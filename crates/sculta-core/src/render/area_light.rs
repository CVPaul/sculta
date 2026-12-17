//! Feature-gated finite-rectangle diffuse experiment for the production emitter path.
//!
//! This is deliberately not a general area-light backend. Only a retained emitter cluster
//! containing exactly the two triangles of one original four-corner face can carry rectangle
//! metadata. Every other source keeps the old point approximation. In particular, no bounding
//! box, arbitrary quad, or cluster of coplanar faces is promoted to a rectangle.

use super::{PolyMesh, Vec3};
use sculta_area_light::{
    rectangle_diffuse_coefficient, GeometryError, Vec3 as AreaVec3,
};
use std::cell::{Cell, RefCell};

thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static SOURCES: RefCell<Vec<Option<RectangleSource>>> = const { RefCell::new(Vec::new()) };
    static STATS: Cell<RectangleDiffuseStats> = const { Cell::new(EMPTY_STATS) };
}

const EMPTY_STATS: RectangleDiffuseStats = RectangleDiffuseStats {
    retained_emitters: 0,
    rectangle_sources: 0,
    integral_calls: 0,
    exact_zero_calls: 0,
    nonparallel_fallback_calls: 0,
    invalid_geometry_fallback_calls: 0,
    nonconvergent_fallback_calls: 0,
    integral_leaf_cells: 0,
};

/// Counts accumulated since the outermost experiment guard was created.
///
/// Emitter/source counts include gathers, while shading and leaf-cell counts include only
/// supported rectangles that reached the numerical helper. Source and receiver geometry is
/// still constrained by `sculta-area-light`; unsupported receivers use the old point term and
/// increment the applicable fallback counter instead of being called area-integrated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectangleDiffuseStats {
    pub retained_emitters: usize,
    pub rectangle_sources: usize,
    pub integral_calls: usize,
    pub exact_zero_calls: usize,
    pub nonparallel_fallback_calls: usize,
    pub invalid_geometry_fallback_calls: usize,
    pub nonconvergent_fallback_calls: usize,
    pub integral_leaf_cells: usize,
}

/// Return the counters for the current thread's active experiment.
#[must_use]
pub fn rectangle_diffuse_stats() -> RectangleDiffuseStats {
    STATS.with(Cell::get)
}

/// Thread-local RAII switch. Creating this guard is the only way to enable the experiment.
/// Drop restores the previous state and removes source metadata when this is the outer guard.
#[must_use = "the experiment remains enabled only while this guard is held"]
pub struct RectangleDiffuseGuard {
    outer: bool,
    // A thread-local guard must not be sent to another thread before it is dropped.
    _not_send: std::marker::PhantomData<std::rc::Rc<()>>,
}

/// Enable finite-rectangle diffuse shading on this thread until the returned guard drops.
/// This API exists only with Cargo feature `area-light-experiment`.
#[must_use = "the experiment remains enabled only while this guard is held"]
pub fn begin_rectangle_diffuse_experiment() -> RectangleDiffuseGuard {
    let outer = ENABLED.with(|enabled| {
        let was_enabled = enabled.replace(true);
        !was_enabled
    });
    if outer {
        SOURCES.with(|sources| sources.borrow_mut().clear());
        STATS.with(|stats| stats.set(EMPTY_STATS));
    }
    RectangleDiffuseGuard {
        outer,
        _not_send: std::marker::PhantomData,
    }
}

impl Drop for RectangleDiffuseGuard {
    fn drop(&mut self) {
        if self.outer {
            SOURCES.with(|sources| sources.borrow_mut().clear());
            STATS.with(|stats| stats.set(EMPTY_STATS));
        }
        ENABLED.with(|enabled| enabled.set(!self.outer));
    }
}

pub(super) fn enabled() -> bool {
    ENABLED.with(Cell::get)
}

/// Provenance for a candidate original polygon, not evidence that the polygon is rectangular.
/// The numerical crate remains the strict geometry validator.
pub(super) struct RectangleProvenance {
    face: usize,
    corners: [Vec3; 4],
    normal: Vec3,
    face_area: f64,
    triangles: usize,
}

