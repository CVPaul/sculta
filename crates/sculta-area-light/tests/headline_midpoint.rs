use sculta_area_light::{rectangle_diffuse_coefficient, Vec3};

const RANGE: f64 = 6.0;
const PI: f64 = std::f64::consts::PI;

/// Copied without numerical changes from the original `tests/diffuse_coefficient.rs`
/// independent_patch_midpoint_reference (lines 90-140 in the source snapshot).
/// This forms independent tiny old patches; it never calls either GL refinement loop.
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
fn real_bridge_direct_case_retains_independent_midpoint_convergence_evidence() {
    let receiver = Vec3::new(0.305, -0.045, 0.0);
    // Exact make_box bottom corners after its z translation, from the read-only core fixture.
    let corners = [
        Vec3::new(-0.20, -0.0175, 0.08),
        Vec3::new(-0.20, 0.0175, 0.08),
        Vec3::new(0.20, 0.0175, 0.08),
        Vec3::new(0.20, -0.0175, 0.08),
    ];
    let coefficient = rectangle_diffuse_coefficient(
        receiver,
        Vec3::new(0.0, 0.0, 1.0),
        corners,
        Vec3::new(0.0, 0.0, -1.0),
        RANGE,
        1.0,
    )
    .expect("supported exact bridge geometry");
    assert_eq!(coefficient.leaf_cells, 3758);
    let mut previous: Option<f64> = None;
    let mut previous_change = f64::INFINITY;
    let mut last_change = f64::INFINITY;
    for subdivisions in [16_usize, 32, 64, 128] {
        let reference = independent_patch_midpoint_reference(
            receiver.x,
            receiver.y,
            0.40,
            0.035,
            0.08,
            1.0,
            subdivisions,
        );
        let error = (reference - coefficient.value).abs();
        if let Some(old) = previous {
            last_change = (reference - old).abs();
        }
        println!(
            "real-direct-96 midpoint={subdivisions}x{subdivisions} reference={reference:.17e} delta_to_candidate={error:.3e} refinement_change={last_change:.3e}"
        );
        if subdivisions == 64 {
            previous_change = last_change;
        }
        if subdivisions == 128 {
            assert!(
                last_change < 0.45 * previous_change + 1.0e-14,
                "midpoint rule did not show its original second-order refinement evidence"
            );
            let allowed = coefficient.estimated_absolute_error + 4.0 * last_change + 1.0e-14;
            assert!(
                error <= allowed,
                "midpoint error {error:.3e} exceeds original combined evidence {allowed:.3e}"
            );
        }
        previous = Some(reference);
    }
}
