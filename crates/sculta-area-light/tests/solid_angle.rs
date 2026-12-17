use sculta_area_light::{rectangle_solid_angle, GeometryError, Vec3};

const RELATIVE_LIMIT: f64 = 1.0e-12;
const ABSOLUTE_LIMIT: f64 = 2.0e-11;

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "actual={actual:.17e}, expected={expected:.17e}, tolerance={tolerance:.3e}"
    );
}

/// A +Z-facing rectangle at z=height. Its corners wind counterclockwise from +Z.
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

/// A luminous bottom facet: same physical rectangle, reversed order and -Z normal.
fn bottom_facet(width: f64, depth: f64, height: f64) -> [Vec3; 4] {
    let mut corners = upward_rectangle(width, depth, height);
    corners.reverse();
    corners
}

fn bottom_solid_angle(
    receiver: Vec3,
    width: f64,
    depth: f64,
    height: f64,
) -> Result<f64, GeometryError> {
    rectangle_solid_angle(
        receiver,
        Vec3::new(0.0, 0.0, 1.0),
        bottom_facet(width, depth, height),
        Vec3::new(0.0, 0.0, -1.0),
    )
}

#[test]
fn visible_patch_is_positive_and_away_facing_patch_is_exactly_zero() {
    let visible = bottom_solid_angle(Vec3::new(0.0, 0.0, 0.0), 0.40, 0.035, 0.08)
        .expect("visible bottom facet");
    assert!(visible.is_finite() && visible > 0.0);

    // This source is above the receiver too, but its emitting face points +Z,
    // away from the receiver. Geometric validity does not make its back luminous.
    let away = rectangle_solid_angle(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        upward_rectangle(0.40, 0.035, 0.08),
        Vec3::new(0.0, 0.0, 1.0),
    )
    .expect("valid away-facing source has a zero one-sided contribution");
    assert_eq!(away.to_bits(), 0.0_f64.to_bits());

    // Exactly edge-on is also zero, not a signed negative area or NaN.
    let edge_on = bottom_solid_angle(Vec3::new(1.0, 1.0, 0.0), 0.40, 0.035, 0.0)
        .expect("edge-on finite rectangle");
    assert_eq!(edge_on, 0.0);
}

#[test]
fn far_field_approaches_area_over_distance_squared_in_steradians() {
    let width = 0.40;
    let depth = 0.035;
    let height = 200.0;
    let omega = bottom_solid_angle(Vec3::new(0.0, 0.0, 0.0), width, depth, height)
        .expect("far-field practical facet");
    let point_far_field = width * depth / (height * height);
    let relative_error = (omega - point_far_field).abs() / omega;
    println!(
        "far field: omega={omega:.17e} sr, A/d^2={point_far_field:.17e} sr, relative error={relative_error:.3e}"
    );
    assert!(relative_error < 1.0e-6);

    // A second, still-far configuration avoids tying the check to a convenient
    // metre/steradian conversion at just one distance.
    let small = bottom_solid_angle(Vec3::new(0.0, 0.0, 0.0), 0.02, 0.01, 10.0)
        .expect("small angular rectangle");
    close(small, 0.0002 / 100.0, 3.0e-12);
}

/// Independent composite Gauss-Legendre quadrature of the projected spherical
/// domain: h/(x^2+y^2+h^2)^(3/2) over the actual finite source rectangle.
/// This never calls rectangle_solid_angle or its four-corner analytical formula.
fn independent_parallel_quadrature(
    receiver_x: f64,
    receiver_y: f64,
    width: f64,
    depth: f64,
    height: f64,
    subdivisions_per_axis: usize,
) -> f64 {
    const NODES: [f64; 4] = [
        0.1834346424956498,
        0.5255324099163290,
        0.7966664774136267,
        0.9602898564975363,
    ];
    const WEIGHTS: [f64; 4] = [
        0.3626837833783620,
        0.3137066458778873,
        0.2223810344533745,
        0.1012285362903763,
    ];

    // Every sample carries its own source-plane Jacobian and both tensor-product
    // weights; this is neither a sampled centroid model nor the analytical formula.
    let mut sum = 0.0;
    let x_min = -0.5 * width - receiver_x;
    let x_max = 0.5 * width - receiver_x;
    let y_min = -0.5 * depth - receiver_y;
    let y_max = 0.5 * depth - receiver_y;
    let x_step = (x_max - x_min) / subdivisions_per_axis as f64;
    let y_step = (y_max - y_min) / subdivisions_per_axis as f64;
    for x_cell in 0..subdivisions_per_axis {
        let x_mid = x_min + (x_cell as f64 + 0.5) * x_step;
        for x_index in 0..4 {
            for x_sign in [-1.0, 1.0] {
                let x = x_mid + x_sign * 0.5 * x_step * NODES[x_index];
                for y_cell in 0..subdivisions_per_axis {
                    let y_mid = y_min + (y_cell as f64 + 0.5) * y_step;
                    for y_index in 0..4 {
                        for y_sign in [-1.0, 1.0] {
                            let y = y_mid + y_sign * 0.5 * y_step * NODES[y_index];
                            let radius_squared = x * x + y * y + height * height;
                            let jacobian = height / (radius_squared * radius_squared.sqrt());
                            sum += jacobian
                                * WEIGHTS[x_index]
                                * WEIGHTS[y_index];
                        }
                    }
                }
            }
        }
    }
    sum * x_step * y_step * 0.25
}

