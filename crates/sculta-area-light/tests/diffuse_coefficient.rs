use sculta_area_light::{
    rectangle_diffuse_coefficient, DiffuseCoefficient, GeometryError, Vec3,
};

const RANGE: f64 = 6.0;
const PI: f64 = std::f64::consts::PI;

fn upward_rectangle(width: f64, depth: f64, height: f64) -> [Vec3; 4] {
    let x = width * 0.5;
    let y = depth * 0.5;
    [
        Vec3::new(-x, -y, height),
        Vec3::new(x, -y, height),
        Vec3::new(x, y, height),
        Vec3::new(-x, y, height),
    ]
}

fn bottom_facet(width: f64, depth: f64, height: f64) -> [Vec3; 4] {
    let mut corners = upward_rectangle(width, depth, height);
    corners.reverse();
    corners
}

fn coefficient(
    receiver: Vec3,
    width: f64,
    depth: f64,
    source_height: f64,
    visibility: f64,
) -> Result<DiffuseCoefficient, GeometryError> {
    rectangle_diffuse_coefficient(
        receiver,
        Vec3::new(0.0, 0.0, 1.0),
        bottom_facet(width, depth, source_height),
        Vec3::new(0.0, 0.0, -1.0),
        RANGE,
        visibility,
    )
}

/// The old production centroid point formula, deliberately written in the same order of
/// physical terms as shade_pbr: L*A/pi, its two cosines, windowed attenuation and 1/pi.
/// This reference uses the production +emitting_normal*0.02 stand-off, not the source plane.
fn current_centroid_scalar(
    receiver: Vec3,
    width: f64,
    depth: f64,
    source_height: f64,
    visibility: f64,
    luminance: f64,
) -> f64 {
    let area = width * depth;
    let centre = Vec3::new(0.0, 0.0, source_height - 0.02);
    let to_light = centre.sub_for_test(receiver);
    let distance = to_light.length_for_test();
    if distance >= RANGE || distance < 1.0e-4 {
        return 0.0;
    }
    let n_dot_l = to_light.z / distance;
    let panel_cos = n_dot_l;
    if n_dot_l <= 1.0e-4 || panel_cos <= 1.0e-4 {
        return 0.0;
    }
    let t = (distance / RANGE).powi(4);
    let window = (1.0 - t).max(0.0).powi(2);
    let attenuation = visibility * window / (distance * distance + 0.05);
    if attenuation <= 1.0e-6 {
        return 0.0;
    }
    let old_patch_intensity = luminance * area / PI;
    n_dot_l * old_patch_intensity * panel_cos * attenuation / PI
}

trait TestVec3 {
    fn sub_for_test(self, rhs: Self) -> Self;
    fn length_for_test(self) -> f64;
}

impl TestVec3 for Vec3 {
    fn sub_for_test(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }

