//! Opt-in solid angles and a narrowly scoped diffuse coefficient for rectangular emitters.
//!
//! This crate deliberately does **not** implement an area-light shader, area shadows,
//! reflection, refraction, diffuse GI, or transmission through dielectrics. The diffuse
//! coefficient is a numerical integration helper, not an integration into `shade_pbr`.
//! This crate has no renderer dependency and is not part of the workspace `default-members`.
//!
//! The first supported domain is intentionally narrow: a valid planar rectangle whose
//! plane is parallel to the receiver plane. For a nonzero result, the emitting face
//! must point towards the receiver, the receiver normal must point towards the source
//! (the two normals are antiparallel), and every corner must lie strictly in the
//! receiver normal's positive hemisphere. Unsupported tilted rectangles return
//! [`GeometryError::UnsupportedNonParallel`]; they are never replaced by points or
//! bounding boxes. A geometrically valid back-facing or exactly edge-on emitter
//! contributes exactly zero instead of illuminating its back.
//!
//! Coordinates are in metres, solid angles in steradians, and all arithmetic is `f64`.
//! The diffuse coefficient additionally reproduces the current renderer's *numeric*
//! `0.02 m` source stand-off, `0.05` distance-softening denominator, range window, and
//! evaluation cut-offs. It is a per-unit-prepared-radiance calibration coefficient, not a
//! universally valid physical unit or an indirect-lighting solution.
//! Relative geometry comparisons use `1e-9`; degenerate input is an error rather
//! than a source of NaN or arbitrary illumination.

use std::error::Error;
use std::fmt;

const GEOMETRY_TOLERANCE: f64 = 1.0e-9;
const TWO_PI: f64 = 2.0 * std::f64::consts::PI;

/// A point or vector in metres. Normals passed to the API need not be normalized.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    fn cross(self, rhs: Self) -> Self {
        Self::new(
            self.y * rhs.z - self.z * rhs.y,
            self.z * rhs.x - self.x * rhs.z,
            self.x * rhs.y - self.y * rhs.x,
        )
    }

    fn length_squared(self) -> f64 {
        self.dot(self)
    }

    fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }

    fn scale(self, factor: f64) -> Self {
        Self::new(self.x * factor, self.y * factor, self.z * factor)
    }

    fn normalized(self, label: &'static str) -> Result<Self, GeometryError> {
        if !self.is_finite() {
            return Err(GeometryError::NonFinite(label));
        }
        let length = self.length();
        if !length.is_finite() {
            return Err(GeometryError::NonFinite(label));
        }
        if length == 0.0 {
            return Err(GeometryError::ZeroLengthDirection(label));
        }
        let unit = self.scale(1.0 / length);
        if unit.is_finite() {
            Ok(unit)
        } else {
            Err(GeometryError::NonFinite(label))
        }
    }
}

/// Explicit validation or supported-domain failures. No variant is a lighting value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeometryError {
    NonFinite(&'static str),
    ZeroLengthDirection(&'static str),
    DuplicateCorners { first: usize, second: usize },
    DegenerateEdge(usize),
    NonPositiveArea,
    NonPlanar,
    NonConvexOrSelfIntersecting,
    NotRectangular,
    NormalWindingMismatch,
    ReceiverCoincidentWithCorner(usize),
    UnsupportedNonParallel,
    OutsideReceiverHemisphere,
    InvalidSourceRange,
    InvalidUniformVisibility,
    IntegrationDidNotConverge,
    NumericalFailure,
}

impl fmt::Display for GeometryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite(label) => write!(f, "{label} contains a non-finite value"),
            Self::ZeroLengthDirection(label) => write!(f, "{label} has zero length"),
            Self::DuplicateCorners { first, second } => {
                write!(f, "rectangle corners {first} and {second} coincide")
            }
            Self::DegenerateEdge(index) => write!(f, "rectangle edge {index} is degenerate"),
            Self::NonPositiveArea => write!(f, "rectangle has no numerically positive area"),
            Self::NonPlanar => write!(f, "rectangle corners are not coplanar"),
            Self::NonConvexOrSelfIntersecting => {
                write!(f, "corner order is not strictly convex and simple")
            }
            Self::NotRectangular => write!(f, "ordered corners do not form a rectangle"),
            Self::NormalWindingMismatch => write!(
                f,
                "emitting normal is not aligned with the ordered corners' winding normal"
            ),
            Self::ReceiverCoincidentWithCorner(index) => {
                write!(f, "receiver coincides with rectangle corner {index}")
            }
            Self::UnsupportedNonParallel => write!(
                f,
                "this increment supports only source and receiver planes that are parallel"
            ),
            Self::OutsideReceiverHemisphere => write!(
                f,
                "a nonzero result requires every source corner in the receiver's positive normal hemisphere"
            ),
            Self::InvalidSourceRange => {
                write!(f, "source_range must be finite and strictly positive")
            }
            Self::InvalidUniformVisibility => {
                write!(f, "uniform_visibility must be finite and in 0.0..=1.0")
            }
            Self::IntegrationDidNotConverge => write!(
                f,
                "the deterministic diffuse integral exceeded its 65536-cell error-estimate budget"
            ),
            Self::NumericalFailure => write!(
                f,
                "analytical solid-angle evaluation failed its finite physical-range check"
            ),
        }
    }
}

