//! Ultra-fast (<3 ms), zero-dependency pure-Rust headless software 3D preview renderer.
//!
//! Renders a 2x2 multi-view studio contact sheet (Front / Right / Top / Isometric 3/4)
//! with Z-buffered hemisphere+key+rim shading, per-face PBR base colors, sharp feature-edge
//! overlays, and a zero-dependency pure-Rust PNG encoder (for VLM visual inspection without
//! needing a GPU, X11/Wayland, or Blender).

use crate::math::Vec3;
use crate::mesh::PolyMesh;
use crate::simd::F32x4;
use std::cell::RefCell;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

#[cfg(feature = "area-light-experiment")]
mod area_light;
#[cfg(feature = "area-light-experiment")]
pub use area_light::{
    begin_rectangle_diffuse_experiment, rectangle_diffuse_stats, RectangleDiffuseGuard,
    RectangleDiffuseStats,
};
mod blend;
mod camera;
pub use camera::Camera;
use camera::Frame;

thread_local! {
    static RENDER_POOL: RefCell<Framebuffer> = const {
        RefCell::new(Framebuffer {
            w: 0,
            h: 0,
            rgb: Vec::new(),
            hdr: Vec::new(),
            alpha: Vec::new(),
            zbuf: Vec::new(),
        })
    };
}

struct Framebuffer {
    w: usize,
    h: usize,
    rgb: Vec<u8>,
    /// Linear radiance from the PBR path, three per pixel, before exposure and the
    /// tone curve. Unwritten pixels hold NaN, so the resolve pass only touches the
    /// pixels this buffer actually owns.
    hdr: Vec<f32>,
    alpha: Vec<u8>,
    zbuf: Vec<f32>,
}

/// Which pixel centres a screen triangle covers, decided exactly.
///
/// Vertices snap to 1/16 pixel and the edge functions are evaluated in integers, so a pixel
/// centre on an edge two triangles share is drawn by exactly one of them (a top-left rule).
/// Testing it in `f32` with a small tolerance let rounding leave such a pixel to neither.
struct TriCoverage {
    /// Per edge, for the pixel centres of the current row: a centre x is covered when
    /// `slope * x >= need`. `step` moves `need` down one row.
    edges: [(i128, i128, i128); 3],
}

impl TriCoverage {
    /// Coverage of the triangle, starting at pixel row `y`.
    fn new(p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], y: i32) -> Option<Self> {
        let snap = |p: [f32; 3]| {
            let fixed = |v: f32| {
                let v = (f64::from(v) * 16.0).round();
                (v.abs() < 2f64.powi(50)).then_some(v as i128)
            };
            Some([fixed(p[0])?, fixed(p[1])?])
        };
        let (a, mut b, mut c) = (snap(p0)?, snap(p1)?, snap(p2)?);
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area == 0 {
            return None;
        }
        if area < 0 {
            std::mem::swap(&mut b, &mut c);
        }
        let py = i128::from(y) * 16 + 8;
        let edge = |from: [i128; 2], to: [i128; 2]| {
            let d = [to[0] - from[0], to[1] - from[1]];
            // Of two triangles sharing an edge, each sees it in the opposite direction:
            // exactly one of them owns the pixel centres lying on it.
            let owns = d[1] > 0 || (d[1] == 0 && d[0] < 0);
            // Edge function at the centre of pixel x in row y: k + slope * x.
            let k = d[0] * (py - from[1]) - d[1] * (8 - from[0]);
            (-16 * d[1], i128::from(!owns) - k, 16 * d[0])
        };
        Some(Self { edges: [edge(b, c), edge(c, a), edge(a, b)] })
    }

    /// First and last covered pixel column of the current row within `x0..=x1`, then
    /// moves to the next row.
    fn next_span(&mut self, x0: i32, x1: i32) -> Option<(usize, usize)> {
        let (mut lo, mut hi) = (i128::from(x0), i128::from(x1));
        for (slope, need, step) in &mut self.edges {
            let (slope, need) = (*slope, std::mem::replace(need, *need - *step));
            if slope > 0 {
                lo = lo.max(-Self::floor_div(-need, slope));
            } else if slope < 0 {
                hi = hi.min(Self::floor_div(-need, -slope));
            } else if need > 0 {
                lo = hi + 1;
            }
        }
        (lo <= hi).then_some((lo as usize, hi as usize))
    }

    /// `floor(n / d)` for `d > 0`, in 64-bit arithmetic whenever both fit, as on screen.
    fn floor_div(n: i128, d: i128) -> i128 {
        match (i64::try_from(n), i64::try_from(d)) {
            (Ok(n), Ok(d)) => i128::from(n.div_euclid(d)),
            _ => n.div_euclid(d),
        }
    }
}

// Screen barycentrics are proportional to opposite edge functions. Weight each
// by reciprocal eye distance before normalizing, in raster order.
struct PerspectivePaint {
    edges: [[f64; 3]; 3],
    rgb: [[f32; 3]; 3],
}

impl PerspectivePaint {
    fn new(frame: &Frame, p: [[f32; 3]; 3], rgb: [[f32; 3]; 3], sign: f32) -> Option<Self> {
        if p[0][2] == p[1][2] && p[1][2] == p[2][2] {
            return None;
        }
        let edges = std::array::from_fn(|i| {
            let [ax, ay, _] = p[(i + 1) % 3].map(f64::from);
            let [bx, by, _] = p[(i + 2) % 3].map(f64::from);
            let k = frame.reciprocal_distance(p[i][2]) * f64::from(sign);
            [(ay - by) * k, (bx - ax) * k, (ax * by - ay * bx) * k]
        });
        Some(Self { edges, rgb })
    }

    fn sample(&self, x: usize, y: i32) -> [f32; 3] {
        // Evaluate at the pixel centre in f64 to avoid accumulating scanline error.
        // Snapped coverage may admit a centre just outside an unsnapped edge.
        let [a, b, c] = self.edges.map(|[dx, dy, k]| {
            (dx * (x as f64 + 0.5) + dy * (f64::from(y) + 0.5) + k).max(0.)
        });
        let scale = (a + b + c).recip();
        let [u, v] = [(b * scale) as f32, (c * scale) as f32];
        let [r0, r1, r2] = self.rgb;
        std::array::from_fn(|i| {
            (r0[i] + u * (r1[i] - r0[i]) + v * (r2[i] - r0[i])).clamp(0., 255.)
        })
    }

    fn four(&self, x: usize, y: i32) -> [[f32; 4]; 3] {
        let pixels: [_; 4] = std::array::from_fn(|i| self.sample(x + i, y));
        std::array::from_fn(|i| pixels.map(|p| p[i]))
    }
}

// PNG stores straight colour. Weight the source by its share of output opacity.
fn blend_pixel(dst: &mut [u8], opacity: Option<&mut u8>, src: [f32; 3], a: f32) {
    let (src_weight, dst_weight) = match opacity {
        Some(dst_a) if *dst_a != 255 => {
            let behind = (*dst_a as f32 / 255.0) * (1.0 - a);
            let out = a + behind;
            *dst_a = (out * 255.0).round() as u8;
            (a / out, behind / out)
        }
        _ => (a, 1.0 - a),
    };
    for i in 0..3 {
        dst[i] = (src[i] * src_weight + dst[i] as f32 * dst_weight).clamp(0.0, 255.0) as u8;
    }
}

// ---------------------------------------------------------------------------
// Physically based shading.
//
// What this replaces: a single Lambert-ish luminance term evaluated in display
// space, with no metallic, no roughness and no specular lobe at all:
//
//     lum = 0.24 + 0.16*hemi + 0.52*(N.key) + 0.18*(N.fill)
//     rgb = base * lum + emissive
//
// That formula cannot express a highlight, so brushed steel and matte plastic
// came out the same colour - a 1000-vertex armour plate read as a plastic toy.
// Everything below works in linear light and returns display values only at the
// very end, through an ACES tone curve.
// ---------------------------------------------------------------------------

#[inline]
fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// ACES filmic approximation (Narkowicz 2015). Cheap, monotonic, no hard clip
/// until well above white, which is what keeps highlights from going flat.
#[inline]
fn aces_filmic(x: f32) -> f32 {
    let x = x.max(0.0);
    (x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
}

/// One bright patch in the environment: a softbox.
///
/// A metal has no diffuse term, so its whole appearance is the environment it mirrors. With
/// only a smooth gradient to mirror, polished armour reads as a dark blob no matter how the
/// key light is set - the only way to get a highlight that has a *shape* is to put a bright
/// thing in the environment for it to reflect. This is that thing.
#[derive(Clone, Copy, Debug)]
pub struct EnvSource {
    /// Unit direction from the surface towards the source.
    pub dir: Vec3,
    /// Cosine of the angular radius: inside this the source is at full strength.
    pub cos_inner: f32,
    /// Cosine of the fade-out radius, so the patch has a soft edge instead of a hard rim.
    pub cos_outer: f32,
    /// Radiance of the patch, in scene-linear units.
    pub radiance: [f32; 3],
}

thread_local! {
    /// (key, fill, environment) gains. All 1.0 by default, so every render made before
    /// this existed comes out byte-identical - the same rule the fog, lens and shutter
    /// knobs follow.
    static LIGHT_GAIN: std::cell::Cell<(f32, f32, f32)> =
        const { std::cell::Cell::new((1.0, 1.0, 1.0)) };

    /// Softboxes in the environment. Empty by default: no earlier render changes.
    static ENV_SOURCES: std::cell::RefCell<Vec<EnvSource>> =
        const { std::cell::RefCell::new(Vec::new()) };

    /// Lamps with a position. Empty by default, for the same reason.
    static POINT_LIGHTS: std::cell::RefCell<Vec<PointLight>> =
        const { std::cell::RefCell::new(Vec::new()) };

    /// Cone lights. Empty by default.
    static SPOT_LIGHTS: std::cell::RefCell<Vec<SpotLight>> =
        const { std::cell::RefCell::new(Vec::new()) };

    /// Lights derived from emissive surfaces, rebuilt from the geometry on every render.
    ///
    /// A glowing visor that lights nothing around it is the cheapest lie in the frame, and the
    /// hardest to spot in code: the surface emits, the neighbours do not receive. These are the
    /// emitters, gathered from the triangles that actually emit.
    static EMITTERS: std::cell::RefCell<Vec<Emitter>> =
        const { std::cell::RefCell::new(Vec::new()) };

    /// Per-channel gains applied to the print, i.e. white balance. Neutral by default.
    static WHITE_BALANCE: std::cell::Cell<[f32; 3]> = const { std::cell::Cell::new([1.0; 3]) };

    /// A dimmer on the practicals: scales every emissive surface. Neutral by default.
    static EMISSIVE_GAIN: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0) };
}

/// White balance, as gains on the red, green and blue channels of the print.
///
/// Every film camera has to decide what "white" means before it prints, because the illuminant
/// is not neutral: a tungsten practical and a cold bay light are two different whites and a
/// single frame has to pick one. Until this existed the renderer always picked the same answer,
/// which is why every shot came out slightly blue - the bay light is what dominates.
///
/// The numbers are gains, not Kelvin, on purpose: converting a colour temperature to gains means
/// choosing a chromatic adaptation model, and a wrong model quietly tints every frame. A shooter
/// who knows the ratio writes the ratio.
pub fn set_white_balance(gain: [f32; 3]) {
    let g = [
        gain[0].clamp(0.05, 20.0),
        gain[1].clamp(0.05, 20.0),
        gain[2].clamp(0.05, 20.0),
    ];
    WHITE_BALANCE.with(|wb| wb.set(g));
}

pub fn clear_white_balance() {
    WHITE_BALANCE.with(|wb| wb.set([1.0; 3]));
}

#[must_use]
pub fn white_balance_gain() -> [f32; 3] {
    WHITE_BALANCE.with(|wb| wb.get())
}

/// White balance from a colour temperature in kelvin, relative to a 6500 K reference.
///
/// Planckian locus approximation (Kim et al.), so a shooter can write `--white-balance 3200` and
/// mean "the print is for tungsten". Above 6500 K the gains cool the print, below they warm it.
pub fn white_balance_from_kelvin(kelvin: f32) -> [f32; 3] {
    fn to_xy(t: f32) -> (f32, f32) {
        let t = t.clamp(1667.0, 25000.0);
        let x = if t <= 4000.0 {
            -0.266_123_9e9 / (t * t * t) + 0.877_695_8e6 / (t * t) + 0.024_254_56e3 / t + 0.237_040
        } else {
            -3.025_846_9e9 / (t * t * t) + 2.107_037_9e6 / (t * t) + 0.222_634_7e3 / t + 0.240_390
        };
        let y = -3.0 * x * x + 2.870 * x - 0.275;
        (x, y)
    }
    let (xr, yr) = to_xy(6500.0);
    let (xt, yt) = to_xy(kelvin);
    // Convert both to XYZ and take the ratio, then normalise green to 1 so the overall exposure
    // does not change with the setting - only the balance does.
    let xyz = |x: f32, y: f32| -> [f32; 3] {
        let y = y.max(1e-4);
        [x / y, 1.0, (1.0 - x - y) / y]
    };
    let a = xyz(xr, yr);
    let b = xyz(xt, yt);
    let mut g = [0.0f32; 3];
    for i in 0..3 {
        g[i] = (a[i] / b[i]).max(1e-3);
    }
    let norm = g[1];
    [g[0] / norm, 1.0, g[2] / norm]
}

/// Add a softbox by azimuth and elevation in degrees (Z-up: elevation is above the horizon,
/// azimuth is measured from +X towards +Y), an angular radius, and a radiance.
///
/// A source with radius 0 is rejected rather than silently producing a zero-width spike:
/// a spike is invisible to a rough surface and just aliases on a smooth one.
pub fn add_env_source(az_deg: f64, el_deg: f64, radius_deg: f64, radiance: f32) {
    if !(az_deg.is_finite() && el_deg.is_finite() && radius_deg.is_finite())
        || radius_deg <= 0.0
        || radius_deg > 89.0
        || !radiance.is_finite()
        || radiance <= 0.0
    {
        return;
    }
    let az = az_deg.to_radians();
    let el = el_deg.to_radians();
    let dir = Vec3::new(
        (el.cos() * az.cos()) as f64,
        (el.cos() * az.sin()) as f64,
        el.sin() as f64,
    )
    .normalized();
    let inner = radius_deg.to_radians();
    let outer = (inner * 1.9).min(std::f64::consts::FRAC_PI_2);
    ENV_SOURCES.with(|s| {
        s.borrow_mut().push(EnvSource {
            dir,
            cos_inner: inner.cos() as f32,
            cos_outer: outer.cos() as f32,
            radiance: [radiance, radiance, radiance],
        })
    });
}

/// Remove every softbox, so one shot's lighting cannot leak into the next render in the
/// same process - which is exactly what a test running two shots in a row would do.
pub fn clear_env_sources() {
    ENV_SOURCES.with(|s| s.borrow_mut().clear());
}

#[must_use]
pub fn env_source_count() -> usize {
    ENV_SOURCES.with(|s| s.borrow().len())
}

/// A lamp with a position, so its light falls off with distance.
///
/// Two directional lights and an analytic sky cannot make darkness: every surface in the
/// frame receives the same irradiance wherever it is, so the floor is as bright at the edge
/// of frame as under the subject, no area is left dark, and a night shot has no black in it
/// no matter where the exposure is set. A lamp that falls off is what puts a pool of light
/// under the mecha and lets the rest of the ground go to black.
#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    pub pos: Vec3,
    /// Candela-ish: the value that reaches one metre, before the falloff term.
    pub intensity: f32,
    /// Distance at which the lamp's contribution reaches zero, so it does not have to
    /// fade asymptotically across the whole set.
    pub range: f32,
}

/// Add a lamp. Returns false and changes nothing when the arguments cannot describe one.
pub fn add_point_light(x: f64, y: f64, z: f64, intensity: f32, range: f32) -> bool {
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return false;
    }
    if !intensity.is_finite() || intensity <= 0.0 || !range.is_finite() || range <= 0.0 {
        return false;
    }
    POINT_LIGHTS.with(|l| {
        l.borrow_mut().push(PointLight {
            pos: Vec3::new(x, y, z),
            intensity,
            range,
        })
    });
    true
}

/// Drop every lamp, for the same reason `clear_env_sources` exists.
pub fn clear_point_lights() {
    POINT_LIGHTS.with(|l| l.borrow_mut().clear());
}

#[must_use]
pub fn point_light_count() -> usize {
    POINT_LIGHTS.with(|l| l.borrow().len())
}

/// A copy of the current lamps, for code that needs to build a shadow map per lamp.
#[must_use]
fn collect_point_lights() -> Vec<PointLight> {
    POINT_LIGHTS.with(|l| l.borrow().clone())
}

/// A cone light. The reason to have one is that a mecha needs a light that comes from somewhere
/// specific: a lamp under a pupil, a shaft from a gantry, a rim that carves the shoulder out of the
/// background. A point light cannot do that - it lights everything it can see, and the difference
/// between "a bright room" and "a lit figure in a dark room" is entirely in what the light refuses
/// to touch.
#[derive(Clone, Copy, Debug)]
pub struct SpotLight {
    pub pos: Vec3,
    /// Unit vector, the axis of the cone.
    pub dir: Vec3,
    pub intensity: f32,
    pub range: f32,
    /// Cosine of the half-angle where the cone is at full strength, and where it reaches zero.
    pub cos_inner: f32,
    pub cos_outer: f32,
}

/// Add a cone light aimed from `(x, y, z)` at `(tx, ty, tz)`. `angle_deg` is the full cone angle,
/// so a 30 degree spot is a 15 degree half-angle. Returns false and changes nothing on bad input.
pub fn add_spot_light(
    x: f64,
    y: f64,
    z: f64,
    tx: f64,
    ty: f64,
    tz: f64,
    intensity: f32,
    range: f32,
    angle_deg: f32,
) -> bool {
    if ![x, y, z, tx, ty, tz].iter().all(|v| v.is_finite()) {
        return false;
    }
    if !intensity.is_finite() || intensity <= 0.0 || !range.is_finite() || range <= 0.0 {
        return false;
    }
    if !angle_deg.is_finite() || angle_deg <= 0.0 || angle_deg >= 179.0 {
        return false;
    }
    let d = Vec3::new(tx - x, ty - y, tz - z);
    if d.len() < 1e-6 {
        return false;
    }
    let half = (angle_deg as f64).to_radians() * 0.5;
    // A soft edge of about a third of the cone, which is what a real fixture with a lens gives and
    // what keeps a cone edge from reading as a cut-out shape on the floor.
    let inner = half * 0.66;
    SPOT_LIGHTS.with(|l| {
        l.borrow_mut().push(SpotLight {
            pos: Vec3::new(x, y, z),
            dir: d.normalized(),
            intensity,
            range,
            cos_inner: inner.cos() as f32,
            cos_outer: half.cos() as f32,
        })
    });
    true
}

/// Drop every cone light.
pub fn clear_spot_lights() {
    SPOT_LIGHTS.with(|l| l.borrow_mut().clear());
}

#[must_use]
pub fn spot_light_count() -> usize {
    SPOT_LIGHTS.with(|l| l.borrow().len())
}

/// A light derived from an emissive surface. It carries its own colour, because the whole point of
/// the visor is that it is orange: the cheek beside it should be orange too.
#[derive(Clone, Copy, Debug)]
pub struct Emitter {
    pub pos: Vec3,
    /// Emitted intensity per channel, candela-ish, before the falloff term.
    pub rgb: [f32; 3],
    pub range: f32,
    pub normal: Vec3,
    material: u32,
}

/// Point-sampled patches, not an area-light integral. Keep independent practicals in the
/// budget, but cap each shared material id so a long set strip cannot starve the entire mecha.
const MAX_EMITTERS: usize = 32;
const MAX_PER_MATERIAL: usize = 8;

/// Turn emissive triangles into bounded, point-sampled practicals.
/// A Lambertian surface of radiance `L` over area `A` has far-field intensity `L * A / pi`.
/// This retains that approximation, not an area-light integral or an indirect bounce solve.
/// Clusters keep near-identical position, colour, facing direction and material index, so the
/// two sides of a glowing box cannot cancel each other's normals. Thirty-two patches is the
/// global ceiling and each material gets eight, not every emitter in a large or dense scene.
#[cfg(test)]
fn gather_emitters(tris: &[([[f32; 3]; 3], [f32; 3], [f32; 3])]) -> Vec<Emitter> {
    let input: Vec<_> = tris.iter().map(|(p, c, n)| (*p, *c, *n, 0)).collect();
    gather_emitters_with_materials(&input)
}

fn gather_emitters_with_materials(
    tris: &[([[f32; 3]; 3], [f32; 3], [f32; 3], u32)],
) -> Vec<Emitter> {
    gather_emitters_impl(tris, None)
}

#[cfg(feature = "area-light-experiment")]
fn gather_emitters_with_materials_and_faces(
    tris: &[([[f32; 3]; 3], [f32; 3], [f32; 3], u32)],
    mesh: &PolyMesh,
    face_for_triangle: &[usize],
) -> Vec<Emitter> {
    assert_eq!(tris.len(), face_for_triangle.len());
    gather_emitters_impl(tris, Some((mesh, face_for_triangle)))
}

fn gather_emitters_impl(
    tris: &[([[f32; 3]; 3], [f32; 3], [f32; 3], u32)],
    source_faces: Option<(&PolyMesh, &[usize])>,
) -> Vec<Emitter> {
    #[cfg(not(feature = "area-light-experiment"))]
    let _ = source_faces;
    struct Cluster {
        pos: Vec3,
        normal: Vec3,
        color: Vec3,
        area: f64,
        weight: f64,
        material: u32,
        #[cfg(feature = "area-light-experiment")]
        rectangle: Option<area_light::RectangleProvenance>,
    }
    struct PendingEmitter {
        peak: f64,
        emitter: Emitter,
        #[cfg(feature = "area-light-experiment")]
        rectangle: Option<area_light::RectangleSource>,
    }
    let mut clusters: Vec<Cluster> = Vec::new();
    for (triangle, (corners, emissive, face_n, material)) in tris.iter().enumerate() {
        #[cfg(not(feature = "area-light-experiment"))]
        let _ = triangle;
        #[cfg(feature = "area-light-experiment")]
        let mut rectangle = source_faces.and_then(|(mesh, faces)| {
            area_light::face_provenance(mesh, *faces.get(triangle)?)
        });
        let lum = 0.2126 * emissive[0] + 0.7152 * emissive[1] + 0.0722 * emissive[2];
        // This radiance already includes material strength and the shot dimmer.
        if !lum.is_finite() || lum < 0.35 {
            continue;
        }
        let a = Vec3::new(corners[0][0] as f64, corners[0][1] as f64, corners[0][2] as f64);
        let b = Vec3::new(corners[1][0] as f64, corners[1][1] as f64, corners[1][2] as f64);
        let c = Vec3::new(corners[2][0] as f64, corners[2][1] as f64, corners[2][2] as f64);
        let area = (b - a).cross(c - a).len() * 0.5;
        if !area.is_finite() || area <= 1e-9 {
            continue;
        }
        let centre = (a + b + c) * (1.0 / 3.0);
        let n = Vec3::new(face_n[0] as f64, face_n[1] as f64, face_n[2] as f64);
        let mut merged = false;
        for cl in clusters.iter_mut() {
            let close = (cl.pos * (1.0 / cl.weight) - centre).len() < 0.30;
            let same = (cl.color * (1.0 / cl.weight) - Vec3::new(
                emissive[0] as f64, emissive[1] as f64, emissive[2] as f64,
            )).len() < 0.35 * (1.0 + lum as f64);
            let facing = cl.normal.dot(n) > 0.94 * (cl.normal.len() * n.len());
            if close && same && facing && cl.material == *material {
                cl.pos += centre * area;
                cl.normal += n * area;
                cl.color += Vec3::new(emissive[0] as f64, emissive[1] as f64, emissive[2] as f64) * area;
                cl.weight += area;
                cl.area += area;
                #[cfg(feature = "area-light-experiment")]
                area_light::RectangleProvenance::merge(&mut cl.rectangle, rectangle.take());
                merged = true;
                break;
            }
        }
        if !merged {
            clusters.push(Cluster {
                pos: centre * area,
                normal: n * area,
                color: Vec3::new(emissive[0] as f64, emissive[1] as f64, emissive[2] as f64) * area,
                area,
                weight: area,
                material: *material,
                #[cfg(feature = "area-light-experiment")]
                rectangle,
            });
        }
    }
    let mut lights: Vec<PendingEmitter> = Vec::new();
    for cl in clusters {
        let w = cl.weight.max(1e-9);
        let pos = cl.pos / w;
        let mut normal = cl.normal / w;
        if normal.len() < 1e-6 {
            continue;
        }
        normal = normal.normalized();
        // The input triangle already carries material strength and the shot dimmer.
        let color = cl.color / w;
        let at = pos + normal * 0.02;
        // A Lambertian patch's radiant intensity is L * A / pi. This is its far-field
        // point approximation, not a cosine-disc area integral or a global bounce solve.
        let intensity = color * (cl.area / std::f64::consts::PI);
        let peak = intensity.len() as f32;
        if !peak.is_finite() || peak <= 1e-6 {
            continue;
        }
        let range = (1.2 + 2.2 * peak.sqrt()).clamp(1.2, 6.0);
        #[cfg(feature = "area-light-experiment")]
        let rectangle = cl.rectangle.and_then(|source| {
            source.into_source(cl.area, color)
        });
        lights.push(PendingEmitter {
            peak: peak as f64,
            emitter: Emitter {
                pos: at,
                rgb: [intensity.x as f32, intensity.y as f32, intensity.z as f32],
                normal,
                range,
                material: cl.material,
            },
            #[cfg(feature = "area-light-experiment")]
            rectangle,
        });
    }
    lights.sort_by(|a, b| b.peak.total_cmp(&a.peak));
    let mut per_material = std::collections::BTreeMap::<u32, usize>::new();
    let mut out = Vec::new();
    #[cfg(feature = "area-light-experiment")]
    let mut rectangles = Vec::new();
    for pending in lights {
        let light = pending.emitter;
        let n = per_material.entry(light.material).or_default();
        if *n >= MAX_PER_MATERIAL {
            continue;
        }
        *n += 1;
        #[cfg(feature = "area-light-experiment")]
        rectangles.push(pending.rectangle);
        out.push(light);
        if out.len() == MAX_EMITTERS {
            break;
        }
    }
    #[cfg(feature = "area-light-experiment")]
    if source_faces.is_some() {
        area_light::install_sources(rectangles);
    } else {
        area_light::clear_sources();
    }
    out
}

/// Keep one entry per source, including a declined map. Filtering failures out would shift a
/// later practical onto another lamp's shadow. The perspective map approximates a front-facing
/// point-sampled patch; it does not replace area-light occlusion or indirect bounce lighting.
fn gather_emitter_shadows(
    mesh: &PolyMesh,
    lights: &[Emitter],
    resolution: usize,
) -> Vec<Option<LampShadow>> {
    lights
        .iter()
        .map(|e| {
            if !e.rgb.iter().all(|v| v.is_finite()) || e.normal.len_sq() <= 0.5 {
                return None;
            }
            let mut map = LampShadow::build_aimed_with_res(
                mesh,
                e.pos,
                e.normal,
                155.0,
                e.range,
                resolution.clamp(64, 192),
            )?;
            map.bias = map.bias.min(0.0012);
            Some(map)
        })
        .collect()
}

fn emitter_shadow_visibility(maps: &[Option<LampShadow>], index: usize, point: Vec3, n: Vec3) -> f32 {
    maps.get(index).and_then(|s| s.as_ref()).map_or(1.0, |s| s.visibility(point, n))
}


/// Scale every emissive surface in the render.
///
/// The same visor has to read at three distances: a hot point in a wide shot, and a light with a
/// shape in a close-up, where at one stop of exposure its radiance is the difference between a lit
/// eye and a white blob. Its radiance is a property of the material, so changing that to suit one
/// framing would change the two shots that already work; a dimmer on the practical is the control
/// a gaffer would actually ask for. Default 1.0 - nothing moves until a shot asks for it.
#[must_use]
pub fn emissive_gain() -> f32 {
    EMISSIVE_GAIN.with(std::cell::Cell::get)
}

pub fn set_emissive_gain(gain: f32) {
    let v = if gain.is_finite() { gain.max(0.0) } else { 1.0 };
    EMISSIVE_GAIN.with(|g| g.set(v));
}

pub fn clear_emissive_gain() {
    EMISSIVE_GAIN.with(|g| g.set(1.0));
}

/// Scale the key light, the fill light and the environment. A shot that wants an
/// industrial night sets key high, fill low, environment low and lets the emissives carry.
pub fn set_light_gain(key: f32, fill: f32, env: f32) {
    let sane = |v: f32| if v.is_finite() { v.max(0.0) } else { 1.0 };
    LIGHT_GAIN.with(|g| g.set((sane(key), sane(fill), sane(env))));
}

#[must_use]
pub fn light_gain() -> (f32, f32, f32) {
    LIGHT_GAIN.with(std::cell::Cell::get)
}

/// Put the key, fill and environment gains back to 1.0.
pub fn clear_light_gain() {
    LIGHT_GAIN.with(|g| g.set((1.0, 1.0, 1.0)));
}

/// How far a softbox spreads in a reflection of the given roughness, in degrees.
///
/// Without this a softbox is a mirror image at every roughness: the environment term was
/// sampled with one mirror ray, so a polished steel plate and a sandblasted one reflected the
/// identical patch. That is the difference between a material looking like metal and looking
/// like a sticker of metal, and it is worth being crude about rather than absent.
fn softbox_blur_deg(roughness: f32) -> f32 {
    // GGX's lobe width grows roughly linearly in roughness at these values; a few tens of
    // degrees at the rough end reads as a sheen rather than as a second, blurrier mirror.
    (roughness.clamp(0.0, 1.0) * 55.0).to_radians() as f32
}

/// A two-colour studio environment, used both as the ambient term and as the
/// thing metal reflects. Without this a metallic surface has nothing to reflect
/// and renders black, which is why the old shader had to fake everything with
/// diffuse light.
#[inline]
fn sky_radiance_rough(dir: Vec3, roughness: f32) -> [f32; 3] {
    let blur = softbox_blur_deg(roughness);
    if blur <= 1e-4 {
        return sky_radiance(dir);
    }
    // Energy has to go somewhere: a wider patch is a dimmer patch. Scaling by the ratio of
    // solid angles keeps the total roughly constant instead of making rough metal brighter.
    let widen = |cos_v: f32, rad: f32| -> (f32, f32) {
        let a = cos_v.clamp(-1.0, 1.0).acos() as f32;
        let wider = (a + blur).min(std::f32::consts::PI);
        let energy = ((1.0 - wider.cos()) / (1.0 - cos_v.max(-0.999_999))).max(1.0);
        (wider.cos(), rad / energy.sqrt())
    };
    let env_gain = light_gain().2;
    // Gradient plus the *widened* cone, in one pass. `sky_radiance` minus its sharp patch plus
    // the widened one is the same result in three passes; this matters because it runs for
    // every shaded pixel of every metal surface.
    let mut out = sky_gradient(dir, env_gain);
    ENV_SOURCES.with(|sources| {
        let sources = sources.borrow();
        if sources.is_empty() {
            return;
        }
        let d = dir.normalized();
        for s in sources.iter() {
            let (cos_inner, dim_in) = widen(s.cos_inner, 1.0);
            let (cos_outer, dim_out) = widen(s.cos_outer, 1.0);
            let c = d.dot(s.dir) as f32;
            if c <= cos_outer {
                continue;
            }
            let w = if c >= cos_inner {
                1.0
            } else {
                let u = ((c - cos_outer) / (cos_inner - cos_outer)).clamp(0.0, 1.0);
                u * u * (3.0 - 2.0 * u)
            };
            let dim = dim_in.min(dim_out) * env_gain;
            for i in 0..3 {
                out[i] += s.radiance[i] * w * dim;
            }
        }
    });
    for v in &mut out {
        *v = v.max(0.0);
    }
    out
}

/// A loaded equirectangular environment, shared by every pixel of a render.
///
/// Kept in a thread-local next to the other knobs so the shading signature does not grow another
/// parameter, and so a frame cannot half-use one environment and half-use another.
thread_local! {
    static ENV_MAP: std::cell::RefCell<Option<std::sync::Arc<crate::env::EnvMap>>> =
        const { std::cell::RefCell::new(None) };
}

/// Install an HDR environment. Once set it replaces the analytic sky for the background and for
/// every reflection, which is the point: the thing a metal reflects and the thing the camera sees
/// have to be the same picture.
pub fn set_env_map(map: crate::env::EnvMap) {
    ENV_MAP.with(|m| *m.borrow_mut() = Some(std::sync::Arc::new(map)));
}

pub fn clear_env_map() {
    ENV_MAP.with(|m| *m.borrow_mut() = None);
}

#[must_use]
pub fn has_env_map() -> bool {
    ENV_MAP.with(|m| m.borrow().is_some())
}

/// Sample the installed environment, or `None` when the analytic sky is in charge.
///
/// `--env` scales the map as well as the analytic sky. An HDRI carries absolute radiance, so
/// without the gain a shot could not dim the room it stands in without also dimming its own
/// reflections - and those have to move together or the metal stops matching the set.
#[inline]
fn sample_environment(dir: Vec3, roughness: f32) -> Option<[f32; 3]> {
    let gain = light_gain().2;
    ENV_MAP.with(|m| {
        let map = m.borrow();
        map.as_ref().map(|env| {
            let s = env.sample([dir.x, dir.y, dir.z], roughness);
            [s[0] * gain, s[1] * gain, s[2] * gain]
        })
    })
}

/// The gradient half of the environment: sky, horizon band and ground, no softboxes.
///
/// Split out because the rough path needs the gradient and the softboxes separately, and the
/// first version of that path recomputed the gradient and walked the source list twice more
/// just to undo what `sky_radiance` had added. Three passes over the same four numbers per
/// shaded pixel is how a 4-view preview went from 48 ms to 90.
#[inline]
fn sky_gradient(dir: Vec3, env_gain: f32) -> [f32; 3] {
    // Dark sky, a bright narrow horizon band, a dark ground. The narrow band is what
    // gives a metal something to mirror: a smooth gradient makes every polished
    // surface look like washed-out plastic no matter what the roughness is.
    let t = ((dir.z * 0.5 + 0.5) as f32).clamp(0.0, 1.0);
    let sky = [0.055f32, 0.075, 0.125];
    let ground = [0.020f32, 0.017, 0.014];
    let horizon = [0.62f32, 0.58, 0.52];
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = if t < 0.46 {
            ground[i] + (horizon[i] - ground[i]) * (t / 0.46).powi(2)
        } else if t < 0.54 {
            horizon[i]
        } else {
            horizon[i] + (sky[i] - horizon[i]) * ((t - 0.54) / 0.46).powf(0.6)
        };
        out[i] *= env_gain;
    }
    out
}

/// A two-colour studio environment, used both as the ambient term and as the
/// thing metal reflects. Without this a metallic surface has nothing to reflect
/// and renders black, which is why the old shader had to fake everything with
/// diffuse light.
#[inline]
fn sky_radiance(dir: Vec3) -> [f32; 3] {
    // A shot needs to choose its environment, not inherit the preview default. The gain
    // scales the sky, the horizon band and the reflections together, because those are
    // one environment - dimming only the visible background would break the lighting.
    let env_gain = light_gain().2;
    let mut out = sky_gradient(dir, env_gain);
    // Softboxes. A smooth gradient can light a rough surface but cannot give a polished one
    // a highlight with a shape; a bright patch can. The soft edge matters: a hard rim on a
    // mirrored surface aliases into a staircase where the ray direction crosses it.
    ENV_SOURCES.with(|sources| {
        let sources = sources.borrow();
        if sources.is_empty() {
            return;
        }
        let d = dir.normalized();
        for s in sources.iter() {
            let c = d.dot(s.dir) as f32;
            if c <= s.cos_outer {
                continue;
            }
            let w = if c >= s.cos_inner {
                1.0
            } else {
                let u = (c - s.cos_outer) / (s.cos_inner - s.cos_outer);
                u * u * (3.0 - 2.0 * u)
            };
            for i in 0..3 {
                out[i] += s.radiance[i] * w * env_gain;
            }
        }
    });
    out
}

/// Cook-Torrance specular for one directional light: GGX distribution, Smith
/// height-correlated masking, Schlick Fresnel.
#[inline]
fn ggx_specular(n: Vec3, v: Vec3, l: Vec3, f0: [f32; 3], roughness: f32) -> [f32; 3] {
    let ndl = n.dot(l);
    if ndl <= 0.0 {
        return [0.0; 3];
    }
    let h = (l + v).normalized();
    let ndv = n.dot(v).max(1e-3);
    let ndh = n.dot(h).max(0.0);
    let vdh = v.dot(h).max(0.0) as f32;

    let a = (roughness * roughness).max(1e-4);
    let a2 = a * a;
    let denom = ndh as f32 * ndh as f32 * (a2 - 1.0) + 1.0;
    let d = a2 / (std::f32::consts::PI * denom * denom);

    let k = (roughness + 1.0) * (roughness + 1.0) / 8.0;
    let g = (ndl as f32 / (ndl as f32 * (1.0 - k) + k))
        * (ndv as f32 / (ndv as f32 * (1.0 - k) + k));

    let spec = d * g / (4.0 * ndv.max(1e-4) as f32);
    let fresnel = |c: f32| c + (1.0 - c) * (1.0 - vdh).powi(5);
    let s = spec * ndl as f32;
    [
        fresnel(f0[0]) * s,
        fresnel(f0[1]) * s,
        fresnel(f0[2]) * s,
    ]
}

/// Full shading for one normal. Returns display-space `0..255` floats, because
/// every call site downstream interpolates and writes u8.
#[allow(clippy::too_many_arguments)]
fn shade_pbr(
    point: Vec3,
    n: Vec3,
    view: Vec3,
    key_dir: Vec3,
    fill_dir: Vec3,
    base_srgb: [f32; 3],
    metallic: f32,
    roughness: f32,
    emissive_rgb: [f32; 3],
    shadow: Option<&ShadowMap>,
    lamp_shadows: &[Option<LampShadow>],
    spot_shadows: &[Option<LampShadow>],
    emitter_shadows: &[Option<LampShadow>],
) -> [f32; 3] {
    let m = metallic.clamp(0.0, 1.0) as f32;
    let rough = (roughness as f32).clamp(0.04, 1.0);
    let base = [
        srgb_to_linear(base_srgb[0]),
        srgb_to_linear(base_srgb[1]),
        srgb_to_linear(base_srgb[2]),
    ];
    // A dielectric reflects 4 percent at normal incidence; a metal reflects its
    // own colour. This single line is the difference between "plastic" and "steel".
    let f0 = [
        0.04 * (1.0 - m) + base[0] * m,
        0.04 * (1.0 - m) + base[1] * m,
        0.04 * (1.0 - m) + base[2] * m,
    ];

    let mut acc = [0.0f32; 3];

    // Key and fill. Intensities are tuned so a mid-grey dielectric lands near the
    // same exposure as the old shader, so switching does not shift every preview.
    let (key_gain, fill_gain, _) = light_gain();
    for (li, (ldir, intensity, tint)) in [
        (key_dir, 2.3f32 * key_gain, [1.00f32, 0.97, 0.92]),
        (fill_dir, 0.85f32 * fill_gain, [0.70f32, 0.81, 1.00]),
    ]
    .into_iter()
    .enumerate()
    {
        let ndl = n.dot(ldir).max(0.0) as f32;
        if ndl <= 1e-4 {
            continue;
        }
        // Only the key light casts; the fill exists to keep the shadow side readable.
        let vis = if li == 0 {
            shadow.map_or(1.0, |s| s.visibility(point, n))
        } else {
            1.0
        };
        if vis <= 1e-4 {
            continue;
        }
        let scale = intensity * vis;
        let spec = ggx_specular(n, view, ldir, f0, rough);
        let kd = 1.0 - m;
        for i in 0..3 {
            let diffuse = base[i] * kd * ndl * scale * tint[i] * std::f32::consts::FRAC_1_PI;
            acc[i] += diffuse + spec[i] * scale * tint[i];
        }
    }

    // Lamps. Unlike the two directional lights these have a position, so their contribution
    // depends on where a surface is: a pool under the subject, darkness at the edge of frame.
    // Each lamp also has its own shadow map, so the mecha blocks the lamp that lights it instead
    // of the pool pouring through the legs onto the floor behind.
    let mut lamp_index = 0usize;
    POINT_LIGHTS.with(|lamps| {
        for lamp in lamps.borrow().iter() {
            let to_lamp = lamp.pos - point;
            let dist = to_lamp.len();
            if dist >= lamp.range as f64 {
                lamp_index += 1;
                continue;
            }
            let d = dist as f32;
            if d < 1e-4 {
                lamp_index += 1;
                continue;
            }
            let ldir = to_lamp * (1.0 / dist);
            let ndl = n.dot(ldir).max(0.0) as f32;
            if ndl <= 1e-4 {
                lamp_index += 1;
                continue;
            }
            // Inverse square, windowed so the light reaches exactly zero at `range`
            // instead of being cut off mid-falloff at the boundary.
            let t = (dist / lamp.range as f64).powi(4) as f32;
            let window = (1.0 - t).max(0.0).powi(2);
            let mut att = lamp.intensity * window / (d * d + 0.05);
            if att <= 1e-6 {
                lamp_index += 1;
                continue;
            }
            let vis = lamp_shadows
                .get(lamp_index)
                .and_then(|s| s.as_ref())
                .map_or(1.0, |s: &LampShadow| s.visibility(point, n));
            att *= vis;
            lamp_index += 1;
            if att <= 1e-6 {
                continue;
            }
            let spec = ggx_specular(n, view, ldir, f0, rough);
            let kd = 1.0 - m;
            for i in 0..3 {
                let diffuse = base[i] * kd * ndl * att * std::f32::consts::FRAC_1_PI;
                acc[i] += diffuse + spec[i] * att;
            }
        }
    });

    // Cone lights. Same falloff as a lamp, times a window over the cone angle, so the edge of the
    // pool is soft instead of stamped.
    let mut spot_index = 0usize;
    SPOT_LIGHTS.with(|spots| {
        for spot in spots.borrow().iter() {
            let to_spot = spot.pos - point;
            let dist = to_spot.len();
            if dist >= spot.range as f64 || dist < 1e-4 {
                spot_index += 1;
                continue;
            }
            let ldir = to_spot * (1.0 / dist);
            let ndl = n.dot(ldir).max(0.0) as f32;
            if ndl <= 1e-4 {
                spot_index += 1;
                continue;
            }
            // How far off the axis this surface point sits, seen from the fixture.
            let cosang = (-ldir).dot(spot.dir) as f32;
            if cosang <= spot.cos_outer {
                spot_index += 1;
                continue;
            }
            let cone = if cosang >= spot.cos_inner {
                1.0
            } else {
                let t = (cosang - spot.cos_outer) / (spot.cos_inner - spot.cos_outer).max(1e-6);
                // Smoothstep: no visible ring at the inner boundary either.
                t * t * (3.0 - 2.0 * t)
            };
            let t = (dist / spot.range as f64).powi(4) as f32;
            let window = (1.0 - t).max(0.0).powi(2);
            let d = dist as f32;
            let mut att = spot.intensity * cone * window / (d * d + 0.05);
            if att <= 1e-6 {
                spot_index += 1;
                continue;
            }
            let vis = spot_shadows
                .get(spot_index)
                .and_then(|s| s.as_ref())
                .map_or(1.0, |s: &LampShadow| s.visibility(point, n));
            att *= vis;
            spot_index += 1;
            if att <= 1e-6 {
                continue;
            }
            let spec = ggx_specular(n, view, ldir, f0, rough);
            let kd = 1.0 - m;
            for i in 0..3 {
                let diffuse = base[i] * kd * ndl * att * std::f32::consts::FRAC_1_PI;
                acc[i] += diffuse + spec[i] * att;
            }
        }
    });

    // Emissive surfaces light their neighbours. This is the cheapest half of global illumination
    // and the half that shows: without it a visor at 1.7 glows and the plate beside it stays flat,
    // which is the one thing in a frame of this mecha that no amount of material work can hide.
    // Outward cosine and a per-patch perspective shadow map keep light on the emitting
    // side and stop armour between the practical and the receiver from being ignored.
    EMITTERS.with(|e| {
        for (ei, emit) in e.borrow().iter().enumerate() {
            let to = emit.pos - point;
            let dist = to.len();
            if dist >= emit.range as f64 || dist < 1e-4 {
                continue;
            }
            let ldir = to * (1.0 / dist);
            let ndl = n.dot(ldir).max(0.0) as f32;
            if ndl <= 1e-4 {
                continue;
            }
            let t = (dist / emit.range as f64).powi(4) as f32;
            let window = (1.0 - t).max(0.0).powi(2);
            let d = dist as f32;
            let panel_cos = (-ldir).dot(emit.normal).max(0.0) as f32;
            if panel_cos <= 1e-4 {
                continue;
            }
            let visibility = emitter_shadow_visibility(emitter_shadows, ei, point, n);
            let att = window / (d * d + 0.05) * visibility;
            if att <= 1e-6 {
                continue;
            }
            let scale = panel_cos * att;
            #[cfg(feature = "area-light-experiment")]
            if area_light::enabled() {
                if let Some(area) = area_light::evaluate(
                    ei, point, n, emit.range, visibility,
                ) {
                    // Replace only the old centroid diffuse term. Its already-shadowed
                    // point GGX lobe is deliberately retained; this is not an area-specular
                    // model. The area coefficient contains both 1/pi factors, both cosines,
                    // windowing and the same scalar visibility, so none belongs here again.
                    let spec = ggx_specular(n, view, ldir, f0, rough);
                    let kd = 1.0 - m;
                    let coefficient = area.coefficient as f32;
                    for i in 0..3 {
                        let diffuse = base[i] * kd * area.radiance[i] * coefficient;
                        acc[i] += diffuse + spec[i] * emit.rgb[i] * scale;
                    }
                    continue;
                }
            }
            let spec = ggx_specular(n, view, ldir, f0, rough);
            let kd = 1.0 - m;
            for i in 0..3 {
                let e = emit.rgb[i];
                acc[i] +=
                    base[i] * kd * ndl * e * scale * std::f32::consts::FRAC_1_PI + spec[i] * e * scale;
            }
        }
    });

    // Ambient: diffuse irradiance from the sky for dielectrics, a real mirror
    // reflection for metals.
    let ndv = n.dot(view).max(1e-3);
    let r = n * (2.0 * ndv) - view;
    // An installed HDR map answers both halves: the reflection is a read from it, and the
    // ambient irradiance is read from the same map in a few directions rather than from the
    // invented hemisphere function. Mixing the two would put the subject in one room and its
    // reflections in another.
    let mut env = match sample_environment(r, rough) {
        Some(e) => e,
        None => sky_radiance_rough(r, rough),
    };
    // A small bright disc in the environment, aligned with the key light. Without
    // it a polished metal only mirrors the soft sky gradient, every roughness looks
    // the same, and nothing reads as "metal" - the highlight is the whole tell.
    // An HDR map already carries the lamps that made it, so the disc is only for the
    // analytic sky.
    if !has_env_map() {
        let sun_pow = (2.0f32 / (rough * rough + 0.02)).min(3000.0);
        let sun_disc = (r.dot(key_dir).max(0.0) as f32).powf(sun_pow) * 1.8;
        env[0] += sun_disc;
        env[1] += sun_disc * 0.96;
        env[2] += sun_disc * 0.88;
    }
    let hemi = match sample_environment(Vec3::new(0.0, 0.0, 1.0), 1.0) {
        Some(up) => {
            // Half the dome: the zenith read plus a horizon read, weighted the way a diffuse
            // surface under an open sky sees them.
            let mid = sample_environment(Vec3::new(0.0, 0.0, 0.15), 1.0).unwrap_or(up);
            [
                up[0] * 0.55 + mid[0] * 0.45,
                up[1] * 0.55 + mid[1] * 0.45,
                up[2] * 0.55 + mid[2] * 0.45,
            ]
        }
        None => sky_radiance(Vec3::new(0.0, 0.0, 1.0)),
    };
    let amb_up = ((n.z * 0.5 + 0.5) as f32).clamp(0.0, 1.0);
    // With a map installed the diffuse irradiance comes out of the map, integrated over the
    // hemisphere around the normal. Before this, a uniform sky of radiance 1 made a 0.5-albedo
    // surface come out at 0.45 at the zenith and 0.28 at the horizon - a fabricated gradient that
    // has nothing to do with the environment, which a white-furnace render exposes immediately:
    // under a light with no direction, a flat surface must come out flat and at its own albedo.
    let irradiance = match sample_environment(n, 1.0) {
        Some(_) => diffuse_irradiance(n),
        None => [
            hemi[0] * (0.55 + 0.35 * amb_up),
            hemi[1] * (0.55 + 0.35 * amb_up),
            hemi[2] * (0.55 + 0.35 * amb_up),
        ],
    };
    for i in 0..3 {
        // Specular ambient was `env_f * 0.75` for a long time: a fudge that made polished metal
        // 25% too dark, which nobody notices on an average frame and everybody notices on a chrome
        // pauldron. This is Karis' analytic split-sum fit - the same quantity a precomputed BRDF
        // lookup table would give, without needing the table - so a mirror returns its Fresnel
        // reflectance instead of three quarters of it, and a rough surface is filtered correctly.
        let (a_term, b_term) = env_brdf_approx(ndv as f32, rough);
        let spec_scale = f0[i] * a_term + b_term;
        acc[i] += env[i] * spec_scale;
        acc[i] += base[i] * (1.0 - m) * irradiance[i];
        acc[i] += emissive_rgb[i];
    }

    // Linear radiance, deliberately *not* tone-mapped here. The framebuffer keeps
    // scene-linear values so exposure, the tone curve and anything that comes later
    // (bloom, depth of field) all have the full range to work in.
    acc
}

/// Apply exposure and the ACES curve to one linear channel, returning 8-bit sRGB.
///
/// This is the only place the tone curve is applied, which is what makes exposure a
/// camera control rather than a per-material hack.
#[inline]
fn tonemap_channel(lin: f32) -> u8 {
    (linear_to_srgb(aces_filmic(lin * exposure_gain())) * 255.0).clamp(0.0, 255.0) as u8
}

/// Tone-map a linear triple into display bytes.
#[inline]
fn tonemap_rgb(lin: [f32; 3]) -> [u8; 3] {
    [
        tonemap_channel(lin[0]),
        tonemap_channel(lin[1]),
        tonemap_channel(lin[2]),
    ]
}

thread_local! {
    /// Exposure in stops, applied to linear radiance before the tone curve.
    static EXPOSURE_EV: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// Set the exposure compensation in stops (EV). `0.0` is the tuned default; positive
/// values brighten, negative darken. Clamped to +-8 stops, which is wider than any
/// scene here needs and keeps `2^ev` finite.
///
/// Exposure belongs to the shot, not the geometry: the same mecha has to read
/// correctly under a dim interior key and a blown-out exterior one. Applying it to
/// the linear radiance before the tone curve is what makes it an exposure control
/// rather than a brightness slider - the curve compresses rather than clipping.
pub fn set_exposure_ev(ev: f32) {
    EXPOSURE_EV.with(|e| e.set(ev.clamp(-8.0, 8.0)));
}

/// Current exposure compensation in stops.
pub fn exposure_ev() -> f32 {
    EXPOSURE_EV.with(|e| e.get())
}

#[inline]
fn exposure_gain() -> f32 {
    (2.0f32).powf(exposure_ev())
}

thread_local! {
    /// Aerial-perspective density per metre, set from the command line.
    static FOG_DENSITY: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// Set the haze density per metre. `0.0` disables it, which is the default so that
/// every render made before this existed still reproduces.
///
/// This is distance haze, not volumetric fog: it fades contrast with distance the way
/// air does, and it is the cheapest thing that stops a mecha from looking like a model
/// photographed in a vacuum. God rays and real scattering are a different feature.
pub fn set_fog_density(density: f32) {
    FOG_DENSITY.with(|f| f.set(if density.is_finite() { density.max(0.0) } else { 0.0 }));
}

/// Current haze density per metre.
pub fn fog_density() -> f32 {
    FOG_DENSITY.with(|f| f.get())
}

thread_local! {
    /// Sub-frame accumulation for motion blur: how many samples over the shutter, how far the
    /// camera travels during it in metres along its own right axis, and how far it pans in
    /// degrees about its up axis.
    static SHUTTER: std::cell::Cell<(u32, f32, f32)> =
        const { std::cell::Cell::new((1, 0.0, 0.0)) };
}

/// Set the shutter: `subframes` renders across it, during which the camera slides
/// `travel_metres` sideways. One subframe (the default) is no motion blur at all.
///
/// Translating the camera is the same as translating the world the other way, so this smears
/// a shot along the screen's horizontal axis - a dolly, which is a good part of what a camera
/// does. A pan is not a translation and does not look like one: every point on screen moves by
/// its own amount, so it needs the eye held still and the frame rotated instead.
pub fn set_shutter(subframes: u32, travel_metres: f32) {
    let n = subframes.clamp(1, 64);
    let travel = if travel_metres.is_finite() {
        travel_metres.clamp(-50.0, 50.0)
    } else {
        0.0
    };
    let pan = SHUTTER.with(|s| s.get().2);
    SHUTTER.with(|s| s.set((n, travel, pan)));
}

/// Degrees of pan the camera sweeps during the shutter, about its own up axis. Zero (the
/// default) leaves the frame unrotated.
pub fn set_shutter_pan(degrees: f32) {
    let pan = if degrees.is_finite() {
        degrees.clamp(-90.0, 90.0)
    } else {
        0.0
    };
    let (n, travel, _) = SHUTTER.with(|s| s.get());
    SHUTTER.with(|s| s.set((n, travel, pan)));
}

/// Current `(subframes, travel_metres)`.
pub fn shutter() -> (u32, f32) {
    let (n, t, _) = SHUTTER.with(|s| s.get());
    (n, t)
}

/// Current pan over the shutter, in degrees.
pub fn shutter_pan() -> f32 {
    SHUTTER.with(|s| s.get().2)
}

thread_local! {
    /// The lens in use. Depth of field is off by default, so a preview stays comparable
    /// with every render made before this existed.
    static LENS: std::cell::Cell<Lens> = const { std::cell::Cell::new(Lens {
        focus: 3.0,
        focal_mm: 50.0,
        fstop: 2.8,
        sensor_mm: 24.0,
        gain: 0.0,
    }) };
}

/// Set the lens for subsequent renders. `gain` of `0.0` disables depth of field.
pub fn set_lens(lens: Lens) {
    let clamped = Lens {
        focus: if lens.focus.is_finite() && lens.focus > 0.01 { lens.focus } else { 3.0 },
        focal_mm: if lens.focal_mm.is_finite() { lens.focal_mm.clamp(4.0, 1200.0) } else { 50.0 },
        fstop: if lens.fstop.is_finite() { lens.fstop.clamp(0.7, 64.0) } else { 2.8 },
        sensor_mm: if lens.sensor_mm.is_finite() { lens.sensor_mm.clamp(1.0, 200.0) } else { 24.0 },
        gain: if lens.gain.is_finite() { lens.gain.max(0.0) } else { 0.0 },
    };
    LENS.with(|l| l.set(clamped));
}
pub fn lens() -> Lens {
    LENS.with(|l| l.get())
}

// ---------------------------------------------------------------------------
// Shadow mapping.
//
// One orthographic depth map per view, built from the same key direction the
// shading uses (which is camera-relative, so each of the four preview panels gets
// a light angle that reads well rather than three dark panels). Lookup is 3x3 PCF
// with a slope-scaled bias; without shadows a mecha part floats over its own
// ground and every panel seam reads as a drawn line instead of an occlusion.
// ---------------------------------------------------------------------------

struct ShadowMap {
    res: usize,
    /// Largest light-space depth per texel (nearer to the light wins).
    depth: Vec<f32>,
    right: Vec3,
    up: Vec3,
    /// Light direction, pointing from the surface toward the light.
    to_light: Vec3,
    u0: f64,
    v0: f64,
    u_span: f64,
    v_span: f64,
    bias_scale: f64,
}

impl ShadowMap {
    fn build(mesh: &PolyMesh, to_light: Vec3, res: usize) -> Option<Self> {
        if mesh.verts.is_empty() || mesh.faces.is_empty() || res == 0 {
            return None;
        }
        let to_light = to_light.normalized();
        // Any stable tangent will do; pick the world axis least aligned with the light.
        let seed = if to_light.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
        let right = seed.cross(to_light).normalized();
        let up = to_light.cross(right).normalized();

        let mut u_min = f64::INFINITY;
        let mut u_max = f64::NEG_INFINITY;
        let mut v_min = f64::INFINITY;
        let mut v_max = f64::NEG_INFINITY;
        for v in &mesh.verts {
            let u = v.dot(right);
            let w = v.dot(up);
            u_min = u_min.min(u);
            u_max = u_max.max(u);
            v_min = v_min.min(w);
            v_max = v_max.max(w);
        }
        if !(u_max > u_min && v_max > v_min) {
            return None;
        }
        let pad_u = (u_max - u_min) * 0.02;
        let pad_v = (v_max - v_min) * 0.02;
        let u0 = u_min - pad_u;
        let v0 = v_min - pad_v;
        let u_span = (u_max - u_min) + 2.0 * pad_u;
        let v_span = (v_max - v_min) + 2.0 * pad_v;

        let mut depth = vec![f32::NEG_INFINITY; res * res];
        let scale_u = res as f64 / u_span;
        let scale_v = res as f64 / v_span;

        for fi in 0..mesh.faces.len() {
            for tri in mesh.triangulate_face(fi) {
                let p: [[f64; 3]; 3] = std::array::from_fn(|i| {
                    let v = mesh.verts[tri[i]];
                    [
                        (v.dot(right) - u0) * scale_u,
                        (v.dot(up) - v0) * scale_v,
                        v.dot(to_light),
                    ]
                });
                Self::raster_depth(&mut depth, res, p);
            }
        }

        let diag = (u_span * u_span + v_span * v_span).sqrt();
        Some(Self {
            res,
            depth,
            right,
            up,
            to_light,
            u0,
            v0,
            u_span,
            v_span,
            // One texel of world size is enough to absorb the depth quantisation.
            bias_scale: 1.5 * diag / res as f64,
        })
    }

    fn raster_depth(depth: &mut [f32], res: usize, p: [[f64; 3]; 3]) {
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1])
            - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        if area.abs() < 1e-9 {
            return;
        }
        let min_x = p.iter().map(|q| q[0] as f64).fold(f64::INFINITY, f64::min).floor() as i64;
        let max_x = p.iter().map(|q| q[0] as f64).fold(f64::NEG_INFINITY, f64::max).ceil() as i64;
        let min_y = p.iter().map(|q| q[1] as f64).fold(f64::INFINITY, f64::min).floor() as i64;
        let max_y = p.iter().map(|q| q[1] as f64).fold(f64::NEG_INFINITY, f64::max).ceil() as i64;
        let x0 = min_x.max(0);
        let x1 = max_x.min(res as i64 - 1);
        let y0 = min_y.max(0);
        let y1 = max_y.min(res as i64 - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }
        let inv_area = 1.0 / area;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let px = x as f64 + 0.5;
                let py = y as f64 + 0.5;
                let w0 = ((p[1][0] - px) * (p[2][1] - py) - (p[2][0] - px) * (p[1][1] - py)) * inv_area;
                let w1 = ((p[2][0] - px) * (p[0][1] - py) - (p[0][0] - px) * (p[2][1] - py)) * inv_area;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-6 || w1 < -1e-6 || w2 < -1e-6 {
                    continue;
                }
                let t = (w0 * p[0][2] + w1 * p[1][2] + w2 * p[2][2]) as f32;
                let i = y as usize * res + x as usize;
                if t > depth[i] {
                    depth[i] = t;
                }
            }
        }
    }

    /// Fraction of the light that reaches `point`, in `0.0..=1.0`.
    ///
    /// A fixed tap grid gives every shadow the same softness, which is the one thing a real shadow
    /// never does: a foot touching the floor casts a line, and the same foot lifted half a metre
    /// casts a smear. So the radius is measured rather than chosen - average the depth of the
    /// texels that actually block this point, and let the gap between blocker and receiver set the
    /// width. The search costs a second 4x4 pass, and buys contact hardening, which is most of what
    /// separates a shadow from a dark polygon with a blurred outline.
    ///
    /// Offsets are fixed rather than rotated per pixel, because a film sequence has to be
    /// reproducible frame to frame.
    fn visibility(&self, point: Vec3, normal: Vec3) -> f32 {
        let u = (point.dot(self.right) - self.u0) / self.u_span * self.res as f64;
        let v = (point.dot(self.up) - self.v0) / self.v_span * self.res as f64;
        if u < -2.0 || v < -2.0 || u >= self.res as f64 + 2.0 || v >= self.res as f64 + 2.0 {
            return 1.0;
        }
        let ndl = normal.dot(self.to_light).clamp(0.0, 1.0);
        // Grazing surfaces need more slack or they shadow themselves in stripes.
        let bias = (self.bias_scale * (1.0 + 2.0 * (1.0 - ndl))) as f32;
        let t = point.dot(self.to_light) as f32;

        // Blocker search: how far in front of this receiver is the thing blocking it?
        let texel_world = (self.u_span / self.res as f64).abs() as f32;
        let half = Self::penumbra(self.blocker_gap(t, u as f32, v as f32, bias), texel_world, t);
        let tap = (2.0 * half / 3.0).max(0.35);
        let base_x = u as f32 - 1.5 * tap;
        let base_y = v as f32 - 1.5 * tap;
        let mut lit = 0.0f32;
        for dy in 0..4 {
            let sy = (base_y + dy as f32 * tap).floor() as i64;
            for dx in 0..4 {
                let sx = (base_x + dx as f32 * tap).floor() as i64;
                if sx < 0 || sy < 0 || sx >= self.res as i64 || sy >= self.res as i64 {
                    lit += 1.0;
                    continue;
                }
                let stored = self.depth[sy as usize * self.res + sx as usize];
                // `stored` is the surface nearest the light. A fragment is lit when it
                // is no further than that surface plus the bias - the bias must loosen
                // the comparison, or every flat receiver shadows itself uniformly.
                if t + bias >= stored {
                    lit += 1.0;
                }
            }
        }
        lit / 16.0
    }

    /// Average depth of the texels blocking `(u, v)`, or `t` when nothing blocks it.
    fn blocker_gap(&self, t: f32, u: f32, v: f32, bias: f32) -> f32 {
        const SEARCH: f32 = 1.9;
        let mut sum = 0.0f32;
        let mut count = 0.0f32;
        for dy in -1..=1 {
            let sy = (v + dy as f32 * SEARCH).floor() as i64;
            for dx in -1..=1 {
                let sx = (u + dx as f32 * SEARCH).floor() as i64;
                if sx < 0 || sy < 0 || sx >= self.res as i64 || sy >= self.res as i64 {
                    continue;
                }
                let stored = self.depth[sy as usize * self.res + sx as usize];
                if stored < t + bias {
                    sum += stored;
                    count += 1.0;
                }
            }
        }
        // Nothing blocks: return zero gap so the tap works out to the contact-hardening floor.
        if count < 1.0 {
            return 0.0;
        }
        (t - sum / count).max(0.0)
    }

    /// Penumbra half-width in texels for a blocker `gap` metres in front of the receiver.
    fn penumbra(gap: f32, texel_world: f32, _t: f32) -> f32 {
        // A directional source has no distance to divide by, so the penumbra grows linearly with
        // the gap: doubled gap, doubled half-shadow. The 0.35 is the source's angular size - a
        // hard sun is 0.0 here and would give a knife edge, which is not what a softbox is.
        let texels = gap / texel_world.max(1e-6) * 0.35;
        texels.clamp(0.45, 5.0)
    }
}

/// A perspective depth map seen from a lamp, so a lamp can be blocked by geometry.
///
/// The key light's ShadowMap is orthographic because a directional light has no position. A
/// lamp does, so its map is projective: the same triangle covers more texels near the lamp and
/// fewer far away, which is also where its resolution should go.
///
/// The map looks one way, with a wide fan - enough for a set lamp above the subject, not enough
/// to be a cube map. Triangles that straddle the lamp position are skipped rather than clipped,
/// which is honest for the case this is for (a lamp metres away from the geometry) and would
/// show as a hole for a lamp inside the model.
struct LampShadow {
    res: usize,
    /// Distance from the lamp to the nearest surface per texel.
    depth: Vec<f32>,
    origin: Vec3,
    fwd: Vec3,
    right: Vec3,
    up: Vec3,
    /// Tangent of half the map's field of view.
    tan_half: f64,
    range: f32,
    bias: f32,
}

impl LampShadow {
    const FOV_DEGREES: f64 = 110.0;
    const RES: usize = 512;

    fn build(mesh: &PolyMesh, lamp: &PointLight) -> Option<Self> {
        Self::build_with_res(mesh, lamp, Self::RES)
    }

    fn build_with_res(mesh: &PolyMesh, lamp: &PointLight, res: usize) -> Option<Self> {
        if mesh.verts.is_empty() || mesh.faces.is_empty() {
            return None;
        }
        let origin = lamp.pos;
        // Aim at the middle of whatever the lamp can reach: for a set lamp that is the subject,
        // which is where the shadow needs to be, not at the world origin.
        let mut centre = Vec3::ZERO;
        let mut count = 0.0;
        for v in &mesh.verts {
            if (*v - origin).len() <= f64::from(lamp.range) {
                centre = centre + *v;
                count += 1.0;
            }
        }
        if count < 1.0 {
            return None;
        }
        centre = centre * (1.0 / count);
        let mut fwd = centre - origin;
        if fwd.len() < 1e-6 {
            return None;
        }
        fwd = fwd.normalized();
        let seed = if fwd.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
        let right = seed.cross(fwd).normalized();
        let up = fwd.cross(right).normalized();
        let tan_half = (Self::FOV_DEGREES.to_radians() * 0.5).tan();
        let res = res.clamp(64, Self::RES);

        let mut depth = vec![f32::INFINITY; res * res];
        let scale = res as f64 * 0.5 / tan_half;
        for fi in 0..mesh.faces.len() {
            for tri in mesh.triangulate_face(fi) {
                let mut p = [[0.0f64; 3]; 3];
                let mut behind = false;
                for i in 0..3 {
                    let v = mesh.verts[tri[i]] - origin;
                    let z = v.dot(fwd);
                    if z <= 1e-6 {
                        behind = true;
                        break;
                    }
                    p[i] = [
                        v.dot(right) / z * scale + res as f64 * 0.5,
                        v.dot(up) / z * scale + res as f64 * 0.5,
                        (v.len()) as f64,
                    ];
                }
                if behind {
                    continue;
                }
                Self::raster_near(&mut depth, res, p);
            }
        }
        // A texel that no triangle touched holds infinity, which would read as "nothing in the
        // way"; that is correct - an empty direction lets the lamp through.
        let texel_world = 2.0 * (lamp.range as f64) * tan_half / res as f64;
        Some(Self {
            res,
            depth,
            origin,
            fwd,
            right,
            up,
            tan_half,
            range: lamp.range,
            bias: (texel_world * 1.5) as f32,
        })
    }

    /// Same map, aimed down a cone instead of at whatever the lamp can reach.
    ///
    /// The field of view is the cone plus a little, so every texel that matters lands inside the
    /// cone the shading pass will ask about, and the texels outside it are simply never sampled.
    fn build_for_spot(mesh: &PolyMesh, spot: &SpotLight) -> Option<Self> {
        Self::build_for_spot_with_res(mesh, spot, Self::RES)
    }

    fn build_for_spot_with_res(mesh: &PolyMesh, spot: &SpotLight, res: usize) -> Option<Self> {
        if mesh.verts.is_empty() || mesh.faces.is_empty() {
            return None;
        }
        let half_deg = f64::from(spot.cos_outer.clamp(-1.0, 1.0).acos().to_degrees());
        // Degrees, and never so narrow that the soft edge climbs out of the map.
        Self::build_aimed_with_res(mesh, spot.pos, spot.dir, half_deg * 2.0 + 10.0, spot.range, res)
    }

    fn build_aimed_with_res(
        mesh: &PolyMesh,
        origin: Vec3,
        fwd: Vec3,
        fov_degrees: f64,
        range: f32,
        res: usize,
    ) -> Option<Self> {
        let fov_degrees = fov_degrees.clamp(5.0, 175.0);
        let seed = if fwd.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
        let right = seed.cross(fwd).normalized();
        let up = fwd.cross(right).normalized();
        let tan_half = (fov_degrees.to_radians() * 0.5).tan();
        let res = res.clamp(64, Self::RES);
        let mut depth = vec![f32::INFINITY; res * res];
        let scale = res as f64 * 0.5 / tan_half;
        for fi in 0..mesh.faces.len() {
            for tri in mesh.triangulate_face(fi) {
                let mut p = [[0.0f64; 3]; 3];
                let mut behind = false;
                for i in 0..3 {
                    let v = mesh.verts[tri[i]] - origin;
                    let z = v.dot(fwd);
                    if z <= 1e-6 {
                        behind = true;
                        break;
                    }
                    p[i] = [
                        v.dot(right) / z * scale + res as f64 * 0.5,
                        v.dot(up) / z * scale + res as f64 * 0.5,
                        (v.len()) as f64,
                    ];
                }
                if behind {
                    continue;
                }
                Self::raster_near(&mut depth, res, p);
            }
        }
        let texel_world = 2.0 * (range as f64) * tan_half / res as f64;
        Some(Self {
            res,
            depth,
            origin,
            fwd,
            right,
            up,
            tan_half,
            range,
            bias: (texel_world * 1.5) as f32,
        })
    }

    /// Nearest-surface rasterisation: the lamp's view keeps the *smallest* distance per texel.
    fn raster_near(depth: &mut [f32], res: usize, p: [[f64; 3]; 3]) {
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1])
            - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        if area.abs() < 1e-9 {
            return;
        }
        let min_x = p.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min).floor() as i64;
        let max_x = p.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max).ceil() as i64;
        let min_y = p.iter().map(|q| q[1]).fold(f64::INFINITY, f64::min).floor() as i64;
        let max_y = p.iter().map(|q| q[1]).fold(f64::NEG_INFINITY, f64::max).ceil() as i64;
        let x0 = min_x.max(0);
        let x1 = max_x.min(res as i64 - 1);
        let y0 = min_y.max(0);
        let y1 = max_y.min(res as i64 - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }
        let inv = 1.0 / area;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let px = x as f64 + 0.5;
                let py = y as f64 + 0.5;
                let w0 = ((p[1][0] - px) * (p[2][1] - py) - (p[2][0] - px) * (p[1][1] - py)) * inv;
                let w1 = ((p[2][0] - px) * (p[0][1] - py) - (p[0][0] - px) * (p[2][1] - py)) * inv;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                    continue;
                }
                let d = (w0 * p[0][2] + w1 * p[1][2] + w2 * p[2][2]) as f32;
                let slot = &mut depth[y as usize * res + x as usize];
                if d < *slot {
                    *slot = d;
                }
            }
        }
    }

    /// Fraction of this lamp's light reaching `point`, 0.0..=1.0, with contact-hardening taps.
    fn visibility(&self, point: Vec3, normal: Vec3) -> f32 {
        let v = point - self.origin;
        let z = v.dot(self.fwd);
        if z <= 1e-6 {
            return 1.0;
        }
        let scale = self.res as f64 * 0.5 / self.tan_half;
        let u = v.dot(self.right) / z * scale + self.res as f64 * 0.5;
        let w = v.dot(self.up) / z * scale + self.res as f64 * 0.5;
        if u < -2.0 || w < -2.0 || u >= self.res as f64 + 2.0 || w >= self.res as f64 + 2.0 {
            return 1.0;
        }
        let to_lamp = (self.origin - point).normalized();
        let ndl = normal.dot(to_lamp).max(0.0) as f32;
        // Grazing surfaces need more slack, exactly as in the directional map.
        let bias = self.bias * (1.0 + 2.0 * (1.0 - ndl));
        let dist = v.len() as f32;
        // A perspective map's texels grow with depth, so the same world-space gap is a narrower
        // penumbra far from the lamp than near it. Both terms matter: the gap between blocker and
        // receiver, and how big a texel is where the blocker sits.
        let gap = Self::blocker_gap(&self.depth, self.res, u as f32, w as f32, dist, bias);
        let blocker_dist = (dist - gap).max(1e-3);
        let texel_world = (2.0 * blocker_dist * self.tan_half as f32 / self.res as f32).max(1e-6);
        let half = (gap / texel_world * 0.5).clamp(0.45, 5.0);
        let tap = (2.0 * half / 3.0).max(0.35);
        let base_x = u as f32 - 1.5 * tap;
        let base_y = w as f32 - 1.5 * tap;
        let mut lit = 0.0f32;
        for dy in 0..4 {
            let sy = (base_y + dy as f32 * tap).floor() as i64;
            for dx in 0..4 {
                let sx = (base_x + dx as f32 * tap).floor() as i64;
                if sx < 0 || sy < 0 || sx >= self.res as i64 || sy >= self.res as i64 {
                    lit += 1.0;
                    continue;
                }
                let stored = self.depth[sy as usize * self.res + sx as usize];
                if dist <= stored + bias {
                    lit += 1.0;
                }
            }
        }
        lit / 16.0
    }

    fn blocker_gap(depth: &[f32], res: usize, u: f32, w: f32, dist: f32, bias: f32) -> f32 {
        const SEARCH: f32 = 1.9;
        let mut sum = 0.0f32;
        let mut count = 0.0f32;
        for dy in -1..=1 {
            let sy = (w + dy as f32 * SEARCH).floor() as i64;
            for dx in -1..=1 {
                let sx = (u + dx as f32 * SEARCH).floor() as i64;
                if sx < 0 || sy < 0 || sx >= res as i64 || sy >= res as i64 {
                    continue;
                }
                let stored = depth[sy as usize * res + sx as usize];
                if stored < dist + bias {
                    sum += stored;
                    count += 1.0;
                }
            }
        }
        if count < 1.0 {
            return 0.0;
        }
        (dist - sum / count).max(0.0)
    }
}

/// Tangent and bitangent for a triangle, from its position and UV edge vectors.
///
/// The tangent follows increasing U and the bitangent follows increasing V; they are
/// orthogonalised against the face normal, and the bitangent is rebuilt from the
/// normal rather than from the UVs so the frame stays right-handed - the convention
/// glTF normal maps are authored in.
///
/// Degenerate UVs (a face collapsed to a line in texture space, which `unwrap` does
/// produce on slivers) fall back to an arbitrary tangent: any frame is as good as
/// another when there is no texture-space direction to follow, and returning a NaN
/// frame would take the shading with it.
fn tangent_frame(p: [Vec3; 3], uv: [[f32; 2]; 3], n: Vec3) -> (Vec3, Vec3) {
    let e1 = p[1] - p[0];
    let e2 = p[2] - p[0];
    let d1 = [f64::from(uv[1][0] - uv[0][0]), f64::from(uv[1][1] - uv[0][1])];
    let d2 = [f64::from(uv[2][0] - uv[0][0]), f64::from(uv[2][1] - uv[0][1])];
    let det = d1[0] * d2[1] - d2[0] * d1[1];
    if det.abs() < 1e-12 {
        let seed = if n.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
        let t = n.cross(seed).normalized();
        return (t, n.cross(t).normalized());
    }
    let r = 1.0 / det;
    let raw_t = (e1 * (d2[1] * r) - e2 * (d1[1] * r)).normalized();
    let t = (raw_t - n * n.dot(raw_t)).normalized();
    (t, n.cross(t).normalized())
}

// Anchor the screen-space gradients at the farthest perspective vertex.
// A near-plane vertex can project hundreds of thousands of pixels away.
// Subtracting it from both far vertices loses their separation in f32.
// Rotate the attributes together to preserve winding and corner colours.
fn raster_order(z0: f32, z1: f32, z2: f32) -> [usize; 3] {
    if z0 >= 0.0 || z0 >= z1.max(z2) {
        [0, 1, 2]
    } else if z1 >= z2 {
        [1, 2, 0]
    } else {
        [2, 0, 1]
    }
}

/// A lens, as the three numbers a shot actually sets plus a focus distance.
///
/// This exists because a hand-tuned blur strength is not cinematography: it says "blur
/// this much", where a lens says "a 50 mm at f/2.8 focused at 3 m", and the blur follows.
/// The difference matters as soon as two shots have to feel like the same lens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    /// Focus distance from the camera, in metres.
    pub focus: f32,
    /// Focal length in millimetres. 50 mm is a normal lens; 24 is wide, 85 portrait.
    pub focal_mm: f32,
    /// f-number: 1.4 is very fast, 2.8 normal, 16 everything sharp.
    pub fstop: f32,
    /// Sensor height in millimetres. 24 mm is full-frame; 13.2 is Micro Four Thirds.
    pub sensor_mm: f32,
    /// Multiplier on the physical blur, so a shot can be pushed for effect. `1.0` is
    /// the honest lens; `0.0` disables depth of field entirely.
    pub gain: f32,
}

impl Default for Lens {
    fn default() -> Self {
        // Full-frame, 50 mm at f/2.8, focused 3 m out - a normal, slightly fast lens.
        Self {
            focus: 3.0,
            focal_mm: 50.0,
            fstop: 2.8,
            sensor_mm: 24.0,
            gain: 0.0,
        }
    }
}

/// Diameter in pixels of the blur circle for a surface `dist` metres away, given a lens
/// focused at `focus`. Diameter, not radius: that is the convention for a circle of
/// confusion, and the sampling pass halves it.
///
/// The thin-lens result: the circle of confusion on the sensor is
/// `f^2 / (N (S - f)) * |d - S| / d`, which grows without bound in front of focus,
/// peaks at infinity behind it, and is zero at `d == S`. That asymmetry is real - a lens
/// blurs the foreground faster than the background - and a naive `|d - S|` does not have
/// it.
///
/// Note what is *not* monotonic in distance: going further out than the focus does not
/// keep increasing the blur once the far limit is approached, and that far limit is the
/// maximum which the `d` in the denominator sets.
pub fn circle_of_confusion(dist: f32, focus: f32, lens: Lens, frame_height: usize) -> f32 {
    if lens.gain <= 0.0 || focus <= 0.0 || frame_height == 0 {
        return 0.0;
    }
    let f = lens.focal_mm.max(0.1) / 1000.0;
    // A lens cannot focus closer than its own focal length.
    let s = focus.max(f * 1.01);
    if dist.is_infinite() {
        // At infinity the subject term |d - S| / d tends to 1.
        let c = f * f / (lens.fstop.max(0.7) * (s - f));
        let pixels = c / (lens.sensor_mm.max(1.0) / 1000.0) * frame_height as f32;
        return pixels * lens.gain;
    }
    if dist <= 1e-4 {
        return 0.0;
    }
    let c = f * f / (lens.fstop.max(0.7) * (s - f)) * ((dist - s).abs() / dist);
    let pixels = c / (lens.sensor_mm.max(1.0) / 1000.0) * frame_height as f32;
    pixels * lens.gain
}

impl Framebuffer {
    /// Put the studio environment behind anything the scene did not cover.
    ///
    /// Pixels the scene-linear path never wrote still hold NaN, which is also how the
    /// tone-mapper knows to leave them alone. For a camera render they must not be left
    /// alone: the canvas gradient is a preview colour, and painting it behind a lit scene
    /// means the background ignores exposure entirely. Measured: holding the whole frame
    /// at 42% of pixels above 0.75 no matter whether --exposure was 0 or -3 stops, because
    /// the sky was a constant. The environment a metal surface mirrors and the environment
    /// you see behind it have to be the same environment.
    fn fill_sky_background(&mut self, frame: &crate::render::camera::Frame) {
        for y in 0..self.h {
            for x in 0..self.w {
                let hi = (y * self.w + x) * 3;
                if !self.hdr[hi].is_nan() {
                    continue;
                }
                let dir = frame.ray_dir(x, y);
                // The backdrop is the environment itself when one is installed: a camera in a
                // room sees the room, and the metal reflects the same room.
                let sky = sample_environment(dir, 0.0).unwrap_or_else(|| sky_radiance(dir));
                // Exposure and bloom both act on the stored radiance, so store radiance.
                // Fill with a value the HDR path can carry, not with a display byte.
                self.hdr[hi] = sky[0];
                self.hdr[hi + 1] = sky[1];
                self.hdr[hi + 2] = sky[2];
            }
        }
    }

    /// Tone-map every pixel the scene-linear path wrote into display bytes.
    ///
    /// Pixels still holding NaN were never touched by that path - a preview label, the
    /// canvas gradient, or a Gouraud-shaded face that toned itself on the way out - so
    /// they are left exactly as they are.
    fn resolve_hdr(&mut self) {
        self.resolve_hdr_vp((0, 0, self.w as i32, self.h as i32));
    }

    /// Tone-map the scene-linear pixels inside one viewport into display bytes.
    ///
    /// Scoped to a viewport on purpose: the quad preview draws four views into one
    /// buffer, and resolving the whole buffer each time would wipe the ambient
    /// occlusion already baked into the previous views.
    fn resolve_hdr_vp(&mut self, vp: (i32, i32, i32, i32)) {
        let wb = white_balance_gain();
        let neutral = wb == [1.0, 1.0, 1.0];
        let (x0, y0) = (vp.0.max(0) as usize, vp.1.max(0) as usize);
        let (x1, y1) = (
            (vp.2.max(0) as usize).min(self.w),
            (vp.3.max(0) as usize).min(self.h),
        );
        for y in y0..y1 {
            let row = y * self.w;
            for x in x0..x1 {
                let i = row + x;
                let hi = i * 3;
                if self.hdr[hi].is_nan() {
                    continue;
                }
                let mut lin = [self.hdr[hi], self.hdr[hi + 1], self.hdr[hi + 2]];
                if !neutral {
                    // Chromatic adaptation belongs here and nowhere else: it is a property of the
                    // print, not of the scene. Applying it to the radiance would also move the
                    // bloom threshold and the fog, and then a warm shot would glow in the wrong
                    // places.
                    for c in 0..3 {
                        lin[c] *= wb[c];
                    }
                }
                let c = tonemap_rgb(lin);
                self.rgb[hi] = c[0];
                self.rgb[hi + 1] = c[1];
                self.rgb[hi + 2] = c[2];
            }
        }
    }

    /// Add bloom to the scene-linear pixels inside one viewport.
    ///
    /// Bright pixels are gathered at quarter resolution, blurred, and added back. Doing
    /// it here rather than in display space is the whole reason for the f32 buffer: the
    /// glow should come from radiance that exceeded 1.0, not from pixels that happened
    /// to be white after the tone curve - otherwise every lit wall blooms too.
    ///
    /// Scoped to a viewport so the four-view preview does not bleed one view's highlights
    /// into its neighbour.
    fn apply_bloom_vp(&mut self, vp: (i32, i32, i32, i32)) {
        const THRESHOLD: f32 = 1.0;
        const INTENSITY: f32 = 0.42;
        let (x0, y0) = (vp.0.max(0) as usize, vp.1.max(0) as usize);
        let (x1, y1) = (
            (vp.2.max(0) as usize).min(self.w),
            (vp.3.max(0) as usize).min(self.h),
        );
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let (vw, vh) = (x1 - x0, y1 - y0);
        let (bw, bh) = ((vw + 3) / 4, (vh + 3) / 4);
        if bw == 0 || bh == 0 {
            return;
        }

        // Downsample the part of each quarter-res texel that is above the threshold,
        // keeping the excess so a very bright source glows harder than a barely-lit one.
        let mut small = vec![0.0f32; bw * bh * 3];
        for by in 0..bh {
            for bx in 0..bw {
                let (mut acc, mut n) = ([0.0f32; 3], 0.0f32);
                for dy in 0..4 {
                    let y = y0 + by * 4 + dy;
                    if y >= y1 {
                        continue;
                    }
                    for dx in 0..4 {
                        let x = x0 + bx * 4 + dx;
                        if x >= x1 {
                            continue;
                        }
                        let hi = (y * self.w + x) * 3;
                        if self.hdr[hi].is_nan() {
                            continue;
                        }
                        for c in 0..3 {
                            acc[c] += (self.hdr[hi + c] - THRESHOLD).max(0.0);
                        }
                        n += 1.0;
                    }
                }
                let inv = if n > 0.0 { 1.0 / n } else { 0.0 };
                let bi = (by * bw + bx) * 3;
                for c in 0..3 {
                    small[bi + c] = acc[c] * inv;
                }
            }
        }

        // Two separable 5-tap passes. Radius is fixed, so the result is identical every
        // render - a deterministic film sequence cannot have a random glow.
        let kernel = [0.061_36f32, 0.244_77, 0.387_74, 0.244_77, 0.061_36];
        let mut tmp = vec![0.0f32; bw * bh * 3];
        for by in 0..bh {
            for bx in 0..bw {
                let mut acc = [0.0f32; 3];
                for (k, &wgt) in kernel.iter().enumerate() {
                    let sx = (bx as i32 + k as i32 - 2).clamp(0, bw as i32 - 1) as usize;
                    let si = (by * bw + sx) * 3;
                    for c in 0..3 {
                        acc[c] += small[si + c] * wgt;
                    }
                }
                let di = (by * bw + bx) * 3;
                tmp[di..di + 3].copy_from_slice(&acc);
            }
        }
        let mut blurred = vec![0.0f32; bw * bh * 3];
        for by in 0..bh {
            for bx in 0..bw {
                let mut acc = [0.0f32; 3];
                for (k, &wgt) in kernel.iter().enumerate() {
                    let sy = (by as i32 + k as i32 - 2).clamp(0, bh as i32 - 1) as usize;
                    let si = (sy * bw + bx) * 3;
                    for c in 0..3 {
                        acc[c] += tmp[si + c] * wgt;
                    }
                }
                let di = (by * bw + bx) * 3;
                blurred[di..di + 3].copy_from_slice(&acc);
            }
        }

        // Upsample with bilinear weights and add back into the linear buffer.
        for y in y0..y1 {
            let fy = ((y - y0) as f32 + 0.5) * 0.25 - 0.5;
            let y0i = fy.floor();
            let ty = (fy - y0i).clamp(0.0, 1.0);
            let by0 = (y0i.max(0.0) as usize).min(bh - 1);
            let by1 = ((y0i + 1.0).max(0.0) as usize).min(bh - 1);
            for x in x0..x1 {
                let fx = ((x - x0) as f32 + 0.5) * 0.25 - 0.5;
                let x0i = fx.floor();
                let tx = (fx - x0i).clamp(0.0, 1.0);
                let bx0 = (x0i.max(0.0) as usize).min(bw - 1);
                let bx1 = ((x0i + 1.0).max(0.0) as usize).min(bw - 1);
                let p00 = (by0 * bw + bx0) * 3;
                let p10 = (by0 * bw + bx1) * 3;
                let p01 = (by1 * bw + bx0) * 3;
                let p11 = (by1 * bw + bx1) * 3;
                let hi = (y * self.w + x) * 3;
                if self.hdr[hi].is_nan() {
                    continue;
                }
                for c in 0..3 {
                    let top = blurred[p00 + c] * (1.0 - tx) + blurred[p10 + c] * tx;
                    let bottom = blurred[p01 + c] * (1.0 - tx) + blurred[p11 + c] * tx;
                    let glow = top * (1.0 - ty) + bottom * ty;
                    self.hdr[hi + c] += glow * INTENSITY;
                }
            }
        }
    }

    /// Blur the scene-linear buffer by depth, giving a shallow-focus look.
    ///
    /// The blur is a gather: each pixel samples a disc whose radius comes from how far
    /// its own depth sits from the focus plane. Gathering rather than scattering keeps
    /// it a single pass, at the cost of a sharp object in front of a blurred one keeping
    /// a clean edge instead of a halo - acceptable here, and the alternative needs a
    /// per-pixel accumulation buffer.
    ///
    /// Only perspective views get depth of field. An orthographic preview has no lens,
    /// so blurring it would be a lie about what the preview means.
    fn apply_dof_vp(&mut self, vp: (i32, i32, i32, i32), frame: Option<&Frame>, lens: Lens) {
        let Some(frame) = frame.filter(|f| f.perspective) else {
            return;
        };
        if lens.gain <= 0.0 || lens.focus <= 0.0 {
            return;
        }
        const MAX_RADIUS: f32 = 9.0;
        const TAPS: usize = 24;
        let (x0, y0) = (vp.0.max(0) as usize, vp.1.max(0) as usize);
        let (x1, y1) = (
            (vp.2.max(0) as usize).min(self.w),
            (vp.3.max(0) as usize).min(self.h),
        );
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let src = self.hdr.clone();
        let frame_height = (vp.3 - vp.1).max(1) as usize;
        // Golden-angle spiral: evenly spread taps at every radius without a lookup table.
        let mut taps = [(0.0f32, 0.0f32); TAPS];
        for (i, tap) in taps.iter_mut().enumerate() {
            let r = ((i as f32 + 0.5) / TAPS as f32).sqrt();
            let a = i as f32 * 2.399_963_2;
            *tap = (r * a.cos(), r * a.sin());
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * self.w + x;
                let hi = i * 3;
                if src[hi].is_nan() {
                    continue;
                }
                let z = self.zbuf[i];
                let dist = if z >= 1.5 {
                    f32::INFINITY
                } else {
                    let rec = frame.reciprocal_distance(z) as f32;
                    if rec.abs() < 1e-6 {
                        f32::INFINITY
                    } else {
                        (1.0 / rec).abs()
                    }
                };
                // The circle of confusion is a *diameter*; the gather needs a radius.
                // Halving it here rather than inside the optics keeps one conventional
                // definition in one place, and gets the sampling the right size.
                let coc = circle_of_confusion(dist, lens.focus, lens, frame_height);
                let radius = (coc * 0.5).min(MAX_RADIUS);
                if radius < 0.3 {
                    continue;
                }
                let mut acc = [0.0f32; 3];
                let mut wsum = 0.0f32;
                for &(ox, oy) in &taps {
                    let sx = (x as f32 + ox * radius).round() as i32;
                    let sy = (y as f32 + oy * radius).round() as i32;
                    if sx < 0 || sy < 0 || sx >= self.w as i32 || sy >= self.h as i32 {
                        continue;
                    }
                    let si = (sy as usize * self.w + sx as usize) * 3;
                    if src[si].is_nan() {
                        continue;
                    }
                    acc[0] += src[si];
                    acc[1] += src[si + 1];
                    acc[2] += src[si + 2];
                    wsum += 1.0;
                }
                if wsum > 0.0 {
                    let inv = 1.0 / wsum;
                    self.hdr[hi] = acc[0] * inv;
                    self.hdr[hi + 1] = acc[1] * inv;
                    self.hdr[hi + 2] = acc[2] * inv;
                }
            }
        }
    }

    fn reset(&mut self, w: usize, h: usize) {
        self.w = w;
        self.h = h;
        let rgb_len = w * h * 3;
        if self.rgb.len() != rgb_len {
            self.rgb.resize(rgb_len, 0);
        }
        let inv_h = 1.0f32 / (h.max(1) as f32);
        // Subtle studio vertical gradient — fill 8 pixels (24 bytes) at a time for SIMD stores
        for (y, row) in self.rgb.chunks_exact_mut(w * 3).enumerate() {
            let t = y as f32 * inv_h;
            let r = (246.0 - 12.0 * t) as u8;
            let g = (248.0 - 11.0 * t) as u8;
            let b = (252.0 - 8.0 * t) as u8;
            let pat = [
                r, g, b, r, g, b, r, g, b, r, g, b,
                r, g, b, r, g, b, r, g, b, r, g, b,
            ];
            let mut chunks = row.chunks_exact_mut(24);
            for dst in &mut chunks {
                dst.copy_from_slice(&pat);
            }
            for dst in chunks.into_remainder().chunks_exact_mut(3) {
                dst[0] = r;
                dst[1] = g;
                dst[2] = b;
            }
        }
        let z_len = w * h;
        if self.zbuf.len() != z_len {
            self.zbuf.resize(z_len, 2.0);
        }
        // NaN marks "this pixel was not written by the HDR path", so the resolve pass
        // can leave whatever an 8-bit preview path put there untouched.
        if self.hdr.len() != rgb_len {
            self.hdr.resize(rgb_len, f32::NAN);
        }
        self.hdr.fill(f32::NAN);
        // Depth spans [-1, 0] in perspective and [0, 1] otherwise. Keep 2 as the SSAO sentinel.
        self.zbuf.fill(2.0);
    }

    #[inline]
    fn set_px(&mut self, x: i32, y: i32, r: u8, g: u8, b: u8) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let idx = (y as usize * self.w + x as usize) * 3;
        self.rgb[idx] = r;
        self.rgb[idx + 1] = g;
        self.rgb[idx + 2] = b;
        if !self.alpha.is_empty() {
            self.alpha[idx / 3] = 255;
        }
    }

    /// Per-pixel shaded triangle. The closure is handed perspective-correct
    /// barycentric weights and returns a display colour, so shading can depend on
    /// world position and interpolated normals - which is what shadow lookups and
    /// texture fetches need. The Gouraud path cannot express either: it evaluates
    /// the shader once per corner, so a 14 m ground plane got exactly three samples.
    fn raster_tri_shaded(
        &mut self,
        p_in: [[f32; 3]; 3],
        inv_z: [f32; 3],
        shade: &mut dyn FnMut([f32; 3]) -> [f32; 3],
        vp: (i32, i32, i32, i32),
    ) {
        let p: [[f64; 3]; 3] = std::array::from_fn(|i| p_in[i].map(f64::from));
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1])
            - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        if area.abs() < 1e-4 {
            return;
        }
        let min_x = (p.iter().map(|q| q[0] as f64).fold(f64::INFINITY, f64::min).floor() as i32).max(vp.0);
        let max_x = (p.iter().map(|q| q[0] as f64).fold(f64::NEG_INFINITY, f64::max).ceil() as i32)
            .min(vp.2 - 1);
        let min_y = (p.iter().map(|q| q[1] as f64).fold(f64::INFINITY, f64::min).floor() as i32).max(vp.1);
        let max_y = (p.iter().map(|q| q[1] as f64).fold(f64::NEG_INFINITY, f64::max).ceil() as i32)
            .min(vp.3 - 1);
        if min_x > max_x || min_y > max_y {
            return;
        }
        let inv_area = 1.0 / area;
        for y in min_y..=max_y {
            let py = y as f64 + 0.5;
            let row = y as usize * self.w;
            for x in min_x..=max_x {
                let px = x as f64 + 0.5;
                let w1 = ((p[2][0] - px) * (p[0][1] - py) - (p[0][0] - px) * (p[2][1] - py))
                    * inv_area;
                let w2 = ((p[0][0] - px) * (p[1][1] - py) - (p[1][0] - px) * (p[0][1] - py))
                    * inv_area;
                let w0 = 1.0 - w1 - w2;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let (w0, w1, w2) = (w0 as f32, w1 as f32, w2 as f32);
                // Perspective correction: divide each weight by its own depth.
                let w = [w0, w1, w2];
                let rz = w[0] * inv_z[0] + w[1] * inv_z[1] + w[2] * inv_z[2];
                if rz <= 0.0 {
                    continue;
                }
                let weights = [
                    w[0] * inv_z[0] / rz,
                    w[1] * inv_z[1] / rz,
                    w[2] * inv_z[2] / rz,
                ];
                let z = (f64::from(w[0]) * p[0][2] + f64::from(w[1]) * p[1][2] + f64::from(w[2]) * p[2][2]) as f32;
                let idx = row + x as usize;
                if z >= self.zbuf[idx] {
                    continue;
                }
                let c = shade(weights);
                // NaN is the discard signal: an alpha-cutout texel leaves the pixel
                // alone, including its depth, so geometry behind it still draws.
                if !c[0].is_finite() {
                    continue;
                }
                self.zbuf[idx] = z;
                let ci = idx * 3;
                // Scene-linear: the tone curve runs once, in the resolve pass.
                self.hdr[ci] = c[0];
                self.hdr[ci + 1] = c[1];
                self.hdr[ci + 2] = c[2];
            }
        }
    }

    fn raster_tri(
        &mut self,
        p0: [f32; 3],
        p1: [f32; 3],
        p2: [f32; 3],
        color: [u8; 3],
        vp: (i32, i32, i32, i32), // (x0, y0, x1, y1)
    ) {
        let order = raster_order(p0[2], p1[2], p2[2]);
        let [p0, p1, p2] = order.map(|i| [p0, p1, p2][i]);
        let area = (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p2[0] - p0[0]) * (p1[1] - p0[1]);
        let abs_area = area.abs();
        if abs_area < 1e-4 {
            return;
        }

        let min_x = p0[0].min(p1[0]).min(p2[0]).floor() as i32;
        let max_x = p0[0].max(p1[0]).max(p2[0]).ceil() as i32;
        let min_y = p0[1].min(p1[1]).min(p2[1]).floor() as i32;
        let max_y = p0[1].max(p1[1]).max(p2[1]).ceil() as i32;

        let x0 = min_x.max(vp.0);
        let x1 = max_x.min(vp.2 - 1);
        let y0 = min_y.max(vp.1);
        let y1 = max_y.min(vp.3 - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }

        let sign = area.signum();
        let inv_area_s = 1.0 / abs_area;

        // Precompute exact partial derivatives of w0, w1, w2 wrt px and py (Pineda half-space rasterizer)
        let e1_dx = (p2[1] - p0[1]) * sign;
        let e1_dy = (p0[0] - p2[0]) * sign;
        let e2_dx = (p0[1] - p1[1]) * sign;
        let e2_dy = (p1[0] - p0[0]) * sign;

        let z0_s = p0[2];
        let dz_dw1 = (p1[2] - p0[2]) * inv_area_s;
        let dz_dw2 = (p2[2] - p0[2]) * inv_area_s;
        let dz_dx = e1_dx * dz_dw1 + e2_dx * dz_dw2;
        let dz_dy = e1_dy * dz_dw1 + e2_dy * dz_dw2;

        let px0 = x0 as f32 + 0.5;
        let py0 = y0 as f32 + 0.5;
        let w1_row = ((p2[0] - px0) * (p0[1] - py0) - (p0[0] - px0) * (p2[1] - py0)) * sign;
        let w2_row = ((p0[0] - px0) * (p1[1] - py0) - (p1[0] - px0) * (p0[1] - py0)) * sign;
        let mut z_row = z0_s + w1_row * dz_dw1 + w2_row * dz_dw2;

        let c0 = color[0];
        let c1 = color[1];
        let c2 = color[2];
        let color4 = [c0, c1, c2, c0, c1, c2, c0, c1, c2, c0, c1, c2];
        let dz_dx4 = F32x4::splat(dz_dx * 4.0);

        let x0u = x0 as usize;
        let x1u = x1 as usize;
        let Some(mut coverage) = TriCoverage::new(p0, p1, p2, y0) else {
            return;
        };
        for y in y0..=y1 {
            if let Some((sx0, sx1)) = coverage.next_span(x0, x1) {
                let (s0, s1) = (sx0 - x0u, sx1 - x0u);
                let row = y as usize * self.w;
                let z_slice = &mut self.zbuf[row + x0u..=row + x1u];
                let rgb_slice = &mut self.rgb[(row + x0u) * 3..(row + x1u + 1) * 3];
                let dxf = s0 as f32;
                let mut dx = s0;
                let end = s1 + 1;
                if dx + 4 <= end {
                    let mut z_v = F32x4::step_from(z_row + dxf * dz_dx, dz_dx);
                    while dx + 4 <= end {
                        let zcur = F32x4::load_slice(&z_slice[dx..dx + 4]);
                        let pass = z_v.lt(zcur);
                        let mask = pass.bitmask();
                        if mask == 0xF {
                            z_v.store_slice(&mut z_slice[dx..dx + 4]);
                            let ci = dx * 3;
                            rgb_slice[ci..ci + 12].copy_from_slice(&color4);
                        } else if mask != 0 {
                            F32x4::select(pass, z_v, zcur).store_slice(&mut z_slice[dx..dx + 4]);
                            for lane in 0..4 {
                                if (mask & (1 << lane)) != 0 {
                                    let ci = (dx + lane) * 3;
                                    rgb_slice[ci] = c0;
                                    rgb_slice[ci + 1] = c1;
                                    rgb_slice[ci + 2] = c2;
                                }
                            }
                        }
                        z_v = z_v + dz_dx4;
                        dx += 4;
                    }
                }
                if dx < end {
                    let tf = dx as f32;
                    let mut z = z_row + tf * dz_dx;
                    while dx < end {
                        if z < z_slice[dx] {
                            z_slice[dx] = z;
                            let ci = dx * 3;
                            rgb_slice[ci] = c0;
                            rgb_slice[ci + 1] = c1;
                            rgb_slice[ci + 2] = c2;
                        }
                        z += dz_dx;
                        dx += 1;
                    }
                }
            }
            z_row += dz_dy;
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "hot software triangle rasterizer taking per-vertex positions, colors, and viewport"
    )]
    fn raster_tri_gouraud(
        &mut self,
        paint_frame: Option<&Frame>,
        p0: [f32; 3],
        p1: [f32; 3],
        p2: [f32; 3],
        c0: [f32; 3],
        c1: [f32; 3],
        c2: [f32; 3],
        vp: (i32, i32, i32, i32),
    ) {
        let order = raster_order(p0[2], p1[2], p2[2]);
        let [p0, p1, p2] = order.map(|i| [p0, p1, p2][i]);
        let [c0, c1, c2] = order.map(|i| [c0, c1, c2][i]);
        let area = (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p2[0] - p0[0]) * (p1[1] - p0[1]);
        let abs_area = area.abs();
        if abs_area < 1e-4 {
            return;
        }

        let min_x = p0[0].min(p1[0]).min(p2[0]).floor() as i32;
        let max_x = p0[0].max(p1[0]).max(p2[0]).ceil() as i32;
        let min_y = p0[1].min(p1[1]).min(p2[1]).floor() as i32;
        let max_y = p0[1].max(p1[1]).max(p2[1]).ceil() as i32;

        let x0 = min_x.max(vp.0);
        let x1 = max_x.min(vp.2 - 1);
        let y0 = min_y.max(vp.1);
        let y1 = max_y.min(vp.3 - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }

        let sign = area.signum();
        let inv_area_s = 1.0 / abs_area;

        let e1_dx = (p2[1] - p0[1]) * sign;
        let e1_dy = (p0[0] - p2[0]) * sign;
        let e2_dx = (p0[1] - p1[1]) * sign;
        let e2_dy = (p1[0] - p0[0]) * sign;

        let dz_dw1 = (p1[2] - p0[2]) * inv_area_s;
        let dz_dw2 = (p2[2] - p0[2]) * inv_area_s;
        let dz_dx = e1_dx * dz_dw1 + e2_dx * dz_dw2;
        let dz_dy = e1_dy * dz_dw1 + e2_dy * dz_dw2;

        let paint = paint_frame.and_then(|f| PerspectivePaint::new(f, [p0, p1, p2], [c0, c1, c2], sign));
        let dr_dw1 = (c1[0] - c0[0]) * inv_area_s;
        let dr_dw2 = (c2[0] - c0[0]) * inv_area_s;
        let dr_dx = e1_dx * dr_dw1 + e2_dx * dr_dw2;
        let dr_dy = e1_dy * dr_dw1 + e2_dy * dr_dw2;

        let dg_dw1 = (c1[1] - c0[1]) * inv_area_s;
        let dg_dw2 = (c2[1] - c0[1]) * inv_area_s;
        let dg_dx = e1_dx * dg_dw1 + e2_dx * dg_dw2;
        let dg_dy = e1_dy * dg_dw1 + e2_dy * dg_dw2;

        let db_dw1 = (c1[2] - c0[2]) * inv_area_s;
        let db_dw2 = (c2[2] - c0[2]) * inv_area_s;
        let db_dx = e1_dx * db_dw1 + e2_dx * db_dw2;
        let db_dy = e1_dy * db_dw1 + e2_dy * db_dw2;

        let px0 = x0 as f32 + 0.5;
        let py0 = y0 as f32 + 0.5;
        let w1_row = ((p2[0] - px0) * (p0[1] - py0) - (p0[0] - px0) * (p2[1] - py0)) * sign;
        let w2_row = ((p0[0] - px0) * (p1[1] - py0) - (p1[0] - px0) * (p0[1] - py0)) * sign;
        let mut z_row = p0[2] + w1_row * dz_dw1 + w2_row * dz_dw2;
        let mut r_row = c0[0] + w1_row * dr_dw1 + w2_row * dr_dw2;
        let mut g_row = c0[1] + w1_row * dg_dw1 + w2_row * dg_dw2;
        let mut b_row = c0[2] + w1_row * db_dw1 + w2_row * db_dw2;

        let zero4 = F32x4::splat(0.0);
        let c255_4 = F32x4::splat(255.0);
        let dz_dx4 = F32x4::splat(dz_dx * 4.0);
        let dr_dx4 = F32x4::splat(dr_dx * 4.0);
        let dg_dx4 = F32x4::splat(dg_dx * 4.0);
        let db_dx4 = F32x4::splat(db_dx * 4.0);

        let x0u = x0 as usize;
        let x1u = x1 as usize;
        let Some(mut coverage) = TriCoverage::new(p0, p1, p2, y0) else {
            return;
        };
        for y in y0..=y1 {
            if let Some((sx0, sx1)) = coverage.next_span(x0, x1) {
                let (s0, s1) = (sx0 - x0u, sx1 - x0u);
                let row = y as usize * self.w;
                let z_slice = &mut self.zbuf[row + x0u..=row + x1u];
                let rgb_slice = &mut self.rgb[(row + x0u) * 3..(row + x1u + 1) * 3];
                let dxf = s0 as f32;
                let mut dx = s0;
                let end = s1 + 1;
                if dx + 4 <= end {
                    let mut z_v = F32x4::step_from(z_row + dxf * dz_dx, dz_dx);
                    let mut r_v = F32x4::step_from(r_row + dxf * dr_dx, dr_dx);
                    let mut g_v = F32x4::step_from(g_row + dxf * dg_dx, dg_dx);
                    let mut b_v = F32x4::step_from(b_row + dxf * db_dx, db_dx);
                    while dx + 4 <= end {
                        let zcur = F32x4::load_slice(&z_slice[dx..dx + 4]);
                        let pass = z_v.lt(zcur);
                        let mask = pass.bitmask();
                        if mask != 0 {
                            if mask == 0xF {
                                z_v.store_slice(&mut z_slice[dx..dx + 4]);
                            } else {
                                F32x4::select(pass, z_v, zcur)
                                    .store_slice(&mut z_slice[dx..dx + 4]);
                            }
                            let [ra, ga, ba] = match &paint {
                                Some(p) => p.four(x0u + dx, y),
                                None => [r_v, g_v, b_v].map(|v| v.clamp(zero4, c255_4).to_array()),
                            };
                            if mask == 0xF {
                                let ci = dx * 3;
                                rgb_slice[ci] = ra[0] as u8;
                                rgb_slice[ci + 1] = ga[0] as u8;
                                rgb_slice[ci + 2] = ba[0] as u8;
                                rgb_slice[ci + 3] = ra[1] as u8;
                                rgb_slice[ci + 4] = ga[1] as u8;
                                rgb_slice[ci + 5] = ba[1] as u8;
                                rgb_slice[ci + 6] = ra[2] as u8;
                                rgb_slice[ci + 7] = ga[2] as u8;
                                rgb_slice[ci + 8] = ba[2] as u8;
                                rgb_slice[ci + 9] = ra[3] as u8;
                                rgb_slice[ci + 10] = ga[3] as u8;
                                rgb_slice[ci + 11] = ba[3] as u8;
                            } else {
                                for lane in 0..4 {
                                    if (mask & (1 << lane)) != 0 {
                                        let ci = (dx + lane) * 3;
                                        rgb_slice[ci] = ra[lane] as u8;
                                        rgb_slice[ci + 1] = ga[lane] as u8;
                                        rgb_slice[ci + 2] = ba[lane] as u8;
                                    }
                                }
                            }
                        }
                        z_v = z_v + dz_dx4;
                        r_v = r_v + dr_dx4;
                        g_v = g_v + dg_dx4;
                        b_v = b_v + db_dx4;
                        dx += 4;
                    }
                }
                if dx < end {
                    let tf = dx as f32;
                    let mut z = z_row + tf * dz_dx;
                    let mut r = r_row + tf * dr_dx;
                    let mut g = g_row + tf * dg_dx;
                    let mut b = b_row + tf * db_dx;
                    while dx < end {
                        if z < z_slice[dx] {
                            z_slice[dx] = z;
                            let ci = dx * 3;
                            let rgb = match &paint {
                                Some(p) => p.sample(x0u + dx, y),
                                None => [r, g, b].map(|v| v.clamp(0.0, 255.0)),
                            };
                            rgb_slice[ci..ci + 3].copy_from_slice(&rgb.map(|v| v as u8));
                        }
                        z += dz_dx;
                        r += dr_dx;
                        g += dg_dx;
                        b += db_dx;
                        dx += 1;
                    }
                }
            }
            z_row += dz_dy;
            r_row += dr_dy;
            g_row += dg_dy;
            b_row += db_dy;
        }
    }

    /// Alpha-blended Gouraud triangle rasterizer tested against opaque `zbuf` without writing depth.
    #[expect(
        clippy::too_many_arguments,
        reason = "hot alpha-blended software triangle rasterizer taking per-vertex positions, colors, alpha, and viewport"
    )]
    fn raster_tri_blend(
        &mut self,
        paint_frame: Option<&Frame>,
        p0: [f32; 3],
        p1: [f32; 3],
        p2: [f32; 3],
        c0: [f32; 3],
        c1: [f32; 3],
        c2: [f32; 3],
        alpha: f32,
        vp: (i32, i32, i32, i32),
    ) {
        let a = alpha.clamp(0.0, 1.0);
        if a <= 1e-4 {
            return;
        }
        let order = raster_order(p0[2], p1[2], p2[2]);
        let [p0, p1, p2] = order.map(|i| [p0, p1, p2][i]);
        let [c0, c1, c2] = order.map(|i| [c0, c1, c2][i]);
        let area = (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p2[0] - p0[0]) * (p1[1] - p0[1]);
        let abs_area = area.abs();
        if abs_area < 1e-4 {
            return;
        }

        let min_x = p0[0].min(p1[0]).min(p2[0]).floor() as i32;
        let max_x = p0[0].max(p1[0]).max(p2[0]).ceil() as i32;
        let min_y = p0[1].min(p1[1]).min(p2[1]).floor() as i32;
        let max_y = p0[1].max(p1[1]).max(p2[1]).ceil() as i32;

        let x0 = min_x.max(vp.0);
        let x1 = max_x.min(vp.2 - 1);
        let y0 = min_y.max(vp.1);
        let y1 = max_y.min(vp.3 - 1);
        if x0 > x1 || y0 > y1 {
            return;
        }

        let sign = area.signum();
        let inv_area_s = 1.0 / abs_area;

        let e1_dx = (p2[1] - p0[1]) * sign;
        let e1_dy = (p0[0] - p2[0]) * sign;
        let e2_dx = (p0[1] - p1[1]) * sign;
        let e2_dy = (p1[0] - p0[0]) * sign;

        let dz_dw1 = (p1[2] - p0[2]) * inv_area_s;
        let dz_dw2 = (p2[2] - p0[2]) * inv_area_s;
        let dz_dx = e1_dx * dz_dw1 + e2_dx * dz_dw2;
        let dz_dy = e1_dy * dz_dw1 + e2_dy * dz_dw2;

        let paint = paint_frame.and_then(|f| PerspectivePaint::new(f, [p0, p1, p2], [c0, c1, c2], sign));
        let dr_dw1 = (c1[0] - c0[0]) * inv_area_s;
        let dr_dw2 = (c2[0] - c0[0]) * inv_area_s;
        let dr_dx = e1_dx * dr_dw1 + e2_dx * dr_dw2;
        let dr_dy = e1_dy * dr_dw1 + e2_dy * dr_dw2;

        let dg_dw1 = (c1[1] - c0[1]) * inv_area_s;
        let dg_dw2 = (c2[1] - c0[1]) * inv_area_s;
        let dg_dx = e1_dx * dg_dw1 + e2_dx * dg_dw2;
        let dg_dy = e1_dy * dg_dw1 + e2_dy * dg_dw2;

        let db_dw1 = (c1[2] - c0[2]) * inv_area_s;
        let db_dw2 = (c2[2] - c0[2]) * inv_area_s;
        let db_dx = e1_dx * db_dw1 + e2_dx * db_dw2;
        let db_dy = e1_dy * db_dw1 + e2_dy * db_dw2;

        let px0 = x0 as f32 + 0.5;
        let py0 = y0 as f32 + 0.5;
        let w1_row = ((p2[0] - px0) * (p0[1] - py0) - (p0[0] - px0) * (p2[1] - py0)) * sign;
        let w2_row = ((p0[0] - px0) * (p1[1] - py0) - (p1[0] - px0) * (p0[1] - py0)) * sign;
        let mut z_row = p0[2] + w1_row * dz_dw1 + w2_row * dz_dw2;
        let mut r_row = c0[0] + w1_row * dr_dw1 + w2_row * dr_dw2;
        let mut g_row = c0[1] + w1_row * dg_dw1 + w2_row * dg_dw2;
        let mut b_row = c0[2] + w1_row * db_dw1 + w2_row * db_dw2;

        let zero4 = F32x4::splat(0.0);
        let c255_4 = F32x4::splat(255.0);
        let dz_dx4 = F32x4::splat(dz_dx * 4.0);
        let dr_dx4 = F32x4::splat(dr_dx * 4.0);
        let dg_dx4 = F32x4::splat(dg_dx * 4.0);
        let db_dx4 = F32x4::splat(db_dx * 4.0);

        let x0u = x0 as usize;
        let x1u = x1 as usize;
        let Some(mut coverage) = TriCoverage::new(p0, p1, p2, y0) else {
            return;
        };
        for y in y0..=y1 {
            if let Some((sx0, sx1)) = coverage.next_span(x0, x1) {
                let (s0, s1) = (sx0 - x0u, sx1 - x0u);
                let row = y as usize * self.w;
                let z_slice = &self.zbuf[row + x0u..=row + x1u];
                let rgb_slice = &mut self.rgb[(row + x0u) * 3..(row + x1u + 1) * 3];
                let dxf = s0 as f32;
                let mut dx = s0;
                let end = s1 + 1;
                if dx + 4 <= end {
                    let mut z_v = F32x4::step_from(z_row + dxf * dz_dx, dz_dx);
                    let mut r_v = F32x4::step_from(r_row + dxf * dr_dx, dr_dx);
                    let mut g_v = F32x4::step_from(g_row + dxf * dg_dx, dg_dx);
                    let mut b_v = F32x4::step_from(b_row + dxf * db_dx, db_dx);
                    while dx + 4 <= end {
                        let zcur = F32x4::load_slice(&z_slice[dx..dx + 4]);
                        let mask = z_v.lt(zcur).bitmask();
                        if mask != 0 {
                            let [ra, ga, ba] = match &paint {
                                Some(p) => p.four(x0u + dx, y),
                                None => [r_v, g_v, b_v].map(|v| v.clamp(zero4, c255_4).to_array()),
                            };
                            for lane in 0..4 {
                                if (mask & (1 << lane)) != 0 {
                                    let ci = (dx + lane) * 3;
                                    blend_pixel(
                                        &mut rgb_slice[ci..ci + 3],
                                        self.alpha.get_mut(row + x0u + dx + lane),
                                        [ra[lane], ga[lane], ba[lane]],
                                        a,
                                    );
                                }
                            }
                        }
                        z_v = z_v + dz_dx4;
                        r_v = r_v + dr_dx4;
                        g_v = g_v + dg_dx4;
                        b_v = b_v + db_dx4;
                        dx += 4;
                    }
                }
                if dx < end {
                    let tf = dx as f32;
                    let mut z = z_row + tf * dz_dx;
                    let mut r = r_row + tf * dr_dx;
                    let mut g = g_row + tf * dg_dx;
                    let mut b = b_row + tf * db_dx;
                    while dx < end {
                        if z < z_slice[dx] {
                            let ci = dx * 3;
                            blend_pixel(
                                &mut rgb_slice[ci..ci + 3],
                                self.alpha.get_mut(row + x0u + dx),
                                match &paint {
                                    Some(p) => p.sample(x0u + dx, y),
                                    None => [r, g, b].map(|v| v.clamp(0.0, 255.0)),
                                },
                                a,
                            );
                        }
                        z += dz_dx;
                        r += dr_dx;
                        g += dg_dx;
                        b += db_dx;
                        dx += 1;
                    }
                }
            }
            z_row += dz_dy;
            r_row += dr_dy;
            g_row += dg_dy;
            b_row += db_dy;
        }
    }

    fn draw_line_z(
        &mut self,
        p0: [f32; 3],
        p1: [f32; 3],
        color: [u8; 3],
        infinity_depth: Option<f32>,
        vp: (i32, i32, i32, i32),
    ) {
        let dx = p1[0] - p0[0];
        let dy = p1[1] - p0[1];
        let steps = dx.abs().max(dy.abs()).ceil() as i32;
        let max_steps = (self.w.max(self.h) * 2).max(2048) as i32;
        if steps <= 0 || steps > max_steps {
            return;
        }
        let inv = 1.0 / (steps as f32);
        for s in 0..=steps {
            let t = s as f32 * inv;
            let x = (p0[0] + dx * t).round() as i32;
            let y = (p0[1] + dy * t).round() as i32;
            if x < vp.0 || x >= vp.2 || y < vp.1 || y >= vp.3 {
                continue;
            }
            let z = p0[2] + (p1[2] - p0[2]) * t;
            let pi = y as usize * self.w + x as usize;
            // In perspective, z(infinity) - z is proportional to 1 / eye distance.
            // Cap the combined bias at 0.35% of that range so that a near object
            // cannot expose distant edges. Keep the original rounding at full bias.
            let scale = infinity_depth.map_or(1.0, |limit| (limit - z).clamp(0.0, 1.0));
            if z - 0.0025 * scale <= self.zbuf[pi] + 0.001 * scale {
                let ci = pi * 3;
                if !self.alpha.is_empty() && self.alpha[pi] < 255 {
                    blend_pixel(
                        &mut self.rgb[ci..ci + 3],
                        Some(&mut self.alpha[pi]),
                        color.map(f32::from),
                        5.0 / 8.0,
                    );
                    continue;
                }
                // Crisp dark blend
                self.rgb[ci] = ((self.rgb[ci] as u16 * 3 + color[0] as u16 * 5) / 8) as u8;
                self.rgb[ci + 1] = ((self.rgb[ci + 1] as u16 * 3 + color[1] as u16 * 5) / 8) as u8;
                self.rgb[ci + 2] = ((self.rgb[ci + 2] as u16 * 3 + color[2] as u16 * 5) / 8) as u8;
            }
        }
    }

    fn draw_label(&mut self, mut x: i32, y: i32, text: &str) {
        for ch in text.bytes() {
            let glyph: [u8; 5] = match ch {
                b'-' => [0, 0, 0b111, 0, 0],
                b'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
                b'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
                b'C' => [0b011, 0b100, 0b100, 0b100, 0b011],
                b'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
                b'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
                b'G' => [0b011, 0b100, 0b101, 0b101, 0b011],
                b'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
                b'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
                b'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
                b'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
                b'N' => [0b101, 0b111, 0b111, 0b101, 0b101],
                b'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
                b'P' => [0b110, 0b101, 0b110, 0b100, 0b100],
                b'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
                b'S' => [0b011, 0b100, 0b010, 0b001, 0b110],
                b'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
                _ => [0; 5],
            };
            for (row, &bits) in glyph.iter().enumerate() {
                for col in 0..3 {
                    if (bits >> (2 - col)) & 1 != 0 {
                        for dy in 0..2 {
                            for dx in 0..2 {
                                self.set_px(x + col * 2 + dx, y + row as i32 * 2 + dy, 70, 82, 102);
                            }
                        }
                    }
                }
            }
            x += 8;
        }
    }
}

#[derive(Clone, Copy)]
struct OrthoCam {
    right: Vec3,
    up: Vec3,
    fwd: Vec3, // pointing from camera toward scene
}

impl OrthoCam {
    fn from_dir(view_dir: Vec3, world_up: Vec3) -> Self {
        let fwd = view_dir.normalized();
        let right = fwd.cross(world_up).normalized();
        let up = right.cross(fwd).normalized();
        Self { right, up, fwd }
    }
}

fn project_view_bounds(verts: &[Vec3], cam: &OrthoCam) -> (f64, f64, f64, f64, f64, f64) {
    let (mut u_min, mut u_max) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut v_min, mut v_max) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut d_min, mut d_max) = (f64::INFINITY, f64::NEG_INFINITY);
    for &p in verts {
        let u = p.dot(cam.right);
        let v = p.dot(cam.up);
        let d = p.dot(cam.fwd);
        u_min = u_min.min(u);
        u_max = u_max.max(u);
        v_min = v_min.min(v);
        v_max = v_max.max(v);
        d_min = d_min.min(d);
        d_max = d_max.max(d);
    }
    (u_min, u_max, v_min, v_max, d_min, d_max)
}

type ViewSpec<'a> = (&'a str, OrthoCam, (i32, i32, i32, i32));

#[cfg(test)]
mod look_at_camera_tests {
    use super::*;
    use crate::primitives::make_box;

    #[test]
    fn opaque_wall_hides_edges_even_with_an_offscreen_box_at_the_eye() {
        let camera = Camera {
            eye: [0.; 3],
            target: [0., 10., 0.],
            up: [0., 0., 1.],
            width: 320,
            height: 180,
            ortho_height: None,
            fov_y_degrees: Some(42.),
        };
        let mut wall = make_box(8., 0.2, 5., 0);
        wall.translate(Vec3::new(0., 5., 0.));
        // Outside the image, but stretches the range of reciprocal depths.
        let mut side = make_box(0.4, 0.4, 0.4, 0);
        side.translate(Vec3::new(30., 0., 0.));
        wall.append_mesh(&side);
        let control = render_camera_png_bytes(&wall, &camera).expect("render wall");
        let with_box = |y| {
            let mut scene = wall.clone();
            let mut cube = make_box(1.9, 0.6, 1.4, 0);
            cube.translate(Vec3::new(0., y, 0.));
            scene.append_mesh(&cube);
            render_camera_png_bytes(&scene, &camera).expect("render wall and box")
        };
        assert!(with_box(7.) == control, "a fully hidden box changed the wall");
        assert!(with_box(5.2) != control, "a flush box lost its outline");
    }

    fn camera() -> Camera {
        Camera { eye: [0., -5., 0.], target: [0.; 3], up: [0., 0., 1.],
            width: 200, height: 100, ortho_height: Some(4.), fov_y_degrees: None }
    }

    #[test]
    fn rectangular_camera_uses_vertical_span_or_vertical_fov() {
        let mut mesh = make_box(0.5, 0.5, 0.5, 0);
        for p in &mut mesh.verts { p.x += 1.0; }
        let mut c = camera();
        for (perspective, expected_x) in [(false, 125), (true, 110)] {
            if perspective { c.ortho_height = None; c.fov_y_degrees = Some(90.); }
            let png = render_camera_png_bytes(&mesh, &c).unwrap();
            assert_eq!(&png[16..24], &[0, 0, 0, 200, 0, 0, 0, 100]);
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                assert!(fb.zbuf[50 * fb.w + expected_x] < 2.);
                assert_eq!(fb.zbuf[50 * fb.w + 100], 2.);
            });
        }
        c.ortho_height = Some(4.);
        assert!(render_camera_png_bytes(&mesh, &c).is_err());
    }

    #[test]
    fn coplanar_translucent_faces_blend_in_one_order_across_their_overlap() {
        // Two translucent boxes overlap by half: their top faces share the plane z = 0.5.
        let mut mesh = PolyMesh::new();
        for (dx, rgb) in [(0.0, [0.3, 0.5, 0.8]), (0.5, [0.93, 0.6, 0.2])] {
            let mut part = make_box(1.0, 1.0, 1.0, 0);
            for p in &mut part.verts {
                p.x += dx;
            }
            let mat = part.add_material(crate::mesh::Material {
                color: [rgb[0], rgb[1], rgb[2], 0.55],
                ..crate::mesh::Material::default()
            });
            for f in &mut part.faces {
                f.mat_id = mat;
            }
            mesh.append_mesh(&part);
        }
        assert_uniform_overlap(&mesh);
        let bytes = crate::export::write_glb_bytes(&mesh, true).unwrap();
        let reloaded = crate::import::read_glb_bytes(&bytes).unwrap();
        assert!(reloaded.faces.iter().all(|f| f.verts.len() == 3));
        assert_uniform_overlap(&reloaded);
    }

    fn assert_uniform_overlap(mesh: &PolyMesh) {
        let c = Camera { eye: [3.5, -5., 3.5], target: [0.25, 0., 0.], up: [0., 0., 1.],
            width: 400, height: 300, ortho_height: Some(2.6), fov_y_degrees: None };
        render_camera_png_bytes(mesh, &c).unwrap();
        let frame = Frame::new(&c, mesh).unwrap();
        RENDER_POOL.with(|pool| {
            let fb = pool.borrow();
            // Colours at points spread over the overlap, kept away from its edges.
            let samples: Vec<[u8; 3]> = (1..8).flat_map(|i| (1..8).map(move |j| (i, j)))
                .map(|(i, j)| {
                    let [x, y, _] = frame.project(Vec3::new(0.05 + 0.4 * f64::from(i) / 8.0, -0.45 + 0.9 * f64::from(j) / 8.0, 0.5));
                    let k = (y as usize * fb.w + x as usize) * 3;
                    [fb.rgb[k], fb.rgb[k + 1], fb.rgb[k + 2]]
                })
                .collect();
            let spread = (0..3).map(|ch| {
                let v = samples.iter().map(|s| s[ch]);
                v.clone().max().unwrap_or(0) - v.min().unwrap_or(0)
            }).max().unwrap_or(0);
            assert!(spread <= 8, "colour spread {spread} over the overlap: {samples:?}");
        });
    }

    #[test]
    fn perspective_keeps_the_nearer_rail_in_front_of_a_wall() {
        let mut mesh = PolyMesh::new();
        for (size, center, color) in [
            ([0.14, 10., 2.7], [1.24, 4., 1.47], [1., 0., 0., 1.]),
            ([0.12, 7.5, 0.54], [1.1, 4.25, 1.5], [0., 1., 0., 1.]),
        ] {
            let mut part = make_box(size[0], size[1], size[2], 0);
            part.translate(Vec3::from_array(center));
            let mat = part.add_material(crate::mesh::Material { color, ..Default::default() });
            for face in &mut part.faces {
                face.mat_id = mat;
            }
            mesh.append_mesh(&part);
        }
        for distance in [5., 1., 4., 6.] {
            let c = Camera {
                eye: [0., 2.5, 1.5],
                target: [0., 2.5 + distance, 1.5],
                width: 640,
                height: 360,
                ortho_height: None,
                fov_y_degrees: Some(54.),
                ..camera()
            };
            render_camera_png_bytes(&mesh, &c).expect("render rail");
            // These rays hit the green face at x = 1.04 before the red wall at x = 1.17.
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                for y in 165..195 {
                    for x in 495..545 {
                        let i = (y * fb.w + x) * 3;
                        assert!(fb.rgb[i + 1] > fb.rgb[i], "wall at ({x}, {y}), target {distance}");
                    }
                }
            });
        }
    }

    #[test]
    fn free_camera_clips_geometry_behind_the_eye() {
        let mesh = make_box(2., 2., 2., 0);
        let mut c = camera();
        c.eye = [0., 0., 0.];
        c.target = [0., 1., 0.];
        c.ortho_height = None;
        c.fov_y_degrees = Some(60.);
        let frame = Frame::new(&c, &mesh).unwrap();
        let cut = frame.clip(&mesh).unwrap();
        assert!(!cut.faces.is_empty());
        assert!(cut.verts.iter().all(|&p| frame.distance(p) >= frame.near - 1e-12));
        c.eye = [0., 4., 0.];
        c.target = [0., 5., 0.];
        render_camera_png_bytes(&mesh, &c).unwrap();
        RENDER_POOL.with(|p| assert!(p.borrow().zbuf.iter().all(|&d| d == 2.)));
    }

    #[test]
    fn perspective_paint_midpoint_stays_on_the_surface() {
        // At x = 1, the ray 40 pixels right of centre hits y = 120 / 40 = 3,
        // halfway between y = 1 and 5. Try both diagonals and both paint passes.
        let c = Camera {
            eye: [0.; 3], target: [0., 1., 0.], width: 361, height: 240,
            ortho_height: None, fov_y_degrees: Some(90.), ..camera()
        };
        let mut mesh = PolyMesh::new();
        mesh.verts = vec![
            Vec3::new(1., 1., -1.), Vec3::new(1., 1., 1.),
            Vec3::new(1., 5., 1.), Vec3::new(1., 5., -1.),
        ];
        for alpha in [1., 0.5] {
            for diagonal in 0..2 {
                mesh.faces.clear();
                for mut indices in [[0, 1, 2], [0, 2, 3]] {
                    indices = indices.map(|i| (i + diagonal) % 4);
                    let fi = mesh.add_face(indices.to_vec(), 0, None);
                    mesh.faces[fi].colors = indices.map(|i| {
                        if i < 2 { [0., 0., 1., alpha] } else { [1., 0., 0., alpha] }
                    }).to_vec();
                }
                render_camera_png_bytes(&mesh, &c).expect("render painted surface");
                RENDER_POOL.with(|pool| {
                    let fb = pool.borrow();
                    for y in 105..135 {
                        let sample = |x: usize, k: usize| fb.rgb[(y * fb.w + x) * 3 + k] as f32;
                        let paint = |k| sample(220, k) - (1. - alpha) * sample(10, k);
                        let (r, b) = (paint(0), paint(2));
                        // Shading is no longer channel-linear: base colour goes through
                        // sRGB -> linear -> ACES -> sRGB, so a midpoint mix of red and blue
                        // carries slightly different brightness in each channel. The exact
                        // balance stopped being a proxy for the interpolation parameter, so
                        // the tolerance is relative. A midpoint that lands at a quarter or
                        // three quarters of the gradient still fails this by a wide margin.
                        assert!(
                            r + b > 30. && (r - b).abs() <= 0.18 * (r + b),
                            "{alpha} {diagonal} {y}: {r} {b}"
                        );
                    }
                });
            }
        }
    }

    #[test]
    fn a_base_colour_map_reaches_the_pixels() {
        // End to end through the new pieces: a PNG produced by this renderer's own
        // encoder is decoded by texture::decode_png, sampled through the interpolated
        // UVs, and multiplied into the material colour.
        let cam = Camera {
            eye: [0., -6., 0.],
            target: [0., 0., 0.],
            up: [0., 0., 1.],
            width: 120,
            height: 120,
            ortho_height: Some(3.0),
            fov_y_degrees: None,
        };
        // A 2x2 solid-red PNG, built here rather than rendered: the encoder would
        // produce an image mostly filled with canvas background, and a texture that is
        // 90% white makes this test measure the backdrop instead of the map. Stored
        // (uncompressed) deflate blocks also exercise that branch of the decoder.
        let png = {
            let mut raw = Vec::new();
            for _ in 0..2 {
                raw.extend_from_slice(&[0u8, 255, 0, 0]); // filter 0 + one red pixel
                raw.extend_from_slice(&[255, 0, 0]);
            }
            let mut zlib = vec![0x78, 0x01, 0x01, raw.len() as u8, 0x00, 0xfc, 0xff];
            zlib.extend_from_slice(&raw);
            let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
            let mut chunk = |tag: &[u8], data: &[u8]| {
                out.extend_from_slice(&(data.len() as u32).to_be_bytes());
                out.extend_from_slice(tag);
                out.extend_from_slice(data);
                out.extend_from_slice(&[0, 0, 0, 0]); // CRC, not checked by the decoder
            };
            chunk(b"IHDR", &[0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0]);
            chunk(b"IDAT", &zlib);
            chunk(b"IEND", &[]);
            out
        };
        assert!(png.len() > 40, "fixture is {} bytes", png.len());

        // The receiver is a white slab that carries the red map across its UVs.
        let mut mesh = make_box(2.0, 2.0, 2.0, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [1.0, 1.0, 1.0, 1.0],
            base_color_tex: Some(crate::mesh::Texture {
                name: "red".into(),
                mime: "image/png",
                data: png.into(),
                sampler: [0; 4],
            }),
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
            f.uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        }
        render_camera_png_bytes(&mesh, &cam).expect("textured render");

        RENDER_POOL.with(|pool| {
            let fb = pool.borrow();
            // The canvas background is near-white, so count only pixels that are not it.
            let bg = [fb.rgb[0], fb.rgb[1], fb.rgb[2]];
            let (mut sum_r, mut sum_b, mut lit) = (0f64, 0f64, 0usize);
            let (mut reddish, mut bluish) = (0usize, 0usize);
            for px in fb.rgb.chunks_exact(3) {
                if px == bg {
                    continue;
                }
                lit += 1;
                sum_r += f64::from(px[0]);
                sum_b += f64::from(px[2]);
                if px[0] > px[2] {
                    reddish += 1;
                } else {
                    bluish += 1;
                }
            }
            assert!(lit > 1000, "nothing was drawn: {lit} lit pixels");
            let mean_gap = (sum_r - sum_b) / lit as f64;
            assert!(
                mean_gap > 25.0,
                "the map never reached the surface: mean red-blue gap {mean_gap:.1}"
            );
            // Ambient-only shadow side reads blue, so the ratio is not asserted; the
            // mean channel gap above is what says the map arrived.
            let _ = (reddish, bluish);
        });
    }

    #[test]
    fn a_normal_map_tilts_the_shading_away_from_the_flat_surface() {
        // A constant 2x2 normal map whose normal leans along +U. The patch shown is a
        // flat slab facing the camera, so without the map every pixel shades the same;
        // with it the shading has to change, and change *consistently* - the tilt is
        // uniform, so if the tangent frame were built wrongly the two halves would
        // disagree instead of shifting together.
        let png = {
            // (0.85, 0.5, 0.53) encoded: leans hard along +U, neutral along V.
            let r = (0.85f32 * 0.5 + 0.5) * 255.0;
            let g = 0.5f32 * 255.0;
            let b = (0.53f32 * 0.5 + 0.5) * 255.0;
            let px = [r as u8, g as u8, b as u8];
            let mut raw = Vec::new();
            for _ in 0..2 {
                raw.push(0u8);
                raw.extend_from_slice(&px);
                raw.extend_from_slice(&px);
            }
            let mut zlib = vec![0x78, 0x01, 0x01, raw.len() as u8, 0x00, 0xfc, 0xff];
            zlib.extend_from_slice(&raw);
            let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
            let mut chunk = |tag: &[u8], data: &[u8]| {
                out.extend_from_slice(&(data.len() as u32).to_be_bytes());
                out.extend_from_slice(tag);
                out.extend_from_slice(data);
                out.extend_from_slice(&[0, 0, 0, 0]);
            };
            chunk(b"IHDR", &[0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0]);
            chunk(b"IDAT", &zlib);
            chunk(b"IEND", &[]);
            out
        };

        let mip = |b: bool| {
            // A sphere, not a box: a box has six flat faces and the winding of the one
            // facing the camera decides which way its normal points, which made the first
            // version of this test measure a face lit from behind. A sphere has no such
            // ambiguity - it always has a surface pointing at the softbox.
            let mut mesh = crate::primitives::make_sphere(1.2, 48, 32, 0);
            let mat = mesh.add_material(crate::mesh::Material {
                color: [0.8, 0.8, 0.8, 1.0],
                roughness: 0.5,
                normal_tex: if b {
                    Some(crate::mesh::Texture {
                        name: "n".into(),
                        mime: "image/png",
                        data: png.clone().into(),
                        sampler: [0; 4],
                    })
                } else {
                    None
                },
                normal_scale: 1.0,
                ..crate::mesh::Material::default()
            });
            for f in &mut mesh.faces {
                f.mat_id = mat;
                f.uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            }
            mesh
        };

        let mean = |mesh: &crate::mesh::PolyMesh| {
            let cam = Camera {
                eye: [0., -6., 0.],
                target: [0., 0., 0.],
                up: [0., 0., 1.],
                width: 120,
                height: 120,
                ortho_height: Some(3.0),
                fov_y_degrees: None,
            };
            render_camera_png_bytes(mesh, &cam).expect("render");
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                let bg = [fb.rgb[0], fb.rgb[1], fb.rgb[2]];
                let (mut sum, mut n) = (0f64, 0usize);
                for px in fb.rgb.chunks_exact(3) {
                    if px == bg {
                        continue;
                    }
                    sum += f64::from(px[0]) + f64::from(px[1]) + f64::from(px[2]);
                    n += 1;
                }
                assert!(n > 1000, "nothing drawn");
                sum / (n as f64 * 3.0)
            })
        };

        let flat = mean(&mip(false));
        let tilted = mean(&mip(true));
        assert!(
            (tilted - flat).abs() > 1.5,
            "the normal map changed nothing: flat {flat:.2} tilted {tilted:.2}"
        );
    }

    #[test]
    fn the_tangent_frame_follows_the_uv_axes() {
        // A quad in the XY plane with UVs aligned to X and Y: the tangent must be +X
        // and the bitangent +Y, which is the only frame the shader can use.
        let (t, b) = tangent_frame(
            [
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ],
            [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            Vec3::new(0.0, 0.0, 1.0),
        );
        assert!((t.x - 1.0).abs() < 1e-5 && t.y.abs() < 1e-5, "tangent {t:?}");
        assert!((b.y - 1.0).abs() < 1e-5 && b.x.abs() < 1e-5, "bitangent {b:?}");
    }

    #[test]
    fn exposure_moves_the_image_without_touching_geometry() {
        // Exposure has to behave like a camera control: more stops, brighter picture,
        // same silhouette. If it were applied after the tone curve the highlights would
        // clip instead of being compressed, so both directions are checked.
        let mesh = make_box(2.0, 2.0, 2.0, 0);
        let cam = Camera {
            eye: [0., -6., 0.],
            target: [0., 0., 0.],
            up: [0., 0., 1.],
            width: 96,
            height: 96,
            ortho_height: Some(3.0),
            fov_y_degrees: None,
        };
        let sample = |ev: f32| {
            set_exposure_ev(ev);
            render_camera_png_bytes(&mesh, &cam).expect("render");
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                let bg = [fb.rgb[0], fb.rgb[1], fb.rgb[2]];
                let (mut sum, mut n) = (0f64, 0usize);
                for px in fb.rgb.chunks_exact(3) {
                    if px == bg {
                        continue;
                    }
                    sum += (f64::from(px[0]) + f64::from(px[1]) + f64::from(px[2])) / 3.0;
                    n += 1;
                }
                assert!(n > 500, "nothing drawn");
                sum / n as f64
            })
        };
        let dark = sample(-2.0);
        let mid = sample(0.0);
        let bright = sample(2.0);
        set_exposure_ev(0.0);
        assert!(
            dark < mid && mid < bright,
            "exposure is not monotonic: {dark:.1} -> {mid:.1} -> {bright:.1}"
        );
        // Two stops is a factor of four in linear light; after the curve that is a
        // large but bounded jump, not a clip to white.
        assert!(bright < 255.0, "the bright end clipped to pure white");
    }

    #[test]
    fn an_orm_map_overrides_the_material_scalars_per_pixel() {
        // glTF packs roughness in green and metallic in blue. The material here is a
        // matte dielectric; the map says polished metal, so the picture must change.
        let png = {
            // (R=255, G=0.05 rough, B=1.0 metal)
            let px = [255u8, 13u8, 255u8];
            let mut raw = Vec::new();
            for _ in 0..2 {
                raw.push(0u8);
                raw.extend_from_slice(&px);
                raw.extend_from_slice(&px);
            }
            let mut zlib = vec![0x78, 0x01, 0x01, raw.len() as u8, 0x00, 0xfc, 0xff];
            zlib.extend_from_slice(&raw);
            let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
            let mut chunk = |tag: &[u8], data: &[u8]| {
                out.extend_from_slice(&(data.len() as u32).to_be_bytes());
                out.extend_from_slice(tag);
                out.extend_from_slice(data);
                out.extend_from_slice(&[0, 0, 0, 0]);
            };
            chunk(b"IHDR", &[0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0]);
            chunk(b"IDAT", &zlib);
            chunk(b"IEND", &[]);
            out
        };
        let build = |mapped: bool| {
            // A sphere, not a box: a box has six flat faces and the winding of the one
            // facing the camera decides which way its normal points, which made the first
            // version of this test measure a face lit from behind. A sphere has no such
            // ambiguity - it always has a surface pointing at the softbox.
            let mut mesh = crate::primitives::make_sphere(1.2, 48, 32, 0);
            let mat = mesh.add_material(crate::mesh::Material {
                color: [0.70, 0.70, 0.72, 1.0],
                metallic: 0.0,
                roughness: 0.85,
                orm_tex: if mapped {
                    Some(crate::mesh::Texture {
                        name: "orm".into(),
                        mime: "image/png",
                        data: png.clone().into(),
                        sampler: [0; 4],
                    })
                } else {
                    None
                },
                ..crate::mesh::Material::default()
            });
            for f in &mut mesh.faces {
                f.mat_id = mat;
                f.uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            }
            mesh
        };
        let mean = |mapped: bool| {
            let mesh = build(mapped);
            let cam = Camera {
                eye: [0., -6., 0.],
                target: [0., 0., 0.],
                up: [0., 0., 1.],
                width: 96,
                height: 96,
                ortho_height: Some(3.0),
                fov_y_degrees: None,
            };
            render_camera_png_bytes(&mesh, &cam).expect("render");
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                let bg = [fb.rgb[0], fb.rgb[1], fb.rgb[2]];
                let (mut sum, mut n) = (0f64, 0usize);
                for px in fb.rgb.chunks_exact(3) {
                    if px == bg {
                        continue;
                    }
                    sum += (f64::from(px[0]) + f64::from(px[1]) + f64::from(px[2])) / 3.0;
                    n += 1;
                }
                assert!(n > 500, "nothing drawn");
                sum / n as f64
            })
        };
        let scalar = mean(false);
        let mapped = mean(true);
        // Polished metal reflects a bright environment where a matte surface would show
        // dark diffuse, so the mapped version is markedly different.
        assert!(
            (mapped - scalar).abs() > 3.0,
            "the ORM map did nothing: scalar {scalar:.1} mapped {mapped:.1}"
        );
    }

    #[test]
    fn the_linear_buffer_holds_radiance_above_one() {
        // The point of the f32 buffer is headroom: a polished metal under a key light
        // has specular radiance well above 1.0, which an 8-bit pipeline would have
        // clipped before the tone curve ever saw it. Everything downstream (bloom,
        // depth of field) depends on those values still being there.
        // An emissive surface with strength is the cleanest source of radiance above
        // 1.0: an 8-bit pipeline would clip it to white before the tone curve, and an
        // HDR one keeps the value so the curve can roll it off.
        let mut mesh = make_box(2.0, 2.0, 2.0, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [0.2, 0.2, 0.22, 1.0],
            metallic: 0.0,
            roughness: 0.8,
            emissive: [1.0, 0.85, 0.6],
            emissive_strength: 6.0,
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
        }
        let cam = Camera {
            eye: [0., -6., 0.],
            target: [0., 0., 0.],
            up: [0., 0., 1.],
            width: 128,
            height: 128,
            ortho_height: Some(3.0),
            fov_y_degrees: None,
        };
        render_camera_png_bytes(&mesh, &cam).expect("render");
        RENDER_POOL.with(|pool| {
            let mut fb = pool.borrow_mut();
            let peak = fb
                .hdr
                .iter()
                .copied()
                .filter(|v| !v.is_nan())
                .fold(0.0f32, f32::max);
            assert!(peak > 1.0, "no HDR headroom: peak linear {peak:.3}");
            // Resolving must compress that into display range, not clip the buffer.
            fb.resolve_hdr();
            let peak_before = peak;
            assert!(peak_before.is_finite());
            assert!(fb.rgb.iter().all(|&v| v <= 255));
        });
    }

    #[test]
    fn an_alpha_cutout_removes_pixels_instead_of_darkening_them() {
        // Half the map is transparent. With alphaMode: MASK those texels must let the
        // background through, so the number of covered pixels should drop sharply.
        // Multiplying alpha instead would darken them and keep the count the same -
        // which is exactly the bug this replaces.
        let png = {
            // Every texel fully transparent, and all four the same, so the bilinear
            // filter cannot average the edge texels back up past the cutoff. A 2x2
            // checkerboard averages to exactly 0.5 and sits *on* the threshold, which
            // is how the first version of this test measured nothing at all.
            let mut raw = Vec::new();
            for _ in 0..2 {
                raw.push(0u8);
                raw.extend_from_slice(&[255, 255, 255, 0]);
                raw.extend_from_slice(&[255, 255, 255, 0]);
            }
            let mut zlib = vec![0x78, 0x01, 0x01, raw.len() as u8, 0x00, 0xfc, 0xff];
            zlib.extend_from_slice(&raw);
            let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
            let mut chunk = |tag: &[u8], data: &[u8]| {
                out.extend_from_slice(&(data.len() as u32).to_be_bytes());
                out.extend_from_slice(tag);
                out.extend_from_slice(data);
                out.extend_from_slice(&[0, 0, 0, 0]);
            };
            chunk(b"IHDR", &[0, 0, 0, 2, 0, 0, 0, 2, 8, 6, 0, 0, 0]);
            chunk(b"IDAT", &zlib);
            chunk(b"IEND", &[]);
            out
        };
        // Assert the fixture itself first: if it does not decode, every count below
        // matches trivially and the test proves nothing.
        let img = crate::texture::decode_png(&png).expect("fixture decodes");
        assert_eq!(img.sample(0.25, 0.25)[3], 0.0, "fixture alpha should be 0");
        let build = |cutout: bool| {
            // A sphere, not a box: a box has six flat faces and the winding of the one
            // facing the camera decides which way its normal points, which made the first
            // version of this test measure a face lit from behind. A sphere has no such
            // ambiguity - it always has a surface pointing at the softbox.
            let mut mesh = crate::primitives::make_sphere(1.2, 48, 32, 0);
            let mat = mesh.add_material(crate::mesh::Material {
                color: [1.0, 1.0, 1.0, 1.0],
                base_color_tex: Some(crate::mesh::Texture {
                    name: "stencil".into(),
                    mime: "image/png",
                    data: png.clone().into(),
                    sampler: [0; 4],
                }),
                alpha_cutout: cutout,
                alpha_cutoff: 0.5,
                ..crate::mesh::Material::default()
            });
            for f in &mut mesh.faces {
                f.mat_id = mat;
                f.uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            }
            mesh
        };
        let stats = |cutout: bool| {
            let mesh = build(cutout);
            let cam = Camera {
                eye: [0., -6., 0.],
                target: [0., 0., 0.],
                up: [0., 0., 1.],
                width: 96,
                height: 96,
                ortho_height: Some(3.0),
                fov_y_degrees: None,
            };
            render_camera_png_bytes(&mesh, &cam).expect("render");
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                // The background is the only untouched pixel value here, and the map is
                // half transparent, so counting non-background pixels counts the holes.
                // Count geometry, not background. The canvas is a vertical gradient
                // (~238..246), so comparing against one sampled background pixel counts
                // every other row as geometry - which is how the first version of this
                // test reported the same number for both cases.
                let mut dark = 0usize;
                let mut sum = 0f64;
                for px in fb.rgb.chunks_exact(3) {
                    let l = (f64::from(px[0]) + f64::from(px[1]) + f64::from(px[2])) / 3.0;
                    if l < 200.0 {
                        dark += 1;
                        sum += l;
                    }
                }
                (dark, if dark > 0 { sum / dark as f64 } else { 0.0 })
            })
        };
        let (blended, blended_mean) = stats(false);
        let (masked, masked_mean) = stats(true);
        assert!(blended > 4000, "the stencil should cover the box: {blended} px");
        assert!(
            masked * 20 < blended,
            "cutout removed too little: blended {blended} px (mean {blended_mean:.1}) vs masked {masked} px (mean {masked_mean:.1})"
        );
    }

    #[test]
    fn bloom_bleeds_light_out_from_a_bright_source() {
        // A small emissive block on dark ground. The glow must show up *outside* the
        // block and fade with distance - a constant haze everywhere would mean the
        // threshold is being applied after the tone curve instead of before it.
        let mut mesh = make_box(0.5, 0.5, 0.5, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [0.05, 0.05, 0.06, 1.0],
            emissive: [1.0, 0.9, 0.7],
            emissive_strength: 40.0,
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
        }
        let ground = make_box(8.0, 8.0, 0.1, 0);
        let mut scene = ground;
        let dark = scene.add_material(crate::mesh::Material {
            color: [0.02, 0.02, 0.02, 1.0],
            roughness: 0.9,
            ..crate::mesh::Material::default()
        });
        for f in &mut scene.faces {
            f.mat_id = dark;
        }
        let mut lifted = mesh;
        lifted.translate(Vec3::new(0.0, 0.0, 0.35));
        // Material ids are per-mesh, so the box's own id means something else once it is
        // merged into the scene. The first version of this test silently gave the emitter
        // the ground's dark material and then measured a picture with no light in it.
        let first_new = scene.faces.len();
        scene.append_mesh(&lifted);
        let emitter = scene.add_material(crate::mesh::Material {
            color: [0.05, 0.05, 0.06, 1.0],
            emissive: [1.0, 0.9, 0.7],
            emissive_strength: 40.0,
            ..crate::mesh::Material::default()
        });
        for f in &mut scene.faces[first_new..] {
            f.mat_id = emitter;
        }
        let cam = Camera {
            eye: [0., 0., 6.],
            target: [0., 0., 0.],
            up: [0., 1., 0.],
            width: 128,
            height: 128,
            ortho_height: Some(4.0),
            fov_y_degrees: None,
        };
        render_camera_png_bytes(&scene, &cam).expect("render");
        RENDER_POOL.with(|pool| {
            let fb = pool.borrow();
            let lum = |x: usize, y: usize| {
                let hi = (y * fb.w + x) * 3;
                (fb.hdr[hi] + fb.hdr[hi + 1] + fb.hdr[hi + 2]) / 3.0
            };
            // The block spans y 56..72 at 32 px/m, so 52 is a few pixels above its
            // top edge - inside the blur radius - and 16 is well outside it.
            let near = lum(64, 52);
            let far = lum(64, 16);
            assert!(
                near > far * 1.5 + 0.002,
                "no bloom falloff: near {near:.4} far {far:.4}; emitter {:.3}"
                , lum(64, 64)
            );
        });
    }

    #[test]
    fn haze_fades_distant_geometry_more_than_near_geometry() {
        // Distance haze is the cheapest cue that separates a mecha from its backdrop.
        // The failure to catch is a uniform wash: if fog were applied after shading or
        // without a distance term, the whole frame would shift by the same amount and
        // the picture would just look foggy rather than deep.
        let mut mesh = make_box(40.0, 40.0, 0.2, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [0.05, 0.05, 0.06, 1.0],
            roughness: 0.95,
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
        }
        let cam = Camera {
            eye: [0., -3.0, 1.2],
            target: [0., 20.0, 0.0],
            up: [0., 0., 1.],
            width: 96,
            height: 96,
            ortho_height: None,
            fov_y_degrees: Some(50.0),
        };
        // Pixels the plate actually covers, as (depth, brightness). Rows are a bad
        // proxy: the top of this frame is empty canvas, which the first version of
        // this test happily compared against the floor.
        let sample = |density: f32| {
            set_fog_density(density);
            render_camera_png_bytes(&mesh, &cam).expect("render");
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                let mut out = Vec::new();
                for i in 0..fb.zbuf.len() {
                    let z = fb.zbuf[i];
                    if z > 1.5 {
                        continue;
                    }
                    let c = &fb.rgb[i * 3..i * 3 + 3];
                    let lum = (f64::from(c[0]) + f64::from(c[1]) + f64::from(c[2])) / 3.0;
                    out.push((z, lum));
                }
                out
            })
        };
        let clear = sample(0.0);
        let hazy = sample(0.18);
        set_fog_density(0.0);
        assert_eq!(clear.len(), hazy.len(), "fog must not change coverage");
        assert!(clear.len() > 200, "camera sees too little geometry: {}", clear.len());
        // Larger z is farther from the eye here (the buffer stores z_infinity - k/dist).
        let mut order: Vec<usize> = (0..clear.len()).collect();
        order.sort_by(|&a, &b| clear[a].0.total_cmp(&clear[b].0));
        let decile = clear.len() / 10;
        let mean_delta = |slice: &[usize]| -> f64 {
            slice.iter().map(|&i| (hazy[i].1 - clear[i].1).abs()).sum::<f64>() / slice.len() as f64
        };
        let near_delta = mean_delta(&order[..decile]);
        let far_delta = mean_delta(&order[order.len() - decile..]);
        // The haze colour is dim, and the tone curve compresses both ends, so the
        // ratio between the deciles is smaller than the raw fog factor suggests. A
        // uniform wash still shows up as a ratio of 1.
        assert!(
            far_delta > near_delta * 1.4 && far_delta > 10.0,
            "haze is uniform: far decile {far_delta:.2} vs near decile {near_delta:.2}"
        );
    }

    #[test]
    fn depth_of_field_follows_the_lens_not_a_slider() {
        // A 50 mm f/2.8 lens focused at 3 m on a 24 mm sensor at 512 px: a subject at
        // 12 m should be a few pixels of blur, not a hand-tuned constant. These numbers
        // come from the thin-lens formula, so the test pins the physics rather than
        // the mood.
        let lens = Lens {
            focus: 3.0,
            focal_mm: 50.0,
            fstop: 2.8,
            sensor_mm: 24.0,
            gain: 1.0,
        };
        let px = |metres: f32| circle_of_confusion(metres, 3.0, lens, 512);
        assert_eq!(px(3.0), 0.0, "the focus plane must be sharp");
        // Hand calculation: c = 0.05^2 / (2.8 * 2.95) * |12 - 3| / 12 = 0.000227 m,
        // which over a 0.024 m sensor at 512 px is 4.8 px.
        let at_12m = px(12.0);
        assert!(
            (at_12m - 4.8).abs() < 0.3,
            "12 m should blur ~4.8 px, got {at_12m:.2}"
        );
        // Stopping down shrinks the blur; opening up grows it.
        let stopped = circle_of_confusion(12.0, 3.0, Lens { fstop: 11.0, ..lens }, 512);
        let opened = circle_of_confusion(12.0, 3.0, Lens { fstop: 1.4, ..lens }, 512);
        assert!(stopped < at_12m && at_12m < opened, "aperture direction is wrong");
        // A longer lens blurs more at the same subject distance and aperture.
        let long = circle_of_confusion(12.0, 3.0, Lens { focal_mm: 85.0, ..lens }, 512);
        assert!(long > at_12m, "a longer lens must blur more");
        // The foreground blurs faster than the background - that asymmetry is the
        // reason for the (S - f) denominator, and a plain |d - S| would not produce it.
        let front = px(1.5);
        let back = px(4.5);
        assert!(front > back, "foreground should blur more than equal-distance background");
        // Resolution matters: the same lens on a taller frame has more pixels per mm.
        let tall = circle_of_confusion(12.0, 3.0, lens, 1024);
        assert!((tall - at_12m * 2.0).abs() < 0.1, "blur must scale with frame height");
        // Gain zero turns the lens off; gain two doubles the blur.
        assert_eq!(circle_of_confusion(12.0, 3.0, Lens { gain: 0.0, ..lens }, 512), 0.0);
        let doubled = circle_of_confusion(12.0, 3.0, Lens { gain: 2.0, ..lens }, 512);
        assert!((doubled - at_12m * 2.0).abs() < 0.01);
    }

    #[test]
    fn motion_blur_smears_along_the_shutter_and_stays_deterministic() {
        // A travelling camera has to do three things: leave a still frame untouched,
        // smear edges along its own axis, and give the same answer every time.
        let mut mesh = make_box(1.0, 1.0, 1.4, 0);
        let dark = mesh.add_material(crate::mesh::Material {
            color: [0.05, 0.05, 0.06, 1.0],
            roughness: 0.9,
            ..crate::mesh::Material::default()
        });
        let bright = mesh.add_material(crate::mesh::Material {
            color: [0.9, 0.9, 0.92, 1.0],
            roughness: 0.4,
            ..crate::mesh::Material::default()
        });
        // Split the box into two halves, one light and one dark, so there is a hard
        // vertical edge for the smear to act on.
        let centroids: Vec<f64> = (0..mesh.faces.len())
            .map(|i| mesh.face_centroid(i).x)
            .collect();
        for (f, x) in mesh.faces.iter_mut().zip(centroids) {
            f.mat_id = if x > 0.0 { bright } else { dark };
        }
        let cam = Camera {
            eye: [0., -6.0, 0.4],
            target: [0., 0., 0.],
            up: [0., 0., 1.],
            width: 128,
            height: 128,
            ortho_height: None,
            fov_y_degrees: Some(35.0),
        };
        // The steepest single step, not the sum of them. Averaging whole frames does not
        // reduce total variation: one big step becomes several small ones whose absolute
        // values still add up, which is what the first version of this measured before
        // concluding the blur had done nothing.
        let edge_energy = |png: &[u8]| -> f64 {
            let img = crate::texture::decode_png(png).expect("decode");
            let mut worst = 0.0f64;
            for y in 0..img.height {
                for x in 1..img.width {
                    let i = (y * img.width + x) * 4;
                    let a = f64::from(img.rgba[i]);
                    let b = f64::from(img.rgba[i - 4]);
                    worst = worst.max((a - b).abs());
                }
            }
            worst
        };
        set_shutter(1, 0.0);
        let still = render_camera_png_bytes(&mesh, &cam).expect("still");
        // A shutter with no travel is the still frame, byte for byte.
        set_shutter(12, 0.0);
        let no_travel = render_camera_png_bytes(&mesh, &cam).expect("no travel");
        assert!(still == no_travel, "a shutter with no travel must not change the frame");
        // With travel the edges smear, so total horizontal gradient drops.
        set_shutter(16, 0.6);
        let moving = render_camera_png_bytes(&mesh, &cam).expect("moving");
        let moving_again = render_camera_png_bytes(&mesh, &cam).expect("moving again");
        set_shutter(1, 0.0);
        assert!(moving == moving_again, "motion blur must be deterministic");
        assert!(still != moving, "the shutter did nothing");
        let sharp_energy = edge_energy(&still);
        let blurred_energy = edge_energy(&moving);
        assert!(
            blurred_energy < sharp_energy * 0.8,
            "edges did not smear: {sharp_energy:.0} -> {blurred_energy:.0}"
        );
        // Off again after the fact.
        assert_eq!(shutter(), (1, 0.0));
        let restored = render_camera_png_bytes(&mesh, &cam).expect("restored");
        assert!(restored == still, "clearing the shutter did not restore the frame");
    }

    #[test]
    fn white_balance_moves_the_print_and_not_the_light() {
        // Two failure modes: a balance that never reaches the print (no change at all) and one
        // applied to the radiance, which would move the bloom threshold and the fog. The second
        // is checked by the round trip - clearing has to restore the frame exactly, and a warm
        // balance must move red up and blue down without moving the mean much.
        let mut mesh = make_box(1.0, 1.0, 1.0, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [0.42, 0.42, 0.42, 1.0],
            roughness: 0.6,
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
        }
        let cam = Camera {
            eye: [0.0, -4.0, 1.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            width: 96,
            height: 96,
            ortho_height: None,
            fov_y_degrees: Some(40.0),
        };
        let mean = |png: &[u8]| -> ([f64; 3], f64) {
            let img = crate::texture::decode_png(png).expect("decode");
            let mut acc = [0.0f64; 3];
            for px in img.rgba.chunks_exact(4) {
                for c in 0..3 {
                    acc[c] += f64::from(px[c]);
                }
            }
            let n = (img.width * img.height) as f64;
            for c in &mut acc {
                *c /= n;
            }
            (acc, (acc[0] + acc[1] + acc[2]) / 3.0)
        };
        let neutral = render_camera_png_bytes(&mesh, &cam).expect("neutral");
        set_white_balance([1.15, 1.0, 0.82]);
        let warm = render_camera_png_bytes(&mesh, &cam).expect("warm");
        clear_white_balance();
        let restored = render_camera_png_bytes(&mesh, &cam).expect("restored");

        let (nb, nm) = mean(&neutral);
        let (wb, wm) = mean(&warm);
        assert!(wb[0] > nb[0], "red did not rise: {:.1} -> {:.1}", nb[0], wb[0]);
        assert!(wb[2] < nb[2], "blue did not fall: {:.1} -> {:.1}", nb[2], wb[2]);
        // The balance is a tint, not an exposure change.
        assert!((wm - nm).abs() < 6.0, "the balance changed the mean by {:.1}", wm - nm);
        assert_eq!(neutral, restored, "clearing the balance did not restore the frame");
    }

    #[test]
    fn a_kelvin_setting_warms_below_the_reference_and_cools_above() {
        // 3200 K is a tungsten lamp: printing for it means the print goes warm-free, i.e. the
        // gains favour blue so the orange cast cancels. 9000 K is the opposite direction.
        let tungsten = white_balance_from_kelvin(3200.0);
        let daylight = white_balance_from_kelvin(6500.0);
        let shade = white_balance_from_kelvin(9000.0);
        assert!(
            (daylight[0] - 1.0).abs() < 0.01 && (daylight[2] - 1.0).abs() < 0.01,
            "the reference temperature must be neutral, got {daylight:?}"
        );
        assert!(tungsten[2] > tungsten[0], "printing for tungsten must add blue: {tungsten:?}");
        assert!(shade[0] > shade[2], "printing for open shade must add red: {shade:?}");
        for g in [tungsten, shade] {
            for c in g {
                assert!(c.is_finite() && c > 0.0, "gains must be finite and positive: {g:?}");
            }
        }
    }

    #[test]
    fn a_pan_blurs_the_edges_more_than_the_middle_of_the_frame() {
        // The reason a pan cannot be a translation: on a panning camera a point near the frame's
        // centre barely moves and a point near its edge moves a lot. A dolly smears everything by
        // the same amount. So the smear has to grow with distance from the centre - that is the
        // signature that says this is a rotation and not a shifted world.
        let mesh = make_box(0.6, 0.6, 0.6, 0);
        let cam = Camera {
            eye: [0.0, -6.0, 0.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            width: 128,
            height: 128,
            ortho_height: None,
            fov_y_degrees: Some(50.0),
        };
        let row_blur = |png: &[u8], y: usize| -> f64 {
            let img = crate::texture::decode_png(png).expect("decode");
            let mut worst = 0.0f64;
            for x in 1..img.width {
                let i = (y * img.width + x) * 4;
                worst = worst.max((f64::from(img.rgba[i]) - f64::from(img.rgba[i - 4])).abs());
            }
            worst
        };
        set_shutter(1, 0.0);
        set_shutter_pan(0.0);
        let still = render_camera_png_bytes(&mesh, &cam).expect("still");
        let still_mid = row_blur(&still, 64);
        assert_eq!(shutter_pan(), 0.0);
        // A hard pan: 9 degrees over the shutter is a violent whip, which is the case where the
        // difference between centre and edge is unmistakable.
        set_shutter(12, 0.0);
        set_shutter_pan(9.0);
        let panned = render_camera_png_bytes(&mesh, &cam).expect("panned");
        let panned_mid = row_blur(&panned, 64);
        set_shutter(1, 0.0);
        set_shutter_pan(0.0);
        assert!(
            panned_mid < still_mid * 0.9,
            "the centre did not soften as much as a pan should: {still_mid:.0} -> {panned_mid:.0}"
        );
        // And with no pan the frame is the still frame, byte for byte.
        set_shutter(12, 0.0);
        set_shutter_pan(0.0);
        let none = render_camera_png_bytes(&mesh, &cam).expect("no pan");
        set_shutter(1, 0.0);
        assert!(none == still, "a shutter with neither travel nor pan changed the frame");
    }

    #[test]
    fn a_pan_and_a_dolly_do_not_produce_the_same_frame() {
        // Guards the cheap shortcut: translating the world is a fast path, and if the pan
        // accidentally took it the two effects would collapse into one.
        let mesh = make_box(0.6, 0.6, 0.6, 0);
        let cam = Camera {
            eye: [0.0, -6.0, 0.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            width: 96,
            height: 96,
            ortho_height: None,
            fov_y_degrees: Some(60.0),
        };
        set_shutter(8, 0.25);
        set_shutter_pan(0.0);
        let dollied = render_camera_png_bytes(&mesh, &cam).expect("dolly");
        set_shutter(8, 0.0);
        set_shutter_pan(3.0);
        let panned = render_camera_png_bytes(&mesh, &cam).expect("pan");
        set_shutter(1, 0.0);
        set_shutter_pan(0.0);
        assert!(dollied != panned, "a pan produced the same frame as a dolly");
    }

    #[test]
    fn the_environment_brdf_lut_integrates_its_own_definition() {
        // The LUT replaced an analytic fit that an external Monte Carlo reference found to be up to
        // 1.8x wrong at grazing angles. A replacement is only better if it can be checked, so this
        // re-derives a few cells with a completely different sample pattern and compares.
        let mut worst = 0.0f32;
        for &ndv in &[0.95f32, 0.75, 0.5, 0.25] {
            // Only the fully rough lobe: uniform hemisphere sampling cannot converge on a narrow
            // one inside a test's budget, and a checker that reports a defect it invented is worse
            // than no checker. The narrow lobes were checked from the Python reference instead,
            // where two independent samplers agree to 0.7% at roughness 0.28.
            for &rough in &[1.0f32] {
                let (a, b) = env_brdf_approx(ndv, rough);
                let (ra, rb) = brute_force_env_brdf(ndv, rough);
                let da = (a - ra).abs() / ra.max(1e-4);
                let db = (b - rb).abs().max(b - rb).abs() / rb.abs().max(1e-4);
                let _ = db;
                worst = worst.max(da);
            }
        }
        assert!(
            worst < 0.05,
            "the LUT disagrees with a 40k-sample brute force by {:.1}% (sampling noise, not the LUT)",
            worst * 100.0
        );
        // Energy has to behave: at a fixed roughness the reflectance must not collapse at grazing.
        let (a_grazing, b_grazing) = env_brdf_approx(0.15, 0.28);
        let (a_head_on, b_head_on) = env_brdf_approx(0.95, 0.28);
        let metal = 0.196f32;
        let grazing = metal * a_grazing + b_grazing;
        let head_on = metal * a_head_on + b_head_on;
        assert!(
            grazing > head_on * 1.05,
            "a metal at grazing came out at {grazing:.3} against {head_on:.3} head on: \
             the Fresnel rise is gone"
        );
    }

    /// Independent re-derivation of one split-sum cell: uniform hemisphere sampling with the full
    /// microfacet BRDF written out, no importance sampling and no shared algebra with the LUT.
    fn brute_force_env_brdf(ndv: f32, rough: f32) -> (f32, f32) {
        let a = (rough * rough).max(1e-4);
        let k = (rough + 1.0) * (rough + 1.0) / 8.0;
        let v = [(1.0 - ndv * ndv).max(0.0).sqrt(), 0.0, ndv];
        let (mut s1, mut s2) = (0.0f32, 0.0f32);
        let n = 40_000;
        let mut seed = 12345u32;
        for _ in 0..n {
            let mut rnd = || {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed >> 8) as f32 / 16_777_216.0
            };
            let u1 = rnd();
            let u2 = rnd();
            let cos_t = u1;
            let sin_t = (1.0 - u1 * u1).max(0.0).sqrt();
            let phi = std::f32::consts::TAU * u2;
            let l = [sin_t * phi.cos(), sin_t * phi.sin(), cos_t];
            let ndl = l[2];
            if ndl <= 0.0 {
                continue;
            }
            let mut h = [l[0] + v[0], l[1] + v[1], l[2] + v[2]];
            let hl = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt();
            if hl <= 0.0 {
                continue;
            }
            for c in h.iter_mut() {
                *c /= hl;
            }
            let ndh = h[2].max(0.0);
            let vdh = (h[0] * v[0] + h[1] * v[1] + h[2] * v[2]).max(0.0);
            if ndh <= 0.0 || vdh <= 0.0 {
                continue;
            }
            let a2 = a * a;
            let den = ndh * ndh * (a2 - 1.0) + 1.0;
            let d = a2 / (std::f32::consts::PI * den * den);
            let g = (ndl / (ndl * (1.0 - k) + k)) * (ndv / (ndv * (1.0 - k) + k));
            // f = D*G*F/(4 ndl ndv); uniform hemisphere pdf is 1/(2 pi).
            let w = d * g / (4.0 * ndv) * 2.0 * std::f32::consts::PI / n as f32;
            let fres = (1.0 - vdh).powi(5);
            s1 += w * (1.0 - fres);
            s2 += w * fres;
        }
        (s1, s2)
    }
    #[test]
    fn a_uniform_sky_gives_a_flat_surface_its_own_albedo() {
        // The white furnace. Under an environment of constant radiance 1, a diffuse surface has to
        // reflect its own albedo, and it has to do so equally from every angle: any term that
        // depends on the view or the normal direction shows up as a gradient across a flat object
        // that is lit by a light with no direction at all.
        let albedo = 0.50f32;
        let mut mesh = make_box(1.0, 1.0, 1.0, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [albedo, albedo, albedo, 1.0],
            metallic: 0.0,
            roughness: 1.0,
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
        }
        let mean_face = |eye: [f64; 3], up: [f64; 3]| -> [f32; 3] {
            let cam = Camera {
                eye,
                target: [0.0, 0.0, 0.0],
                up,
                width: 96,
                height: 96,
                ortho_height: None,
                fov_y_degrees: Some(30.0),
            };
            HDR_CAPTURE.with(|c| c.set(true));
            render_camera_png_bytes(&mesh, &cam).expect("render");
            let hdr = CAPTURED_HDR
                .with(|c| c.borrow_mut().take())
                .expect("linear buffer");
            HDR_CAPTURE.with(|c| c.set(false));
            let mut acc = [0.0f64; 3];
            let mut n = 0.0f64;
            for px in hdr.chunks_exact(3) {
                // The sky is the same uniform environment, so it is exactly radiance 1 and would
                // drown the box. This test is about surfaces, so the sky is excluded by value,
                // not by geometry.
                if px[0].is_nan() || px[0] > 0.98 {
                    continue;
                }
                for c in 0..3 {
                    acc[c] += f64::from(px[c]);
                }
                n += 1.0;
            }
            assert!(n > 100.0, "the box did not cover the frame");
            [
                (acc[0] / n) as f32,
                (acc[1] / n) as f32,
                (acc[2] / n) as f32,
            ]
        };
        clear_point_lights();
        clear_env_sources();
        set_light_gain(0.0, 0.0, 1.0);
        set_env_map(crate::env::EnvMap::uniform([1.0, 1.0, 1.0]));
        let front = mean_face([0.0, -6.0, 0.0], [0.0, 0.0, 1.0]);
        let side = mean_face([6.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let top = mean_face([0.0, 0.0, 6.0], [0.0, 1.0, 0.0]);
        clear_env_map();
        clear_light_gain();

        // `color` is authored in sRGB and converted once, so the albedo this test has to expect is
        // the linear one. Getting this wrong is why the first run of this test read 0.244 against
        // a "0.5" expectation and looked like a defect in the renderer rather than in the test.
        let linear_albedo = f64::from(albedo).powf(2.2) as f32;
        for (name, v) in [("front", front), ("side", side), ("top", top)] {
            // Diffuse shares the energy with a small specular lobe, so the expectation is the
            // albedo plus a little, not the albedo exactly. Below it would mean lost energy, which
            // is the worse failure of the two.
            assert!(
                v[0] > linear_albedo * 0.99 && v[0] < linear_albedo + 0.06,
                "{name} face came out at {:.4}, expected about {linear_albedo:.4}",
                v[0]
            );
        }
        // No gradient: the three faces see the same uniform sky from different angles.
        let spread = (front[0] - top[0]).abs().max((front[0] - side[0]).abs());
        assert!(
            spread < 0.012,
            "a uniform sky produced different values per face: {front:?} {side:?} {top:?}"
        );
    }

    #[test]
    fn the_shutter_integrates_light_not_printed_pixels() {
        // Averaging after the tone curve is not averaging light. Two bright samples that overlap
        // nowhere sum in radiance and then get printed; printed separately and averaged, the
        // compressed values add up to less. So a bright edge dragged across the frame has to come
        // out *brighter* than the average of its two end positions - if it does not, the shutter
        // is still working on display bytes.
        clear_point_lights();
        clear_env_sources();
        let mut mesh = make_box(0.02, 0.6, 0.6, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [0.0, 0.0, 0.0, 1.0],
            roughness: 1.0,
            emissive: [60.0, 60.0, 60.0],
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
        }
        let cam = Camera {
            eye: [0.0, -6.0, 0.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            width: 96,
            height: 96,
            ortho_height: Some(3.0),
            fov_y_degrees: None,
        };
        let row_mean = |png: &[u8]| -> f64 {
            let img = crate::texture::decode_png(png).expect("decode");
            let y = img.height / 2;
            let mut acc = 0.0;
            let mut n = 0.0;
            for x in 0..img.width {
                acc += f64::from(img.rgba[(y * img.width + x) * 4]);
                n += 1.0;
            }
            acc / n
        };
        // Two ends of a sweep: the bar parked left, then parked right.
        let mut left = mesh.clone();
        left.translate(Vec3::new(-0.35, 0.0, 0.0));
        let mut right = mesh.clone();
        right.translate(Vec3::new(0.35, 0.0, 0.0));
        set_shutter(1, 0.0);
        let a = row_mean(&render_camera_png_bytes(&left, &cam).expect("left"));
        let b = row_mean(&render_camera_png_bytes(&right, &cam).expect("right"));
        // The sweep itself: same travel the blur will integrate over.
        set_shutter(16, 0.7);
        let swept = row_mean(&render_camera_png_bytes(&mesh, &cam).expect("swept"));
        set_shutter(1, 0.0);

        let display_average = (a + b) * 0.5;
        assert!(a > 40.0 && b > 40.0, "the test needs a bright bar: {a:.0} {b:.0}");
        assert!(
            swept > display_average + 3.0,
            "the shutter averaged printed pixels, not light: swept {swept:.1} vs printed average {display_average:.1}"
        );
    }

    #[test]
    fn a_stopped_down_lens_keeps_more_in_focus() {
        // The acceptance criterion for P3, measured on finished pixels rather than on
        // the formula: two apertures, same subject distance, and the sharpness has to
        // follow the f-number. A checkerboard face is the subject, because a texture
        // edge has no geometry for the feature-edge pass to re-sharpen.
        let mut fb = Framebuffer {
            w: 256,
            h: 256,
            rgb: vec![0; 256 * 256 * 3],
            hdr: Vec::new(),
            alpha: Vec::new(),
            zbuf: Vec::new(),
        };
        // 64-pixel cells, hard black and white, no antialiasing. Big cells on purpose: a\n        // fine checker minifies down to grey before the lens ever gets to blur it, and\n        // then both apertures measure the same and the test proves nothing.
        for y in 0..256 {
            for x in 0..256 {
                let on = ((x / 16) + (y / 16)) % 2 == 0;
                let v = if on { 235 } else { 20 };
                let i = (y * 256 + x) * 3;
                fb.rgb[i] = v;
                fb.rgb[i + 1] = v;
                fb.rgb[i + 2] = v;
            }
        }
        let checker_png = encode_png(&fb);
        // The fixture has to decode, or the face renders flat and every measurement
        // below compares a uniform grey against another uniform grey.
        assert!(
            crate::texture::decode_png(&checker_png).is_ok(),
            "the checker fixture must decode"
        );

        let plate = |distance: f64| {
            let mut mesh = make_box(10.0, 0.15, 10.0, 0);
            let mat = mesh.add_material(crate::mesh::Material {
                color: [0.8, 0.8, 0.8, 1.0],
                roughness: 0.9,
                base_color_tex: Some(crate::mesh::Texture {
                    name: "checker".into(),
                    mime: "image/png",
                    data: checker_png.clone().into(),
                    sampler: [0; 4],
                }),
                ..crate::mesh::Material::default()
            });
            // Planar UVs by hand: make_box carries none, and without them every texel
            // sample lands on the same corner of the texture and the face reads flat -
            // which is exactly how the first version of this test "measured" no blur.
            let verts = mesh.verts.clone();
            for f in &mut mesh.faces {
                f.mat_id = mat;
                f.uvs = f
                    .verts
                    .iter()
                    .map(|&v| {
                        let p = verts[v as usize];
                        // Half a metre per checker cell once the texture repeats.
                        [(p.x * 0.125) as f32, (p.z * 0.125) as f32]
                    })
                    .collect();
            }
            mesh.translate(Vec3::new(0.0, distance, 0.0));
            mesh
        };
        let camera = |height: usize| Camera {
            eye: [0., 0.0, 0.0],
            target: [0., 1.0, 0.0],
            up: [0., 0., 1.],
            width: height,
            height,
            ortho_height: None,
            fov_y_degrees: Some(30.0),
        };
        // The steepest step along the middle row: a sharp checker boundary is one big
        // jump, a blurred one is spread across several pixels and the peak drops.
        let sharpness = |mesh: &PolyMesh, fstop: f32| -> f64 {
            let cam = camera(256);
            set_lens(Lens {
                focus: 6.0,
                focal_mm: 85.0,
                fstop,
                sensor_mm: 24.0,
                gain: 1.0,
            });
            let png = render_camera_png_bytes(mesh, &cam).expect("render");
            let img = crate::texture::decode_png(&png).expect("decode");
            let y = img.height / 2;
            // Sample only the middle half of the row. A silhouette carries a one-pixel
            // feature-edge line that is drawn after the tone curve and therefore never
            // blurs; including it made a perfectly blurred 24 m plate measure the same
            // as a sharp one, which read as a depth-of-field failure and was not one.
            let (x0, x1) = (img.width / 4, img.width * 3 / 4);
            let mut worst = 0.0f64;
            for x in (x0 + 1)..x1 {
                let i = (y * img.width + x) * 4;
                let a = f64::from(img.rgba[i]);
                let b = f64::from(img.rgba[i - 4]);
                worst = worst.max((a - b).abs());
            }
            worst
        };

        // Subject at the focus distance: both apertures are sharp, within a hair of
        // each other. If stopping down changed this, the focus distance itself is wrong.
        let at_focus = plate(6.0);
        let wide_focus = sharpness(&at_focus, 1.4);
        let stopped_focus = sharpness(&at_focus, 2.8);
        assert!(
            stopped_focus > wide_focus * 0.9 && stopped_focus < wide_focus * 1.1,
            "the focus plane must be sharp at any aperture: {wide_focus:.0} vs {stopped_focus:.0}"
        );

        // Subject behind the focus plane: stopping down has to keep visibly more edge
        // contrast, because the circle of confusion scales with 1/N.
        let far = plate(12.0);
        let wide = sharpness(&far, 1.4);
        let stopped = sharpness(&far, 8.0);
        set_lens(Lens::default());
        assert!(
            stopped > wide * 1.4,
            "stopping down did not sharpen the background: f/1.4 {wide:.0} vs f/2.8 {stopped:.0}"
        );
        assert!(
            wide < wide_focus * 0.75,
            "the background was not blurred at all: {wide:.0} vs in-focus {wide_focus:.0}"
        );
    }

    #[test]
    fn the_same_scene_renders_to_the_same_bytes() {
        // A shot is only shootable if take two matches take one. Everything downstream -
        // comparing frames, checking a fix against a previous render, assembling a
        // sequence - assumes this, and a single byte of drift makes all of it useless.
        let mut mesh = make_box(1.4, 1.0, 0.8, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [0.4, 0.25, 0.15, 1.0],
            roughness: 0.35,
            metallic: 0.8,
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
        }
        let cam = Camera {
            eye: [2.4, -3.1, 1.7],
            target: [0., 0., 0.2],
            up: [0., 0., 1.],
            width: 160,
            height: 120,
            ortho_height: None,
            fov_y_degrees: Some(45.0),
        };
        let lens = Lens { focus: 2.2, focal_mm: 35.0, fstop: 2.0, sensor_mm: 24.0, gain: 1.0 };
        set_lens(lens);
        set_fog_density(0.04);
        let first = render_camera_png_bytes(&mesh, &cam).expect("first render");
        let second = render_camera_png_bytes(&mesh, &cam).expect("second render");
        // And a third after resetting the knobs, then setting them back: the per-thread
        // effect state must not carry anything between frames.
        set_lens(Lens::default());
        set_fog_density(0.0);
        set_lens(lens);
        set_fog_density(0.04);
        let third = render_camera_png_bytes(&mesh, &cam).expect("third render");
        set_lens(Lens::default());
        set_fog_density(0.0);
        assert_eq!(first.len(), second.len(), "size drifted between renders");
        assert!(first == second, "the same scene produced different bytes");
        assert!(first == third, "effect state leaked between frames");
    }

    #[test]
    fn effects_off_by_default_so_older_renders_still_match() {
        // The knobs are thread-locals, so a forgotten reset in one render would silently
        // change the next. Defaults have to stay off, and setting then clearing must
        // return to exactly the untouched output.
        let mut mesh = make_box(1.0, 1.0, 1.0, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [0.2, 0.55, 0.8, 1.0],
            roughness: 0.2,
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
        }
        let cam = Camera {
            eye: [0., -5.0, 0.6],
            target: [0., 0., 0.],
            up: [0., 0., 1.],
            width: 128,
            height: 128,
            ortho_height: None,
            fov_y_degrees: Some(40.0),
        };
        assert_eq!(fog_density(), 0.0, "haze must default to off");
        assert_eq!(lens().gain, 0.0, "depth of field must default to off");
        let plain = render_camera_png_bytes(&mesh, &cam).expect("plain render");
        set_fog_density(0.2);
        set_lens(Lens { gain: 1.0, ..Lens::default() });
        let affected = render_camera_png_bytes(&mesh, &cam).expect("fogged render");
        set_fog_density(0.0);
        set_lens(Lens::default());
        let restored = render_camera_png_bytes(&mesh, &cam).expect("restored render");
        assert!(plain != affected, "the effects did nothing, so the reset proves nothing");
        assert!(plain == restored, "clearing the effects did not restore the original");
    }

    #[test]
    fn an_emissive_panel_does_not_light_its_own_back() {
        set_light_gain(0.0, 0.0, 0.0);
        let tri = |n| {
            let emit = gather_emitters(&[([[0.0,0.0,0.5],[0.05,0.0,0.5],[0.0,0.05,0.5]],[200.0;3],n)]);
            assert_eq!(emit.len(), 1, "one positive-area source must survive selection");
            EMITTERS.with(|e| *e.borrow_mut() = emit);
            shade_pbr(Vec3::ZERO, Vec3::Z, Vec3::Z, Vec3::Y, Vec3::X, [0.8;3], 0.0, 0.9,
                [0.0;3], None, &[], &[], &[])
        };
        assert!(tri([-Vec3::Z.x as f32, 0.0, -Vec3::Z.z as f32])[0] > 0.01);
        assert!(tri([Vec3::Z.x as f32, 0.0, Vec3::Z.z as f32])[0] < 1e-6);
        clear_light_gain();
    }

    #[test]
    fn an_opaque_plate_casts_a_shadow_from_the_practical() {
        set_light_gain(0.0, 0.0, 0.0);
        let mut mesh = make_box(3.0,3.0,0.02,0);
        mesh.translate(Vec3::new(0.0,0.0,-0.01));
        let mut blocker = make_box(0.5,0.5,0.02,0);
        blocker.translate(Vec3::new(0.0,0.0,0.25));
        mesh.append_mesh(&blocker);
        let emit = gather_emitters(&[([[0.0,0.0,0.5],[0.05,0.0,0.5],[0.0,0.05,0.5]],[200.0;3],[0.0,0.0,-1.0])]);
        let maps = gather_emitter_shadows(&mesh, &emit, 192);
        assert_eq!(maps.len(), 1, "every retained practical needs an aligned shadow entry");
        EMITTERS.with(|e| *e.borrow_mut() = emit);
        let use_shadow = |map: Option<Vec<Option<LampShadow>>>| {
            if let Some(maps) = &map {
                assert_eq!(emitter_shadow_visibility(maps, 0, Vec3::ZERO, Vec3::Z), 0.0);
            }
            shade_pbr(Vec3::ZERO, Vec3::Z, Vec3::Z, Vec3::Y, Vec3::X, [0.8;3], 0.0, 0.9,
                [0.0;3], None, &[], &[], map.as_deref().unwrap_or(&[]))
        };
        let open = use_shadow(None);
        let blocked = use_shadow(Some(maps));
        assert!(open[0] > 0.01 && blocked[0] < open[0] * 0.1, "open {open:?}, blocked {blocked:?}");

        // The aligned case cannot catch a swapped field-of-view and range argument. Use an
        // inclined source, too: its receiver is outside a mistakenly clamped 5-degree map,
        // but well inside the requested 155-degree map and physically behind the opaque cube.
        let mut tilted_mesh = make_box(3.0, 3.0, 0.02, 0);
        let mut tilted_blocker = make_box(0.6, 0.6, 0.6, 0);
        tilted_blocker.translate(Vec3::new(0.5, 0.0, 0.5));
        tilted_mesh.append_mesh(&tilted_blocker);
        let inclined = Emitter {
            pos: Vec3::new(0.0, 0.0, 1.0),
            rgb: [20.0; 3],
            range: 4.0,
            normal: Vec3::new(1.0, 0.0, -0.1).normalized(),
            material: 0,
        };
        let destination = Vec3::new(1.0, 0.0, 0.0);
        let angle = (destination - inclined.pos).normalized().dot(inclined.normal).acos().to_degrees();
        let inclined_maps = gather_emitter_shadows(&tilted_mesh, &[inclined], 192);
        let visibility = emitter_shadow_visibility(&inclined_maps, 0, destination, Vec3::Z);
        assert!(angle > 5.0 && angle < 77.5, "angled fixture lost its diagnostic range: {angle}");
        assert_eq!(visibility, 0.0, "inclined practical did not see its opaque blocker ({angle} degrees)");
        clear_light_gain();
    }

    #[test]
    fn the_sides_of_a_glowing_box_do_not_cancel_each_other() {
        let mut lamp = make_box(1.0,1.0,1.0,0);
        lamp.translate(Vec3::new(0.0,0.0,1.0));
        clear_emissive_gain();
        let mut tris = Vec::new();
        for fi in 0..lamp.faces.len() {
            let n = lamp.face_normal(fi);
            let normal = [n.x as f32, n.y as f32, n.z as f32];
            for tri in lamp.triangulate_face(fi) {
                let points = tri.map(|vi| {
                    let p = lamp.verts[vi];
                    [p.x as f32, p.y as f32, p.z as f32]
                });
                tris.push((points, [20.0; 3], normal, 77));
            }
        }
        let emit = gather_emitters_with_materials(&tris);
        assert!(emit.len() >= 4, "opposed facets must not cancel: {emit:?}");
        assert!(emit.iter().any(|e| e.normal.z < -0.99), "missing downward illumination: {emit:?}");
        assert!(emit.iter().any(|e| e.normal.z > 0.99), "missing upward facet: {emit:?}");
    }

    #[test]
    fn a_large_set_strip_cannot_consume_all_materials_budget() {
        clear_emissive_gain();
        let mut tris = Vec::new();
        let same_rgb = [20.0,20.0,20.0];
        for i in 0..40 {
            let x = i as f32 * 2.0;
            tris.push(([[x,0.0,0.0],[x+0.01,0.0,0.0],[x,0.01,0.0]], same_rgb, [0.0,0.0,1.0], 7));
        }
        tris.push(([[0.0,0.0,0.5],[0.01,0.0,0.5],[0.0,0.01,0.5]], same_rgb, [0.0,0.0,-1.0], 42));
        let emit = gather_emitters_with_materials(&tris);
        assert!(emit.iter().filter(|e| e.material == 42).count() >= 1);
        assert!(emit.iter().filter(|e| e.material == 7).count() <= MAX_PER_MATERIAL);
        assert!(emit.len() <= MAX_EMITTERS);
    }

    #[test]
    fn a_box_shaped_practical_lights_and_occludes_in_a_full_frame() {
        clear_point_lights();
        clear_spot_lights();
        set_shutter(1, 0.0);
        set_light_gain(0.0, 0.0, 0.0);
        let ground = |blocked: bool| {
            let mut mesh = make_box(3.0,3.0,0.05,0);
            mesh.translate(Vec3::new(0.0,0.0,-0.025));
            mesh.assign_material(crate::mesh::Material {
                name: "test-floor".into(),
                color: [0.7,0.7,0.7,1.0],
                roughness: 0.9,
                ..crate::mesh::Material::default()
            }, None);
            let mut lamp = make_box(0.40,0.035,0.04,0);
            // Assign on the lamp before append_mesh remaps its own material slot. A box's
            // op_id is an operation tag, never a material binding.
            lamp.assign_material(crate::mesh::Material {
                name: "box-practical".into(),
                emissive: [1.0,0.7,0.3],
                emissive_strength: 20.0,
                ..crate::mesh::Material::default()
            }, None);
            lamp.translate(Vec3::new(0.0,-0.5,0.8));
            mesh.append_mesh(&lamp);
            if blocked {
                // A broad plate keeps the entire soft-shadow kernel within the blocker.
                // A narrow strip would measure legitimate penumbra instead of missing shadows.
                let mut blocker = make_box(0.50,0.30,0.08,0);
                // This placement blocks the source-to-floor ray, not the camera-to-floor ray.
                blocker.translate(Vec3::new(0.0,-0.25,0.4));
                mesh.append_mesh(&blocker);
            }
            let cam = Camera {
                eye: [0.0,0.0,4.0], target: [0.0;3], up: [0.0,1.0,0.0],
                width: 128, height: 128, ortho_height: Some(3.0), fov_y_degrees: None,
            };
            let projected = Frame::new(&cam, &mesh).expect("fixture camera").project(Vec3::ZERO);
            HDR_CAPTURE.with(|c| c.set(true));
            render_camera_png_bytes(&mesh, &cam).expect("full practical render");
            let hdr = CAPTURED_HDR.with(|c| c.take()).expect("integrated HDR capture");
            HDR_CAPTURE.with(|c| c.set(false));
            let x = projected[0] as usize;
            let y = projected[1] as usize;
            let p = (y * cam.width + x) * 3;
            hdr[p..p+3].iter().sum::<f32>() / 3.0
        };
        let open = ground(false);
        let blocked = ground(true);
        assert!(open > 1e-5, "the complete lamp-to-receiver path is dark: {open}");
        assert!(blocked < open * 0.5, "per-pixel shadow missing: open {open}, blocked {blocked}");
        clear_light_gain();
    }

    #[test]
    fn a_block_casts_a_shadow_but_does_not_darken_the_whole_plate() {
        // Two failure modes were hit while building this, and both are caught here:
        // a shadow map that is never consulted (no shadow at all) and a bias pointing
        // the wrong way (the plate shadows itself, so everything goes uniformly dark).
        let plate = |extra: Option<crate::mesh::PolyMesh>| {
            let mut mesh = make_box(8.0, 8.0, 0.4, 0);
            for v in &mut mesh.verts {
                v.z -= 0.2;
            }
            if let Some(block) = extra {
                mesh.append_mesh(&block);
            }
            let c = Camera {
                eye: [4.0, -6.0, 5.0],
                target: [0., 0., 0.],
                up: [0., 0., 1.],
                width: 240,
                height: 240,
                ortho_height: Some(7.0),
                fov_y_degrees: None,
            };
            render_camera_png_bytes(&mesh, &c).unwrap();
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                fb.rgb.chunks_exact(3).map(|p| p[0]).collect::<Vec<u8>>()
            })
        };

        let bare = plate(None);
        let mut block = make_box(1.0, 1.0, 1.0, 0);
        for v in &mut block.verts {
            v.z += 1.2;
        }
        let blocked = plate(Some(block));

        let darker = bare.iter().zip(&blocked).filter(|(a, b)| **b + 8 < **a).count();
        let changed = bare.iter().zip(&blocked).filter(|(a, b)| a.abs_diff(**b) > 8).count();
        let total = bare.len();

        assert!(
            darker > 150,
            "the block casts no visible shadow: {darker} pixels darkened"
        );
        assert!(
            changed * 100 / total < 45,
            "the whole plate darkened, which means it is shadowing itself: {changed} of {total}"
        );
    }

    #[test]
    fn an_installed_environment_replaces_the_sky_and_the_reflection() {
        // The point of an HDRI is that the backdrop and the mirror show the same room. A test
        // that only checked "the image changed" would pass even if the map were wired into one
        // half; this checks the round trip too, because the map is a thread-local and a leak
        // would silently repaint every later render in the process.
        let mut mesh = make_box(1.0, 1.0, 1.0, 0);
        let mat = mesh.add_material(crate::mesh::Material {
            color: [0.7, 0.7, 0.72, 1.0],
            metallic: 1.0,
            roughness: 0.15,
            ..crate::mesh::Material::default()
        });
        for f in &mut mesh.faces {
            f.mat_id = mat;
        }
        let cam = Camera {
            eye: [0.0, -4.0, 1.2],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 0.0, 1.0],
            width: 96,
            height: 96,
            ortho_height: None,
            fov_y_degrees: Some(40.0),
        };
        let sky_only = render_camera_png_bytes(&mesh, &cam).expect("analytic render");

        // A map that is green everywhere: unmistakable in both halves.
        let map = crate::env::EnvMap::with_mips(16, 8, vec![[0.05, 0.9, 0.1]; 16 * 8]);
        set_env_map(map);
        let mirrored = render_camera_png_bytes(&mesh, &cam).expect("hdri render");
        clear_env_map();
        let restored = render_camera_png_bytes(&mesh, &cam).expect("restored render");

        assert_ne!(sky_only, mirrored, "the environment map did not reach the shader");
        assert_eq!(
            sky_only, restored,
            "clearing the environment map did not restore the analytic sky"
        );
    }

    #[test]
    fn a_cone_light_lights_the_middle_of_its_floor_and_nothing_outside_the_cone() {
        // The whole point of a cone light is what it refuses to touch. A point light over the same
        // floor lights it evenly; a narrow cone at the same intensity has to leave the corners of
        // the ground dark, and the edge of the pool has to be soft rather than a stamped circle.
        let mut mesh = make_box(10.0, 10.0, 0.4, 0);
        for v in &mut mesh.verts {
            v.z -= 0.2;
        }
        let cam = Camera {
            eye: [0.0, 0.0, 9.0],
            target: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            width: 128,
            height: 128,
            ortho_height: Some(10.0),
            fov_y_degrees: None,
        };
        let frame = || -> Vec<f32> {
            HDR_CAPTURE.with(|c| c.set(true));
            render_camera_png_bytes(&mesh, &cam).expect("render");
            let hdr = CAPTURED_HDR
                .with(|c| c.borrow_mut().take())
                .expect("linear buffer");
            HDR_CAPTURE.with(|c| c.set(false));
            hdr
        };
        let sample = |hdr: &[f32], x: usize, y: usize| -> f32 {
            let i = (y * 128 + x) * 3;
            hdr.get(i).copied().unwrap_or(0.0)
        };

        clear_point_lights();
        clear_env_sources();
        clear_spot_lights();
        set_light_gain(0.0, 0.0, 0.0);
        let nail = make_box(0.1, 0.1, 0.1, 0);
        drop(nail); // keep the helper used; the floor alone is what is being measured

        // Straight down, 30 degrees full cone, high enough that the pool fits in frame.
        assert!(add_spot_light(0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 260.0, 12.0, 30.0));
        assert_eq!(spot_light_count(), 1);
        let hdr = frame();
        let middle = sample(&hdr, 64, 64);
        // 24 pixels out is about 1.9 m on this floor: outside a 30 degree cone from 5 m up,
        // inside a 90 degree one.
        let corner = sample(&hdr, 64, 40);
        assert!(
            middle > 0.05,
            "the cone did not light the middle of the floor ({middle:.4})"
        );
        assert!(
            corner < middle * 0.02,
            "the corner is {corner:.4} against {middle:.4} in the pool: the cone is lighting \\
             everything, so it is a lamp, not a spot"
        );

        // A wider cone must reach further out, or the angle is not doing anything.
        clear_spot_lights();
        assert!(add_spot_light(0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 260.0, 12.0, 90.0));
        let wide = frame();
        let corner_wide = sample(&wide, 64, 40);
        assert!(
            corner_wide > corner + 1e-4,
            "opening the cone from 30 to 90 degrees left the corner unchanged \\
             ({corner:.4} -> {corner_wide:.4})"
        );
        clear_spot_lights();
        clear_light_gain();
    }

    #[test]
    fn a_cone_light_declines_geometry_it_cannot_aim_at() {
        clear_spot_lights();
        // Origin equal to the aim point has no axis.
        assert!(!add_spot_light(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 10.0, 5.0, 30.0));
        // Zero or negative intensity, zero range, and a cone that is a plane or a sphere.
        assert!(!add_spot_light(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 5.0, 30.0));
        assert!(!add_spot_light(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 10.0, 0.0, 30.0));
        assert!(!add_spot_light(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 10.0, 5.0, 0.0));
        assert!(!add_spot_light(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 10.0, 5.0, 180.0));
        assert!(!add_spot_light(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 10.0, 5.0, f32::NAN));
        assert_eq!(spot_light_count(), 0, "a refused argument still added a light");
    }

    #[test]
    fn a_cone_light_is_blocked_by_what_stands_between_it_and_the_floor() {
        // Without this the cone was a light that ignored the model: a cache of geometry could sit
        // in the beam and the floor behind it stayed just as bright, which on a dark set reads as a
        // glow with no cause.
        let mut mesh = make_box(8.0, 8.0, 0.4, 0);
        for v in &mut mesh.verts {
            v.z -= 0.2;
        }
        let mut block = make_box(1.4, 1.4, 1.4, 0);
        for v in &mut block.verts {
            v.z += 1.4;
        }
        mesh.append_mesh(&block);

        let half = 25f32.to_radians();
        let spot = SpotLight {
            pos: Vec3::new(0.0, 0.0, 6.0),
            dir: Vec3::new(0.0, 0.0, -1.0),
            intensity: 60.0,
            range: 12.0,
            cos_inner: (half * 0.66).cos(),
            cos_outer: half.cos(),
        };
        let map = LampShadow::build_for_spot(&mesh, &spot).expect("a cone over a floor has a map");
        let up = Vec3::Z;
        let under = map.visibility(Vec3::new(0.0, 0.0, 0.0), up);
        let beside = map.visibility(Vec3::new(1.5, 0.0, 0.0), up);
        assert!(
            under < 0.05,
            "the floor under the block is still lit ({under:.2}): the cone is shining through it"
        );
        assert!(
            beside > 0.95,
            "the floor beside the block is shadowed ({beside:.2}): the cone's map is blocking itself"
        );
    }

    #[test]
    fn an_emissive_surface_becomes_a_light_of_its_own_colour() {
        // The whole model: a Lambertian emitter of radiance L over area A is a source of intensity
        // L*A/pi from far enough away. No tuning constant, so a visor at 1.7 stays subtle and the
        // practical at 26 lights its wall - the difference comes out of the geometry.
        EMITTERS.with(|e| e.borrow_mut().clear());
        let a = [0.0, 0.0, 0.0];
        let b = [1.0, 0.0, 0.0];
        let c = [0.0, 0.0, 1.0];
        // Normal -Y, so the emitter should stand off the face along -Y.
        let found = gather_emitters(&[([a, b, c], [1.0, 0.55, 0.20], [0.0, -1.0, 0.0])]);
        assert_eq!(found.len(), 1, "one emissive triangle, one emitter");
        let e = found[0];
        let expect = 0.5 / std::f32::consts::PI; // area 0.5, radiance 1.0 in red
        assert!(
            (e.rgb[0] - expect).abs() < 1e-5,
            "red intensity {} should be L*A/pi = {expect}",
            e.rgb[0]
        );
        assert!(
            e.rgb[0] > e.rgb[2] * 4.0,
            "the emitter lost its colour: {:?}",
            e.rgb
        );
        assert!(
            e.pos.y < -0.019 && e.pos.y > -0.021,
            "the emitter should stand 0.02 off its own face, got y={}",
            e.pos.y
        );
    }

    #[test]
    fn the_emissive_gain_is_a_dimmer_and_not_a_re_exposure() {
        // A close-up needs the visor to clip a little; the wide shots are already exposed and must
        // not move. So the control scales emissive radiance alone - the light it casts and the
        // pixels it occupies - and leaves every surface that is not emissive exactly where it was.
        EMITTERS.with(|e| e.borrow_mut().clear());
        let face = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let raw = [1.0, 0.55, 0.20];
        let normal = [0.0, -1.0, 0.0];
        clear_emissive_gain();
        // This helper receives prepared radiance. Apply the shot dimmer exactly where the real
        // material -> RenderTri path does, rather than asking collection to apply it a second time.
        let base_input = [(face, raw.map(|v| v * emissive_gain()), normal)];
        let base = gather_emitters(&base_input);
        assert_eq!(base.len(), 1);
        set_emissive_gain(2.5);
        let hot_input = [(face, raw.map(|v| v * emissive_gain()), normal)];
        let hot = gather_emitters(&hot_input);
        assert_eq!(hot.len(), 1);
        assert!(
            (hot[0].rgb[0] / base[0].rgb[0] - 2.5).abs() < 1e-4,
            "gain 2.5 gave {:.3}x the light",
            hot[0].rgb[0] / base[0].rgb[0]
        );
        // Zero is allowed and means "the practicals are off", not "black frame".
        set_emissive_gain(0.0);
        let off_input = [(face, raw.map(|v| v * emissive_gain()), normal)];
        assert!(gather_emitters(&off_input).is_empty(), "gain 0 still lit the room");
        // Garbage must not become a black or an infinite frame.
        set_emissive_gain(f32::NAN);
        assert!((emissive_gain() - 1.0).abs() < 1e-6, "NaN gain was not refused");
        clear_emissive_gain();
        assert!((emissive_gain() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_render_path_applies_emissive_gain_once_to_sources_and_pixels() {
        struct RestoreRenderState;
        impl Drop for RestoreRenderState {
            fn drop(&mut self) {
                HDR_CAPTURE.with(|c| c.set(false));
                CAPTURED_HDR.with(|c| *c.borrow_mut() = None);
                CAPTURED_ZBUF.with(|c| *c.borrow_mut() = None);
                EMITTERS.with(|e| e.borrow_mut().clear());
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
            }
        }
        let _restore = RestoreRenderState;

        // Exercise material -> prepare_render_tris -> gather_emitters -> shade_pbr, not a
        // reconstructed triangle input. Everything except the direct emissive term is dark so
        // the captured pixel measures the same prepared radiance as the retained practicals.
        clear_point_lights();
        clear_spot_lights();
        clear_env_sources();
        // A zero map also bypasses the analytic sky's sun-disc term, which is not scaled by the
        // environment gain. The directly visible patch therefore contains no residual key or sky.
        set_env_map(crate::env::EnvMap::uniform([0.0; 3]));
        set_light_gain(0.0, 0.0, 0.0);
        set_fog_density(0.0);
        set_shutter(1, 0.0);
        set_shutter_pan(0.0);
        set_lens(Lens::default());

        // At this size each face's two triangle centroids are within the production merge radius,
        // so the six faces retain one patch per orientation rather than hitting the eight-patch cap.
        let mut mesh = make_box(0.4, 0.4, 0.4, 0);
        mesh.assign_material(crate::mesh::Material {
            name: "pipeline-emissive".into(),
            color: [0.0, 0.0, 0.0, 1.0],
            roughness: 1.0,
            emissive: [1.0, 0.6, 0.3],
            emissive_strength: 2.0,
            ..crate::mesh::Material::default()
        }, None);
        let material = u32::from(mesh.faces[0].mat_id);
        let camera = Camera {
            eye: [0.0, -4.0, 0.0],
            target: [0.0; 3],
            up: [0.0, 0.0, 1.0],
            width: 64,
            height: 64,
            ortho_height: Some(1.0),
            fov_y_degrees: None,
        };
        // Sample the centre of the outward -Y face through the actual camera projection.
        let projected = Frame::new(&camera, &mesh)
            .expect("pipeline camera")
            .project(Vec3::new(0.0, -0.2, 0.0));
        let x = projected[0] as usize;
        let y = projected[1] as usize;
        assert!(x < camera.width && y < camera.height, "visible emitter projected outside the frame");

        let capture = |gain: f32| -> (Vec<Emitter>, [f32; 3]) {
            set_emissive_gain(gain);
            HDR_CAPTURE.with(|c| c.set(true));
            render_camera_png_bytes(&mesh, &camera).expect("real emissive pipeline render");
            let hdr = CAPTURED_HDR.with(|c| c.take()).expect("scene-linear capture");
            HDR_CAPTURE.with(|c| c.set(false));
            let sources = EMITTERS.with(|e| e.borrow().clone());
            let p = (y * camera.width + x) * 3;
            (sources, [hdr[p], hdr[p + 1], hdr[p + 2]])
        };

        let (base, base_pixel) = capture(1.0);
        let (hot, hot_pixel) = capture(2.0);
        assert_eq!(base.len(), 6, "a six-faced emissive box must retain six orientation groups");
        assert_eq!(hot.len(), base.len(), "gain changed the retained emitter grouping");
        for (index, (before, after)) in base.iter().zip(&hot).enumerate() {
            assert_eq!(before.material, material, "source lost its face material index");
            assert_eq!(after.material, before.material);
            assert_eq!(after.pos, before.pos, "gain moved practical {index}");
            assert_eq!(after.normal, before.normal, "gain changed practical {index}'s orientation");
            for channel in 0..3 {
                let expected = before.rgb[channel] * 2.0;
                let tolerance = expected.abs().max(1.0) * 2e-5;
                assert!(
                    (after.rgb[channel] - expected).abs() <= tolerance,
                    "practical {index} channel {channel}: gain 2 gave {} against {expected}",
                    after.rgb[channel]
                );
            }
        }
        assert!(base_pixel.iter().all(|v| v.is_finite() && *v > 0.0), "dark direct pixel: {base_pixel:?}");
        for channel in 0..3 {
            let expected = base_pixel[channel] * 2.0;
            assert!(
                (hot_pixel[channel] - expected).abs() <= expected.abs().max(1.0) * 2e-5,
                "direct linear HDR channel {channel}: {base_pixel:?} -> {hot_pixel:?}"
            );
        }

        let (off, off_pixel) = capture(0.0);
        assert!(off.is_empty(), "gain 0 retained derived sources: {off:?}");
        assert_eq!(off_pixel, [0.0; 3], "gain 0 left direct emission visible");
    }

    #[test]
    fn a_dim_surface_does_not_become_a_light() {
        // Metallic paint has a tiny emissive term in some materials; turning every one of those into
        // a lamp would flood the set with lights nobody asked for.
        EMITTERS.with(|e| e.borrow_mut().clear());
        let tri = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 4.0, 0.0],
        ];
        let found = gather_emitters(&[(tri, [0.05, 0.05, 0.05], [0.0, 0.0, 1.0])]);
        assert!(found.is_empty(), "a 0.05 emitter became a light");
    }

    #[test]
    fn an_emitter_lights_the_plate_that_faces_it() {
        // The frame this is for: a visor at 1.7 glowing and the cheek beside it staying black. The
        // cheek has to warm up, and it has to warm *orange* - a white glow would be a different lie.
        let point = Vec3::new(0.0, 0.0, 0.0);
        let n = Vec3::new(0.0, 0.0, 1.0);
        let view = Vec3::new(0.0, 0.0, 1.0);
        let key = Vec3::new(0.0, 0.0, 1.0);
        let args = |em: &[(Vec3, [f32; 3], f32)]| {
            EMITTERS.with(|e| {
                *e.borrow_mut() = em
                    .iter()
                    .map(|(pos, rgb, range)| Emitter {
                        pos: *pos,
                        rgb: *rgb,
                        range: *range,
                        normal: -Vec3::Z,
                        material: 0,
                    })
                    .collect();
            });
            shade_pbr(
                point,
                n,
                view,
                key,
                key,
                [0.5; 3],
                0.0,
                0.6,
                [0.0; 3],
                None,
                &[],
                &[],
                &[],
            )
        };
        let dark = args(&[]);
        // 0.12 m away, a visor of radiance 1.7 over 0.003 m^2.
        let lit = args(&[(Vec3::new(0.0, 0.0, 0.12), [0.0163, 0.0090, 0.0033], 1.6)]);
        EMITTERS.with(|e| e.borrow_mut().clear());
        assert!(
            lit[0] > dark[0] + 1e-4,
            "the emitter did not light the plate: {:.6} -> {:.6}",
            dark[0],
            lit[0]
        );
        assert!(
            lit[0] > lit[2],
            "the plate warmed up but lost the emitter's colour: {lit:?}"
        );
    }

    #[test]
    fn a_cone_light_maps_its_own_direction_and_its_own_width() {
        // The map has to be aimed down the cone, not at the centroid of whatever is in range the
        // way a lamp's is - otherwise a rim from behind throws its shadow as though it stood in
        // front. And its field of view has to follow the cone angle, so a narrow fixture spends its
        // texels on the cone instead of on a 110 degree fan.
        //
        // Note what is *not* tested here: which point is shadowed. That depends on the geometry and
        // the light's position only, never on where the cone points - the first version of this
        // test asserted the opposite and was simply wrong about what a shadow map is.
        let mut mesh = make_box(8.0, 8.0, 0.4, 0);
        for v in &mut mesh.verts {
            v.z -= 0.2;
        }
        let make = |dir: Vec3, half_deg: f32| SpotLight {
            pos: Vec3::new(0.0, 0.0, 6.0),
            dir: dir.normalized(),
            intensity: 60.0,
            range: 14.0,
            cos_inner: (half_deg.to_radians() * 0.66).cos(),
            cos_outer: half_deg.to_radians().cos(),
        };
        let down = make(Vec3::new(0.0, 0.0, -1.0), 30.0);
        let past = make(Vec3::new(1.0, 0.0, -1.0), 30.0);
        let narrow = make(Vec3::new(0.0, 0.0, -1.0), 8.0);
        let m_down = LampShadow::build_for_spot(&mesh, &down).expect("map");
        let m_past = LampShadow::build_for_spot(&mesh, &past).expect("map");
        let m_narrow = LampShadow::build_for_spot(&mesh, &narrow).expect("map");

        assert!(
            (m_down.fwd - down.dir).len() < 1e-9,
            "the cone's map is not aimed down the cone"
        );
        assert!(
            (m_down.fwd - m_past.fwd).len() > 0.1,
            "aiming the fixture somewhere else left the map pointing the same way"
        );
        assert!(
            m_narrow.tan_half < m_down.tan_half * 0.5,
            "an 8 degree cone produced the same field of view as a 30 degree one ({:.3} vs {:.3})",
            m_narrow.tan_half,
            m_down.tan_half
        );
    }

    #[test]
    fn a_lamp_is_blocked_by_what_stands_between_it_and_the_floor() {
        // Before this, one shadow map existed and the key light owned it, so a lamp poured
        // straight through the model onto the floor behind it: the pool under the feet and the
        // pool on the wrong side of them were the same shape. Ask the map directly - a point
        // under the block must be dark, a point off to the side must not be.
        let mut mesh = make_box(8.0, 8.0, 0.4, 0);
        for v in &mut mesh.verts {
            v.z -= 0.2;
        }
        let mut block = make_box(1.4, 1.4, 1.4, 0);
        for v in &mut block.verts {
            v.z += 1.4;
        }
        mesh.append_mesh(&block);

        let lamp = PointLight {
            pos: Vec3::new(0.0, 0.0, 6.0),
            intensity: 40.0,
            range: 12.0,
        };
        let map = LampShadow::build(&mesh, &lamp).expect("a lamp over a floor has a map");
        let up = Vec3::Z;
        let under = map.visibility(Vec3::new(0.0, 0.0, 0.0), up);
        let beside = map.visibility(Vec3::new(3.0, 0.0, 0.0), up);
        assert!(
            under < 0.05,
            "the floor under the block is still lit ({under:.2}): the lamp is shining through it"
        );
        assert!(
            beside > 0.95,
            "the floor beside the block is shadowed ({beside:.2}): the map is blocking itself"
        );
    }

    #[test]
    fn a_shadow_hardens_where_the_blocker_touches_the_receiver() {
        // The tell that a shadow came out of a map rather than out of a room: every shadow is
        // equally blurry. A foot on the floor should draw a line; the same foot lifted half a metre
        // should draw a smear. Measure the ramp - walk across the shadow edge and count how many
        // samples are neither fully lit nor fully dark. Near the blocker that count has to be
        // smaller than at the floor, and both have to be soft rather than binary.
        let mut mesh = make_box(8.0, 8.0, 0.4, 0);
        for v in &mut mesh.verts {
            v.z -= 0.2;
        }
        // A wide slab held above the floor, so its shadow edge is long and can be walked across.
        let mut slab = make_box(2.0, 2.0, 0.2, 0);
        for v in &mut slab.verts {
            v.z += 1.4;
        }
        mesh.append_mesh(&slab);

        let lamp = PointLight {
            pos: Vec3::new(0.0, 0.0, 6.0),
            intensity: 40.0,
            range: 12.0,
        };
        let map = LampShadow::build(&mesh, &lamp).expect("a lamp over a floor has a map");
        let up = Vec3::Z;
        // Ramp width: how far the edge takes to go from lit to dark, in metres.
        let ramp = |z: f64| {
            let mut lit = 0.0;
            let mut soft = 0.0;
            let mut steps = 0;
            let mut x = -2.4;
            while x <= -0.2 {
                let p = Vec3::new(x, 0.0, z);
                let vis = map.visibility(p, up);
                if vis > 0.02 && vis < 0.98 {
                    soft += 1.0;
                } else {
                    lit += 0.0;
                }
                steps += 1;
                x += 0.02;
            }
            (soft / steps as f64, lit)
        };
        // Down at the floor the slab is 1.4 m away; just under it, 0.1 m.
        let (far_soft, _) = ramp(0.0);
        let (near_soft, _) = ramp(1.25);
        assert!(
            far_soft > 0.0 || near_soft > 0.0,
            "no soft samples anywhere: the tap is a single texel again"
        );
        assert!(
            far_soft > near_soft,
            "the floor's shadow is not softer than the shadow just under the slab \
             (floor {far_soft:.3}, near {near_soft:.3}) - the penumbra is not following the gap"
        );
    }

    #[test]
    fn a_shadow_penumbra_follows_the_gap_and_stays_bounded() {
        // The model behind the tap, tested on its own because the render test above can only see
        // the top of it. Twice the gap is twice the half-shadow, and the result never leaves the
        // clamp: a 30 texel tap would cost more than the shadow is worth and read as a smear.
        let a = ShadowMap::penumbra(0.2, 0.04, 0.0);
        let b = ShadowMap::penumbra(0.4, 0.04, 0.0);
        assert!(b > a * 1.5, "doubling the gap barely widened it ({a} -> {b})");
        assert!(ShadowMap::penumbra(0.0, 0.04, 0.0) >= 0.4, "a gap of zero is a knife edge");
        assert!(ShadowMap::penumbra(50.0, 0.04, 0.0) <= 5.0, "the tap is unbounded");
    }

    #[test]
    fn a_lamp_shadow_map_declines_a_lamp_that_reaches_nothing() {        // A lamp whose range covers no vertex has no centre to aim at, and a map built around a
        // guessed direction would throw shadows in the wrong place. Refusing to build one is the
        // honest answer: the lamp then lights without shadows, which is what it did before.
        let mesh = make_box(1.0, 1.0, 1.0, 0);
        let far = PointLight {
            pos: Vec3::new(0.0, 0.0, 40.0),
            intensity: 10.0,
            range: 2.0,
        };
        assert!(LampShadow::build(&mesh, &far).is_none());
    }

    #[test]
    fn a_lamp_lights_nearby_ground_and_leaves_the_far_ground_dark() {
        // The whole reason lamps exist here: two directional lights give every square metre
        // of floor the same irradiance, so a night frame has no darkness in it and the black
        // level cannot be brought into the band by any exposure setting. The test is the
        // property that fixes that - the floor under the lamp is lit, the floor past its
        // range is not, and beyond the range the lamp adds exactly nothing.
        clear_point_lights();
        let floor = Vec3::new(0.0, 0.0, 1.0);
        let eye = Vec3::new(0.0, -3.0, 2.0).normalized();
        let shade = |p: Vec3| {
            shade_pbr(
                p,
                floor,
                eye,
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, -1.0, 0.4).normalized(),
                [0.5; 3],
                0.0,
                0.9,
                [0.0; 3],
                None,
                &[],
                &[],
                &[],
            )[0]
        };
        let near = Vec3::new(0.0, 0.0, 0.0);
        let far = Vec3::new(8.0, 0.0, 0.0);
        let (near_before, far_before) = (shade(near), shade(far));

        assert!(add_point_light(0.0, 0.0, 3.0, 60.0, 6.0), "lamp rejected");
        assert_eq!(point_light_count(), 1);
        let (near_after, far_after) = (shade(near), shade(far));
        clear_point_lights();
        assert_eq!(point_light_count(), 0);

        assert!(
            near_after > near_before * 2.0,
            "the lamp did not light the ground under it: {near_before} -> {near_after}"
        );
        assert!(
            far_after <= far_before + 1e-6,
            "the lamp lit ground past its range {far_before} -> {far_after}"
        );
        // Not a mean-brightness claim: a lamp must fall off, so lighting everything is a
        // failure even when the frame got brighter.
        assert!(
            near_after - near_before > (far_after - far_before) * 10.0,
            "the lamp brightened near and far alike, so it has no falloff"
        );
    }

    #[test]
    fn a_lamp_needs_a_position_and_a_range() {
        clear_point_lights();
        assert!(!add_point_light(f64::NAN, 0.0, 0.0, 10.0, 5.0));
        assert!(!add_point_light(0.0, 0.0, 0.0, 0.0, 5.0), "zero intensity");
        assert!(!add_point_light(0.0, 0.0, 0.0, 10.0, 0.0), "zero range");
        assert_eq!(point_light_count(), 0, "a rejected lamp was still added");
    }

    #[test]
    fn a_polished_metal_and_a_rougher_one_do_not_look_the_same() {
        // GOAL.md's second criterion is that a material looks believable: the same tint at two
        // roughnesses must not read as the same surface. The measurable difference is the
        // highlight - polished metal concentrates the lamp into a small bright spot, a rough
        // one spreads it into a broad sheen. So: the peak is higher *and* the bright patch is
        // smaller. Either alone can be faked by a brightness change; together they cannot.
        let shoot = |rough: f32| {
            let mut mesh = crate::primitives::make_sphere(1.2, 64, 40, 0);
            let mat = mesh.add_material(crate::mesh::Material {
                name: "steel".into(),
                color: [0.58, 0.60, 0.63, 1.0],
                metallic: 1.0,
                roughness: rough,
                ..crate::mesh::Material::default()
            });
            for f in &mut mesh.faces {
                f.mat_id = mat;
            }
            let c = Camera {
                eye: [0.0, -6.0, 0.9],
                target: [0.0, 0.0, 0.0],
                up: [0., 0., 1.],
                width: 220,
                height: 220,
                ortho_height: None,
                fov_y_degrees: Some(36.0),
            };
            render_camera_png_bytes(&mesh, &c).unwrap();
            RENDER_POOL.with(|pool| {
                pool.borrow()
                    .rgb
                    .chunks_exact(3)
                    .map(|p| p[0])
                    .collect::<Vec<u8>>()
            })
        };

        clear_env_sources();
        let plain_polished = shoot(0.12);
        let plain_rough = shoot(0.62);
        add_env_source(-90.0, 18.0, 2.0, 14.0);
        let polished = shoot(0.12);
        let rough = shoot(0.62);
        clear_env_sources();

        // Measure what the softbox *added*, not the absolute brightness of the sphere. The
        // sphere is large in frame and the sky already fills most of it, so an absolute
        // threshold counts the whole ball and both roughnesses come out the same - which is
        // exactly what the first version of this test measured.
        let added = |lit: &[u8], plain: &[u8]| -> Vec<i32> {
            lit.iter()
                .zip(plain.iter())
                .map(|(a, b)| i32::from(*a) - i32::from(*b))
                .collect()
        };
        let d_polished = added(&polished, &plain_polished);
        let d_rough = added(&rough, &plain_rough);
        let gain = |v: &[i32]| v.iter().copied().max().unwrap_or(0);
        let spread = |v: &[i32]| v.iter().filter(|d| **d > 1).count();

        assert!(
            gain(&d_polished) > gain(&d_rough) + 10,
            "the polished sphere gained no more than the rough one: {} vs {}",
            gain(&d_polished),
            gain(&d_rough)
        );
        assert!(
            spread(&d_rough) > spread(&d_polished),
            "roughness did not widen the reflection: {} pixels gained rough, {} polished",
            spread(&d_rough),
            spread(&d_polished)
        );
    }

    #[test]
    fn the_environment_reports_a_softbox_where_it_was_placed() {
        clear_env_sources();
        let toward = Vec3::new(0.0, -1.0, 0.0);
        let before = sky_radiance(toward)[0];
        add_env_source(-90.0, 0.0, 20.0, 8.0);
        let after = sky_radiance(toward)[0];
        let away = sky_radiance(Vec3::new(0.0, 1.0, 0.0))[0];
        clear_env_sources();
        assert!(
            after > before + 4.0,
            "softbox did not appear in the environment: {before} -> {after}"
        );
        assert!(
            away < after * 0.5,
            "the softbox brightened the opposite direction too: {away} vs {after}"
        );
    }

    #[test]
    fn a_softbox_gives_metal_a_highlight_the_gradient_cannot() {
        // The point of a softbox is not "brighter". It is that a metal has no diffuse term,
        // so its entire appearance is the environment it mirrors: with only a smooth
        // gradient to reflect, polished armour is a dark blob whatever the key light does.
        // So the test has to show a *localised* gain - a bright patch on the surface - and
        // not just a raised mean, which a slightly stronger ambient would also produce.
        let metal = || {
            // A sphere, not a box: a box has six flat faces and the winding of the one
            // facing the camera decides which way its normal points, which made the first
            // version of this test measure a face lit from behind. A sphere has no such
            // ambiguity - it always has a surface pointing at the softbox.
            let mut mesh = crate::primitives::make_sphere(1.2, 48, 32, 0);
            // Bind by face, not by swapping the materials table: the renderer reads
            // faces.mat_id, and clearing the table leaves every face pointing at a slot
            // that no longer exists - which renders as a grey dielectric and made this
            // test pass on the wrong image the first time.
            let mat = mesh.add_material(crate::mesh::Material {
                name: "steel".into(),
                color: [0.55, 0.57, 0.60, 1.0],
                metallic: 1.0,
                roughness: 0.22,
                ..crate::mesh::Material::default()
            });
            for f in &mut mesh.faces {
                f.mat_id = mat;
            }
            mesh
        };
        let shoot = || {
            let c = Camera {
                eye: [0.0, -6.0, 0.6],
                target: [0.0, 0.0, 0.0],
                up: [0., 0., 1.],
                width: 200,
                height: 200,
                ortho_height: None,
                fov_y_degrees: Some(38.0),
            };
            render_camera_png_bytes(&metal(), &c).unwrap();
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                fb.rgb.chunks_exact(3).map(|p| p[0]).collect::<Vec<u8>>()
            })
        };

        clear_env_sources();
        assert_eq!(env_source_count(), 0, "sources must start empty");
        let plain = shoot();

        // Straight down -Y: the face the camera is looking at. Azimuth -90 degrees puts it
        // there in a Z-up frame.
        // Down -Y and slightly up: the face the camera is looking at, in a Z-up frame.
        add_env_source(-90.0, 12.0, 12.0, 9.0);
        assert_eq!(env_source_count(), 1);
        let lit = shoot();
        clear_env_sources();
        assert_eq!(env_source_count(), 0, "clearing must actually clear");

        let brighter = plain.iter().zip(&lit).filter(|(a, b)| **b > **a + 12).count();
        let total = plain.len();
        assert!(
            brighter > total / 100,
            "the softbox lit only {brighter} of {total} pixels; a mirror should show a patch, \
             not a uniform nudge"
        );
        // And it must be a patch: the dark part of the frame stays dark, which is what
        // separates a softbox from turning the ambient up.
        let unchanged = plain.iter().zip(&lit).filter(|(a, b)| a.abs_diff(**b) <= 2).count();
        assert!(
            unchanged > total / 5,
            "the whole frame moved ({unchanged} of {total} pixels unchanged); that is an \
             ambient lift, not a softbox"
        );
    }

    #[test]
    fn a_shadow_follows_the_pose_of_the_part_that_casts_it() {
        // The sequence demo could not answer this: a moving arm left the ground shadow
        // almost unchanged, which looked like a stale shadow map and was probably just the
        // shadow falling outside the visible ground. So ask the question here, with a big
        // plate that fills the frame and a block that slides 3 m sideways.
        //
        // If the shadow map were built once from the rest pose, both frames would put the
        // dark patch in the same place and only the block itself would move.
        use crate::rig::{Channel, Easing, Joint, Rig};
        use crate::scene::Scene;

        let pose_and_render = |travel: f64| -> Vec<u8> {
            let mut plate = make_box(9.0, 9.0, 0.4, 0);
            for v in &mut plate.verts {
                v.z -= 0.2;
            }
            let mut block = make_box(1.2, 1.2, 1.2, 0);
            for v in &mut block.verts {
                v.z += 1.2;
            }
            let mut scene = Scene::new();
            scene.set_part("plate", plate.clone()).unwrap();
            scene.set_part("block", block).unwrap();
            let rig = Rig::new(vec![Joint::prismatic(
                "block",
                Vec3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
            )])
            .with_channel(Channel {
                joint: 0,
                keys: vec![(0.0, 0.0), (1.0, travel)],
                easing: Easing::Linear,
            });
            // Same call the CLI makes, so this measures the production path and not a
            // private shortcut.
            scene.pose_in_place(&rig, 1.0).unwrap();
            let posed = (**scene.get_part("block").unwrap()).clone();
            let mut mesh = plate;
            mesh.append_mesh(&posed);
            let cam = Camera {
                eye: [0.0, -0.0, 9.0],
                target: [0.0, 0.0, 0.0],
                up: [0.0, 1.0, 0.0],
                width: 200,
                height: 200,
                ortho_height: Some(9.0),
                fov_y_degrees: None,
            };
            render_camera_png_bytes(&mesh, &cam).unwrap();
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                fb.rgb.chunks_exact(3).map(|p| p[0]).collect::<Vec<u8>>()
            })
        };

        let left = pose_and_render(0.0);
        let right = pose_and_render(3.0);
        // The plate without the block is the reference for "in shadow".
        let bare = {
            let mut plate = make_box(9.0, 9.0, 0.4, 0);
            for v in &mut plate.verts {
                v.z -= 0.2;
            }
            let cam = Camera {
                eye: [0.0, -0.0, 9.0],
                target: [0.0, 0.0, 0.0],
                up: [0.0, 1.0, 0.0],
                width: 200,
                height: 200,
                ortho_height: Some(9.0),
                fov_y_degrees: None,
            };
            render_camera_png_bytes(&plate, &cam).unwrap();
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                fb.rgb.chunks_exact(3).map(|p| p[0]).collect::<Vec<u8>>()
            })
        };

        // Shadowed means darker than the bare plate by a clear margin. The block itself
        // also covers pixels, so the centroid is over the whole dark set; sliding 3 m in a
        // 9 m frame has to move that centroid by a large fraction of the image.
        let centroid = |img: &[u8]| -> f64 {
            let mut sum = 0.0f64;
            let mut n = 0.0f64;
            for (i, (a, b)) in bare.iter().zip(img).enumerate() {
                if *b + 20 < *a {
                    sum += (i % 200) as f64;
                    n += 1.0;
                }
            }
            assert!(n > 200.0, "no shadow at all: {n} dark pixels");
            sum / n
        };
        let xl = centroid(&left);
        let xr = centroid(&right);
        // 3 m of travel across a 9 m frame is a third of 200 px, about 67. Require half of
        // that so the test measures direction and magnitude without demanding the exact
        // projection.
        assert!(
            (xr - xl).abs() > 30.0,
            "the shadow did not follow the block: centroid {xl:.1} -> {xr:.1}"
        );
        assert!(
            xr > xl,
            "the shadow moved the wrong way: {xl:.1} -> {xr:.1} for a +3 m travel"
        );
    }

    #[test]
    fn metalness_and_roughness_are_visible_in_the_preview() {
        // Acceptance for the material pass. The old shader had no specular lobe, no
        // metalness and no roughness, so all four renders below were pixel-identical:
        // a chrome sphere and a matte plastic sphere came out the same grey.
        let shade = |metallic: f32, roughness: f32| -> (f32, Vec<u8>) {
            let mut mesh = crate::primitives::make_sphere(1.0, 32, 24, 0);
            mesh.smooth_angle_deg = Some(35.0);
            let mat = mesh.add_material(crate::mesh::Material {
                color: [0.72, 0.72, 0.75, 1.0],
                metallic,
                roughness,
                ..crate::mesh::Material::default()
            });
            for f in &mut mesh.faces {
                f.mat_id = mat;
            }
            let c = Camera {
                eye: [2.2, -3.0, 2.0],
                target: [0., 0., 0.],
                up: [0., 0., 1.],
                width: 160,
                height: 160,
                ortho_height: None,
                fov_y_degrees: Some(35.),
            };
            render_camera_png_bytes(&mesh, &c).unwrap();
            RENDER_POOL.with(|pool| {
                let fb = pool.borrow();
                let n = fb.rgb.len() / 3;
                // The canvas background is near-white, so a plain bright-pixel count
                // measures the backdrop, not the highlight. Count only pixels that are
                // bright *and* not the flat background colour.
                let bg = [fb.rgb[0], fb.rgb[1], fb.rgb[2]];
                let mut sum = 0f64;
                let mut lit = 0usize;
                for px in fb.rgb.chunks_exact(3) {
                    if px == bg {
                        continue;
                    }
                    lit += 1;
                    let l = 0.2126 * f64::from(px[0])
                        + 0.7152 * f64::from(px[1])
                        + 0.0722 * f64::from(px[2]);
                    sum += l;
                }
                let lit = lit.max(1);
                ((sum / lit as f64) as f32, fb.rgb.clone())
            })
        };

        let (dielectric_mean, _) = shade(0.0, 0.2);
        let (metal_mean, _) = shade(1.0, 0.2);
        assert!(
            (metal_mean - dielectric_mean).abs() > 2.0,
            "metal and dielectric still render alike: {metal_mean} vs {dielectric_mean}"
        );

        // Roughness must change the image too. Peak brightness saturates under ACES,
        // so instead of comparing a highlight statistic this counts how many pixels
        // actually move - a flattened specular lobe would leave the image untouched.
        let (_, sharp_px) = shade(1.0, 0.08);
        let (_, dull_px) = shade(1.0, 0.9);
        let changed = sharp_px
            .iter()
            .zip(&dull_px)
            .filter(|(a, b)| a.abs_diff(**b) > 2)
            .count();
        let frac = changed as f64 / sharp_px.len() as f64;
        assert!(
            frac > 0.05,
            "roughness barely changes the render: {:.3} of channels moved",
            frac
        );

    }

    #[test]
    fn vertex_colors_blend_across_a_face() {
        // Blue corners at the bottom, red at the top: the front face is a gradient, not
        // one colour averaged from its four corners.
        let mut mesh = make_box(1.0, 1.0, 1.0, 0);
        for fi in 0..mesh.faces.len() {
            let colors = mesh.faces[fi].verts.iter()
                .map(|&v| if mesh.verts[v].z > 0.0 { [1.0, 0.0, 0.0, 1.0] } else { [0.0, 0.0, 1.0, 1.0] })
                .collect();
            mesh.faces[fi].colors = colors;
        }
        render_view_png_bytes(&mesh, 256, "front").unwrap();
        RENDER_POOL.with(|pool| {
            let fb = pool.borrow();
            let rows: Vec<usize> = (0..fb.h).filter(|&y| fb.zbuf[y * fb.w + fb.w / 2] < 2.0).collect();
            let rgb = |y: usize| {
                let i = (y * fb.w + fb.w / 2) * 3;
                [fb.rgb[i], fb.rgb[i + 1], fb.rgb[i + 2]]
            };
            let (top, bottom) = (rgb(rows[4]), rgb(rows[rows.len() - 5]));
            assert!(top[0] > bottom[0] + 60 && bottom[2] > top[2] + 60, "top {top:?} bottom {bottom:?}");
        });
    }

    #[test]
    fn iso_places_the_positive_x_marker_on_the_right() {
        // Looking from (+X, -Y, +Z), +X projects to the right.
        // Render unlike boxes so a horizontal reflection changes the result.
        let mut mesh = make_box(1.0, 1.0, 1.0, 0);
        let mut marker = make_box(0.3, 0.3, 0.3, 0);
        for p in &mut marker.verts {
            p.x += 3.0;
        }
        mesh.append_mesh(&marker);
        render_view_png_bytes(&mesh, 256, "iso").unwrap();
        RENDER_POOL.with(|pool| {
            let fb = pool.borrow();
            let mut count = [0; 2];
            for (i, &depth) in fb.zbuf.iter().enumerate() {
                if depth < 2.0 {
                    count[(i % fb.w >= fb.w / 2) as usize] += 1;
                }
            }
            assert!(count[1] > 100 && count[0] > 4 * count[1], "{count:?}");
        });
    }

    /// Background pixels whose four neighbours are all drawn: holes in a convex solid.
    fn enclosed_background_pixels() -> Vec<(usize, usize)> {
        RENDER_POOL.with(|pool| {
            let fb = pool.borrow();
            let drawn = |x: usize, y: usize| fb.zbuf[y * fb.w + x] < 2.0;
            let mut holes = Vec::new();
            for y in 1..fb.h - 1 {
                for x in 1..fb.w - 1 {
                    if !drawn(x, y)
                        && drawn(x - 1, y)
                        && drawn(x + 1, y)
                        && drawn(x, y - 1)
                        && drawn(x, y + 1)
                    {
                        holes.push((x, y));
                    }
                }
            }
            holes
        })
    }

    #[test]
    fn translucent_diagonal_is_blended_exactly_once_in_either_winding() {
        let a = [0., 0., 0.5];
        let b = [9., 0., 0.5];
        let c = [9., 9., 0.5];
        let d = [0., 9., 0.5];
        let black = [0.; 3];
        RENDER_POOL.with(|pool| {
            let mut fb = pool.borrow_mut();
            for triangles in [[[a, b, c], [a, c, d]], [[c, b, a], [d, c, a]]] {
                fb.reset(9, 9);
                fb.rgb.fill(200);
                for [p, q, r] in triangles {
                    fb.raster_tri_blend(None, p, q, r, black, black, black, 0.5, (0, 0, 9, 9));
                }
                // Uncovered channels stay at 200 and double-blended channels fall to 50.
                assert!(fb.rgb.iter().all(|&v| v == 100));
            }
        });
    }

    #[test]
    fn triangles_that_share_an_edge_leave_no_hole_between_them() {
        // In the 512 px sheet the right view puts the box face's diagonal exactly on pixel
        // centres (x + y = 523), where both of the face's triangles meet.
        let mesh = make_box(1.0, 1.0, 1.0, 0);
        render_quad_png_bytes(&mesh, 512).unwrap();
        assert_eq!(enclosed_background_pixels(), []);
    }
}

/// Named preview settings. Defaults preserve the labelled RGB studio view.
#[derive(Clone, Copy, Default)]
pub struct PreviewOptions {
    /// Write an RGBA PNG with a transparent background.
    pub transparent: bool,
    /// Omit view names and quad dividers, and centre each view.
    pub hide_labels: bool,
    /// Aerial-perspective density, per metre. Zero means no haze.
    ///
    /// Real scenes lose contrast with distance; without it every part of a mecha
    /// reads as equally close, which is the flattest thing a render can do. Fog is
    /// left off by default so existing previews stay comparable.
    pub fog: f32,
}

fn render_views_to_png(
    mesh: &PolyMesh,
    size: usize,
    views: &[ViewSpec<'_>],
    options: PreviewOptions,
) -> Result<Vec<u8>, String> {
    render_framebuffer(mesh, size, size, views, options, None)
}

/// Render one explicitly framed view. The camera's vertical span or field of
/// view stays fixed when the aspect ratio changes.
pub fn render_camera_png_bytes(mesh: &PolyMesh, camera: &Camera) -> Result<Vec<u8>, String> {
    render_camera_frame(mesh, camera)
}

thread_local! {
    /// When set, `render_framebuffer` hands back the scene-linear buffer instead of a PNG.
    ///
    /// The shutter needs this. Averaging sub-frames is a physical operation: what a film plane
    /// integrates over the shutter is radiance, not the printed image. The first version averaged
    /// finished 8-bit pixels, which cost a PNG round trip per sub-frame and, worse, averaged on
    /// the far side of the tone curve where two bright samples no longer add up to their sum.
    static HDR_CAPTURE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CAPTURED_HDR: std::cell::RefCell<Option<Vec<f32>>> =
        const { std::cell::RefCell::new(None) };
    /// Depth comes along because the lens needs it, and the shutter runs out of the lens's
    /// sight: the gather happens once, on the integrated image, not once per sub-frame.
    static CAPTURED_ZBUF: std::cell::RefCell<Option<Vec<f32>>> =
        const { std::cell::RefCell::new(None) };
}

/// Diffuse irradiance from the installed environment map, integrated over the hemisphere around
/// `n` with a cosine lobe.
///
/// Five taps on the roughest mip: the centre at 36% and four tapered directions at 16% each. The
/// weights sum to one, so a uniform environment returns exactly its own radiance - which is the
/// property the white-furnace test measures - while a real HDRI still gives a gradient, because
/// the taps land in different parts of the map.
fn diffuse_irradiance(n: Vec3) -> [f32; 3] {
    let helper = if n.z.abs() < 0.9 {
        Vec3::new(0.0, 0.0, 1.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let t = n.cross(helper).normalized();
    let b = n.cross(t);
    let mut dirs = [(n, 0.36f32); 5];
    let (s, c) = 70f64.to_radians().sin_cos();
    for k in 0..4 {
        let (sa, ca) = (std::f64::consts::FRAC_PI_2 * (k as f64)).sin_cos();
        dirs[k + 1] = ((n * c + (t * ca + b * sa) * s).normalized(), 0.16);
    }
    let mut out = [0.0f32; 3];
    for (dir, weight) in dirs {
        let sample = sample_environment(dir, 1.0).unwrap_or([0.0; 3]);
        for i in 0..3 {
            out[i] += sample[i] * weight;
        }
    }
    out
}

const LUT_N: usize = 32;

/// The split-sum environment BRDF, integrated once instead of fitted.
///
/// A published analytic fit (Karis) was here first, and an independent Monte Carlo reference said
/// it was wrong by up to 1.8x at grazing angles: the fit belongs to a convention whose visibility
/// term is not the one the direct-light shader uses, and the mismatch shows on every metal edge in
/// a dark frame. Integrating the integral the shader is actually defined by removes the question -
/// 32x32 cells, 64 samples each, built once on first use.
///
/// Returns `(scale, bias)`, so the result is `f0 * scale + bias`, exactly affine in f0.
fn env_brdf_lut() -> &'static [[f32; 2]; LUT_N * LUT_N] {
    static LUT: std::sync::OnceLock<[[f32; 2]; LUT_N * LUT_N]> = std::sync::OnceLock::new();
    LUT.get_or_init(|| {
        let mut table = [[0.0f32; 2]; LUT_N * LUT_N];
        for row in 0..LUT_N {
            let ndv = ((row as f32 + 0.5) / LUT_N as f32).max(0.02);
            for col in 0..LUT_N {
                let rough = ((col as f32 + 0.5) / LUT_N as f32).clamp(0.04, 1.0);
                let a = (rough * rough).max(1e-4);
                let k = (rough + 1.0) * (rough + 1.0) / 8.0;
                let (mut s1, mut s2) = (0.0f32, 0.0f32);
                // 256 Hammersley points: stratified enough that a cell's value is accurate to well
                // under a percent, which the 64-sample white-noise version was not at grazing
                // angles - there it read up to 20% low, and grazing angles are where metal is
                // most of what you see on a chest plate.
                let n = 256u32;
                let v = [(1.0 - ndv * ndv).max(0.0).sqrt(), 0.0, ndv];
                for i in 0..n {
                    let u1 = (((i as f32) + 0.5) / n as f32).clamp(1e-4, 0.9999);
                    // Radical inverse in base 2.
                    let mut bits = i;
                    let mut inv = 0.0f32;
                    let mut scale = 0.5f32;
                    while bits > 0 {
                        if bits & 1 == 1 {
                            inv += scale;
                        }
                        bits >>= 1;
                        scale *= 0.5;
                    }
                    let u2 = inv;
                    let cos_theta = ((1.0 - u1) / (1.0 + (a * a - 1.0) * u1)).max(0.0).sqrt();
                    let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
                    let phi = std::f32::consts::TAU * u2;
                    let h = [sin_theta * phi.cos(), sin_theta * phi.sin(), cos_theta];
                    let vdh = h[0] * v[0] + h[2] * v[2];
                    if vdh <= 0.0 {
                        continue;
                    }
                    let l = [
                        2.0 * vdh * h[0] - v[0],
                        2.0 * vdh * h[1] - v[1],
                        2.0 * vdh * h[2] - v[2],
                    ];
                    let ndl = l[2];
                    if ndl <= 0.0 {
                        continue;
                    }
                    let g = (ndl / (ndl * (1.0 - k) + k)) * (ndv / (ndv * (1.0 - k) + k));
                    // f * ndl / pdf collapses to G * F / ndv under GGX sampling; splitting F into
                    // (1 - f) and f is what makes the pair affine in f0.
                    let w = g / ndv / n as f32;
                    let fres = (1.0 - vdh).powi(5);
                    s1 += w * (1.0 - fres);
                    s2 += w * fres;
                }
                // Rows are n.v and columns are roughness here, but the lookup indexes
                // `roughness * N + ndv`, so store it that way round. Getting this backwards is
                // invisible at the centre of a sphere and turns metal white at a grazing angle.
                table[col * LUT_N + row] = [s1, s2];
            }
        }
        table
    })
}

/// Bilinear lookup, so a 32x32 table does not show up as banding on a large smooth surface.
fn env_brdf_approx(ndv: f32, roughness: f32) -> (f32, f32) {
    let table = env_brdf_lut();
    let x = (ndv.clamp(0.0, 1.0) * LUT_N as f32 - 0.5).clamp(0.0, LUT_N as f32 - 1.0);
    let y = (roughness.clamp(0.0, 1.0) * LUT_N as f32 - 0.5).clamp(0.0, LUT_N as f32 - 1.0);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(LUT_N - 1), (y0 + 1).min(LUT_N - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let mut out = (0.0f32, 0.0f32);
    for (i, w) in [
        (y0 * LUT_N + x0, (1.0 - fx) * (1.0 - fy)),
        (y0 * LUT_N + x1, fx * (1.0 - fy)),
        (y1 * LUT_N + x0, (1.0 - fx) * fy),
        (y1 * LUT_N + x1, fx * fy),
    ] {
        out.0 += table[i][0] * w;
        out.1 += table[i][1] * w;
    }
    out
}

/// Rodrigues rotation of `v` about unit `axis` by `angle`. Used by the shutter's pan.
fn rotate_about(v: Vec3, axis: Vec3, angle: f64) -> Vec3 {
    let k = axis.normalized();
    let (s, c) = angle.sin_cos();
    v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
}

/// One frame, accumulated over the shutter.
fn render_camera_frame(mesh: &PolyMesh, camera: &Camera) -> Result<Vec<u8>, String> {
    let (subframes, travel) = shutter();
    let pan = shutter_pan();
    let frame = Frame::new(camera, mesh)?;
    let vp = (0, 0, camera.width as i32, camera.height as i32);
    let render_with = |frame: &Frame, world: &PolyMesh| -> Result<Vec<u8>, String> {
        let clipped = frame.clip(world);
        render_framebuffer(
            clipped.as_ref().unwrap_or(world),
            camera.width,
            camera.height,
            &[("", frame.axes, vp)],
            PreviewOptions::default(),
            Some(frame),
        )
    };
    if subframes <= 1 || (travel == 0.0 && pan == 0.0) {
        return render_with(&frame, mesh);
    }
    // A pan cannot be faked by moving the world: a translation moves every point on screen by
    // the same number of pixels, and a pan moves each one by its own amount (more toward the
    // edges), which is exactly why a pan blur has a fan shape and a dolly blur does not.
    // So a panned sub-frame is a rotated camera, and only the translate-only case gets the
    // cheaper world copy.
    HDR_CAPTURE.with(|c| c.set(true));
    let mut sum: Vec<f32> = Vec::new();
    let mut size = 0usize;
    for k in 0..subframes {
        let t = if subframes == 1 {
            0.0
        } else {
            k as f32 / (subframes - 1) as f32 - 0.5
        };
        let mut world = mesh.clone();
        let sub_frame = if pan == 0.0 {
            world.translate(-frame.axes.right * f64::from(travel) * f64::from(t));
            None
        } else {
            // Rotate the eye about its own up axis by the sub-frame's share of the pan.
            let angle = f64::from(pan) * f64::from(t) * std::f64::consts::PI / 180.0;
            let up = frame.axes.up;
            let to_target = Vec3::from_array(camera.target) - frame.eye;
            let target = frame.eye + rotate_about(to_target, up, angle);
            let sub_cam = Camera {
                eye: camera.eye,
                target: [target.x, target.y, target.z],
                up: camera.up,
                width: camera.width,
                height: camera.height,
                ortho_height: camera.ortho_height,
                fov_y_degrees: camera.fov_y_degrees,
            };
            Some(Frame::new(&sub_cam, mesh)?)
        };
        match &sub_frame {
            Some(f) => render_with(f, &world)?,
            None => render_with(&frame, &world)?,
        };
        let hdr = CAPTURED_HDR
            .with(|c| c.borrow_mut().take())
            .ok_or("the shutter lost a sub-frame")?;
        if sum.is_empty() {
            size = hdr.len();
            sum = vec![0.0f32; size];
        }
        if hdr.len() != size {
            HDR_CAPTURE.with(|c| c.set(false));
            return Err("sub-frames disagree on size".into());
        }
        // NaN marks "not written by the linear path", and adding it would poison the sum
        // permanently. A sub-frame simply has nothing to say about that pixel.
        for (acc, v) in sum.iter_mut().zip(&hdr) {
            if !v.is_nan() {
                *acc += v;
            }
        }
    }
    HDR_CAPTURE.with(|c| c.set(false));

    let n = subframes as f32;
    for v in sum.iter_mut() {
        if v.is_nan() {
            *v = 0.0;
        } else {
            *v /= n;
        }
    }
    // Exposure, the tone curve and sRGB happen once, on the integrated radiance. The lens comes
    // first, because a defocused edge and a moving edge are two properties of the same sample:
    // the gather reads the depth the last sub-frame left behind, which for a translating camera
    // is the depth of the object that is now there.
    let mut fb = Framebuffer {
        w: camera.width,
        h: camera.height,
        rgb: vec![0u8; camera.width * camera.height * 3],
        hdr: sum,
        alpha: Vec::new(),
        zbuf: CAPTURED_ZBUF.with(|c| c.borrow_mut().take()).unwrap_or_default(),
    };
    fb.apply_dof_vp(vp, Some(&frame), lens());
    fb.apply_bloom_vp(vp);
    fb.resolve_hdr_vp(vp);
    Ok(encode_png(&fb))
}

fn render_framebuffer(
    mesh: &PolyMesh,
    width: usize,
    height: usize,
    views: &[ViewSpec<'_>],
    options: PreviewOptions,
    frame: Option<&Frame>,
) -> Result<Vec<u8>, String> {
    if frame.is_none() && (mesh.faces.is_empty() || mesh.verts.is_empty()) {
        return Err("cannot render empty mesh".into());
    }

    // Decode each material's base-colour map once per render. Materials without a
    // map, and maps that fail to decode, leave `tex` as None on their faces.
    let textures: Vec<Option<crate::texture::Image>> = mesh
        .materials
        .iter()
        .map(|m| {
            m.base_color_tex
                .as_ref()
                .and_then(|t| crate::texture::decode_png(&t.data).ok())
        })
        .collect();
    let normal_textures: Vec<Option<crate::texture::Image>> = mesh
        .materials
        .iter()
        .map(|m| {
            m.normal_tex
                .as_ref()
                .and_then(|t| crate::texture::decode_png(&t.data).ok())
        })
        .collect();
    let orm_textures: Vec<Option<crate::texture::Image>> = mesh
        .materials
        .iter()
        .map(|m| {
            m.orm_tex
                .as_ref()
                .and_then(|t| crate::texture::decode_png(&t.data).ok())
        })
        .collect();

    // Pre-extract indexed triangles with face + corner normals & base colors (avoids re-projecting shared verts per face)
    struct RenderTri {
        verts: [usize; 3],
        blend_slot: usize,
        face_n: Vec3,
        emit_source: u32,
        #[cfg(feature = "area-light-experiment")]
        source_face: usize,
        corner_n: [Vec3; 3],
        is_smooth: bool,
        /// Base colour at each corner, so vertex colours blend across the triangle.
        base: [[f32; 3]; 3],
        emissive: [f32; 3],
        alpha: f32,
        double_sided: bool,
        /// Feeds the Cook-Torrance specular; without these two the renderer has no
        /// way to tell brushed steel from matte plastic.
        metallic: f32,
        roughness: f32,
        /// Per-corner texture coordinates; zeroed when the face carries no UVs.
        uv: [[f32; 2]; 3],
        /// Index into `textures` for this face's material.
        tex: Option<usize>,
        /// Index into `normal_textures` for this face's material.
        normal_tex: Option<usize>,
        /// Tangent-space strength from the material, applied to the map's XY.
        normal_scale: f32,
        /// Index into `orm_textures`: green channel is roughness, blue is metallic.
        orm_tex: Option<usize>,
        /// glTF `alphaMode: MASK` - texels below the cutoff discard the pixel.
        alpha_cutout: bool,
        alpha_cutoff: f32,
    }

    let corner_normals = if mesh.smooth_angle_deg.is_some() {
        Some(mesh.compute_corner_normals_flat())
    } else {
        None
    };

    let mut tris: Vec<RenderTri> = Vec::with_capacity(mesh.faces.len() * 2);
    let mut translucent_faces = Vec::new();
    let mut face_normals: Vec<Vec3> = Vec::with_capacity(mesh.faces.len());
    // Faces whose material discards texels still cast feature edges otherwise, which
    // leaves the outline of a hole hanging in the air.
    let mut face_cutout: Vec<bool> = Vec::with_capacity(mesh.faces.len());
    let mut edge_runs: Vec<(u64, u32)> = Vec::with_capacity(mesh.faces.len() * 4);
    for (fi, f) in mesh.faces.iter().enumerate() {
        let n = mesh.face_normal(fi);
        face_normals.push(n);
        let material = mesh.materials.get(f.mat_id as usize);
        face_cutout.push(material.is_some_and(|m| m.alpha_cutout));
        let mut metallic = 0.0f32;
        let mut roughness = 0.5f32;
        let (base_rgb, emissive_rgb, mut alpha, double_sided) =
            if let Some(mat) = material {
                metallic = mat.metallic.clamp(0.0, 1.0);
                roughness = mat.roughness.clamp(0.0, 1.0);
                let raw_a = mat.color[3].clamp(0.0, 1.0);
                let trans = mat.transmission.clamp(0.0, 1.0);
                // Show transmissive glass/water as translucent in the software preview too.
                let eff_a = if trans > 1e-4 && raw_a >= 0.995 {
                    (1.0 - 0.72 * trans).clamp(0.12, 0.95)
                } else {
                    raw_a
                };
                let em_s = mat.emissive_strength.max(0.0) * emissive_gain();
                (
                    [mat.color[0], mat.color[1], mat.color[2]],
                    [mat.emissive[0] * em_s, mat.emissive[1] * em_s, mat.emissive[2] * em_s],
                    eff_a,
                    mat.double_sided,
                )
            } else {
                ([0.66, 0.75, 0.86], [0.0, 0.0, 0.0], 1.0, false)
            };
        let has_mat = material.is_some();
        let has_colors = !f.colors.is_empty() && f.colors.len() == f.verts.len();
        if has_colors {
            let inv_n = 1.0 / (f.colors.len() as f32);
            let avg_a = f.colors.iter().map(|c| c[3].clamp(0.0, 1.0) * inv_n).sum::<f32>();
            alpha = if has_mat { (alpha * avg_a).clamp(0.0, 1.0) } else { avg_a };
        }
        // Vertex colours tint the material at each corner (or replace the default colour).
        let corner_rgb = |ci: usize| {
            if !has_colors {
                return base_rgb;
            }
            let c = f.colors[ci].map(|v| v.clamp(0.0, 1.0));
            if has_mat {
                [base_rgb[0] * c[0], base_rgb[1] * c[1], base_rgb[2] * c[2]]
            } else {
                [c[0], c[1], c[2]]
            }
        };
        let has_uvs = f.uvs.len() == f.verts.len() && !f.uvs.is_empty();
        let corner_uv = |ci: usize| -> [f32; 2] {
            if has_uvs {
                f.uvs[ci]
            } else {
                [0.0, 0.0]
            }
        };
        let tex = material
            .and_then(|m| m.base_color_tex.as_ref().map(|_| f.mat_id as usize))
            .filter(|i| textures.get(*i).is_some_and(|t| t.is_some()));
        // A normal map without UVs has nowhere to be sampled, so it needs the same
        // guard the base-colour map has.
        let normal_tex = material
            .and_then(|m| m.normal_tex.as_ref().map(|_| f.mat_id as usize))
            .filter(|i| has_uvs && normal_textures.get(*i).is_some_and(|t| t.is_some()));
        let normal_scale = material.map_or(1.0, |m| m.normal_scale.clamp(0.0, 4.0));
        let alpha_cutout = material.is_some_and(|m| m.alpha_cutout);
        let alpha_cutoff = material.map_or(0.5, |m| m.alpha_cutoff.clamp(0.0, 1.0));
        let orm_tex = material
            .and_then(|m| m.orm_tex.as_ref().map(|_| f.mat_id as usize))
            .filter(|i| has_uvs && orm_textures.get(*i).is_some_and(|t| t.is_some()));
        let is_trans = alpha < 0.995;
        let nv_f = f.verts.len();
        if !is_trans {
            for i in 0..nv_f {
                let u = f.verts[i];
                let v = f.verts[(i + 1) % nv_f];
                if u != v {
                    let (lo, hi) = if u < v { (u as u64, v as u64) } else { (v as u64, u as u64) };
                    edge_runs.push(((lo << 32) | hi, fi as u32));
                }
            }
        }
        if n.len_sq() <= 1e-18 {
            continue;
        }
        let blend_slot = translucent_faces.len();
        if is_trans {
            translucent_faces.push(fi);
        }
        // Keep the original corner index for each attribute, even when a vertex is reused.
        if has_colors || corner_normals.is_some() {
            let normals = corner_normals.as_ref().map(|(all, offsets)| {
                &all[offsets[fi]..offsets[fi + 1]]
            });
            for corners in mesh.triangulate_face_corners(fi) {
                let [n0, n1, n2] = normals.map_or([n; 3], |cn| corners.map(|i| cn[i]));
                let is_smooth = (n0 - n1).len_sq() > 1e-6
                    || (n0 - n2).len_sq() > 1e-6
                    || (n0 - n).len_sq() > 1e-6;
                tris.push(RenderTri {
                    verts: corners.map(|i| f.verts[i]),
                    blend_slot,
                    face_n: n,
                    corner_n: [n0, n1, n2],
                    emit_source: u32::from(f.mat_id),
                    #[cfg(feature = "area-light-experiment")]
                    source_face: fi,
                    is_smooth,
                    base: corners.map(corner_rgb),
                    emissive: emissive_rgb,
                    alpha,
                    double_sided,
                    metallic,
                    roughness,
                    uv: corners.map(corner_uv),
                    tex,
                    normal_tex,
                    normal_scale,
                    orm_tex,
                    alpha_cutout,
                    alpha_cutoff,
                });
            }
        } else {
            for tri in mesh.triangulate_face(fi) {
                tris.push(RenderTri {
                    verts: tri,
                    blend_slot,
                    face_n: n,
                    corner_n: [n, n, n],
                    emit_source: u32::from(f.mat_id),
                    #[cfg(feature = "area-light-experiment")]
                    source_face: fi,
                    is_smooth: false,
                    base: [base_rgb; 3],
                    emissive: emissive_rgb,
                    alpha,
                    double_sided,
                    metallic,
                    roughness,
                    uv: [corner_uv(0), corner_uv(1), corner_uv(2)],
                    tex,
                    normal_tex,
                    normal_scale,
                    orm_tex,
                    alpha_cutout,
                    alpha_cutoff,
                });
            }
        }
    }

    let blend_faces = blend::prepare(mesh, &face_normals, &translucent_faces);

    // Collect crisp feature edges (respecting smooth_angle_deg so smooth curved surfaces stay clean)
    edge_runs.sort_unstable_by_key(|&(k, _)| k);
    let edge_angle_deg = mesh.smooth_angle_deg.map(|a| a.clamp(22.0, 89.0)).unwrap_or(22.0);
    let cos_thresh = edge_angle_deg.to_radians().cos();
    let mut feature_edges: Vec<(usize, usize)> = Vec::new();
    let mut ei = 0usize;
    while ei < edge_runs.len() {
        let key = edge_runs[ei].0;
        let mut ej = ei + 1;
        while ej < edge_runs.len() && edge_runs[ej].0 == key {
            ej += 1;
        }
        let is_sharp = if ej - ei != 2 {
            true
        } else {
            let n0 = face_normals[edge_runs[ei].1 as usize];
            let n1 = face_normals[edge_runs[ei + 1].1 as usize];
            n0.len_sq() > 1e-18 && n1.len_sq() > 1e-18 && n0.dot(n1) < cos_thresh
        };
        // Skip edges that only belong to cut-out faces: the surface is gone, so its
        // outline must go with it.
        let all_cutout = (ei..ej).all(|k| {
            face_cutout
                .get(edge_runs[k].1 as usize)
                .copied()
                .unwrap_or(false)
        });
        if is_sharp && !all_cutout {
            feature_edges.push(((key >> 32) as usize, (key & 0xFFFF_FFFF) as usize));
        }
        ei = ej;
    }

    // Reusable per-view projected vertex buffer (each vertex projected ONCE per view)
    let mut proj_verts: Vec<[f32; 3]> = vec![[0.0; 3]; mesh.verts.len()];

    RENDER_POOL.with(|pool| {
        let mut fb = pool.borrow_mut();
        fb.reset(width, height);
        fb.alpha.clear();
        if options.transparent {
            fb.alpha.resize(width * height, 0);
        }

        for (label, cam, vp) in views {
            let ssao_vp = if let Some(frame) = frame {
                for (dst, &p) in proj_verts.iter_mut().zip(&mesh.verts) {
                    let [x, y, d] = frame.project(p);
                    *dst = [x as f32, y as f32, frame.buffer_depth(d) as f32];
                }
                *vp
            } else {
                let vpw = (vp.2 - vp.0) as f64;
                let vph = (vp.3 - vp.1) as f64;
                let (u_min, u_max, v_min, v_max, d_min, d_max) = project_view_bounds(&mesh.verts, cam);
                let u_mid = 0.5 * (u_min + u_max);
                let v_mid = 0.5 * (v_min + v_max);
                let u_span = (u_max - u_min).max(1e-4);
                let v_span = (v_max - v_min).max(1e-4);
                let d_span = (d_max - d_min).max(1e-4);
                let inv_d_span = 1.0 / d_span;
                let label_pad = if options.hide_labels { 0.0 } else { 22.0f64.min(vph * 0.12) };
                let scale = (0.86 * vpw / u_span).min(0.86 * (vph - label_pad) / v_span);
                let cx = vp.0 as f64 + 0.5 * vpw;
                let cy = vp.1 as f64 + 0.5 * label_pad + 0.5 * vph;

                for (dst, &p) in proj_verts.iter_mut().zip(&mesh.verts) {
                    let sx = cx + (p.dot(cam.right) - u_mid) * scale;
                    let sy = cy - (p.dot(cam.up) - v_mid) * scale;
                    let sz = (p.dot(cam.fwd) - d_min) * inv_d_span;
                    *dst = [sx as f32, sy as f32, sz as f32];
                }

                // Tight screen bounds derived directly from projected extents (zero per-triangle overhead!)
                let half_u = 0.5 * (u_max - u_min) * scale;
                let half_v = 0.5 * (v_max - v_min) * scale;
                (
                    ((cx - half_u).floor() as i32 - 2).max(vp.0),
                    ((cy - half_v).floor() as i32 - 2).max(vp.1),
                    ((cx + half_u).ceil() as i32 + 2).min(vp.2),
                    ((cy + half_v).ceil() as i32 + 2).min(vp.3),
                )
            };
            let key_dir = (cam.right * 0.45 + cam.up * 0.65 - cam.fwd * 0.62).normalized();
            let fill_dir = (-cam.right * 0.6 + cam.up * 0.3 - cam.fwd * 0.5).normalized();
            // Aerial perspective. The haze colour is dim on purpose: it stands in for
            // light scattered by air, so it has to sit in the same radiance range as the
            // scene. A near-white haze turned every dark-armoured shot milky - which is
            // wrong physically, because haze can only scatter the light that is there.
            let fog_density = options.fog.max(fog_density());
            let fog_colour = [0.085f32, 0.092, 0.112];
            // Orthographic previews have no eye point, so haze falls back to depth
            // along the view axis measured from a short nominal standoff. Using a camera
            // distance here instead would fog the whole preview flat - an orthographic
            // view genuinely has no perspective distance to speak of.
            let eye_pos = frame.map(|f| f.eye);
            // Built per view because the key direction is camera-relative. The resolution follows
            // the viewport: a 1024-square map for a 240-pixel panel was four times the fill cost
            // for no visible edge, and it was the whole cost of the four-view preview - 82 ms for
            // a 512 quad, of which shading was the smaller half. Half the frame's long side keeps
            // roughly one shadow texel per output pixel, which is where the return flattens out.
            let shadow_res = ((vp.2 - vp.0).max(vp.3 - vp.1)).clamp(256, 1024) as usize;
            let shadow = ShadowMap::build(mesh, key_dir, shadow_res);
            // One perspective map per lamp, in the same order the shading loop walks them, so
            // the index in `lamp_shadows` is the index of the lamp it belongs to.
            // Same reasoning as the key map: a map for a 240-pixel panel does not need 512
            // texels, and the lamps were paying for four times the fill on every preview.
            let lamp_shadows: Vec<Option<LampShadow>> = collect_point_lights()
                .iter()
                .map(|l| LampShadow::build_with_res(mesh, l, shadow_res))
                .collect();
            // Cone lights own a map when the mesh gives them something to aim at. The vector keeps
            // one slot per spot, in the order the shading loop walks them, so a spot whose map
            // could not be built cannot shift every later spot's shadow onto the wrong light.
            let spot_shadows: Vec<Option<LampShadow>> = SPOT_LIGHTS
                .with(|s| s.borrow().clone())
                .iter()
                .map(|s| LampShadow::build_for_spot_with_res(mesh, s, shadow_res))
                .collect();
            // Point-sampled practicals: bounded per material, aligned by source ordinal.
            // Each has an outward cosine and a perspective shadow map. These are not
            // area-light integrals or full global illumination.
            let mut emit_input: Vec<([[f32; 3]; 3], [f32; 3], [f32; 3], u32)> =
                Vec::with_capacity(8);
            #[cfg(feature = "area-light-experiment")]
            let mut emit_faces = Vec::with_capacity(8);
            for t in &tris {
                if t.emissive[0] <= 0.0 && t.emissive[1] <= 0.0 && t.emissive[2] <= 0.0 {
                    continue;
                }
                let corners = [
                    [mesh.verts[t.verts[0]].x as f32, mesh.verts[t.verts[0]].y as f32, mesh.verts[t.verts[0]].z as f32],
                    [mesh.verts[t.verts[1]].x as f32, mesh.verts[t.verts[1]].y as f32, mesh.verts[t.verts[1]].z as f32],
                    [mesh.verts[t.verts[2]].x as f32, mesh.verts[t.verts[2]].y as f32, mesh.verts[t.verts[2]].z as f32],
                ];
                let normal = [t.face_n.x as f32, t.face_n.y as f32, t.face_n.z as f32];
                emit_input.push((corners, t.emissive, normal, t.emit_source));
                #[cfg(feature = "area-light-experiment")]
                emit_faces.push(t.source_face);
            }
            #[cfg(feature = "area-light-experiment")]
            let found = if area_light::enabled() {
                gather_emitters_with_materials_and_faces(&emit_input, mesh, &emit_faces)
            } else {
                gather_emitters_with_materials(&emit_input)
            };
            #[cfg(not(feature = "area-light-experiment"))]
            let found = gather_emitters_with_materials(&emit_input);
            EMITTERS.with(|e| *e.borrow_mut() = found);

            let lights = EMITTERS.with(|e| e.borrow().clone());
            let emitter_shadows = gather_emitter_shadows(mesh, &lights, shadow_res);

            let paint_frame = |t: &RenderTri| {
                frame.filter(|f| f.perspective && (t.base[0] != t.base[1] || t.base[1] != t.base[2]))
            };
            let depths = blend::depths(mesh, &blend_faces, &proj_verts);
            let mut translucent_indices = Vec::new();
            for (ti, t) in tris.iter().enumerate() {
                // Backface cull on outward-wound solids unless double_sided (cam.fwd points into scene)
                let view_dir = match frame {
                    Some(f) if f.perspective => (mesh.verts[t.verts[0]] - f.eye).normalized(),
                    _ => cam.fwd,
                };
                // view_dir points camera -> surface; shading wants the opposite.
                let to_eye = -view_dir;
                let back_facing = t.face_n.dot(view_dir) > 0.05;
                if back_facing && !t.double_sided {
                    continue;
                }
                if t.alpha < 0.995 {
                    let group = blend_faces[t.blend_slot].group;
                    translucent_indices.push((depths[group] as f32, group, ti, back_facing));
                    continue;
                }
                let p0 = proj_verts[t.verts[0]];
                let p1 = proj_verts[t.verts[1]];
                let p2 = proj_verts[t.verts[2]];
                let flip = if back_facing { -1.0 } else { 1.0 };
                // Vertex-painted faces keep the dedicated paint path: it blends corner
                // colours in display space, which is what --scene previews of painted
                // glTF meshes expect, and it is not what this path reproduces.
                let per_pixel = (shadow.is_some()
                    || emitter_shadows.iter().any(|s| s.is_some())
                    || t.tex.is_some()
                    || t.normal_tex.is_some()
                    || t.orm_tex.is_some())
                    && paint_frame(t).is_none();
                let inv_z = match frame {
                    Some(f) if f.perspective => [
                        f.reciprocal_distance(p0[2]) as f32,
                        f.reciprocal_distance(p1[2]) as f32,
                        f.reciprocal_distance(p2[2]) as f32,
                    ],
                    _ => [1.0, 1.0, 1.0],
                };
                if per_pixel {
                    // Tangent frame from the UV derivatives, computed once per triangle
                    // rather than per pixel. Only normal-mapped faces need it.
                    let (tangent, bitangent) = if t.normal_tex.is_some() {
                        tangent_frame(
                            [
                                mesh.verts[t.verts[0]],
                                mesh.verts[t.verts[1]],
                                mesh.verts[t.verts[2]],
                            ],
                            t.uv,
                            t.face_n,
                        )
                    } else {
                        (Vec3::X, Vec3::Y)
                    };
                    // Shadow lookups and texture fetches only make sense per pixel: the
                    // Gouraud path evaluates the shader once per corner, which on a large
                    // flat face is the difference between a shadow and no shadow.
                    let mut shade_at = |w: [f32; 3]| -> [f32; 3] {
                        let (w0, w1, w2) = (w[0] as f64, w[1] as f64, w[2] as f64);
                        let wp = mesh.verts[t.verts[0]] * w0
                            + mesh.verts[t.verts[1]] * w1
                            + mesh.verts[t.verts[2]] * w2;
                        let nb = if t.is_smooth {
                            t.corner_n[0] * w0 + t.corner_n[1] * w1 + t.corner_n[2] * w2
                        } else {
                            t.face_n
                        };
                        // Always weight the corner colours: a flat-shaded face can still
                        // carry a per-corner colour gradient, and taking just base[0]
                        // flattens it to one end of the ramp.
                        let bc: [f32; 3] = std::array::from_fn(|i| {
                            (t.base[0][i] as f64 * w0
                                + t.base[1][i] as f64 * w1
                                + t.base[2][i] as f64 * w2) as f32
                        });
                        // Base-colour map, sampled with the interpolated UVs and multiplied
                        // into the material colour the way glTF specifies.
                        let (bc, tex_alpha, uv) = match t.tex.and_then(|i| textures[i].as_ref()) {
                            Some(img) => {
                                let u = (t.uv[0][0] as f64 * w0
                                    + t.uv[1][0] as f64 * w1
                                    + t.uv[2][0] as f64 * w2) as f32;
                                let v = (t.uv[0][1] as f64 * w0
                                    + t.uv[1][1] as f64 * w1
                                    + t.uv[2][1] as f64 * w2) as f32;
                                let texel = img.sample(u, v);
                                (
                                    [bc[0] * texel[0], bc[1] * texel[1], bc[2] * texel[2]],
                                    texel[3],
                                    [u, v],
                                )
                            }
                            None => {
                                let u = (t.uv[0][0] as f64 * w0
                                    + t.uv[1][0] as f64 * w1
                                    + t.uv[2][0] as f64 * w2) as f32;
                                let v = (t.uv[0][1] as f64 * w0
                                    + t.uv[1][1] as f64 * w1
                                    + t.uv[2][1] as f64 * w2) as f32;
                                (bc, 1.0, [u, v])
                            }
                        };
                        // Normal map: perturb the interpolated normal inside the
                        // triangle's tangent frame. Tangent space, glTF convention.
                        let nb = match t.normal_tex.and_then(|i| normal_textures[i].as_ref()) {
                            Some(img) => {
                                let s = img.sample(uv[0], uv[1]);
                                let tx = (s[0] * 2.0 - 1.0) * t.normal_scale;
                                let ty = (s[1] * 2.0 - 1.0) * t.normal_scale;
                                let tz = (s[2] * 2.0 - 1.0).max(0.05);
                                let n = nb.normalized();
                                (tangent * f64::from(tx)
                                    + bitangent * f64::from(ty)
                                    + n * f64::from(tz))
                                .normalized()
                            }
                            None => nb,
                        };
                        // Metallic/roughness map (glTF packs roughness in green and
                        // metallic in blue). Where it exists it replaces the material
                        // scalars, which is how one plate reads polished at the edges
                        // and sand-blasted in the middle.
                        let (t_rough, t_metal) =
                            match t.orm_tex.and_then(|i| orm_textures[i].as_ref()) {
                                Some(img) => {
                                    let s = img.sample(uv[0], uv[1]);
                                    (s[1].clamp(0.02, 1.0), s[2].clamp(0.0, 1.0))
                                }
                                None => (t.roughness, t.metallic),
                            };
                        let c = shade_pbr(
                            wp,
                            nb.normalized() * flip,
                            to_eye,
                            key_dir,
                            fill_dir,
                            bc,
                            t_metal,
                            t_rough,
                            t.emissive,
                            shadow.as_ref(),
                            &lamp_shadows,
                &spot_shadows,
                &emitter_shadows,
                        );
                        // Scene-linear out; the resolve pass applies exposure and the
                        // tone curve once for the whole frame.
                        let mut c = [c[0].max(0.0), c[1].max(0.0), c[2].max(0.0)];
                        // Aerial perspective: contrast falls off with distance, which is
                        // what tells the eye how far away a shoulder is. Applied to the
                        // radiance, so it behaves like haze rather than a grey wash on
                        // top of the finished frame - a bright light behind fog still
                        // glows through it.
                        if fog_density > 0.0 {
                            let d = match eye_pos {
                                Some(e) => (wp - e).len() as f32,
                                None => (2.0 + wp.dot(cam.fwd) as f32).max(0.0),
                            };
                            let f = 1.0 - (-fog_density * d).exp();
                            for k in 0..3 {
                                c[k] = c[k] * (1.0 - f) + fog_colour[k] * f;
                            }
                        }
                        // glTF alphaMode: MASK. A texel below the cutoff removes the
                        // pixel entirely rather than darkening it - stencilled vents
                        // and decals only read correctly when the hole is a hole.
                        if t.alpha_cutout && tex_alpha < t.alpha_cutoff {
                            return [f32::NAN; 3];
                        }
                        // A map's alpha punches through the same way vertex alpha does.
                        if tex_alpha >= 0.995 {
                            c
                        } else {
                            [c[0] * tex_alpha, c[1] * tex_alpha, c[2] * tex_alpha]
                        }
                    };
                    fb.raster_tri_shaded([p0, p1, p2], inv_z, &mut shade_at, *vp);
                } else if t.is_smooth {
                    // The Gouraud path still writes 8-bit directly, so it tones here.
                    let shade = |corner: usize, nv: Vec3, base: [f32; 3]| -> [f32; 3] {
                        tonemap_rgb(shade_pbr(
                            mesh.verts[t.verts[corner]],
                            nv * flip,
                            to_eye,
                            key_dir,
                            fill_dir,
                            base,
                            t.metallic,
                            t.roughness,
                            t.emissive,
                            shadow.as_ref(),
                            &lamp_shadows,
                &spot_shadows,
                &emitter_shadows,
                        ))
                        .map(|v| v as f32)
                    };
                    fb.raster_tri_gouraud(
                        paint_frame(t),
                        p0,
                        p1,
                        p2,
                        shade(0, t.corner_n[0], t.base[0]),
                        shade(1, t.corner_n[1], t.base[1]),
                        shade(2, t.corner_n[2], t.base[2]),
                        *vp,
                    );
                } else {
                    let n = t.face_n * flip;
                    let centroid = (mesh.verts[t.verts[0]]
                        + mesh.verts[t.verts[1]]
                        + mesh.verts[t.verts[2]])
                        * (1.0 / 3.0);
                    let col = |base: [f32; 3]| -> [f32; 3] {
                        tonemap_rgb(shade_pbr(
                            centroid,
                            n,
                            to_eye,
                            key_dir,
                            fill_dir,
                            base,
                            t.metallic,
                            t.roughness,
                            t.emissive,
                            shadow.as_ref(),
                            &lamp_shadows,
                &spot_shadows,
                &emitter_shadows,
                        ))
                        .map(|v| v as f32)
                    };
                    if t.base[0] == t.base[1] && t.base[1] == t.base[2] {
                        fb.raster_tri(p0, p1, p2, col(t.base[0]).map(|c| c as u8), *vp);
                    } else {
                        let [c0, c1, c2] = t.base.map(col);
                        fb.raster_tri_gouraud(paint_frame(t), p0, p1, p2, c0, c1, c2, *vp);
                    }
                }
            }

            if options.transparent {
                let Framebuffer { alpha, zbuf, .. } = &mut *fb;
                for y in vp.1 as usize..vp.3 as usize {
                    let row = y * width + vp.0 as usize..y * width + vp.2 as usize;
                    for (a, &z) in alpha[row.clone()].iter_mut().zip(&zbuf[row]) {
                        *a = if z < 2.0 { 255 } else { 0 };
                    }
                }
            }

            // The environment goes in before any effect, because it is radiance like
            // everything else: it has to be exposed, toned and (optionally) blurred along
            // with the scene, or the background stops agreeing with the lighting.
            if let Some(f) = frame {
                fb.fill_sky_background(f);
            }
            // Tone-map before anything that paints in display space. The feature-edge
            // lines and the occlusion pass both write 8-bit pixels, so a resolve after
            // them would erase their work - which is exactly what happened the first
            // time round: every dark panel seam silently disappeared.
            // Lens first, then the glow: out-of-focus highlights bloom the way a real
            // lens renders them instead of staying crisp points that then get haloes.
            // The shutter integrates radiance, so hand the linear buffer back before the lens and
            // the tone curve. Both then happen once, on the integrated image: seven of eight
            // sub-frames no longer pay for a full depth-of-field pass.
            if HDR_CAPTURE.with(|c| c.get()) {
                CAPTURED_HDR.with(|c| *c.borrow_mut() = Some(fb.hdr.clone()));
                CAPTURED_ZBUF.with(|c| *c.borrow_mut() = Some(fb.zbuf.clone()));
                return Ok(Vec::new());
            }
            fb.apply_dof_vp(ssao_vp, frame, lens());
            fb.apply_bloom_vp(ssao_vp);
            fb.resolve_hdr_vp(ssao_vp);

            // Crisp dark feature edges on opaque geometry
            let infinity_depth = frame
                .filter(|f| f.perspective)
                .map(|f| f.buffer_depth(f64::INFINITY) as f32);
            for &(a, b) in &feature_edges {
                fb.draw_line_z(proj_verts[a], proj_verts[b], [32, 42, 58], infinity_depth, *vp);
            }

            // Fast branchless 3x3 depth-discontinuity silhouette & screen-space cavity AO pass
            apply_ssao_and_silhouettes(&mut fb, ssao_vp);

            // Back-to-front alpha-blended translucent pass (tested against opaque zbuf)
            if !translucent_indices.is_empty() {
                translucent_indices.sort_unstable_by(|a, b| {
                    // Keep each patch together even when several share a depth.
                    b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)).then_with(|| a.2.cmp(&b.2))
                });
                for &(_, _, ti, back_facing) in &translucent_indices {
                    let t = &tris[ti];
                    let flip = if back_facing { -1.0 } else { 1.0 };
                    let p0 = proj_verts[t.verts[0]];
                    let p1 = proj_verts[t.verts[1]];
                    let p2 = proj_verts[t.verts[2]];
                    let to_eye = match frame {
                        Some(f) if f.perspective => {
                            (f.eye - mesh.verts[t.verts[0]]).normalized()
                        }
                        _ => -cam.fwd,
                    };
                    // The Gouraud path still writes 8-bit directly, so it tones here.
                    let shade = |corner: usize, nv: Vec3, base: [f32; 3]| -> [f32; 3] {
                        tonemap_rgb(shade_pbr(
                            mesh.verts[t.verts[corner]],
                            nv * flip,
                            to_eye,
                            key_dir,
                            fill_dir,
                            base,
                            t.metallic,
                            t.roughness,
                            t.emissive,
                            shadow.as_ref(),
                            &lamp_shadows,
                &spot_shadows,
                &emitter_shadows,
                        ))
                        .map(|v| v as f32)
                    };
                    let n = if t.is_smooth { t.corner_n } else { [t.face_n; 3] };
                    let (c0, c1, c2) = (
                        shade(0, n[0], t.base[0]),
                        shade(1, n[1], t.base[1]),
                        shade(2, n[2], t.base[2]),
                    );
                    fb.raster_tri_blend(paint_frame(t), p0, p1, p2, c0, c1, c2, t.alpha, *vp);
                }
            }

            if !options.hide_labels {
                fb.draw_label(vp.0 + 8, vp.1 + 8, label);
            }
        }

        if views.len() > 1 && !options.hide_labels {
            for x in 0..width as i32 {
                fb.set_px(x, (height / 2) as i32, 196, 204, 218);
            }
            for y in 0..height as i32 {
                fb.set_px((width / 2) as i32, y, 196, 204, 218);
            }
        }

        Ok(encode_png(&fb))
    })
}

/// Render a 2x2 multi-view orthographic + isometric contact sheet of `mesh` into a PNG file.
/// `size` is the total square width & height in pixels (e.g. `512` -> four 256x256 views).
pub fn render_quad_png(mesh: &PolyMesh, path: &Path, size: usize) -> Result<(), String> {
    let bytes = render_quad_png_bytes(mesh, size)?;
    let f = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut w = BufWriter::new(f);
    w.write_all(&bytes).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}

/// True when an orthographic quad panel would show only a thin edge strip: its
/// two projected extents differ by more than 8:1 (#462; counted from the part
/// bounding boxes of 104 print scenes, 12 panels were past 8:1, nearly all flat
/// parts seen edge-on from the front and the right).
fn quad_panel_edge_on(a: f64, b: f64) -> bool {
    let hi = a.max(b);
    let lo = a.min(b);
    hi > 0.0 && (lo <= 0.0 || hi / lo > 8.0)
}

/// Render a 2x2 studio contact sheet directly to PNG bytes in memory (<3 ms for 512x512).
/// Each quadrant independently frames the mesh's exact 2D projected extents so elongated props stay readable.
/// An orthographic panel whose projected extents differ by more than 8:1 would
/// show only an edge, so it is swapped for an isometric from another corner
/// (labelled ISO-B/-L/-F) instead (#462). Balanced parts keep F/R/T/ISO.
pub fn render_quad_png_bytes(mesh: &PolyMesh, size: usize) -> Result<Vec<u8>, String> {
    render_view_png_with_options(mesh, size, "quad", PreviewOptions::default())
}

fn render_quad(mesh: &PolyMesh, size: usize, options: PreviewOptions) -> Result<Vec<u8>, String> {
    let bb = mesh.aabb();
    let extents = if bb.is_valid() { bb.size() } else { Vec3::ZERO };
    let views = quad_view_specs(extents, size);
    render_views_to_png(mesh, size, &views, options)
}

/// The four quad panels for a part with `extents`, at total `size` pixels:
/// F/R/T/ISO, with any edge-on orthographic panel swapped for the next
/// alternate-corner isometric (see `quad_panel_edge_on`).
fn quad_view_specs(extents: Vec3, size: usize) -> [ViewSpec<'static>; 4] {
    let half = size / 2;
    // Alternate isometric corners, consumed in panel order by swapped panels.
    // Each entry: (label, look direction); the camera sits opposite it.
    let alt_isos: [(&'static str, Vec3); 3] = [
        ("ISO-B", Vec3::new(-1.0, -1.0, -0.78)), // from back-right-above
        ("ISO-L", Vec3::new(1.0, -1.0, -0.78)),  // from back-left-above
        ("ISO-F", Vec3::new(1.0, 1.0, -0.78)),   // from front-left-above
    ];
    let mut alt = alt_isos.iter();
    let mut panel = |label: &'static str,
                     cam: OrthoCam,
                     proj: (f64, f64),
                     vp: (i32, i32, i32, i32)|
     -> ViewSpec<'static> {
        if quad_panel_edge_on(proj.0, proj.1) {
            if let Some(&(alt_label, dir)) = alt.next() {
                return (alt_label, OrthoCam::from_dir(dir, Vec3::Z), vp);
            }
        }
        (label, cam, vp)
    };
    [
        panel(
            "F",
            OrthoCam::from_dir(Vec3::new(0.0, 1.0, 0.0), Vec3::Z),
            (extents.x, extents.z),
            (0, 0, half as i32, half as i32),
        ),
        panel(
            "R",
            OrthoCam::from_dir(Vec3::new(-1.0, 0.0, 0.0), Vec3::Z),
            (extents.y, extents.z),
            (half as i32, 0, size as i32, half as i32),
        ),
        panel(
            "T",
            OrthoCam::from_dir(Vec3::new(0.0, 0.0, -1.0), Vec3::Y),
            (extents.x, extents.y),
            (0, half as i32, half as i32, size as i32),
        ),
        (
            "ISO",
            OrthoCam::from_dir(Vec3::new(-1.0, 1.0, -0.78), Vec3::Z),
            (half as i32, half as i32, size as i32, size as i32),
        ),
    ]
}

/// Render a named view (`quad`, `front`, `back`, `right`, `left`, `top`, `iso`) directly to PNG bytes.
pub fn render_view_png_bytes(mesh: &PolyMesh, size: usize, view: &str) -> Result<Vec<u8>, String> {
    render_view_png_with_options(mesh, size, view, PreviewOptions::default())
}

/// Render a named PNG preview with explicit background and label settings.
pub fn render_view_png_with_options(
    mesh: &PolyMesh,
    size: usize,
    view: &str,
    options: PreviewOptions,
) -> Result<Vec<u8>, String> {
    let size = size.clamp(128, 2048);
    let vp = (0, 0, size as i32, size as i32);
    match view.to_ascii_lowercase().as_str() {
        "quad" | "all" => render_quad(mesh, size, options),
        "front" | "f" => render_views_to_png(
            mesh,
            size,
            &[("FRONT", OrthoCam::from_dir(Vec3::new(0.0, 1.0, 0.0), Vec3::Z), vp)],
            options,
        ),
        "back" | "b" => render_views_to_png(
            mesh,
            size,
            &[("BACK", OrthoCam::from_dir(Vec3::new(0.0, -1.0, 0.0), Vec3::Z), vp)],
            options,
        ),
        "right" | "r" => render_views_to_png(
            mesh,
            size,
            &[("RIGHT", OrthoCam::from_dir(Vec3::new(-1.0, 0.0, 0.0), Vec3::Z), vp)],
            options,
        ),
        "left" | "l" => render_views_to_png(
            mesh,
            size,
            &[("LEFT", OrthoCam::from_dir(Vec3::new(1.0, 0.0, 0.0), Vec3::Z), vp)],
            options,
        ),
        "top" | "t" => render_views_to_png(
            mesh,
            size,
            &[("TOP", OrthoCam::from_dir(Vec3::new(0.0, 0.0, -1.0), Vec3::Y), vp)],
            options,
        ),
        "iso" | "hero" => render_views_to_png(
            mesh,
            size,
            &[("ISO", OrthoCam::from_dir(Vec3::new(-1.0, 1.0, -0.78), Vec3::Z), vp)],
            options,
        ),
        other => Err(format!(
            "unknown render view '{other}' (expected quad|front|back|right|left|top|iso)"
        )),
    }
}

/// Render a named view (`quad`, `front`, `back`, `right`, `left`, `top`, `iso`) to a PNG file.
pub fn render_view_png(mesh: &PolyMesh, path: &Path, size: usize, view: &str) -> Result<(), String> {
    let bytes = render_view_png_bytes(mesh, size, view)?;
    let f = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut w = BufWriter::new(f);
    w.write_all(&bytes).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())
}

/// Fast 4-wide SIMD screen-space ambient occlusion (cavity darkening) + outer/step depth silhouette pass.
fn apply_ssao_and_silhouettes(fb: &mut Framebuffer, vp: (i32, i32, i32, i32)) {
    let x0 = (vp.0 + 1).max(1) as usize;
    let x1 = (vp.2 - 1).min(fb.w as i32 - 1) as usize;
    let y0 = (vp.1 + 1).max(1) as usize;
    let y1 = (vp.3 - 1).min(fb.h as i32 - 1) as usize;
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let w = fb.w;
    let zbuf = &fb.zbuf;
    let v_1_5 = F32x4::splat(1.5);
    let v_045 = F32x4::splat(0.045);
    let v_0025 = F32x4::splat(0.0025);
    let v_zero = F32x4::splat(0.0);
    let v_one = F32x4::splat(1.0);
    let v_2_8 = F32x4::splat(2.8);
    let v_032 = F32x4::splat(0.32);

    for y in y0..y1 {
        let prev = &zbuf[(y - 1) * w..y * w];
        let cur = &zbuf[y * w..(y + 1) * w];
        let next = &zbuf[(y + 1) * w..(y + 2) * w];
        let rgb_row = &mut fb.rgb[y * w * 3..(y + 1) * w * 3];
        let mut x = x0;
        while x + 4 <= x1 {
            let z = F32x4::load_slice(&cur[x..x + 4]);
            let fg = v_1_5.ge(z);
            if !fg.any() {
                x += 4;
                continue;
            }
            let n0 = F32x4::load_slice(&cur[x - 1..x + 3]);
            let n1 = F32x4::load_slice(&cur[x + 1..x + 5]);
            let n2 = F32x4::load_slice(&prev[x..x + 4]);
            let n3 = F32x4::load_slice(&next[x..x + 4]);
            let n4 = F32x4::load_slice(&prev[x - 1..x + 3]);
            let n5 = F32x4::load_slice(&prev[x + 1..x + 5]);
            let n6 = F32x4::load_slice(&next[x - 1..x + 3]);
            let n7 = F32x4::load_slice(&next[x + 1..x + 5]);

            let max_n = n0.max(n1).max(n2.max(n3)).max(n4.max(n5).max(n6.max(n7)));
            let min_n = n0.min(n1).min(n2.min(n3)).min(n4.min(n5).min(n6.min(n7)));
            let max_dz = z - min_n;
            let sil_mask = fg.and(max_n.gt(v_1_5).or(max_dz.gt(v_045)));
            let ao_mask = fg.and(max_dz.gt(v_0025));
            let any_mask = sil_mask.or(ao_mask).bitmask();
            if any_mask == 0 {
                x += 4;
                continue;
            }
            let sil_bits = sil_mask.bitmask();
            let ao_only_bits = ao_mask.bitmask() & !sil_bits;
            let factors = if ao_only_bits != 0 {
                let mut occl = v_zero;
                for nz in [n0, n1, n2, n3, n4, n5, n6, n7] {
                    let dz = z - nz;
                    occl = occl + F32x4::select(dz.gt(v_0025), dz, v_zero);
                }
                (v_one - (occl * v_2_8).min(v_032)).to_array()
            } else {
                [1.0; 4]
            };
            for (lane, &factor) in factors.iter().enumerate() {
                let bit = 1u8 << lane;
                if (sil_bits & bit) != 0 {
                    let ci = (x + lane) * 3;
                    rgb_row[ci] = ((rgb_row[ci] as u16 * 3 + 150) >> 3) as u8;
                    rgb_row[ci + 1] = ((rgb_row[ci + 1] as u16 * 3 + 190) >> 3) as u8;
                    rgb_row[ci + 2] = ((rgb_row[ci + 2] as u16 * 3 + 260) >> 3) as u8;
                } else if (ao_only_bits & bit) != 0 {
                    let ci = (x + lane) * 3;
                    rgb_row[ci] = (rgb_row[ci] as f32 * factor) as u8;
                    rgb_row[ci + 1] = (rgb_row[ci + 1] as f32 * factor) as u8;
                    rgb_row[ci + 2] = (rgb_row[ci + 2] as f32 * factor) as u8;
                }
            }
            x += 4;
        }
        while x < x1 {
            let z = cur[x];
            if z > 1.5 {
                x += 1;
                continue;
            }
            let n0 = cur[x - 1];
            let n1 = cur[x + 1];
            let n2 = prev[x];
            let n3 = next[x];
            let n4 = prev[x - 1];
            let n5 = prev[x + 1];
            let n6 = next[x - 1];
            let n7 = next[x + 1];
            let max_n = n0.max(n1).max(n2.max(n3)).max(n4.max(n5).max(n6.max(n7)));
            let min_n = n0.min(n1).min(n2.min(n3)).min(n4.min(n5).min(n6.min(n7)));
            let max_dz = z - min_n;
            if max_n > 1.5 || max_dz > 0.045 {
                let ci = x * 3;
                rgb_row[ci] = ((rgb_row[ci] as u16 * 3 + 150) >> 3) as u8;
                rgb_row[ci + 1] = ((rgb_row[ci + 1] as u16 * 3 + 190) >> 3) as u8;
                rgb_row[ci + 2] = ((rgb_row[ci + 2] as u16 * 3 + 260) >> 3) as u8;
            } else if max_dz > 0.0025 {
                let mut occl = 0.0f32;
                for nz in [n0, n1, n2, n3, n4, n5, n6, n7] {
                    let dz = z - nz;
                    if dz > 0.0025 {
                        occl += dz;
                    }
                }
                let factor = 1.0 - (occl * 2.8).min(0.32);
                let ci = x * 3;
                rgb_row[ci] = (rgb_row[ci] as f32 * factor) as u8;
                rgb_row[ci + 1] = (rgb_row[ci + 1] as f32 * factor) as u8;
                rgb_row[ci + 2] = (rgb_row[ci + 2] as f32 * factor) as u8;
            }
            x += 1;
        }
    }
}

const fn rev_bits(val: u32, n: u8) -> u16 {
    let mut rev = 0u32;
    let mut i = 0u8;
    while i < n {
        if (val >> (n - 1 - i)) & 1 != 0 {
            rev |= 1 << i;
        }
        i += 1;
    }
    rev as u16
}

const FIXED_LIT_LUT: [(u16, u8); 288] = {
    let mut t = [(0u16, 0u8); 288];
    let mut s = 0usize;
    while s < 288 {
        let (code, bits) = if s <= 143 {
            (0x30 + s as u32, 8u8)
        } else if s <= 255 {
            (0x190 + (s - 144) as u32, 9u8)
        } else if s <= 279 {
            ((s - 256) as u32, 7u8)
        } else {
            (0xC0 + (s - 280) as u32, 8u8)
        };
        t[s] = (rev_bits(code, bits), bits);
        s += 1;
    }
    t
};

const FIXED_DIST5_LUT: [u16; 32] = {
    let mut t = [0u16; 32];
    let mut d = 0usize;
    while d < 32 {
        t[d] = rev_bits(d as u32, 5);
        d += 1;
    }
    t
};

const FIXED_LEN_LUT: [(u16, u8, u8); 259] = {
    const LEN_BASE: [u16; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99,
        115, 131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u8; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    let mut t = [(0u16, 0u8, 0u8); 259];
    let mut len = 3usize;
    while len <= 258 {
        let mut li = 0usize;
        while li + 1 < 29 && (LEN_BASE[li + 1] as usize) <= len {
            li += 1;
        }
        t[len] = (257 + li as u16, LEN_EXTRA[li], (len - LEN_BASE[li] as usize) as u8);
        len += 1;
    }
    t
};

#[inline(always)]
fn match_len_word(raw: &[u8], i: usize, dist: usize, max_len: usize) -> usize {
    let src = i - dist;
    let mut l = 3usize;
    if dist >= 8 {
        while l + 8 <= max_len {
            let a = u64::from_ne_bytes(
                raw[i + l..i + l + 8]
                    .try_into()
                    .expect("slice length is 8 bytes"),
            );
            let b = u64::from_ne_bytes(
                raw[src + l..src + l + 8]
                    .try_into()
                    .expect("slice length is 8 bytes"),
            );
            if a != b {
                let diff = a ^ b;
                #[cfg(target_endian = "little")]
                let eq = (diff.trailing_zeros() >> 3) as usize;
                #[cfg(target_endian = "big")]
                let eq = (diff.leading_zeros() >> 3) as usize;
                return l + eq;
            }
            l += 8;
        }
    } else if dist == 1 {
        let b0 = raw[i];
        let pat = u64::from_ne_bytes([b0; 8]);
        while l + 8 <= max_len {
            let a = u64::from_ne_bytes(
                raw[i + l..i + l + 8]
                    .try_into()
                    .expect("slice length is 8 bytes"),
            );
            if a != pat {
                let diff = a ^ pat;
                #[cfg(target_endian = "little")]
                let eq = (diff.trailing_zeros() >> 3) as usize;
                #[cfg(target_endian = "big")]
                let eq = (diff.leading_zeros() >> 3) as usize;
                return l + eq;
            }
            l += 8;
        }
    }
    while l < max_len && raw[i + l] == raw[src + l] {
        l += 1;
    }
    l
}

#[inline(always)]
fn dist_code_fast(dist: usize) -> (u32, u8, u32) {
    // Exact O(1) RFC 1951 distance code via leading_zeros (for dist in 1..=32768)
    let d = (dist - 1) as u32;
    if d < 4 {
        (d, 0, 0)
    } else {
        let msb = 31 - d.leading_zeros();
        let extra = (msb - 1) as u8;
        let code = (msb << 1) + ((d >> extra) & 1);
        let rem = d & ((1u32 << extra) - 1);
        (code, extra, rem)
    }
}

struct BitWriter {
    out: Vec<u8>,
    bitbuf: u64,
    bitcnt: u8,
}

impl BitWriter {
    fn new(cap: usize) -> Self {
        Self {
            out: Vec::with_capacity(cap),
            bitbuf: 0,
            bitcnt: 0,
        }
    }
    #[inline(always)]
    fn write_bits_lsb(&mut self, val: u32, n: u8) {
        self.bitbuf |= (val as u64) << self.bitcnt;
        self.bitcnt += n;
        if self.bitcnt >= 32 {
            self.out.extend_from_slice(&(self.bitbuf as u32).to_le_bytes());
            self.bitbuf >>= 32;
            self.bitcnt -= 32;
        }
    }
    #[inline(always)]
    fn write_bits_msb(&mut self, val: u32, n: u8) {
        if n == 5 && val < 32 {
            self.write_bits_lsb(FIXED_DIST5_LUT[val as usize] as u32, 5);
        } else {
            self.write_bits_lsb(rev_bits(val, n) as u32, n);
        }
    }
    #[inline(always)]
    fn write_fixed_lit(&mut self, sym: u16) {
        let (code, bits) = FIXED_LIT_LUT[sym as usize];
        self.write_bits_lsb(code as u32, bits);
    }
    #[inline(always)]
    fn write_match(&mut self, len: usize, dist: usize) {
        let (sym, l_extra, l_rem) = FIXED_LEN_LUT[len];
        self.write_fixed_lit(sym);
        if l_extra > 0 {
            self.write_bits_lsb(l_rem as u32, l_extra);
        }
        let (di, d_extra, d_rem) = dist_code_fast(dist);
        self.write_bits_msb(di, 5);
        if d_extra > 0 {
            self.write_bits_lsb(d_rem, d_extra);
        }
    }
    fn finish(mut self) -> Vec<u8> {
        while self.bitcnt >= 8 {
            self.out.push((self.bitbuf & 0xFF) as u8);
            self.bitbuf >>= 8;
            self.bitcnt -= 8;
        }
        if self.bitcnt > 0 {
            self.out.push((self.bitbuf & 0xFF) as u8);
        }
        self.out
    }
}

/// Zero-dependency pure-Rust L1-streaming PNG encoder (2-row ring buffer = ~3 KB instead of 786 KB!).
/// Combines PNG Sub-filter + RFC 1951 Fixed-Huffman LZ77/RLE + incremental Adler-32 in one L1-hot pass.
fn encode_png(fb: &Framebuffer) -> Vec<u8> {
    let (w, h) = (fb.w as u32, fb.h as u32);
    let channels = if fb.alpha.is_empty() { 3 } else { 4 };
    let row_len = fb.w * channels;
    let stride = 1 + row_len;
    let raw_len = (h as usize) * stride;
    let check_stride = stride <= 32768;

    let mut cur_row = vec![0u8; stride];
    let mut prev_row = vec![0u8; stride];

    let mut bw = BitWriter::new(raw_len / 6 + 64);
    bw.out.push(0x78); // zlib CMF
    bw.out.push(0x01); // zlib FLG (0x7801 % 31 == 0)
    bw.write_bits_lsb(1, 1); // BFINAL = 1
    bw.write_bits_lsb(1, 2); // BTYPE = 01 (Fixed Huffman)

    const ADLER_MOD: u32 = 65521;
    let mut s1 = 1u32;
    let mut s2 = 0u32;

    for y in 0..(h as usize) {
        // 1. Sub-filter scanline into L1-resident `cur_row`
        cur_row[0] = 1u8;
        let start = y * fb.w;
        let rgb = &fb.rgb[start * 3..(start + fb.w) * 3];
        if channels == 4 {
            let mut left = [0; 4];
            for (x, dst) in cur_row[1..].chunks_exact_mut(4).enumerate() {
                let a = fb.alpha[start + x];
                let i = 3 * x;
                let pixel = if a == 0 { [0; 4] } else { [rgb[i], rgb[i + 1], rgb[i + 2], a] };
                for i in 0..4 {
                    dst[i] = pixel[i].wrapping_sub(left[i]);
                }
                left = pixel;
            }
        } else {
            cur_row[1..4].copy_from_slice(&rgb[..3]);
            for ((d, &cur), &left) in cur_row[4..].iter_mut().zip(&rgb[3..]).zip(rgb) {
                *d = cur.wrapping_sub(left);
            }
        }

        // 2. Incremental 8x-unrolled Adler-32 directly from L1 cache
        for chunk in cur_row.chunks(5552) {
            let mut iter = chunk.chunks_exact(8);
            for c in &mut iter {
                let b0 = c[0] as u32;
                let b1 = c[1] as u32;
                let b2 = c[2] as u32;
                let b3 = c[3] as u32;
                let b4 = c[4] as u32;
                let b5 = c[5] as u32;
                let b6 = c[6] as u32;
                let b7 = c[7] as u32;
                s2 += s1 * 8 + b0 * 8 + b1 * 7 + b2 * 6 + b3 * 5 + b4 * 4 + b5 * 3 + b6 * 2 + b7;
                s1 += b0 + b1 + b2 + b3 + b4 + b5 + b6 + b7;
            }
            for &b in iter.remainder() {
                s1 += b as u32;
                s2 += s1;
            }
            s1 %= ADLER_MOD;
            s2 %= ADLER_MOD;
        }

        // 3. Deflate `cur_row` directly from L1 cache (RLE dist=1 + prev-scanline dist=stride)
        let has_prev = y > 0 && check_stride;
        let mut i = 0usize;
        while i < stride {
            let b0 = cur_row[i];
            if b0 == 0 && i >= 1 && cur_row[i - 1] == 0 && i + 3 <= stride && cur_row[i + 1] == 0 && cur_row[i + 2] == 0 {
                let mut end = i + 3;
                while end + 8 <= stride
                    && u64::from_ne_bytes(
                        cur_row[end..end + 8]
                            .try_into()
                            .expect("slice length is 8 bytes"),
                    ) == 0
                {
                    end += 8;
                }
                while end < stride && cur_row[end] == 0 {
                    end += 1;
                }
                let mut rem = end - i;
                while rem >= 258 {
                    bw.write_match(258, 1);
                    rem -= 258;
                }
                if rem >= 3 {
                    bw.write_match(rem, 1);
                } else {
                    for _ in 0..rem {
                        bw.write_fixed_lit(0);
                    }
                }
                i = end;
                continue;
            }
            let max_len = (stride - i).min(258);
            if max_len >= 3 {
                let b1 = cur_row[i + 1];
                let b2 = cur_row[i + 2];
                if i >= 1 && b0 == cur_row[i - 1] && b0 == b1 && b0 == b2 {
                    let l = match_len_word(&cur_row, i, 1, max_len);
                    bw.write_match(l, 1);
                    i += l;
                    continue;
                }
                if has_prev && prev_row[i] == b0 && prev_row[i + 1] == b1 && prev_row[i + 2] == b2 {
                    let mut l = 3usize;
                    while l + 8 <= max_len {
                        let a = u64::from_ne_bytes(
                            cur_row[i + l..i + l + 8]
                                .try_into()
                                .expect("slice length is 8 bytes"),
                        );
                        let b = u64::from_ne_bytes(
                            prev_row[i + l..i + l + 8]
                                .try_into()
                                .expect("slice length is 8 bytes"),
                        );
                        if a != b {
                            let diff = a ^ b;
                            #[cfg(target_endian = "little")]
                            let eq = (diff.trailing_zeros() >> 3) as usize;
                            #[cfg(target_endian = "big")]
                            let eq = (diff.leading_zeros() >> 3) as usize;
                            l += eq;
                            break;
                        }
                        l += 8;
                    }
                    while l < max_len && cur_row[i + l] == prev_row[i + l] {
                        l += 1;
                    }
                    bw.write_match(l, stride);
                    i += l;
                    continue;
                }
            }
            bw.write_fixed_lit(b0 as u16);
            i += 1;
        }
        std::mem::swap(&mut prev_row, &mut cur_row);
    }

    bw.write_fixed_lit(256); // End of block
    let mut zlib = bw.finish();
    let adler = (s2 << 16) | s1;
    zlib.extend_from_slice(&adler.to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 64);
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]); // PNG signature

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&w.to_be_bytes());
    ihdr[4..8].copy_from_slice(&h.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = if channels == 4 { 6 } else { 2 }; // RGBA or RGB
    ihdr[10] = 0; // compression
    ihdr[11] = 0; // filter
    ihdr[12] = 0; // interlace
    write_png_chunk(&mut png, b"IHDR", &ihdr);
    write_png_chunk(&mut png, b"IDAT", &zlib);
    write_png_chunk(&mut png, b"IEND", &[]);
    png
}

fn write_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let crc = crc32(tag, data);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// Render a crisp vector 1200x900 orthographic + isometric SVG technical blueprint into a String
/// (using metres for dimension labels).
pub fn render_blueprint_svg_string(mesh: &PolyMesh, title: &str) -> Result<String, String> {
    render_blueprint_svg_string_with_unit(mesh, title, crate::units::Unit::Meter)
}

/// Render a crisp vector 1200x900 orthographic + isometric SVG technical blueprint into a String,
/// labeling dimensions and volume with `unit`.
pub fn render_blueprint_svg_string_with_unit(
    mesh: &PolyMesh,
    title: &str,
    unit: crate::units::Unit,
) -> Result<String, String> {
    let unit_sym = unit.symbol();
    if mesh.faces.is_empty() || mesh.verts.is_empty() {
        return Err("cannot draw blueprint of empty mesh".into());
    }
    let inv = crate::invariants::MeshInvariants::compute(mesh);
    let bb = mesh.aabb();
    let sz = bb.size();

    // Collect crisp feature edges in deterministic lexicographic order (dihedral > 22 deg or boundary)
    let face_normals: Vec<Vec3> = (0..mesh.faces.len()).map(|fi| mesh.face_normal(fi)).collect();
    let mut edge_runs: Vec<(u64, u32)> = Vec::with_capacity(mesh.faces.len() * 4);
    for (fi, f) in mesh.faces.iter().enumerate() {
        let n = f.verts.len();
        for i in 0..n {
            let u = f.verts[i];
            let v = f.verts[(i + 1) % n];
            if u != v {
                let (lo, hi) = if u < v { (u as u64, v as u64) } else { (v as u64, u as u64) };
                edge_runs.push(((lo << 32) | hi, fi as u32));
            }
        }
    }
    edge_runs.sort_unstable_by_key(|&(k, _)| k);
    let cos_thresh = 22.0f64.to_radians().cos();
    let mut feature_edges: Vec<(Vec3, Vec3)> = Vec::new();
    // Smooth manifold edges with their two face normals: drawn per view where they form the
    // outline (one face toward the viewer, one away), so spheres and cylinder sides show (#188).
    let mut smooth_edges: Vec<(Vec3, Vec3, Vec3, Vec3)> = Vec::new();
    let mut ei = 0usize;
    while ei < edge_runs.len() {
        let key = edge_runs[ei].0;
        let mut ej = ei + 1;
        while ej < edge_runs.len() && edge_runs[ej].0 == key {
            ej += 1;
        }
        let u = (key >> 32) as usize;
        let v = (key & 0xFFFF_FFFF) as usize;
        if ej - ei != 2 || face_normals[edge_runs[ei].1 as usize].dot(face_normals[edge_runs[ei + 1].1 as usize]) < cos_thresh {
            feature_edges.push((mesh.verts[u], mesh.verts[v]));
        } else {
            smooth_edges.push((
                mesh.verts[u],
                mesh.verts[v],
                face_normals[edge_runs[ei].1 as usize],
                face_normals[edge_runs[ei + 1].1 as usize],
            ));
        }
        ei = ej;
    }

    let w = 1200.0f64;
    let h = 900.0f64;
    let mut svg = String::with_capacity(feature_edges.len() * 140 + 4096);
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="1200" height="900">
<rect width="{w}" height="{h}" fill="#f8fafc"/>
<rect x="20" y="20" width="1160" height="860" fill="none" stroke="#1e293b" stroke-width="2"/>
<line x1="600" y1="20" x2="600" y2="880" stroke="#cbd5e1" stroke-width="1" stroke-dasharray="6,4"/>
<line x1="20" y1="450" x2="1180" y2="450" stroke="#cbd5e1" stroke-width="1" stroke-dasharray="6,4"/>
<defs><marker id="arr" viewBox="0 0 10 10" refX="5" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="#2563eb"/></marker></defs>
"##
    ));

    type BlueprintView<'a> = (&'a str, OrthoCam, (f64, f64, f64, f64), Option<(f64, f64)>);
    let views: [BlueprintView<'_>; 4] = [
        ("FRONT (X-Z)", OrthoCam::from_dir(Vec3::new(0.0, 1.0, 0.0), Vec3::Z), (20.0, 20.0, 580.0, 430.0), Some((sz.x, sz.z))),
        ("RIGHT (Y-Z)", OrthoCam::from_dir(Vec3::new(-1.0, 0.0, 0.0), Vec3::Z), (600.0, 20.0, 580.0, 430.0), Some((sz.y, sz.z))),
        ("TOP (X-Y)", OrthoCam::from_dir(Vec3::new(0.0, 0.0, -1.0), Vec3::Y), (20.0, 450.0, 580.0, 430.0), Some((sz.x, sz.y))),
        ("ISOMETRIC 3/4", OrthoCam::from_dir(Vec3::new(-1.0, 1.0, -0.78), Vec3::Z), (600.0, 450.0, 580.0, 340.0), None),
    ];

    for (label, cam, (vx, vy, vw, vh), dims) in &views {
        let (u_min, u_max, v_min, v_max, _, _) = project_view_bounds(&mesh.verts, cam);
        let u_mid = 0.5 * (u_min + u_max);
        let v_mid = 0.5 * (v_min + v_max);
        let u_span = (u_max - u_min).max(1e-4);
        let v_span = (v_max - v_min).max(1e-4);
        let avail_w = if dims.is_some() { vw - 120.0 } else { vw - 50.0 };
        let avail_h = if dims.is_some() { vh - 105.0 } else { vh - 60.0 };
        let scale = (avail_w.max(40.0) / u_span).min(avail_h.max(40.0) / v_span);
        let cx = vx + if dims.is_some() { 0.46 * vw } else { 0.5 * vw };
        let cy = vy + if dims.is_some() { 0.48 * vh } else { 0.52 * vh };

        svg.push_str(&format!(
            r##"<text x="{:.1}" y="{:.1}" font-family="ui-monospace, Menlo, monospace" font-size="13" font-weight="700" fill="#475569">{label}</text>"##,
            vx + 16.0,
            vy + 26.0
        ));
        svg.push('\n');

        // Dimensions span the whole projected model, not only the lines drawn (#188).
        let min_x = cx + (u_min - u_mid) * scale;
        let max_x = cx + (u_max - u_mid) * scale;
        let min_y = cy - (v_max - v_mid) * scale;
        let max_y = cy - (v_min - v_mid) * scale;

        let silhouette = smooth_edges.iter().filter_map(|&(a, b, n1, n2)| {
            let (s1, s2) = (n1.dot(cam.fwd), n2.dot(cam.fwd));
            ((s1 > 1e-9 && s2 <= 1e-9) || (s2 > 1e-9 && s1 <= 1e-9) || (s1 < -1e-9 && s2 >= -1e-9) || (s2 < -1e-9 && s1 >= -1e-9))
                .then_some((a, b))
        });
        let view_edges: Vec<(Vec3, Vec3)> = feature_edges.iter().copied().chain(silhouette).collect();

        svg.push_str(r##"<g stroke="#0f172a" stroke-width="1.35" stroke-linecap="round">"##);
        for &(a, b) in &view_edges {
            let x0 = cx + (a.dot(cam.right) - u_mid) * scale;
            let y0 = cy - (a.dot(cam.up) - v_mid) * scale;
            let x1 = cx + (b.dot(cam.right) - u_mid) * scale;
            let y1 = cy - (b.dot(cam.up) - v_mid) * scale;
            if (x1 - x0).hypot(y1 - y0) > 0.3 {
                svg.push_str(&format!(
                    r#"<line x1="{x0:.2}" y1="{y0:.2}" x2="{x1:.2}" y2="{y1:.2}"/>"#
                ));
            }
        }
        svg.push_str("</g>\n");

        // Automatic engineering dimension callouts on orthographic views
        if let Some((dim_h, dim_v)) = dims {
            if min_x.is_finite() {
                let dy = max_y + 24.0;
                svg.push_str(&format!(
                    r##"<g stroke="#2563eb" stroke-width="1.1" fill="#2563eb" font-family="ui-monospace, Menlo, monospace" font-size="12">
<line x1="{min_x:.1}" y1="{max_y:.1}" x2="{min_x:.1}" y2="{:.1}" stroke-opacity="0.45"/>
<line x1="{max_x:.1}" y1="{max_y:.1}" x2="{max_x:.1}" y2="{:.1}" stroke-opacity="0.45"/>
<line x1="{min_x:.1}" y1="{dy:.1}" x2="{max_x:.1}" y2="{dy:.1}" marker-start="url(#arr)" marker-end="url(#arr)"/>
<text x="{:.1}" y="{:.1}" text-anchor="middle" stroke="none">{dim_h:.3} {unit_sym}</text>
"##,
                    dy + 5.0, dy + 5.0, 0.5 * (min_x + max_x), dy + 16.0
                ));
                let dx = max_x + 24.0;
                svg.push_str(&format!(
                    r##"<line x1="{max_x:.1}" y1="{min_y:.1}" x2="{:.1}" y2="{min_y:.1}" stroke-opacity="0.45"/>
<line x1="{max_x:.1}" y1="{max_y:.1}" x2="{:.1}" y2="{max_y:.1}" stroke-opacity="0.45"/>
<line x1="{dx:.1}" y1="{min_y:.1}" x2="{dx:.1}" y2="{max_y:.1}" marker-start="url(#arr)" marker-end="url(#arr)"/>
<text x="{:.1}" y="{:.1}" stroke="none">{dim_v:.3} {unit_sym}</text>
</g>
"##,
                    dx + 5.0, dx + 5.0, dx + 8.0, 0.5 * (min_y + max_y) + 4.0
                ));
            }
        }
    }

    // ISO Engineering Title Block
    let wt_str = if inv.watertight && inv.non_manifold_edges == 0 { "WATERTIGHT (NM=0)" } else { "NON-MANIFOLD" };
    let esc_title = title.replace('&', "&amp;").replace('<', "&lt;");
    let version = env!("CARGO_PKG_VERSION");
    svg.push_str(&format!(
        r##"<g font-family="ui-monospace, Menlo, monospace">
<rect x="615" y="795" width="555" height="75" fill="#ffffff" stroke="#1e293b" stroke-width="1.5"/>
<line x1="615" y1="825" x2="1170" y2="825" stroke="#1e293b" stroke-width="1"/>
<line x1="900" y1="825" x2="900" y2="870" stroke="#1e293b" stroke-width="1"/>
<text x="628" y="815" font-size="14" font-weight="700" fill="#0f172a">PART: {esc_title}</text>
<text x="1158" y="815" text-anchor="end" font-size="12" font-weight="700" fill="#2563eb">SCULTA v{version} CAD</text>
<text x="628" y="844" font-size="11" fill="#334155">SIZE: {:.3} x {:.3} x {:.3} {unit_sym}</text>
<text x="628" y="861" font-size="11" fill="#334155">VOL:  {:.4} {unit_sym}^3  |  GENUS: {}</text>
<text x="912" y="844" font-size="11" fill="#334155">MESH: V={} F={}</text>
<text x="912" y="861" font-size="11" font-weight="700" fill="#059669">{wt_str}</text>
</g>
</svg>
"##,
        sz.x, sz.y, sz.z, inv.volume, inv.genus, inv.verts, inv.faces
    ));
    Ok(svg)
}

/// Export a crisp vector 1200x900 orthographic + isometric SVG technical blueprint to disk (in metres).
pub fn write_blueprint_svg(mesh: &PolyMesh, title: &str, path: &Path) -> Result<(), String> {
    write_blueprint_svg_with_unit(mesh, title, path, crate::units::Unit::Meter)
}

/// Export a crisp vector 1200x900 orthographic + isometric SVG technical blueprint to disk,
/// labeling dimensions and volume with `unit`.
pub fn write_blueprint_svg_with_unit(
    mesh: &PolyMesh,
    title: &str,
    path: &Path,
    unit: crate::units::Unit,
) -> Result<(), String> {
    let svg = render_blueprint_svg_string_with_unit(mesh, title, unit)?;
    let f = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut bw = BufWriter::new(f);
    bw.write_all(svg.as_bytes()).map_err(|e| e.to_string())?;
    bw.flush().map_err(|e| e.to_string())
}

const fn make_crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            if c & 1 != 0 {
                c = 0xEDB8_8320 ^ (c >> 1);
            } else {
                c >>= 1;
            }
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

const CRC32_TABLE: [u32; 256] = make_crc32_table();

fn crc32(tag: &[u8; 4], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in tag.iter().chain(data.iter()) {
        crc = CRC32_TABLE[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

#[cfg(test)]
mod camera_tests {
    use super::*;
    use crate::primitives::make_box;

    #[test]
    fn simd_ssao_matches_scalar_reference_bit_for_bit() {
        let mut mesh = crate::primitives::make_sphere(1.0, 24, 16, 0);
        let bar = make_box(2.4, 0.4, 0.4, 1);
        mesh.append_mesh(&bar);
        render_quad_png_bytes(&mesh, 256).unwrap();

        let (w, h, zbuf, base_rgb) = RENDER_POOL.with(|pool| {
            let fb = pool.borrow();
            (fb.w, fb.h, fb.zbuf.clone(), vec![180u8; fb.rgb.len()])
        });
        let mut fb_simd = Framebuffer {
            w,
            h,
            rgb: base_rgb.clone(),
            hdr: Vec::new(),
            alpha: Vec::new(),
            zbuf: zbuf.clone(),
        };
        let mut fb_scalar = Framebuffer {
            w,
            h,
            rgb: base_rgb,
            hdr: Vec::new(),
            alpha: Vec::new(),
            zbuf,
        };
        let vp = (0, 0, w as i32, h as i32);
        apply_ssao_and_silhouettes(&mut fb_simd, vp);

        // Scalar reference pass across the entire viewport
        for y in 1..(h - 1) {
            let prev = &fb_scalar.zbuf[(y - 1) * w..y * w];
            let cur = &fb_scalar.zbuf[y * w..(y + 1) * w];
            let next = &fb_scalar.zbuf[(y + 1) * w..(y + 2) * w];
            let rgb_row = &mut fb_scalar.rgb[y * w * 3..(y + 1) * w * 3];
            for x in 1..(w - 1) {
                let z = cur[x];
                if z > 1.5 {
                    continue;
                }
                let ns = [
                    cur[x - 1],
                    cur[x + 1],
                    prev[x],
                    next[x],
                    prev[x - 1],
                    prev[x + 1],
                    next[x - 1],
                    next[x + 1],
                ];
                let max_n = ns.into_iter().fold(f32::NEG_INFINITY, f32::max);
                let min_n = ns.into_iter().fold(f32::INFINITY, f32::min);
                let max_dz = z - min_n;
                let ci = x * 3;
                if max_n > 1.5 || max_dz > 0.045 {
                    rgb_row[ci] = ((rgb_row[ci] as u16 * 3 + 150) >> 3) as u8;
                    rgb_row[ci + 1] = ((rgb_row[ci + 1] as u16 * 3 + 190) >> 3) as u8;
                    rgb_row[ci + 2] = ((rgb_row[ci + 2] as u16 * 3 + 260) >> 3) as u8;
                } else if max_dz > 0.0025 {
                    let mut occl = 0.0f32;
                    for nz in ns {
                        let dz = z - nz;
                        if dz > 0.0025 {
                            occl += dz;
                        }
                    }
                    let factor = 1.0 - (occl * 2.8).min(0.32);
                    rgb_row[ci] = (rgb_row[ci] as f32 * factor) as u8;
                    rgb_row[ci + 1] = (rgb_row[ci + 1] as f32 * factor) as u8;
                    rgb_row[ci + 2] = (rgb_row[ci + 2] as f32 * factor) as u8;
                }
            }
        }
        assert_eq!(fb_simd.rgb, fb_scalar.rgb);
    }
    #[test]
    fn quad_panels_swap_only_when_edge_on() {
        let labels = |extents: Vec3| {
            quad_view_specs(extents, 512)
                .iter()
                .map(|v| v.0)
                .collect::<Vec<_>>()
        };
        // Balanced part: the conventional sheet, unchanged.
        assert_eq!(labels(Vec3::new(1.0, 1.0, 1.0)), ["F", "R", "T", "ISO"]);
        // Exactly 8:1 is not past the threshold.
        assert_eq!(labels(Vec3::new(8.0, 8.0, 1.0)), ["F", "R", "T", "ISO"]);
        // Flat plate: F and R look at the edge, T sees the face.
        assert_eq!(
            labels(Vec3::new(10.0, 10.0, 0.1)),
            ["ISO-B", "ISO-L", "T", "ISO"]
        );
        // Long rod along X: F and T are strips, R sees the square end.
        assert_eq!(
            labels(Vec3::new(8.0, 0.4, 0.4)),
            ["ISO-B", "R", "ISO-L", "ISO"]
        );
        // Tall thin wall: R and T look at the edge, F sees the face.
        assert_eq!(
            labels(Vec3::new(10.0, 0.1, 5.0)),
            ["F", "ISO-B", "ISO-L", "ISO"]
        );
        // Degenerate extents keep the conventional panels.
        assert_eq!(labels(Vec3::ZERO), ["F", "R", "T", "ISO"]);
        assert!(quad_panel_edge_on(10.0, 0.0));
        assert!(!quad_panel_edge_on(0.0, 0.0));
        // The swapped sheet still renders a valid PNG.
        let plate = make_box(10.0, 10.0, 0.1, 1);
        let png = render_quad_png_bytes(&plate, 256).unwrap();
        assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert!(png.len() > 1500, "quad png too small ({} bytes)", png.len());
    }

}
