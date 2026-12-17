//! Opt-in, geometry-only solid angles for finite rectangular emitters.
//!
//! This crate deliberately does **not** implement an area-light shader, visibility,
//! shadows, reflection, refraction, diffuse GI, or transmission through dielectrics.
//! It has no renderer dependency and is not part of the workspace `default-members`.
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
//! Coordinates are in metres, angles in steradians, and all arithmetic is `f64`.
//! Relative comparisons use `1e-9`; geometrically degenerate input is an error rather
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