impl Error for GeometryError {}

struct ValidRectangle {
    corners: [Vec3; 4],
    normal: Vec3,
    u: Vec3,
    width: f64,
    height: f64,
}

/// Returns the unsigned solid angle, in steradians, subtended by a one-sided
/// rectangular emitting face at `receiver_point`.
///
/// The four `corners` must follow the perimeter in winding order (not merely form a
/// set). Their cross-product winding normal must align with `emitting_normal`;
/// reversing the corners while keeping the old normal is therefore rejected rather
/// than silently cancelling triangles or merging oppositely oriented faces.
/// `receiver_normal` is used only for the documented receiving-hemisphere restriction,
/// not as a cosine weighting: this function returns geometric solid angle, not
/// projected solid angle or irradiance.
///
/// For this first increment, nonzero results are restricted to parallel source and
/// receiver planes. A back-facing or edge-on source returns `Ok(0.0)` after its shape
/// and directions are validated. All other unsupported or malformed input returns an
/// explicit error. The analytical formula is never evaluated for a tilted rectangle.
pub fn rectangle_solid_angle(
    receiver_point: Vec3,
    receiver_normal: Vec3,
    corners: [Vec3; 4],
    emitting_normal: Vec3,
) -> Result<f64, GeometryError> {
    let receiver_normal = receiver_normal.normalized("receiver_normal")?;
    if !receiver_point.is_finite() {
        return Err(GeometryError::NonFinite("receiver_point"));
    }
    let rectangle = validate_rectangle(corners, emitting_normal)?;

    let alignment = rectangle.normal.dot(receiver_normal);
    if !alignment.is_finite() {
        return Err(GeometryError::NumericalFailure);
    }
    if alignment.abs() < 1.0 - GEOMETRY_TOLERANCE {
        return Err(GeometryError::UnsupportedNonParallel);
    }

    for (index, corner) in rectangle.corners.iter().enumerate() {
        let distance_squared = corner.sub(receiver_point).length_squared();
        if !distance_squared.is_finite() {
            return Err(GeometryError::NonFinite("receiver-to-corner direction"));
        }
        if distance_squared == 0.0 {
            return Err(GeometryError::ReceiverCoincidentWithCorner(index));
        }
    }

    // Plane-constant signed separation determines one-sided visibility without an
    // abs() or a clamp that could make an away-facing face luminous.
    let separation = rectangle.normal.dot(receiver_point.sub(rectangle.corners[0]));
    if !separation.is_finite() {
        return Err(GeometryError::NonFinite("source-to-receiver separation"));
    }
    if separation <= 0.0 {
        return Ok(0.0);
    }

    if alignment > -1.0 + GEOMETRY_TOLERANCE
        || rectangle.corners.iter().any(|corner| {
            let cosine_numerator = receiver_normal.dot(corner.sub(receiver_point));
            !cosine_numerator.is_finite() || cosine_numerator <= 0.0
        })
    {
        return Err(GeometryError::OutsideReceiverHemisphere);
    }

    // In the source plane, u/v are orthogonal unit axes following edges 0 and 1.
    // Relative to the receiver's perpendicular projection, opposite corners are
    // (x0,y0) and (x1,y1). For z = separation = h, the defining differential is
    //
    //   dOmega = (emitting_normal . -omega) / |source-receiver|^2 dA
    //          = h / (x^2 + y^2 + h^2)^(3/2) dx dy.
    //
    // Its exact rectangular integral is the four-corner alternating sum of
    // F(x,y) = atan2(x*y, h*sqrt(x^2+y^2+h^2)). No receiver cosine is included.
    let v = rectangle.normal.cross(rectangle.u);
    let relative = rectangle.corners[0].sub(receiver_point);
    let x0 = relative.dot(rectangle.u);
    let y0 = relative.dot(v);
    let x1 = x0 + rectangle.width;
    let y1 = y0 + rectangle.height;
    if ![x0, y0, x1, y1].iter().all(|value| value.is_finite()) {
        return Err(GeometryError::NonFinite("rectangle local coordinates"));
    }

    let corner_term = |x: f64, y: f64| {
        let radius = (x * x + y * y + separation * separation).sqrt();
        (x * y).atan2(separation * radius)
    };
    let omega = corner_term(x1, y1) - corner_term(x0, y1) - corner_term(x1, y0)
        + corner_term(x0, y0);

    // The open receiving hemisphere bounds a finite patch strictly below 2*pi sr.
    // Do not clamp a failed or reversed evaluation into a plausible-looking result.
    if omega.is_finite() && omega > 0.0 && omega < TWO_PI {
        Ok(omega)
    } else {
        Err(GeometryError::NumericalFailure)
    }
}