#[test]
fn independent_quadrature_converges_on_axis_off_axis_and_in_the_near_field() {
    let cases = [
        ("practical centre", 0.0, 0.0, 0.40, 0.035, 0.08, 128),
        ("off-axis close", 0.16, 0.022, 0.40, 0.035, 0.004, 128),
        ("fully displaced near field", 0.31, -0.043, 0.40, 0.035, 0.003, 128),
        ("large coverage", 0.0, 0.0, 0.40, 0.035, 0.0005, 2048),
    ];
    for (name, rx, ry, width, depth, height, finest) in cases {
        let analytical = bottom_solid_angle(Vec3::new(rx, ry, 0.0), width, depth, height)
            .expect("accepted parallel geometry");
        println!("{name}: analytical={analytical:.17e} sr");
        let mut coarse_error = f64::INFINITY;
        for subdivisions in [4_usize, 8, 16, 32, 64, 128, 256, 512, 1024, 2048] {
            if subdivisions > finest {
                continue;
            }
            let numerical = independent_parallel_quadrature(
                rx,
                ry,
                width,
                depth,
                height,
                subdivisions,
            );
            let error = (numerical - analytical).abs();
            println!(
                "  {subdivisions:3}x{subdivisions:<3} cells: quadrature={numerical:.17e} error={error:.3e}"
            );
            if subdivisions == 4 {
                coarse_error = error;
            }
            if subdivisions == finest {
                assert!(
                    error <= ABSOLUTE_LIMIT,
                    "{name}: independent reference differs by {error:.3e} sr"
                );
                if coarse_error > ABSOLUTE_LIMIT {
                    assert!(
                        error < coarse_error * 1.0e-3,
                        "{name}: refinement improved by less than three orders of magnitude"
                    );
                }
            }
        }
    }
}

#[test]
fn near_field_is_not_a_point_at_centroid_and_coverage_is_bounded() {
    let receiver = Vec3::new(0.16, 0.022, 0.0);
    let width = 0.40;
    let depth = 0.035;
    let height = 0.004;
    let finite = bottom_solid_angle(receiver, width, depth, height).expect("near field");
    let distance_squared = receiver.x * receiver.x + receiver.y * receiver.y + height * height;
    let source_cosine = height / distance_squared.sqrt();
    let centroid_point = width * depth * source_cosine / distance_squared;
    let relative_difference = (finite - centroid_point).abs() / finite;
    println!(
        "near/off-axis: finite rectangle={finite:.17e} sr, centroid point={centroid_point:.17e} sr, relative difference={relative_difference:.3e}"
    );
    assert!(relative_difference > 0.98 && finite > 50.0 * centroid_point);

    let almost_hemisphere = bottom_solid_angle(Vec3::new(0.0, 0.0, 0.0), 0.40, 0.035, 1.0e-6)
        .expect("large but finite angular coverage");
    println!("large coverage: {almost_hemisphere:.17e} sr; open-hemisphere bound=6.283185307179586 sr");
    assert!(almost_hemisphere > 3.13);
    assert!(almost_hemisphere < 2.0 * std::f64::consts::PI);

    let wide = bottom_solid_angle(Vec3::new(0.0, 0.0, 0.0), 0.40, 0.035, 0.02)
        .expect("wide source");
    let narrow = bottom_solid_angle(Vec3::new(0.0, 0.0, 0.0), 0.20, 0.035, 0.02)
        .expect("narrower source");
    let thinner = bottom_solid_angle(Vec3::new(0.0, 0.0, 0.0), 0.20, 0.0175, 0.02)
        .expect("narrower and thinner source");
    assert!(wide > narrow && narrow > thinner && thinner > 0.0);
}

