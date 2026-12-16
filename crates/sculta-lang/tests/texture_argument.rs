//! `mat(texture=...)` reads a base-colour map from disk.
//!
//! Three things must hold: a real file is picked up and reaches the material, a
//! missing file fails with a message naming the path rather than silently rendering
//! untextured, and an evaluation with filesystem imports disabled refuses to read.

use sculta_core::Scene;
use sculta_lang::{eval_script, Dialect};

/// A 2x2 solid-red PNG with stored (uncompressed) deflate blocks.
fn tiny_png() -> Vec<u8> {
    let mut raw = Vec::new();
    for _ in 0..2 {
        raw.extend_from_slice(&[0u8, 255, 0, 0]);
        raw.extend_from_slice(&[255, 0, 0]);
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
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("sculta-tex-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn a_texture_argument_reaches_the_material() {
    let dir = temp_dir("hit");
    let path = dir.join("red.png");
    std::fs::write(&path, tiny_png()).expect("write png");

    let mut scene = Scene::new();
    let src = format!(
        "p = box(1,1,1) | unwrap() | mat(\"m\", texture=\"{}\")\n",
        path.to_string_lossy().replace('\\', "/")
    );
    eval_script(&mut scene, Dialect::Pipe, &src).expect("textured material");

    let mesh = scene.merged_scene_mesh().expect("scene mesh");
    let tex = mesh
        .materials
        .iter()
        .find_map(|m| m.base_color_tex.as_ref())
        .expect("material should carry a base colour map");
    assert_eq!(tex.mime, "image/png");
    assert_eq!(tex.data.len(), tiny_png().len());
}

#[test]
fn unwrap_tile_multiplies_the_charts_it_just_packed() {
    // A chart always lands in 0..1 however big the part is, so the same sheet puts eight
    // panels across a shin and eight across the torso. `tile` is the knob that fixes that,
    // and it has to multiply what unwrap produced rather than anything else.
    let uvs = |src: &str| {
        let mut scene = Scene::new();
        eval_script(&mut scene, Dialect::Pipe, src).expect("unwrap");
        let mesh = scene.merged_scene_mesh().expect("scene mesh");
        mesh.faces
            .iter()
            .flat_map(|f| f.uvs.iter().copied())
            .collect::<Vec<_>>()
    };

    let once = uvs("p = box(1,1,1) | unwrap()\n");
    let twice = uvs("p = box(1,1,1) | unwrap(tile=2)\n");
    let half = uvs("p = box(1,1,1) | unwrap(tile=0.5)\n");
    assert!(!once.is_empty(), "unwrap produced no UVs at all");
    assert_eq!(once.len(), twice.len());

    for (a, b) in once.iter().zip(twice.iter()) {
        assert!(
            (a[0] * 2.0 - b[0]).abs() < 1e-6 && (a[1] * 2.0 - b[1]).abs() < 1e-6,
            "tile=2 is not twice the chart: {a:?} -> {b:?}"
        );
    }
    for (a, b) in once.iter().zip(half.iter()) {
        assert!(
            (a[0] * 0.5 - b[0]).abs() < 1e-6 && (a[1] * 0.5 - b[1]).abs() < 1e-6,
            "tile=0.5 is not half the chart: {a:?} -> {b:?}"
        );
    }

    let mut scene = Scene::new();
    let err = eval_script(&mut scene, Dialect::Pipe, "p = box(1,1,1) | unwrap(tile=0)\n")
        .expect_err("tile=0 must be refused");
    assert!(
        err.to_string().contains("positive"),
        "unhelpful message for a zero tile: {err}"
    );
}

#[test]
fn a_missing_texture_file_is_an_error_not_a_silent_no_op() {
    let mut scene = Scene::new();
    let src = "p = box(1,1,1) | mat(\"m\", texture=\"does-not-exist.png\")\n";
    let err = eval_script(&mut scene, Dialect::Pipe, src).expect_err("should fail");
    let msg = err.to_string();
    assert!(
        msg.contains("cannot read") && msg.contains("does-not-exist.png"),
        "unhelpful error: {msg}"
    );
}

#[test]
fn a_disabled_filesystem_import_blocks_the_read() {
    let dir = temp_dir("blocked");
    let path = dir.join("red.png");
    std::fs::write(&path, tiny_png()).expect("write png");

    let mut scene = Scene::new();
    scene.allow_fs_import = false;
    let src = format!(
        "p = box(1,1,1) | mat(\"m\", texture=\"{}\")\n",
        path.to_string_lossy().replace('\\', "/")
    );
    let err = eval_script(&mut scene, Dialect::Pipe, &src).expect_err("should refuse");
    assert!(
        err.to_string().contains("filesystem imports are disabled"),
        "unexpected error: {err}"
    );
}