/// The production point-sampled emissive patch is moved this far along its emitting normal.
pub const SOURCE_STANDOFF_METERS: f64 = 0.02;
/// The raw numeric constant in the production `distance_squared + 0.05` denominator.
pub const DISTANCE_SOFTENING: f64 = 0.05;
/// Absolute part of the accepted Gauss-Legendre integration error-estimate budget.
pub const DIFFUSE_ABSOLUTE_ERROR_TOLERANCE: f64 = 1.0e-30;
/// Relative part of the accepted Gauss-Legendre integration error-estimate budget.
pub const DIFFUSE_RELATIVE_ERROR_TOLERANCE: f64 = 1.0e-10;

/// A diffuse scalar coefficient and its deterministic integration diagnostics.
///
/// `value` multiplies each channel of already prepared emissive radiance `L` (including
/// material strength and the shot's emissive gain), then the receiver's linear base colour
/// and `(1-metallic)`. It already contains both production factors of `1/pi` and the
/// supplied uniform visibility. `estimated_absolute_error` is the summed difference
/// between two- and four-point Gauss-Legendre rules, not a mathematical proof certificate.
/// Neither that estimate nor this value includes a future renderer's shadow, geometry,
/// f32-rounding, or point-budget errors. `leaf_cells` makes the work auditable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiffuseCoefficient {
    pub value: f64,
    pub estimated_absolute_error: f64,
    pub leaf_cells: usize,
}

#[derive(Clone, Copy, Debug)]
struct IntegralCell {
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    coarse: f64,
    fine: f64,
}

impl IntegralCell {
    fn value(self) -> f64 {
        self.fine
    }

    fn error_estimate(self) -> f64 {
        (self.fine - self.coarse).abs()
    }
}