#[test]
fn uniform_scaling_preserves_angle_and_repeated_calls_are_bit_reproducible() {
    let receiver = Vec3::new(0.073, -0.011, 0.0);
    let baseline = bottom_solid_angle(receiver, 0.40, 0.035, 0.017)
        .expect("baseline scaled geometry");
    for _ in 0..32 {
        let repeated = bottom_solid_angle(receiver, 0.40, 0.035, 0.017)
            .expect("repeated scaled geometry");
        assert_eq!(baseline.to_bits(), repeated.to_bits());
    }
    for scale in [0.01, 0.1, 10.0, 100.0] {
        let scaled = bottom_solid_angle(
            Vec3::new(receiver.x * scale, receiver.y * scale, 0.0),
            0.40 * scale,
            0.035 * scale,
            0.017 * scale,
        )
        .expect("uniformly scaled geometry");
        let error = (scaled - baseline).abs();
        println!("scale={scale:6.2}: omega={scaled:.17e}, |delta|={error:.3e}");
        assert!(error <= RELATIVE_LIMIT * baseline);
    }
}

#[test]
fn malformed_stale_and_unsupported_shapes_are_explicit_errors() {
    let normal = Vec3::new(0.0, 0.0, 1.0);
    let receiver = Vec3::new(0.0, 0.0, -1.0);
    let rectangle = upward_rectangle(2.0, 1.0, 0.0);
    let evaluate = |corners| rectangle_solid_angle(receiver, normal, corners, normal);

    let mut duplicate = rectangle;
    duplicate[1] = duplicate[0];
    assert!(matches!(
        evaluate(duplicate),
        Err(GeometryError::DuplicateCorners { .. })
    ));

    let bow_tie = [
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(-1.0, 1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
    ];
    assert_eq!(
        evaluate(bow_tie),
        Err(GeometryError::NonConvexOrSelfIntersecting)
    );

    let concave = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(1.0, 0.5, 0.0),
        Vec3::new(0.0, 2.0, 0.0),
    ];
    assert_eq!(
        evaluate(concave),
        Err(GeometryError::NonConvexOrSelfIntersecting)
    );

    let nonplanar = [
        Vec3::new(-1.0, -0.5, 0.0),
        Vec3::new(1.0, -0.5, 0.0),
        Vec3::new(1.0, 0.5, 0.2),
        Vec3::new(-1.0, 0.5, 0.0),
    ];
    assert_eq!(evaluate(nonplanar), Err(GeometryError::NonPlanar));

    let sheared = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 0.5, 0.0),
        Vec3::new(2.0, 1.5, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    assert_eq!(evaluate(sheared), Err(GeometryError::NotRectangular));

    let mut reversed = rectangle;
    reversed.reverse();
    assert_eq!(
        evaluate(reversed),
        Err(GeometryError::NormalWindingMismatch)
    );

    let mut nan_corner = rectangle;
    nan_corner[2].x = f64::NAN;
    assert_eq!(evaluate(nan_corner), Err(GeometryError::NonFinite("rectangle corner")));
    assert_eq!(
        rectangle_solid_angle(receiver, Vec3::new(0.0, 0.0, 0.0), rectangle, normal),
        Err(GeometryError::ZeroLengthDirection("receiver_normal"))
    );
    assert_eq!(
        rectangle_solid_angle(rectangle[2], normal, rectangle, normal),
        Err(GeometryError::ReceiverCoincidentWithCorner(2))
    );
}

#[test]
fn tilted_sources_and_wrong_receiving_hemispheres_are_not_silently_accepted() {
    // A valid rotated rectangle, not a malformed shape; only its receiver plane is
    // outside this increment's supported parallel domain.
    let slope = 0.5_f64;
    let z0 = 2.0;
    let root = (1.0 + slope * slope).sqrt();
    let emitting = Vec3::new(0.0, slope / root, -1.0 / root);
    let corners = [
        Vec3::new(-0.4, -0.2, z0 - slope * 0.2),
        Vec3::new(-0.4, 0.2, z0 + slope * 0.2),
        Vec3::new(0.4, 0.2, z0 + slope * 0.2),
        Vec3::new(0.4, -0.2, z0 - slope * 0.2),
    ];
    // The supplied normal exactly matches the winding, isolating the domain check.

    assert_eq!(
        rectangle_solid_angle(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            corners,
            emitting,
        ),
        Err(GeometryError::UnsupportedNonParallel)
    );

    assert_eq!(
        rectangle_solid_angle(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            bottom_facet(0.40, 0.035, 0.08),
            Vec3::new(0.0, 0.0, -1.0),
        ),
        Err(GeometryError::OutsideReceiverHemisphere)
    );
}