    fn length_for_test(self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

/// Independent composite midpoint quadrature. Each sample explicitly forms a tiny old
/// point patch with L*dA/pi and a separate receiving 1/pi; it calls neither the new
/// integral, its interval bounds, nor the centroid helper above.
fn independent_patch_midpoint_reference(
    receiver_x: f64,
    receiver_y: f64,
    width: f64,
    depth: f64,
    source_height: f64,
    visibility: f64,
    subdivisions: usize,
) -> f64 {
    let dx = width / subdivisions as f64;
    let dy = depth / subdivisions as f64;
    let shifted_height = source_height - 0.02;
    if shifted_height <= 0.0 {
        return 0.0;
    }
    let mut sum = 0.0;
    for ix in 0..subdivisions {
        let world_x = -0.5 * width + (ix as f64 + 0.5) * dx;
        let x = world_x - receiver_x;
        for iy in 0..subdivisions {
            let world_y = -0.5 * depth + (iy as f64 + 0.5) * dy;
            let y = world_y - receiver_y;
            let distance = (x * x + y * y + shifted_height * shifted_height).sqrt();
            if distance >= RANGE || distance < 1.0e-4 {
                continue;
            }
            let receiving_n_dot_l = shifted_height / distance;
            let outgoing_panel_cos = shifted_height / distance;
            if receiving_n_dot_l <= 1.0e-4 || outgoing_panel_cos <= 1.0e-4 {
                continue;
            }
            let range_ratio = distance / RANGE;
            let window = (1.0 - range_ratio.powi(4)).max(0.0).powi(2);
            let attenuation = visibility * window / (distance * distance + 0.05);
            if attenuation <= 1.0e-6 {
                continue;
            }
            let little_old_patch_intensity = dx * dy / PI;
            let old_patch_scalar = receiving_n_dot_l
                * little_old_patch_intensity
                * outgoing_panel_cos
                * attenuation
                / PI;
            sum += old_patch_scalar;
        }
    }
    sum
}

#[test]
fn far_field_approaches_exact_current_centroid_scalar_with_same_range_and_standoff() {
    let receiver = Vec3::new(0.073, -0.041, 0.0);
    let mut relative_errors = Vec::new();
    for (width, source_height) in [1.02, 2.02, 4.02].map(|height| (0.40, height)) {
        let finite = coefficient(receiver, width, 0.035, source_height, 1.0)
            .expect("far-field finite source");
        let centroid = current_centroid_scalar(receiver, width, 0.035, source_height, 1.0, 1.0);
        let relative = (finite.value - centroid).abs() / finite.value;
        relative_errors.push(relative);
        println!(
            "far field source_z={source_height:.2}, shifted_d={:.6}: finite={:.17e}, current centroid={:.17e}, relative={relative:.6e}, error_estimate={:.3e}, cells={}",
            source_height - 0.02,
            finite.value,
            centroid,
            finite.estimated_absolute_error,
            finite.leaf_cells
        );
    }
    assert!(relative_errors[0] > relative_errors[1]);
    assert!(relative_errors[1] > relative_errors[2]);
    // The full 0.40 m source still differs by about 0.25% at d=4 m. Do not relabel that
    // as sub-0.2% agreement: use a genuinely smaller angular source for the tight far-field
    // check. Halving only its width reduces the second-order variance term by about four.
    let small = coefficient(receiver, 0.20, 0.035, 4.02, 1.0)
        .expect("smaller far-field source at the same position");
    let point = current_centroid_scalar(receiver, 0.20, 0.035, 4.02, 1.0, 1.0);
    let small_relative = (small.value - point).abs() / small.value;
    println!(
        "far-field tight check at the same d=4 m, width=0.20 m: finite={:.17e}, current centroid={point:.17e}, relative={small_relative:.6e}",
        small.value
    );
    assert!(
        small_relative < 0.001,
        "small-angular-source discrepancy exceeds its justified 0.1% band: {small_relative}"
    );
}

#[test]
fn near_field_off_centre_has_a_measured_non_point_result() {
    let receiver = Vec3::new(0.31, -0.043, 0.0);
    let finite = coefficient(receiver, 0.40, 0.035, 0.06, 1.0)
        .expect("displaced near-field receiver");
    let centroid = current_centroid_scalar(receiver, 0.40, 0.035, 0.06, 1.0, 1.0);
    let relative = (finite.value - centroid).abs() / finite.value;
    println!(
        "near/off-axis: finite={:.17e}, centroid={:.17e}, |delta|/finite={relative:.17e}; receiver projected 0.110 m beyond the width edge",
        finite.value, centroid
    );
    assert!(finite.value.is_finite() && finite.value > 0.0);
    assert!(centroid.is_finite() && centroid > 0.0);
    assert!(
        relative > 0.02,
        "this fixture no longer distinguishes finite geometry from its centroid: {relative}"
    );
}

#[test]
fn production_scalar_and_rgb_diffuse_normalization_match_in_point_limit() {
    let receiver = Vec3::new(0.003, -0.002, 0.0);
    let width = 0.00002;
    let depth = 0.000005;
    let source_height = 1.52;
    let finite = coefficient(receiver, width, depth, source_height, 0.83)
        .expect("small point-like source");
    let scalar = current_centroid_scalar(receiver, width, depth, source_height, 0.83, 1.0);
    let scalar_relative = (finite.value - scalar).abs() / scalar;
    println!(
        "point-limit scalar: finite={:.17e}, old centroid={scalar:.17e}, relative={scalar_relative:.3e}, estimate={:.3e}",
        finite.value, finite.estimated_absolute_error
    );
    assert!(scalar_relative < 2.0e-9);

    // These are already prepared L values: material emissive_strength and the shot's
    // emissive_gain are already included. There is intentionally no second gain input.
    let prepared_luminance = [2.4, 0.8, 0.30];
    let base_linear = [0.35, 0.50, 0.70];
    let diffuse_fraction = 0.60;
    for channel in 0..3 {
        let old_scalar = current_centroid_scalar(
            receiver,
            width,
            depth,
            source_height,
            0.83,
            prepared_luminance[channel],
        );
        let old_rgb = base_linear[channel] * diffuse_fraction * old_scalar;
        let integrated_rgb = base_linear[channel]
            * diffuse_fraction
            * prepared_luminance[channel]
            * finite.value;
        let tolerance = old_rgb.abs() * 2.0e-9 + 1.0e-30;
        println!(
            "RGB channel {channel}: old={old_rgb:.17e}, finite={integrated_rgb:.17e}, |delta|={:.3e}",
            (old_rgb - integrated_rgb).abs()
        );
        assert!((old_rgb - integrated_rgb).abs() <= tolerance);
    }
}

#[test]
fn independent_patch_midpoint_refinement_validates_finite_integral() {
    let cases = [
        ("scene facet centre", 0.0, 0.0, 0.40, 0.035, 0.08, 1.0),
        ("scene facet near edge", 0.205, 0.020, 0.40, 0.035, 0.08, 1.0),
        ("displaced close", 0.31, -0.043, 0.40, 0.035, 0.06, 1.0),
        ("wide unequal sides", -0.04, 0.20, 0.12, 0.50, 0.15, 0.70),
    ];
    for (name, rx, ry, width, depth, source_height, visibility) in cases {
        let finite = coefficient(
            Vec3::new(rx, ry, 0.0),
            width,
            depth,
            source_height,
            visibility,
        )
        .expect("Gauss-Legendre integrated test case");
        println!(
            "{name}: four-point GL={:.17e}, two/four-point error estimate={:.3e}, cells={}",
            finite.value, finite.estimated_absolute_error, finite.leaf_cells
        );
        let mut previous: Option<f64> = None;
        let mut previous_change = f64::INFINITY;
        let mut last_change = f64::INFINITY;
        for subdivisions in [16_usize, 32, 64, 128] {
            let reference = independent_patch_midpoint_reference(
                rx,
                ry,
                width,
                depth,
                source_height,
                visibility,
                subdivisions,
            );
            let error = (reference - finite.value).abs();
            if let Some(old) = previous {
                last_change = (reference - old).abs();
                println!(
                    "  {subdivisions:3}x{subdivisions:<3}: midpoint={reference:.17e}, delta-to-GL={error:.3e}, refinement-change={last_change:.3e}"
                );
            } else {
                println!(
                    "  {subdivisions:3}x{subdivisions:<3}: midpoint={reference:.17e}, delta-to-GL={error:.3e}"
                );
            }
            if subdivisions == 64 {
                previous_change = last_change;
            }
            if subdivisions == 128 {
                // Composite midpoint refinement supplies its own error estimate. Do not
                // use the integral's estimate alone to excuse reference discretization error.
                assert!(
                    last_change < 0.45 * previous_change + 1.0e-14,
                    "{name}: midpoint rule did not show second-order refinement"
                );
                let allowed = finite.estimated_absolute_error + 4.0 * last_change + 1.0e-14;
                assert!(
                    error <= allowed,
                    "{name}: independent midpoint error {error:.3e} exceeds combined evidence {allowed:.3e}"
                );
            }
            previous = Some(reference);
        }
    }
}

#[test]
fn orientations_standoff_and_coefficient_inputs_keep_the_strict_domain() {
    let visible = coefficient(Vec3::new(0.0, 0.0, 0.0), 0.40, 0.035, 0.08, 1.0)
        .expect("visible scene facet");
    assert!(visible.value.is_finite() && visible.value > 0.0);
    println!(
        "scene 0.40x0.035 m bottom facet at z=0.08 (stand-off z=0.06): C={:.17e}, estimate={:.3e}, cells={}",
        visible.value, visible.estimated_absolute_error, visible.leaf_cells
    );

    let away = rectangle_diffuse_coefficient(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        upward_rectangle(0.40, 0.035, 0.08),
        Vec3::new(0.0, 0.0, 1.0),
        RANGE,
        1.0,
    )
    .expect("valid away-facing source");
    assert_eq!(away.value.to_bits(), 0.0_f64.to_bits());
    let edge_on = coefficient(Vec3::new(1.0, 1.0, 0.0), 0.40, 0.035, 0.0, 1.0)
        .expect("edge-on source");
    assert_eq!(edge_on.value, 0.0);
    let hidden_by_standoff = coefficient(
        Vec3::new(0.0, 0.0, 0.0),
        0.40,
        0.035,
        0.01,
        1.0,
    )
    .expect("stand-off beyond receiver has clamped receiving cosine");
    assert_eq!(hidden_by_standoff.value, 0.0);

    let wrong_receiver = rectangle_diffuse_coefficient(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
        bottom_facet(0.40, 0.035, 0.08),
        Vec3::new(0.0, 0.0, -1.0),
        RANGE,
        1.0,
    );
    assert_eq!(wrong_receiver, Err(GeometryError::OutsideReceiverHemisphere));
    let invalid_range = coefficient(Vec3::new(0.0, 0.0, 0.0), 0.40, 0.035, 0.08, 1.0)
        .expect("valid geometry");
    assert!(invalid_range.value > 0.0);
    assert_eq!(
        rectangle_diffuse_coefficient(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            bottom_facet(0.40, 0.035, 0.08),
            Vec3::new(0.0, 0.0, -1.0),
            f64::NAN,
            1.0,
        ),
        Err(GeometryError::InvalidSourceRange)
    );
    assert_eq!(
        coefficient(Vec3::new(0.0, 0.0, 0.0), 0.40, 0.035, 0.08, 1.01),
        Err(GeometryError::InvalidUniformVisibility)
    );
}

#[test]
fn tilt_is_not_replaced_by_a_point_and_visibility_zero_is_exact() {
    let slope = 0.5_f64;
    let root = (1.0 + slope * slope).sqrt();
    let emitting = Vec3::new(0.0, slope / root, -1.0 / root);
    let corners = [
        Vec3::new(-0.4, -0.2, 2.0 - slope * 0.2),
        Vec3::new(-0.4, 0.2, 2.0 + slope * 0.2),
        Vec3::new(0.4, 0.2, 2.0 + slope * 0.2),
        Vec3::new(0.4, -0.2, 2.0 - slope * 0.2),
    ];
    assert_eq!(
        rectangle_diffuse_coefficient(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            corners,
            emitting,
            RANGE,
            1.0,
        ),
        Err(GeometryError::UnsupportedNonParallel)
    );
    let invisible = coefficient(Vec3::new(0.0, 0.0, 0.0), 0.40, 0.035, 0.08, 0.0)
        .expect("uniformly shadowed source");
    assert_eq!(invisible.value, 0.0);
    assert_eq!(invisible.estimated_absolute_error, 0.0);
}

#[test]
fn sizes_scaling_and_repeated_calls_are_finite_and_deterministic() {
    let receiver = Vec3::new(0.073, -0.011, 0.0);
    let baseline = coefficient(receiver, 0.40, 0.035, 0.08, 1.0)
        .expect("baseline practical geometry");
    for _ in 0..32 {
        assert_eq!(
            coefficient(receiver, 0.40, 0.035, 0.08, 1.0),
            Ok(baseline)
        );
    }
    let narrower = coefficient(receiver, 0.20, 0.035, 0.08, 1.0)
        .expect("narrower source");
    let thinner = coefficient(receiver, 0.20, 0.0175, 0.08, 1.0)
        .expect("narrower and thinner source");
    assert!(baseline.value > narrower.value && narrower.value > thinner.value);
    println!(
        "sizes: full={:.17e}, half-width={:.17e}, half-width-and-depth={:.17e}",
        baseline.value, narrower.value, thinner.value
    );

    for scale in [0.5, 2.0, 10.0] {
        let scaled = coefficient(
            Vec3::new(receiver.x * scale, receiver.y * scale, 0.0),
            0.40 * scale,
            0.035 * scale,
            0.08 * scale,
            1.0,
        )
        .expect("uniformly scaled finite coefficient");
        println!(
            "uniform scale={scale:4.1}: C={:.17e}, estimate={:.3e}, cells={} (fixed 0.02 m stand-off and 0.05 softening intentionally break angle-style scale invariance)",
            scaled.value, scaled.estimated_absolute_error, scaled.leaf_cells
        );
        assert!(scaled.value.is_finite() && scaled.value > 0.0);
        assert!(scaled.estimated_absolute_error.is_finite());
    }
}