/// Integrates the current production point-sampled emissive-patch *diffuse scalar* over
/// a finite, stand-off-shifted rectangle, per unit of prepared emissive radiance.
///
/// For each infinitesimal source patch `dA`, the current convention is
/// `dI = L*dA/pi` and, before receiver base colour and metallic,
///
/// `dC = visibility * N.L * cos_emit * window / (distance^2 + 0.05) * dI / pi`.
///
/// `window = max(1-(distance/source_range)^4, 0)^2`. The returned value is the
/// integral of `dC/L`, with every source patch moved by `+emitting_normal*0.02 m`, just
/// like the production centroid patch. The same `distance < 1e-4`, distance/range,
/// cosine `<= 1e-4`, and attenuation `<= 1e-6` early-outs are evaluated per patch. Use
/// `diffuse_rgb = base_linear * (1-metallic) * prepared_emissive_rgb * coefficient.value`.
/// No emissive strength/gain is applied here. GGX is deliberately excluded.
///
/// `uniform_visibility` is one already evaluated scalar in `0..=1` shared by every source
/// patch. It permits a like-for-like comparison with one current centroid shadow value;
/// it is **not area-shadow integration**. Shadows varying across the rectangle, indirect
/// bounces, transmission/refraction, and specular area lobes remain unimplemented.
///
/// This is deterministic adaptive numerical integration, not a closed-form solution. Each
/// cell is evaluated by independent two- and four-point Gauss-Legendre tensor-product rules;
/// their absolute difference is its conservative local *error estimate*. Refinement stops
/// only when the summed estimate is at most `1e-30 + 1e-10*value`, or when the 65536-leaf
/// budget is exhausted with [`GeometryError::IntegrationDidNotConverge`]. Discontinuous
/// production cut-offs can defeat any smooth-rule estimate, so this field is not represented
/// as a rigorous bound; an independent midpoint-refinement suite checks realistic cases.
///
/// Domain, one-sidedness, winding, finite-value, and rectangle validation are exactly the
/// existing [`rectangle_solid_angle`] gate. Tilted/nonparallel receiver planes still return
/// [`GeometryError::UnsupportedNonParallel`]. If the 0.02 m stand-off moves a front-facing
/// source onto or beyond the receiver plane, all parallel patches have zero receiving
/// cosine under the production clamp, so the coefficient is exactly zero.
#[allow(
    clippy::too_many_lines,
    reason = "the two-quadrature refinement keeps its numeric controls together"
)]
pub fn rectangle_diffuse_coefficient(
    receiver_point: Vec3,
    receiver_normal: Vec3,
    corners: [Vec3; 4],
    emitting_normal: Vec3,
    source_range: f64,
    uniform_visibility: f64,
) -> Result<DiffuseCoefficient, GeometryError> {
    // Reuse the complete public geometry gate so no coefficient-only domain can drift away
    // from the solid-angle implementation. Exact back/edge-on results remain exact zero.
    let solid_angle = rectangle_solid_angle(
        receiver_point,
        receiver_normal,
        corners,
        emitting_normal,
    )?;
    if !source_range.is_finite() || source_range <= 0.0 {
        return Err(GeometryError::InvalidSourceRange);
    }
    if !uniform_visibility.is_finite()
        || !(0.0..=1.0).contains(&uniform_visibility)
    {
        return Err(GeometryError::InvalidUniformVisibility);
    }
    if solid_angle == 0.0 || uniform_visibility == 0.0 {
        return Ok(DiffuseCoefficient {
            value: 0.0,
            estimated_absolute_error: 0.0,
            leaf_cells: 0,
        });
    }

    // The gate above has already validated this same input. Retrieving its local axes is
    // cheaper and safer than duplicating a subtly different rectangle validator here.
    let rectangle = validate_rectangle(corners, emitting_normal)?;
    let separation = rectangle.normal.dot(receiver_point.sub(rectangle.corners[0]));
    let effective_height = separation - SOURCE_STANDOFF_METERS;
    if effective_height <= 0.0 {
        return Ok(DiffuseCoefficient {
            value: 0.0,
            estimated_absolute_error: 0.0,
            leaf_cells: 0,
        });
    }

    // The stand-off follows the source normal, towards the receiver for a front-facing
    // source. In the local source plane only radial distance enters this parallel kernel.
    let standoff_corner = rectangle.corners[0]
        .add(rectangle.normal.scale(SOURCE_STANDOFF_METERS));
    let relative = standoff_corner.sub(receiver_point);
    let v = rectangle.normal.cross(rectangle.u);
    let initial_x = relative.dot(rectangle.u);
    let initial_y = relative.dot(v);
    if !effective_height.is_finite()
        || !initial_x.is_finite()
        || !initial_y.is_finite()
    {
        return Err(GeometryError::NonFinite("diffuse local coordinates"));
    }
    let initial = integrate_cell(
        initial_x,
        initial_x + rectangle.width,
        initial_y,
        initial_y + rectangle.height,
        effective_height,
        source_range,
        uniform_visibility,
    )?;
    let mut cells = vec![initial];

    // Globally refine the largest error contribution first. This avoids distributing an
    // absolute tolerance over tiny or thin patches before their coefficient is known.
    const MAX_LEAF_CELLS: usize = 65_536;
    loop {
        let value = cells.iter().map(|cell| cell.value()).sum::<f64>();
        let error_estimate =
            cells.iter().map(|cell| cell.error_estimate()).sum::<f64>();
        if !value.is_finite() || !error_estimate.is_finite() {
            return Err(GeometryError::NonFinite("diffuse coefficient"));
        }
        if error_estimate
            <= DIFFUSE_ABSOLUTE_ERROR_TOLERANCE
                + DIFFUSE_RELATIVE_ERROR_TOLERANCE * value
        {
            return Ok(DiffuseCoefficient {
                value,
                estimated_absolute_error: error_estimate,
                leaf_cells: cells.len(),
            });
        }
        if cells.len() >= MAX_LEAF_CELLS {
            return Err(GeometryError::IntegrationDidNotConverge);
        }
        let (split_index, _) = cells
            .iter()
            .enumerate()
            .max_by(|(_, left), (_, right)| {
                left.error_estimate().total_cmp(&right.error_estimate())
            })
            .expect("a nonconverged integral always has a cell to split");
        let cell = cells.swap_remove(split_index);
        let (left, right) = if cell.x1 - cell.x0 >= cell.y1 - cell.y0 {
            let middle = cell.x0 + 0.5 * (cell.x1 - cell.x0);
            (
                integrate_cell(
                    cell.x0,
                    middle,
                    cell.y0,
                    cell.y1,
                    effective_height,
                    source_range,
                    uniform_visibility,
                )?,
                integrate_cell(
                    middle,
                    cell.x1,
                    cell.y0,
                    cell.y1,
                    effective_height,
                    source_range,
                    uniform_visibility,
                )?,
            )
        } else {
            let middle = cell.y0 + 0.5 * (cell.y1 - cell.y0);
            (
                integrate_cell(
                    cell.x0,
                    cell.x1,
                    cell.y0,
                    middle,
                    effective_height,
                    source_range,
                    uniform_visibility,
                )?,
                integrate_cell(
                    cell.x0,
                    cell.x1,
                    middle,
                    cell.y1,
                    effective_height,
                    source_range,
                    uniform_visibility,
                )?,
            )
        };
        cells.push(left);
        cells.push(right);
    }
}

