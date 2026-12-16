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