/// Build provenance directly from a real four-corner face. No positions are inferred.
pub(super) fn face_provenance(mesh: &PolyMesh, face: usize) -> Option<RectangleProvenance> {
    let polygon = mesh.faces.get(face)?;
    let corners: [usize; 4] = polygon.verts.as_slice().try_into().ok()?;
    Some(RectangleProvenance {
        face,
        corners: corners.map(|index| mesh.verts[index]),
        normal: mesh.face_normal(face),
        face_area: mesh.face_area(face),
        triangles: 1,
    })
}

impl RectangleProvenance {
    /// A merged cluster remains a candidate only when every triangle comes from the same face.
    pub(super) fn merge(slot: &mut Option<Self>, next: Option<Self>) {
        *slot = match (slot.take(), next) {
            (Some(mut previous), Some(next)) if previous.face == next.face => {
                previous.triangles += 1;
                Some(previous)
            }
            _ => None,
        };
    }

    /// Preserve four corners only after the cluster is proven to be the face's complete
    /// two-triangle triangulation. A close pair of rectangles must never pass this gate.
    pub(super) fn into_source(
        self,
        triangle_area: f64,
        radiance: Vec3,
    ) -> Option<RectangleSource> {
        let tolerance = 1.0e-9 * self.face_area.max(1.0);
        if self.triangles != 2 || (triangle_area - self.face_area).abs() > tolerance {
            return None;
        }
        Some(RectangleSource {
            corners: self.corners,
            normal: self.normal,
            radiance: radiance.to_f32_array(),
        })
    }
}

#[derive(Clone, Debug)]
pub(super) struct RectangleSource {
    corners: [Vec3; 4],
    normal: Vec3,
    /// Already prepared emissive radiance L, including material strength and shot gain once.
    radiance: [f32; 3],
}

/// Install a sidecar aligned with the already sorted and budget-filtered emitter vector.
pub(super) fn install_sources(sources: Vec<Option<RectangleSource>>) {
    STATS.with(|stats| {
        let mut value = stats.get();
        value.retained_emitters = value.retained_emitters.saturating_add(sources.len());
        value.rectangle_sources = value.rectangle_sources.saturating_add(
            sources.iter().filter(|source| source.is_some()).count(),
        );
        stats.set(value);
    });
    SOURCES.with(|slot| *slot.borrow_mut() = sources);
}

/// Direct/manual emitter installations must not accidentally reuse a previous render's sidecar.
pub(super) fn clear_sources() {
    SOURCES.with(|sources| sources.borrow_mut().clear());
}

pub(super) struct AreaTerm {
    pub coefficient: f64,
    pub radiance: [f32; 3],
}

/// Evaluate a supported source. `None` means that the caller must retain its old point path;
/// the reason for a rejected numerical evaluation is visible in the public counters.
pub(super) fn evaluate(
    emitter: usize,
    point: Vec3,
    normal: Vec3,
    range: f32,
    uniform_visibility: f32,
) -> Option<AreaTerm> {
    if !enabled() {
        return None;
    }
    let source = SOURCES
        .with(|sources| sources.borrow().get(emitter).cloned())
        .flatten()?;
    evaluate_source(&source, point, normal, range, uniform_visibility)
}