fn integrate_cell(
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    height: f64,
    source_range: f64,
    visibility: f64,
) -> Result<IntegralCell, GeometryError> {
    if !((x1 - x0) * (y1 - y0)).is_finite() || x1 <= x0 || y1 <= y0 {
        return Err(GeometryError::NonFinite("diffuse integration cell"));
    }
    const TWO_POINT_NODES: [f64; 1] = [0.5773502691896258];
    const TWO_POINT_WEIGHTS: [f64; 1] = [1.0];
    const FOUR_POINT_NODES: [f64; 4] = [
        0.1834346424956498,
        0.5255324099163290,
        0.7966664774136267,
        0.9602898564975363,
    ];
    const FOUR_POINT_WEIGHTS: [f64; 4] = [
        0.3626837833783620,
        0.3137066458778873,
        0.2223810344533745,
        0.1012285362903763,
    ];
    let coarse = gauss_legendre_cell(
        x0,
        x1,
        y0,
        y1,
        height,
        source_range,
        visibility,
        &TWO_POINT_NODES,
        &TWO_POINT_WEIGHTS,
    );
    let fine = gauss_legendre_cell(
        x0,
        x1,
        y0,
        y1,
        height,
        source_range,
        visibility,
        &FOUR_POINT_NODES,
        &FOUR_POINT_WEIGHTS,
    );
    if !coarse.is_finite() || !fine.is_finite() {
        return Err(GeometryError::NonFinite("diffuse quadrature"));
    }
    Ok(IntegralCell {
        x0,
        x1,
        y0,
        y1,
        coarse,
        fine,
    })
}

#[allow(
    clippy::too_many_arguments,
    reason = "cell geometry, kernel calibration and tensor rule are independent numeric inputs"
)]
fn gauss_legendre_cell(
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    height: f64,
    source_range: f64,
    visibility: f64,
    nodes: &[f64],
    weights: &[f64],
) -> f64 {
    let x_middle = x0 + 0.5 * (x1 - x0);
    let y_middle = y0 + 0.5 * (y1 - y0);
    let x_half_width = 0.5 * (x1 - x0);
    let y_half_width = 0.5 * (y1 - y0);
    let mut sum = 0.0;
    for (x_index, x_node) in nodes.iter().enumerate() {
        for x_sign in [-1.0, 1.0] {
            let x = x_middle + x_sign * x_half_width * x_node;
            for (y_index, y_node) in nodes.iter().enumerate() {
                for y_sign in [-1.0, 1.0] {
                    let y = y_middle + y_sign * y_half_width * y_node;
                    let radius = (x * x + y * y + height * height).sqrt();
                    sum += production_density(radius, height, source_range, visibility)
                        * weights[x_index]
                        * weights[y_index];
                }
            }
        }
    }
    sum * x_half_width * y_half_width
}

/// Scalar density per unit prepared radiance. Keeping the two cosines visible here makes
/// the two production `1/pi` factors (patch intensity and receiver diffusion) explicit.
fn production_density(radius: f64, height: f64, range: f64, visibility: f64) -> f64 {
    if radius >= range || radius < 1.0e-4 {
        return 0.0;
    }
    let receiving_cosine = height / radius;
    let emitting_cosine = receiving_cosine;
    if receiving_cosine <= 1.0e-4 || emitting_cosine <= 1.0e-4 {
        return 0.0;
    }
    let window = (1.0 - (radius / range).powi(4)).max(0.0).powi(2);
    let attenuation = window / (radius * radius + DISTANCE_SOFTENING) * visibility;
    if attenuation <= 1.0e-6 {
        return 0.0;
    }
    receiving_cosine * emitting_cosine * attenuation
        / (std::f64::consts::PI * std::f64::consts::PI)
}

fn validate_rectangle(
    corners: [Vec3; 4],
    emitting_normal: Vec3,
) -> Result<ValidRectangle, GeometryError> {
    let emitting_normal = emitting_normal.normalized("emitting_normal")?;
    for corner in corners {
        if !corner.is_finite() {
            return Err(GeometryError::NonFinite("rectangle corner"));
        }
    }
    for first in 0..4 {
        for second in (first + 1)..4 {
            if corners[first].sub(corners[second]).length_squared() == 0.0 {
                return Err(GeometryError::DuplicateCorners { first, second });
            }
        }
    }

    let edges: [Vec3; 4] = std::array::from_fn(|index| {
        corners[(index + 1) % 4].sub(corners[index])
    });
    let lengths = edges.map(Vec3::length);
    let scale = lengths.iter().copied().fold(0.0_f64, f64::max);
    if !scale.is_finite() || scale == 0.0 {
        return Err(GeometryError::NonPositiveArea);
    }
    for (index, length) in lengths.iter().enumerate() {
        if !length.is_finite() || *length <= f64::EPSILON * scale {
            return Err(GeometryError::DegenerateEdge(index));
        }
    }

    let winding = edges[0].cross(edges[1]);
    let twice_area = winding.length();
    if !twice_area.is_finite()
        || twice_area <= 64.0 * f64::EPSILON * scale * scale
    {
        return Err(GeometryError::NonPositiveArea);
    }
    let winding_normal = winding.scale(1.0 / twice_area);

    // Check planarity before trying to classify the perimeter's shape.
    if corners.iter().any(|corner| {
        let offset = winding_normal.dot(corner.sub(corners[0]));
        !offset.is_finite() || offset.abs() > GEOMETRY_TOLERANCE * scale
    }) {
        return Err(GeometryError::NonPlanar);
    }

    // All consecutive turns must have the same strictly positive orientation as
    // the first. This catches concave, self-crossed, and stale/cancelled windings.
    for index in 0..4 {
        let turn = edges[index]
            .cross(edges[(index + 1) % 4])
            .dot(winding_normal);
        if !turn.is_finite() || turn <= 64.0 * f64::EPSILON * scale * scale {
            return Err(GeometryError::NonConvexOrSelfIntersecting);
        }
    }

    let opposite_residual = |first: usize, second: usize| {
        edges[first].add(edges[second]).length()
    };
    if opposite_residual(0, 2) > GEOMETRY_TOLERANCE * scale
        || opposite_residual(1, 3) > GEOMETRY_TOLERANCE * scale
        || edges[0].dot(edges[1]).abs() > GEOMETRY_TOLERANCE * lengths[0] * lengths[1]
    {
        return Err(GeometryError::NotRectangular);
    }
    if winding_normal.dot(emitting_normal) < 1.0 - GEOMETRY_TOLERANCE {
        return Err(GeometryError::NormalWindingMismatch);
    }

    let area = lengths[0] * lengths[1];
    if !area.is_finite() || area <= 0.0 {
        return Err(GeometryError::NonPositiveArea);
    }
    Ok(ValidRectangle {
        corners,
        normal: emitting_normal,
        u: edges[0].scale(1.0 / lengths[0]),
        width: lengths[0],
        height: lengths[1],
    })
}