fn evaluate_source(
    source: &RectangleSource,
    point: Vec3,
    normal: Vec3,
    range: f32,
    uniform_visibility: f32,
) -> Option<AreaTerm> {
    let convert = |p: Vec3| AreaVec3::new(p.x, p.y, p.z);
    let result = rectangle_diffuse_coefficient(
        convert(point),
        convert(normal),
        source.corners.map(convert),
        convert(source.normal),
        f64::from(range),
        f64::from(uniform_visibility),
    );
    STATS.with(|stats| {
        let mut value = stats.get();
        match &result {
            Ok(coefficient) => {
                value.integral_calls = value.integral_calls.saturating_add(1);
                value.integral_leaf_cells = value
                    .integral_leaf_cells
                    .saturating_add(coefficient.leaf_cells);
                if coefficient.value == 0.0 {
                    value.exact_zero_calls = value.exact_zero_calls.saturating_add(1);
                }
            }
            Err(GeometryError::UnsupportedNonParallel) => {
                value.nonparallel_fallback_calls =
                    value.nonparallel_fallback_calls.saturating_add(1);
            }
            Err(GeometryError::IntegrationDidNotConverge) => {
                value.nonconvergent_fallback_calls =
                    value.nonconvergent_fallback_calls.saturating_add(1);
            }
            Err(_) => {
                value.invalid_geometry_fallback_calls =
                    value.invalid_geometry_fallback_calls.saturating_add(1);
            }
        }
        stats.set(value);
    });
    result.ok().map(|coefficient| AreaTerm {
        coefficient: coefficient.value,
        radiance: source.radiance,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Material;
    use crate::primitives::make_box;
    use crate::render::{
        clear_emissive_gain, clear_env_map, clear_env_sources, clear_light_gain,
        clear_point_lights, clear_spot_lights, clear_white_balance, set_emissive_gain,
        set_env_map, set_exposure_ev, set_fog_density, set_lens,
        set_light_gain, set_shutter, set_shutter_pan, Camera, Emitter, Lens,
    };
    use std::time::Instant;

    struct RestoreRenderState;

    impl RestoreRenderState {
        fn new() -> Self {
            clear_point_lights();
            clear_spot_lights();
            clear_env_sources();
            clear_env_map();
            clear_light_gain();
            clear_emissive_gain();
            set_fog_density(0.0);
            set_shutter(1, 0.0);
            set_shutter_pan(0.0);
            set_lens(Lens::default());
            set_exposure_ev(0.0);
            clear_white_balance();
            set_env_map(crate::env::EnvMap::uniform([0.0; 3]));
            set_light_gain(0.0, 0.0, 0.0);
            Self
        }
    }

    impl Drop for RestoreRenderState {
        fn drop(&mut self) {
            super::super::HDR_CAPTURE.with(|capture| capture.set(false));
            super::super::CAPTURED_HDR.with(|capture| *capture.borrow_mut() = None);
            super::super::CAPTURED_ZBUF.with(|capture| *capture.borrow_mut() = None);
            super::super::EMITTERS.with(|emitters| emitters.borrow_mut().clear());
            clear_sources();
            clear_emissive_gain();
            clear_point_lights();
            clear_spot_lights();
            clear_env_sources();
            clear_env_map();
            clear_light_gain();
            set_fog_density(0.0);
            set_shutter(1, 0.0);
            set_shutter_pan(0.0);
            set_lens(Lens::default());
            set_exposure_ev(0.0);
            clear_white_balance();
        }
    }

    struct SceneFixture {
        mesh: PolyMesh,
        camera: Camera,
        receiver: Vec3,
        pixel: (usize, usize),
        floor_material: u16,
        bottom_face: usize,
    }

    fn real_scene(
        width: usize,
        height: usize,
        pixels_per_meter: f64,
        receiver: Vec3,
        pixel: (usize, usize),
    ) -> SceneFixture {
        let mut floor = make_box(1.2, 0.8, 0.05, 0);
        floor.translate(Vec3::new(0.0, 0.0, -0.025));
        let floor_material = floor.add_material(Material {
            name: "area-experiment-floor".into(),
            color: [0.4, 0.6, 0.8, 1.0],
            metallic: 0.25,
            roughness: 0.9,
            ..Material::default()
        });
        for face in &mut floor.faces {
            face.mat_id = floor_material;
        }

        let mut lamp = make_box(0.40, 0.035, 0.04, 0);
        lamp.translate(Vec3::new(0.0, 0.0, 0.10)); // genuine bottom quad at z=0.08
        let matte = lamp.add_material(Material {
            name: "area-experiment-housing".into(),
            color: [0.08, 0.08, 0.08, 1.0],
            ..Material::default()
        });
        for face in &mut lamp.faces {
            face.mat_id = matte;
        }
        let panel = lamp.add_material(Material {
            name: "area-experiment-bottom-radiance".into(),
            emissive: [1.0, 0.7, 0.3],
            emissive_strength: 800.0,
            ..Material::default()
        });
        let mut bottoms = 0;
        for index in 0..lamp.faces.len() {
            if lamp.face_normal(index).z < -0.99 {
                lamp.faces[index].mat_id = panel;
                bottoms += 1;
            }
        }
        assert_eq!(bottoms, 1, "box must expose one bottom face");
        floor.append_mesh(&lamp);
        let bottom_face = (0..floor.faces.len())
            .find(|&index| {
                floor.face_normal(index).z < -0.99
                    && floor.faces[index].verts.iter().all(|&vertex| {
                        (floor.verts[vertex].z - 0.08).abs() < 1.0e-12
                    })
            })
            .expect("real bottom quadrilateral");
        let camera = Camera {
            eye: [0.0, 0.0, 3.0],
            target: [0.0; 3],
            up: [0.0, 1.0, 0.0],
            width,
            height,
            ortho_height: Some(height as f64 / pixels_per_meter),
            fov_y_degrees: None,
        };
        SceneFixture {
            mesh: floor,
            camera,
            receiver,
            pixel,
            floor_material,
            bottom_face,
        }
    }

    fn raw_rectangle_source() -> RectangleSource {
        let mut lamp = make_box(0.40, 0.035, 0.04, 0);
        lamp.translate(Vec3::new(0.0, 0.0, 0.10));
        let bottom = (0..lamp.faces.len())
            .find(|&index| lamp.face_normal(index).z < -0.99)
            .expect("box bottom");
        let corners: [usize; 4] = lamp.faces[bottom]
            .verts
            .as_slice()
            .try_into()
            .expect("four ordered corners");
        RectangleSource {
            corners: corners.map(|index| lamp.verts[index]),
            normal: lamp.face_normal(bottom),
            radiance: [1000.0, 700.0, 300.0],
        }
    }

    fn capture(mesh: &PolyMesh, camera: &Camera) -> (Vec<u8>, Vec<f32>) {
        super::super::HDR_CAPTURE.with(|capture| capture.set(true));
        let png = super::super::render_camera_png_bytes(mesh, camera).expect("real frame");
        let hdr = super::super::CAPTURED_HDR
            .with(|capture| capture.borrow_mut().take())
            .expect("scene-linear frame");
        super::super::HDR_CAPTURE.with(|capture| capture.set(false));
        (png, hdr)
    }

    fn checksum(png: &[u8], hdr: &[f32]) -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        for byte in png
            .iter()
            .copied()
            .chain(hdr.iter().flat_map(|value| value.to_bits().to_le_bytes()))
        {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash
    }

    fn pixel(hdr: &[f32], camera: &Camera, at: (usize, usize)) -> [f32; 3] {
        let offset = (at.1 * camera.width + at.0) * 3;
        [hdr[offset], hdr[offset + 1], hdr[offset + 2]]
    }

    fn convert(point: Vec3) -> AreaVec3 {
        AreaVec3::new(point.x, point.y, point.z)
    }

    fn verify_real_box_bottom_scene(fixture: SceneFixture) {
        let _restore = RestoreRenderState::new();
        set_emissive_gain(1.25);

        let (plain_png, plain_hdr) = capture(&fixture.mesh, &fixture.camera);
        let default_start = Instant::now();
        let (repeat_png, repeat_hdr) = capture(&fixture.mesh, &fixture.camera);
        let default_ms = default_start.elapsed().as_secs_f64() * 1000.0;
        let plain_checksum = checksum(&plain_png, &plain_hdr);
        assert_eq!(plain_checksum, checksum(&repeat_png, &repeat_hdr));
        assert_eq!(plain_png, repeat_png, "feature-enabled default changed finished pixels");
        assert_eq!(plain_hdr, repeat_hdr, "feature-enabled default changed raw HDR");

        let projected = super::super::Frame::new(&fixture.camera, &fixture.mesh)
            .expect("fixture camera")
            .project(fixture.receiver);
        assert!((projected[0] - (fixture.pixel.0 as f64 + 0.5)).abs() < 1.0e-12);
        assert!((projected[1] - (fixture.pixel.1 as f64 + 0.5)).abs() < 1.0e-12);
        let point_pixel = pixel(&plain_hdr, &fixture.camera, fixture.pixel);
        assert!(point_pixel.iter().all(|value| value.is_finite() && *value > 0.0));

        let point_emitters = super::super::EMITTERS.with(|emitters| emitters.borrow().clone());
        assert_eq!(point_emitters.len(), 1, "only the bottom face may emit");
        let point = point_emitters[0];
        assert_eq!(point.range, 6.0, "fixture must use the calibrated range limit");
        assert!((point.pos.z - 0.06).abs() < 2.0e-7,
            "centroid must stand off once; f32 source conversion gives z={:.17}", point.pos.z);
        assert_eq!(point.normal, -Vec3::Z);
        let source_material = u32::from(fixture.mesh.faces[fixture.bottom_face].mat_id);
        assert_eq!(point.material, source_material, "budget/material association changed");

        let experiment = begin_rectangle_diffuse_experiment();
        let area_start = Instant::now();
        let (_area_png, area_hdr) = capture(&fixture.mesh, &fixture.camera);
        let area_ms = area_start.elapsed().as_secs_f64() * 1000.0;
        let area_pixel = pixel(&area_hdr, &fixture.camera, fixture.pixel);
        let stats = rectangle_diffuse_stats();
        let source = SOURCES.with(|sources| {
            let sources = sources.borrow();
            assert_eq!(sources.len(), 1);
            sources[0].clone().expect("complete original quad sidecar")
        });
        assert_eq!(stats.retained_emitters, 1);
        assert_eq!(stats.rectangle_sources, 1);
        assert_eq!(stats.nonparallel_fallback_calls, 0);
        assert_eq!(stats.invalid_geometry_fallback_calls, 0);
        assert_eq!(stats.nonconvergent_fallback_calls, 0);
        assert!(stats.integral_calls > 0, "no real pixel called the integral");
        assert!(stats.integral_leaf_cells >= stats.integral_calls);

        let expected_radiance = [1000.0f64, 700.0, 300.0];
        for channel in 0..3 {
            let tolerance = expected_radiance[channel] * 2.0e-6;
            assert!((f64::from(source.radiance[channel]) - expected_radiance[channel]).abs() <= tolerance,
                "prepared L channel {channel}: {:?}; strength/gain was not applied exactly once",
                source.radiance);
            let old_intensity = expected_radiance[channel] * 0.014 / std::f64::consts::PI;
            assert!((f64::from(point.rgb[channel]) - old_intensity).abs()
                <= old_intensity * 2.0e-5,
                "old L*A/pi channel {channel} changed");
        }
        assert!(source.corners.iter().all(|corner| (corner.z - 0.08).abs() < 1.0e-12),
            "source corners must remain at z=.08, with stand-off applied only inside the integral");
        assert_eq!(source.normal, -Vec3::Z, "bottom winding/semantic normal was flipped");

        let direct = rectangle_diffuse_coefficient(
            convert(fixture.receiver),
            convert(Vec3::Z),
            source.corners.map(convert),
            convert(source.normal),
            6.0,
            1.0,
        )
        .expect("supported off-axis floor coefficient");
        assert!(direct.value.is_finite() && direct.value > 0.0);

        // Independently reconstruct the old point diffuse from the retained old-patch RGB.
        // Everything else in the two real shader calls, including the old point-GGX lobe,
        // must stay unchanged. This detects forgotten cosines and either missing/extra 1/pi.
        let to_light = point.pos - fixture.receiver;
        let distance = to_light.len();
        let light_direction = to_light * (1.0 / distance);
        let n_dot_l = Vec3::Z.dot(light_direction).max(0.0) as f32;
        let panel_cos = (-light_direction).dot(point.normal).max(0.0) as f32;
        assert!(n_dot_l > 0.0 && n_dot_l < 1.0, "off-axis N.L lost its spatial sign/magnitude");
        assert!(panel_cos > 0.0 && panel_cos < 1.0,
            "off-axis emitter cosine lost its spatial sign/magnitude");
        let d = distance as f32;
        let window = (1.0 - (distance / 6.0).powi(4) as f32).max(0.0).powi(2);
        let scale = panel_cos * window / (d * d + 0.05);
        let floor = &fixture.mesh.materials[fixture.floor_material as usize];
        let base = [floor.color[0], floor.color[1], floor.color[2]]
            .map(super::super::srgb_to_linear);
        let kd = 1.0 - floor.metallic;
        let mut max_f32_error = 0.0f32;
        for channel in 0..3 {
            let old_diffuse = base[channel] * kd * n_dot_l * point.rgb[channel] * scale
                * std::f32::consts::FRAC_1_PI;
            let new_diffuse = base[channel] * kd * source.radiance[channel]
                * direct.value as f32;
            let expected = point_pixel[channel] + new_diffuse - old_diffuse;
            let error = (area_pixel[channel] - expected).abs();
            // The integral is f64, production accumulation is f32; do not demand bit equality.
            let tolerance = 5.0e-5 * expected.abs().max(1.0) + 2.0e-6;
            max_f32_error = max_f32_error.max(error);
            assert!(error <= tolerance,
                "raw HDR channel {channel}: point={} area={} expected={} error={error} tolerance={tolerance}",
                point_pixel[channel], area_pixel[channel], expected);
        }
        assert!(plain_hdr != area_hdr, "opt-in coefficient did not alter the real frame");

        // The reverse receiving hemisphere is zero before the integral, as in the old shader.
        let back = super::super::shade_pbr(
            fixture.receiver, -Vec3::Z, Vec3::Z, Vec3::Y, Vec3::X,
            [0.4, 0.6, 0.8], 0.25, 0.9, [0.0; 3], None, &[], &[], &[],
        );
        assert!(back.iter().all(|value| value.abs() <= 1.0e-6), "wrong N.L sign lit the floor: {back:?}");
        drop(experiment);

        let (restored_png, restored_hdr) = capture(&fixture.mesh, &fixture.camera);
        assert_eq!(plain_checksum, checksum(&restored_png, &restored_hdr));
        assert_eq!(plain_png, restored_png, "guard Drop did not restore finished pixels");
        assert_eq!(plain_hdr, restored_hdr, "guard Drop did not restore raw HDR");
        assert_eq!(rectangle_diffuse_stats(), RectangleDiffuseStats::default());

        println!("area_experiment default_checksum={plain_checksum:016x}");
        println!("area_experiment receiver={:?} point_rgb={point_pixel:?} area_rgb={area_pixel:?}",
            fixture.receiver.to_array());
        println!("area_experiment coefficient={:.17e} estimated_abs_error={:.3e} direct_leaf_cells={} max_f32_error={max_f32_error:.3e}",
            direct.value, direct.estimated_absolute_error, direct.leaf_cells);
        println!("area_experiment resolution={}x{} frames=1_per_measured_mode shutter_samples=1 default_ms={default_ms:.3} area_ms={area_ms:.3} stats={stats:?}",
            fixture.camera.width, fixture.camera.height);
    }

    #[test]
    fn real_box_bottom_rectangle_replaces_only_diffuse_in_raw_hdr() {
        // The default CI-sized frame keeps the exact same scene and checks at a second,
        // spatially off-axis point without repeatedly paying the documented 96x64 cost.
        verify_real_box_bottom_scene(real_scene(
            32, 24, 50.0, Vec3::new(0.31, -0.05, 0.0), (31, 14),
        ));
    }

    #[test]
    #[ignore = "one-frame experiment measured at 25 s after optimization; run only explicitly"]
    fn one_frame_area_experiment_96x64() {
        // Measured receiver/pixel centre is (0.305,-0.045,0) at 100 pixels per metre.
        verify_real_box_bottom_scene(real_scene(
            96, 64, 100.0, Vec3::new(0.305, -0.045, 0.0), (78, 36),
        ));
    }

    #[test]
    fn nonparallel_and_malformed_geometry_fall_back_explicitly_and_back_is_zero() {
        let _restore = RestoreRenderState::new();
        let source = raw_rectangle_source();
        let area = 0.40f32 * 0.035;
        let emitter = Emitter {
            pos: Vec3::new(0.0, 0.0, 0.06),
            rgb: [
                source.radiance[0] * area / std::f32::consts::PI,
                source.radiance[1] * area / std::f32::consts::PI,
                source.radiance[2] * area / std::f32::consts::PI,
            ],
            range: 6.0,
            normal: source.normal,
            material: 7,
        };
        let _experiment = begin_rectangle_diffuse_experiment();
        install_sources(vec![Some(source.clone())]);
        super::super::EMITTERS.with(|emitters| *emitters.borrow_mut() = vec![emitter]);
        let receiver = Vec3::new(0.305, -0.045, 0.0);
        let tilted = (Vec3::Z + Vec3::X * 0.15).normalized();
        let shade = || {
            super::super::shade_pbr(
                receiver, tilted, Vec3::Z, Vec3::Y, Vec3::X,
                [0.8; 3], 0.0, 0.9, [0.0; 3], None, &[], &[], &[],
            )
        };
        let rejected = shade();
        assert_eq!(rectangle_diffuse_stats().nonparallel_fallback_calls, 1);
        clear_sources();
        let old_point = shade();
        assert_eq!(rejected, old_point, "nonparallel receiver was not the exact old point path");
        assert_eq!(rectangle_diffuse_stats().integral_calls, 0,
            "unsupported geometry was counted as integrated");

        // Above the one-sided bottom face, its geometric source back contributes exact zero.
        let back = evaluate_source(
            &source, Vec3::new(0.0, 0.0, 0.16), -Vec3::Z, 6.0, 1.0,
        )
        .expect("valid back-facing geometry is zero, not an error");
        assert_eq!(back.coefficient, 0.0);
        assert_eq!(rectangle_diffuse_stats().exact_zero_calls, 1);

        let mismatched = RectangleSource { normal: Vec3::Z, ..source.clone() };
        let error = rectangle_diffuse_coefficient(
            convert(Vec3::ZERO), convert(Vec3::Z), mismatched.corners.map(convert),
            convert(mismatched.normal), 6.0, 1.0,
        )
        .expect_err("normal/winding mismatch must be rejected");
        assert_eq!(error, GeometryError::NormalWindingMismatch);
        assert!(evaluate_source(
            &mismatched, Vec3::ZERO, Vec3::Z, 6.0, 1.0,
        ).is_none());

        let mut malformed = source;
        malformed.corners[1].x += 0.01;
        assert!(evaluate_source(
            &malformed, Vec3::ZERO, Vec3::Z, 6.0, 1.0,
        ).is_none(), "a malformed quad became an area integral");
        assert_eq!(rectangle_diffuse_stats().invalid_geometry_fallback_calls, 2);
        assert_eq!(rectangle_diffuse_stats().integral_calls, 1,
            "only the valid back-facing zero may have reached the integral");
    }

    #[test]
    fn nearby_distinct_quads_are_not_merged_into_an_area_source() {
        let _restore = RestoreRenderState::new();
        let mut mesh = PolyMesh::new();
        for x in [0.0, 0.05] {
            let mut lamp = make_box(0.40, 0.035, 0.04, 0);
            lamp.translate(Vec3::new(x, 0.0, 0.10));
            mesh.append_mesh(&lamp);
        }
        let shared = mesh.add_material(Material {
            emissive: [1.0, 0.7, 0.3],
            emissive_strength: 20.0,
            ..Material::default()
        });
        let bottom_faces: Vec<usize> = (0..mesh.faces.len())
            .filter(|&index| {
                mesh.face_normal(index).z < -0.99
                    && mesh.faces[index].verts.iter().all(|&vertex| {
                        (mesh.verts[vertex].z - 0.08).abs() < 1.0e-12
                    })
            })
            .collect();
        assert_eq!(bottom_faces.len(), 2);
        let mut input = Vec::new();
        let mut face_for_triangle = Vec::new();
        for &bottom in &bottom_faces {
            mesh.faces[bottom].mat_id = shared;
            let n = mesh.face_normal(bottom).to_f32_array();
            for triangle in mesh.triangulate_face(bottom) {
                let corners = triangle.map(|index| mesh.verts[index].to_f32_array());
                input.push((corners, [20.0, 14.0, 6.0], n, u32::from(shared)));
                face_for_triangle.push(bottom);
            }
        }
        let _experiment = begin_rectangle_diffuse_experiment();
        let emitters = super::super::gather_emitters_with_materials_and_faces(
            &input, &mesh, &face_for_triangle,
        );
        assert_eq!(emitters.len(), 1, "old close/material clustering should still merge points");
        SOURCES.with(|sources| {
            let sources = sources.borrow();
            assert_eq!(sources.len(), 1);
            assert!(sources[0].is_none(), "two distinct rectangles were promoted to one quad");
        });
        assert_eq!(rectangle_diffuse_stats().retained_emitters, 1);
        assert_eq!(rectangle_diffuse_stats().rectangle_sources, 0);
    }
}
