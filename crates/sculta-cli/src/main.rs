//! sculta: Unix-composable headless 3D modeling CLI for AI agents.

use sculta_core::{LintOptions, LintProfile, MeshInvariants, Scene, Unit};
use sculta_lang::{
    eval_script_typed, spec_topic, Dialect, SPEC_COMPACT, SPEC_PIPE, SPEC_PIPE_GBNF,
};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process;

mod camera;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Write one line to stdout, returning `false` cleanly when a downstream pipe (`head`, `grep -q`, etc.) closes early.
fn write_stdout_line(line: &str) -> bool {
    let mut out = io::stdout().lock();
    match writeln!(out, "{line}").and_then(|()| out.flush()) {
        Ok(()) => true,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => false,
        Err(e) => {
            eprintln!("ERR: stdout write failed: {e}");
            process::exit(1);
        }
    }
}

const SCRIPT_OPTIONS: &str = "[--dialect|-d pipe|compact] [--unit|-u UNIT] [--strict|--no-strict] [--no-fs] [--allow-import-dir|--fs-root DIR] [--json] [--critique] [--profile general|mechanical|print] [--raw-box] [--contact-tolerance LEN] [--report-disjoint] [--scene] [--pivot origin|center|base] [--smooth DEG]";
const PREVIEW_OPTIONS: &str = "[--size PX] [--view quad|front|back|right|left|top|iso]";

fn command_usage(cmd: &str) -> Option<String> {
    let options = match cmd {
        "eval" | "lint" => format!(
            "{SCRIPT_OPTIONS} [--out|-o FILE] [--render PNG] [--draw SVG] {PREVIEW_OPTIONS} [file|-]"
        ),
        "render" => format!(
            "{SCRIPT_OPTIONS} (--out|-o|--render) PNG [--draw SVG] [{PREVIEW_OPTIONS} | --camera FILE] [file|-]"
        ),
        "draw" => format!(
            "{SCRIPT_OPTIONS} (--out|-o|--draw) SVG [--render PNG] {PREVIEW_OPTIONS} [file|-]"
        ),
        "inspect" => "[--unit|-u m|cm|mm|um|in|ft] [--yup|--no-yup] [--json] <file.(glb|obj|stl)>".into(),
        "spec" => "[--dialect|-d pipe|compact] [--topic|-t TOPIC | TOPIC] [--gbnf]".into(),
        "version" => return Some("sculta version | sculta --version | sculta -V".into()),
        _ => return None,
    };
    Some(format!("sculta {cmd} {options}"))
}

fn print_help() {
    let general_gap = LintOptions::for_profile(LintProfile::General).grazing_ratio;
    let mechanical_gap = LintOptions::for_profile(LintProfile::Mechanical).grazing_ratio;
    let usage = ["eval", "lint", "render", "draw", "inspect", "spec", "version"]
        .iter()
        .filter_map(|cmd| command_usage(cmd))
        .collect::<Vec<_>>()
        .join("\n  ");
    write_stdout_line(&format!(
        "sculta {VERSION} — pure-Rust headless 3D polyhedral modeling engine for AI agents\n\n\
         USAGE:\n  {usage}\n  sculta help [subcommand]\n  sculta --help\n\n\
         KEY OPTIONS:\n\
           --scene               Export/render/draw ALL named parts together\n\
                                 (default without --scene exports ONLY the last-modified part)\n\
           --out, -o FILE        Write a mesh or PNG. Repeat or separate paths with commas for eval and lint.\n\
           --render PNG          Render studio preview PNG (combine with --scene for full assembly)\n\
           --view VIEW           Preview angle: quad|front|back|right|left|top|iso (default: quad)\n\
           --size PX             Preview PNG size in pixels (default: 512)\n\
           --camera FILE         Render one JSON camera frame (eye, target, up, width, height,\n\
                                 and ortho_height or fov_y_degrees)\n\
           --focus METRES        Lens focus distance for depth of field (used with --dof)\n\
           --focal MM            Focal length, default 50 (35 wide, 85 portrait)\n\
           --fstop N             f-number, default 2.8 (smaller = shallower focus)\n\
           --sensor MM           Sensor height in mm, default 24 (full-frame)\n\
           --dof GAIN            Depth of field on; 1 = the blur the lens really gives\n\
           --fog DENSITY         Aerial haze per metre (0 = off)\n\
           --shutter N           Motion blur samples across the shutter (default 1 = off)\n\
           --white-balance K     Print for a K-kelvin illuminant (default 6500 = neutral)\n\
           --wb-gain R,G,B       The same balance written as gains\n\
           --env-flat R          A uniform environment of radiance R (white furnace / light tent)\n\
           --lamp X,Y,Z,I,RANGE  A lamp with a falloff: a pool of light and darkness around it\n\
           --spot X,Y,Z,TX,TY,TZ,I,ANGLE[,RANGE]\n\
                                 A cone light aimed at a point. ANGLE is the full cone in degrees\n\
           --travel METRES       How far the camera slides during the shutter\n\
           --pan DEGREES         How far the camera pans during the shutter (rotation, not a slide)\n\
           --draw SVG            Emit 3-view orthographic blueprint SVG (combine with --scene for full assembly)\n\
           --unit, -u UNIT       Model unit: m|cm|mm|um|in|ft (default: m)\n\
           --strict/--no-strict  Enforce watertight manifold geometry and reject perturbed Boolean results (default: --strict)\n\
           --critique            Run deterministic craftsmanship lint & assembly contact checks\n\
           --contact-tolerance L Absolute NEAR_GAP window in model units\n\
                                 (default: {general_gap:e} * each pair's bounding-box diagonal, {mechanical_gap:e} with --profile mechanical|print)\n\
           --report-disjoint     Also list DISJOINT pairs in the contact graph\n\
           --json                Emit machine-readable JSON observation to stdout\n\
           --pivot MODE          glTF node origin for every part: origin|center|base (default: origin)\n\
           --smooth DEG          Default auto-smooth angle for parts that never call smooth()/flat() (0 = flat)\n\
         \n\
         EXAMPLES:\n\
           sculta eval --scene --out scene.glb --render preview.png scene.sculta\n\
           sculta spec --topic deform     # also: curves, uv, remesh, scene\n\
         \n\
         EXIT CODES:\n\
           0  Success\n\
           1  Script, I/O, or export error\n\
           2  Invalid CLI usage or flag\n\
           3  Strict manifold/invariant check failed"
    ));
}

// A following flag cannot be an option value. Leave negative numbers and "-" alone.
fn option_value(args: &[String], i: usize) -> Option<&str> {
    let value = args.get(i + 1)?;
    if value.starts_with("--") || matches!(value.as_bytes(), [b'-', c] if c.is_ascii_alphabetic()) {
        return None;
    }
    Some(value)
}

fn set_input_file(input: &mut Option<String>, arg: &str) {
    if input.is_some() {
        eprintln!("ERR: unexpected extra input file '{arg}' (only one script file is accepted)");
        process::exit(2);
    }
    *input = Some(arg.to_string());
}

fn is_help(arg: &str) -> bool {
    matches!(arg, "--help" | "-h")
}

fn unknown_command(cmd: &str) -> ! {
    if cmd == "docs" {
        eprintln!("ERR: unknown subcommand 'docs'. Run `sculta spec` for the language reference or `sculta --help` for usage.");
    } else {
        eprintln!("ERR: unknown subcommand '{cmd}'. Run `sculta --help`.");
    }
    process::exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        print_help();
        return;
    };
    if is_help(cmd)
        || (cmd == "help" && args.get(1).is_none_or(|arg| is_help(arg) || arg == "help"))
    {
        print_help();
        return;
    }
    let help_flag = args[1..].iter().take_while(|arg| arg.as_str() != "--").any(|arg| is_help(arg));
    if cmd == "help" || (!matches!(cmd, "--version" | "-V") && help_flag) {
        let topic = if cmd == "help" { &args[1] } else { cmd };
        let usage = command_usage(topic).unwrap_or_else(|| unknown_command(topic));
        write_stdout_line(&format!("USAGE:\n  {usage}\n\n  -h, --help  Print this help"));
        return;
    }

    match cmd {
        "version" | "--version" | "-V" => {
            write_stdout_line(&format!("sculta {VERSION}"));
            return;
        }
        "spec" => {
            let mut dialect = Dialect::Pipe;
            let mut gbnf = false;
            let mut topic: Option<String> = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--dialect" | "-d" => {
                        if option_value(&args, i).is_none() {
                            eprintln!("ERR: --dialect requires value (pipe|compact)");
                            process::exit(2);
                        }
                        dialect = Dialect::parse_name(&args[i + 1]).unwrap_or_else(|e| {
                            eprintln!("ERR: {e}");
                            process::exit(2);
                        });
                        i += 2;
                    }
                    "--topic" | "-t" => {
                        if option_value(&args, i).is_none() {
                            eprintln!("ERR: --topic requires value (deform|curves|uv|remesh|scene)");
                            process::exit(2);
                        }
                        topic = Some(args[i + 1].clone());
                        i += 2;
                    }
                    "--gbnf" => {
                        gbnf = true;
                        i += 1;
                    }
                    arg if arg.starts_with('-') => {
                        eprintln!("ERR: unknown flag '{arg}' for `sculta spec`. Run `sculta --help`.");
                        process::exit(2);
                    }
                    arg if topic.is_none() => {
                        topic = Some(arg.to_string());
                        i += 1;
                    }
                    arg => {
                        eprintln!("ERR: unexpected argument '{arg}' for `sculta spec`. Run `sculta --help`.");
                        process::exit(2);
                    }
                }
            }
            if let Some(t) = topic {
                match spec_topic(&t) {
                    Ok(s) => {
                        write_stdout_line(s);
                    }
                    Err(e) => {
                        eprintln!("ERR: {e}");
                        process::exit(2);
                    }
                }
            } else if gbnf {
                write_stdout_line(SPEC_PIPE_GBNF);
            } else {
                write_stdout_line(match dialect {
                    Dialect::Pipe => SPEC_PIPE,
                    Dialect::Compact => SPEC_COMPACT,
                });
            }
            return;
        }
        "inspect" => {
            let mut unit = Unit::default();
            let mut as_json = false;
            let mut yup: Option<bool> = None;
            let mut mesh_file: Option<String> = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--unit" | "-u" => {
                        if option_value(&args, i).is_none() {
                            eprintln!("ERR: --unit requires value (m|cm|mm|um|in|ft)");
                            process::exit(2);
                        }
                        unit = Unit::parse(&args[i + 1]).unwrap_or_else(|e| {
                            eprintln!("ERR: {e}");
                            process::exit(2);
                        });
                        i += 2;
                    }
                    "--json" => {
                        as_json = true;
                        i += 1;
                    }
                    "--yup" => {
                        yup = Some(true);
                        i += 1;
                    }
                    "--no-yup" => {
                        yup = Some(false);
                        i += 1;
                    }
                    arg if arg.starts_with('-') => {
                        eprintln!("ERR: unknown flag '{arg}' for `sculta inspect`. Run `sculta --help`.");
                        process::exit(2);
                    }
                    arg if mesh_file.is_none() => {
                        mesh_file = Some(arg.to_string());
                        i += 1;
                    }
                    arg => {
                        eprintln!("ERR: unexpected extra argument '{arg}' for `sculta inspect`");
                        process::exit(2);
                    }
                }
            }
            let Some(path_str) = mesh_file else {
                eprintln!("ERR: `sculta inspect` requires a mesh file (.glb, .obj, or .stl)");
                process::exit(2);
            };
            let path = PathBuf::from(&path_str);
            let t0 = std::time::Instant::now();
            let mut scene = Scene::new();
            scene.unit = unit;
            // A GLB with several nodes is welded node by node, as `eval --scene` wrote it, so two
            // parts that touch do not share a vertex and each node is checked on its own.
            let is_glb = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("glb"));
            let loaded = match is_glb.then(|| scene.load_glb_parts(&path_str, yup)) {
                Some(Ok(parts)) => {
                    let mut parts = parts.into_iter();
                    let (name, mut mesh) = parts.next().expect("successful GLB import has a mesh");
                    let mut invs = Vec::new();
                    if !parts.as_slice().is_empty() {
                        invs.push((name, MeshInvariants::compute(&mesh)));
                        for (name, part) in parts {
                            invs.push((name, MeshInvariants::compute(&part)));
                            mesh.append_mesh(&part);
                        }
                    }
                    Ok((mesh, invs))
                }
                // Helper-only GLBs have no visual nodes. Keep the original mesh import for them.
                _ => scene.load_asset_mesh_with_opts(&path_str, yup).map(|mesh| (mesh, Vec::new())),
            };
            match loaded {
                Ok((mesh, part_invs)) => {
                    let inv = MeshInvariants::compute(&mesh);
                    let feats = sculta_core::features::extract_features(&mesh);
                    let ms = t0.elapsed().as_secs_f64() * 1000.0;
                    let name = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("mesh");
                    // One line per node; the tags line is left out, it only repeats `imported`.
                    let part_lines: String = part_invs
                        .iter()
                        .filter_map(|(n, i)| Some(format!("\n  {}", i.summary_line(n).lines().next()?)))
                        .collect();
                    let text = format!(
                        "OK [{ms:.2}ms]\n{}{part_lines}\n{}",
                        inv.summary_line(name),
                        feats.summary(name, unit)
                    );
                    if as_json {
                        let mut report = serde_json::json!({
                            "ok": true,
                            "elapsed_ms": ms,
                            "part": name,
                            "unit": unit.symbol(),
                            "invariants": inv,
                            "features": feats,
                            "text": text,
                        });
                        if !part_invs.is_empty() {
                            report["parts"] = part_invs
                                .iter()
                                .map(|(n, i)| serde_json::json!({ "name": n, "invariants": i }))
                                .collect();
                        }
                        write_stdout_line(&report.to_string());
                    } else {
                        write_stdout_line(&text);
                    }
                }
                Err(e) => {
                    if as_json {
                        write_stdout_line(&serde_json::json!({ "ok": false, "error": e }).to_string());
                    } else {
                        eprintln!("ERR: {e}");
                    }
                    process::exit(1);
                }
            }
            return;
        }
        "eval" | "lint" | "render" | "draw" => {}
        other => unknown_command(other),
    }

    let is_lint_cmd = args[0] == "lint";
    let is_render_cmd = args[0] == "render";
    let is_draw_cmd = args[0] == "draw";
    let mut dialect = Dialect::Pipe;
    let mut unit: Option<Unit> = None;
    let mut export_settings = sculta_core::ExportSettings::default();
    let mut strict = true;
    let mut allow_fs_import = true;
    let mut fs_import_root: Option<PathBuf> = None;
    let mut critique = is_lint_cmd;
    let mut lint_profile = LintProfile::General;
    let mut include_raw_box = false;
    let mut contact_tolerance: Option<f64> = None;
    let mut report_disjoint = false;
    let mut as_json = false;
    let mut export_scene = false;
    let mut out_paths: Vec<PathBuf> = Vec::new();
    let mut render_path: Option<PathBuf> = None;
    let mut draw_path: Option<PathBuf> = None;
    let mut render_size: usize = 512;
    let mut render_view: String = "quad".into();
        let mut render_fog: f32 = 0.0;
        let mut lens = sculta_core::render::Lens::default();
        let mut shutter_steps: u32 = 1;
        let mut shutter_travel: f32 = 0.0;
    let mut shutter_pan: f32 = 0.0;
    // Rig animation: a pose file and a time. Frame 0 with no rig is the still render.
    let mut softboxes: Vec<(f64, f64, f64, f32)> = Vec::new();
    // Lamps: position, intensity, range. Empty means the two directional lights only.
    let mut lamps: Vec<(f64, f64, f64, f32, f32)> = Vec::new();
    // Cone lights: origin, aim point, intensity, angle, range.
    #[allow(clippy::type_complexity)]
    let mut spots: Vec<(f64, f64, f64, f64, f64, f64, f32, f32, f32)> = Vec::new();
    let mut key_gain: f32 = 1.0;
    let mut fill_gain: f32 = 1.0;
    let mut env_gain: f32 = 1.0;
    let mut rig_path: Option<String> = None;
    let mut frame_time: f64 = 0.0;
    let mut camera_path = None;
    let mut preset_option = false;
    let mut in_file: Option<String> = None;
    let mut options_ended = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--" if !options_ended => {
                options_ended = true;
                i += 1;
            }
            arg if options_ended => {
                set_input_file(&mut in_file, arg);
                i += 1;
            }
            "--dialect" | "-d" => {
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --dialect requires value (pipe|compact)");
                    process::exit(2);
                }
                dialect = Dialect::parse_name(&args[i + 1]).unwrap_or_else(|e| {
                    eprintln!("ERR: {e}");
                    process::exit(2);
                });
                i += 2;
            }
            "--unit" | "-u" => {
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --unit requires value (m|cm|mm|um|in|ft)");
                    process::exit(2);
                }
                unit = Some(Unit::parse(&args[i + 1]).unwrap_or_else(|e| {
                    eprintln!("ERR: {e}");
                    process::exit(2);
                }));
                i += 2;
            }
            "--out" | "-o" => {
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --out requires path");
                    process::exit(2);
                }
                if is_render_cmd {
                    render_path = Some(PathBuf::from(&args[i + 1]));
                } else if is_draw_cmd {
                    draw_path = Some(PathBuf::from(&args[i + 1]));
                } else {
                    for part in args[i + 1].split(',') {
                        let p = part.trim();
                        if p.is_empty() {
                            eprintln!("ERR: --out list contains an empty path ('{}')", args[i + 1]);
                            process::exit(2);
                        }
                        out_paths.push(PathBuf::from(p));
                    }
                }
                i += 2;
            }
            "--render" => {
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --render requires PNG path");
                    process::exit(2);
                }
                render_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--draw" => {
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --draw requires SVG path");
                    process::exit(2);
                }
                draw_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--camera" if is_render_cmd => {
                camera_path = Some(PathBuf::from(option_value(&args, i).unwrap_or_else(|| {
                    eprintln!("ERR: --camera requires a JSON file");
                    process::exit(2)
                })));
                i += 2;
            }
            "--size" => {
                preset_option = true;
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --size requires pixel integer");
                    process::exit(2);
                }
                render_size = args[i + 1].parse::<u32>().unwrap_or_else(|_| {
                    eprintln!("ERR: invalid --size '{}': expected positive integer up to 4294967295", args[i + 1]);
                    process::exit(2);
                }) as usize;
                if render_size == 0 {
                    eprintln!("ERR: invalid --size '0': expected positive integer");
                    process::exit(2);
                }
                i += 2;
            }
            "--view" => {
                preset_option = true;
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --view requires value (quad|front|back|right|left|top|iso)");
                    process::exit(2);
                }
                render_view = args[i + 1].clone();
                i += 2;
            }
            // A softbox in the environment. Repeatable. AZ,EL,RADIUS,INTENSITY in
            // degrees and radiance: a metal mirrors the environment, so this is the only
            // way to give polished armour a highlight that has a shape.
            "--softbox" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --softbox needs AZ,EL,RADIUS,INTENSITY, e.g. --softbox -35,42,14,6");
                    process::exit(2);
                };
                let parts: Vec<&str> = v.split(',').map(str::trim).collect();
                if parts.len() != 4 {
                    eprintln!("ERR: --softbox needs four comma-separated values, got '{v}'");
                    process::exit(2);
                }
                let nums: Vec<f64> = parts
                    .iter()
                    .filter_map(|p| p.parse::<f64>().ok())
                    .collect();
                if nums.len() != 4 {
                    eprintln!("ERR: --softbox values must all be numbers, got '{v}'");
                    process::exit(2);
                }
                softboxes.push((nums[0], nums[1], nums[2], nums[3] as f32));
                i += 2;
            }
            // A lamp with a position, so its light falls off and leaves darkness around it.
            // Repeatable: --lamp 0,-1.5,6.5,140,9
            "--lamp" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --lamp needs X,Y,Z,INTENSITY,RANGE, e.g. --lamp 0,-1.5,6.5,140,9");
                    process::exit(2);
                };
                let parts: Vec<&str> = v.split(',').map(str::trim).collect();
                if parts.len() != 5 {
                    eprintln!("ERR: --lamp needs five comma-separated values, got '{v}'");
                    process::exit(2);
                }
                let nums: Vec<f64> = parts
                    .iter()
                    .filter_map(|p| p.parse::<f64>().ok())
                    .collect();
                if nums.len() != 5 {
                    eprintln!("ERR: --lamp values must all be numbers, got '{v}'");
                    process::exit(2);
                }
                lamps.push((nums[0], nums[1], nums[2], nums[3] as f32, nums[4] as f32));
                i += 2;
            }
            // A cone light: X,Y,Z, aim point X,Y,Z, intensity, cone angle in degrees, and an
            // optional range. The angle is the full cone, so 30 means 15 degrees either side.
            // Repeatable: --spot 4,-6,7,0,0,3,90,30
            "--spot" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --spot needs X,Y,Z,TX,TY,TZ,INTENSITY,ANGLE[,RANGE]");
                    process::exit(2);
                };
                let parts: Vec<&str> = v.split(',').map(str::trim).collect();
                if parts.len() != 8 && parts.len() != 9 {
                    eprintln!("ERR: --spot needs eight or nine comma-separated values, got '{v}'");
                    process::exit(2);
                }
                let nums: Vec<f64> = parts
                    .iter()
                    .filter_map(|p| p.parse::<f64>().ok())
                    .collect();
                if nums.len() != parts.len() {
                    eprintln!("ERR: --spot values must all be numbers, got '{v}'");
                    process::exit(2);
                }
                let range = if nums.len() == 9 { nums[8] as f32 } else { 18.0 };
                spots.push((
                    nums[0], nums[1], nums[2],
                    nums[3], nums[4], nums[5],
                    nums[6] as f32, nums[7] as f32, range,
                ));
                i += 2;
            }
            // Light gains. The key/fill/environment balance is a look, not a fixed
            // property of the renderer, so a shot sets it.
            "--key" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --key requires a gain, e.g. --key 3.5");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(g) if g.is_finite() && g >= 0.0 => key_gain = g,
                    _ => {
                        eprintln!("ERR: --key expects a non-negative gain, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            "--fill" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --fill requires a gain, e.g. --fill 0.3");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(g) if g.is_finite() && g >= 0.0 => fill_gain = g,
                    _ => {
                        eprintln!("ERR: --fill expects a non-negative gain, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            "--env" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --env requires a gain, e.g. --env 0.4");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(g) if g.is_finite() && g >= 0.0 => env_gain = g,
                    _ => {
                        eprintln!("ERR: --env expects a non-negative gain, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // Exposure in stops. It changes the image, not the geometry, so it stays a
            // view option next to --view rather than a scene statement. It must not mark
            // preset_option: like --focus and --dof, exposure is exactly what a camera
            // shot wants to pass, and setting that flag made --exposure unusable with
            // --camera ("camera supplies both view and image dimensions").
            "--exposure" | "--ev" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --exposure requires a value in stops, e.g. --exposure 0.5");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(ev) if ev.is_finite() => sculta_core::render::set_exposure_ev(ev),
                    _ => {
                        eprintln!("ERR: --exposure expects a number in stops, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // A real HDRI, not the analytic three-band sky. `--env` still scales it: the gain is
            // the exposure of the environment, the file is its shape.
            "--envmap" | "--hdri" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --envmap requires a path to a Radiance .hdr, e.g. --envmap sandbox/studio.hdr");
                    process::exit(2);
                };
                match std::fs::read(&v) {
                    Ok(bytes) => match sculta_core::env::EnvMap::from_hdr(&bytes) {
                        Ok(map) => {
                            if std::env::var_os("SCULTA_TRACE").is_some() {
                                eprintln!(
                                    "TRACE: envmap {v} {}x{} {} mips",
                                    map.base().width,
                                    map.base().height,
                                    map.level_count()
                                );
                            }
                            sculta_core::render::set_env_map(map);
                        }
                        Err(e) => {
                            eprintln!("ERR: --envmap could not read '{v}': {e}");
                            process::exit(2);
                        }
                    },
                    Err(e) => {
                        eprintln!("ERR: --envmap cannot open '{v}': {e}");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // White balance. `--white-balance 3200` means "print for a 3200 K illuminant";
            // `--wb-gain 1.10,1.0,0.92` writes the ratio directly when the shooter knows it.
            "--white-balance" | "--wb" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --white-balance requires a kelvin value, e.g. --white-balance 3200");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(k) if k.is_finite() && k >= 1000.0 && k <= 25000.0 => {
                        let g = sculta_core::render::white_balance_from_kelvin(k);
                        sculta_core::render::set_white_balance(g);
                    }
                    _ => {
                        eprintln!("ERR: --white-balance expects kelvin in 1000..25000, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // A dimmer on the practicals. The visor's radiance is a material property, so a
            // close-up cannot ask it to stop clipping without also changing the wide shots that
            // are already exposed for it; this knob scales every emissive surface for one render.
            "--emissive" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --emissive requires a gain, e.g. --emissive 2.5");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(g) if g.is_finite() && g >= 0.0 && g <= 1000.0 => {
                        sculta_core::render::set_emissive_gain(g);
                    }
                    _ => {
                        eprintln!("ERR: --emissive expects a gain in 0..1000, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // A uniform environment of one radiance in every direction. This is the white furnace
            // and also a photographer's light tent: the only environment with no direction in it,
            // which makes it the only one where "did the surface come back at its own albedo" is
            // a question with an answer.
            "--env-flat" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --env-flat requires a radiance, e.g. --env-flat 1.0");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(x) if x.is_finite() && x >= 0.0 && x <= 1.0e4 => {
                        sculta_core::render::set_env_map(sculta_core::env::EnvMap::uniform([x, x, x]));
                    }
                    _ => {
                        eprintln!("ERR: --env-flat expects a non-negative radiance, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            "--wb-gain" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --wb-gain requires R,G,B, e.g. --wb-gain 1.1,1.0,0.9");
                    process::exit(2);
                };
                let parts: Vec<&str> = v.split(',').collect();
                if parts.len() != 3 {
                    eprintln!("ERR: --wb-gain expects three comma-separated gains");
                    process::exit(2);
                }
                let mut g = [1.0f32; 3];
                for (slot, p) in g.iter_mut().zip(&parts) {
                    match p.trim().parse::<f32>() {
                        Ok(x) if x.is_finite() && x > 0.0 => *slot = x,
                        _ => {
                            eprintln!("ERR: --wb-gain expects positive numbers, got '{p}'");
                            process::exit(2);
                        }
                    }
                }
                sculta_core::render::set_white_balance(g);
                i += 2;
            }
            // Aerial perspective density, per metre. Zero (the default) keeps the
            // previews comparable with everything rendered before it existed.
            "--fog" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --fog requires a density per metre, e.g. --fog 0.04");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(d) if d.is_finite() && d >= 0.0 => render_fog = d,
                    _ => {
                        eprintln!("ERR: --fog expects a non-negative number, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // Depth of field: a focus distance in metres plus a strength. Kept as two
            // numbers because "how sharp is the subject" and "how fast does it fall
            // away" are different decisions a shot makes separately.
            "--focus" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --focus requires a distance in metres, e.g. --focus 4.5");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(d) if d.is_finite() && d > 0.0 => lens.focus = d,
                    _ => {
                        eprintln!("ERR: --focus expects a positive distance, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // A lens, not a slider: `--dof 1` means "the real blur this lens gives",
            // and any other number scales it for effect. Zero (the default) means the
            // preview is sharp, so every earlier render still reproduces.
            "--dof" | "--aperture" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --dof requires a gain, e.g. --dof 1");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(s) if s.is_finite() && s >= 0.0 => lens.gain = s,
                    _ => {
                        eprintln!("ERR: --dof expects a non-negative number, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            "--fstop" | "--f-number" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --fstop requires an f-number, e.g. --fstop 2.8");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(n) if n.is_finite() && n > 0.0 => lens.fstop = n,
                    _ => {
                        eprintln!("ERR: --fstop expects a positive f-number, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            "--focal" | "--focal-length" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --focal requires a focal length in millimetres");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(f) if f.is_finite() && f > 0.0 => lens.focal_mm = f,
                    _ => {
                        eprintln!("ERR: --focal expects a positive length in mm, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            "--sensor" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --sensor requires a sensor height in millimetres");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(s) if s.is_finite() && s > 0.0 => lens.sensor_mm = s,
                    _ => {
                        eprintln!("ERR: --sensor expects a positive height in mm, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // Motion blur: how many samples across the shutter, and how far the camera
            // slides during it. Two numbers because a shutter is a duration and a speed,
            // and a shot sets both.
            "--shutter" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --shutter requires a sample count, e.g. --shutter 16");
                    process::exit(2);
                };
                match v.parse::<u32>() {
                    Ok(n) if (1..=64).contains(&n) => shutter_steps = n,
                    _ => {
                        eprintln!("ERR: --shutter expects 1..64 samples, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            "--travel" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --travel requires a distance in metres, e.g. --travel 0.35");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(d) if d.is_finite() => shutter_travel = d,
                    _ => {
                        eprintln!("ERR: --travel expects a number of metres, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // Degrees of pan swept during the shutter. A pan is not a dolly: each point on
            // screen moves by its own amount, more toward the edges.
            "--pan" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --pan requires degrees swept during the shutter, e.g. --pan 1.2");
                    process::exit(2);
                };
                match v.parse::<f32>() {
                    Ok(d) if d.is_finite() => shutter_pan = d,
                    _ => {
                        eprintln!("ERR: --pan expects degrees, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            // Rig animation: --rig points at the pose file, --frame picks the time.
            "--rig" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --rig requires a JSON path, e.g. --rig shot/pose.json");
                    process::exit(2);
                };
                rig_path = Some(v.to_string());
                i += 2;
            }
            "--frame" => {
                let Some(v) = option_value(&args, i) else {
                    eprintln!("ERR: --frame requires a time in seconds, e.g. --frame 1.5");
                    process::exit(2);
                };
                match v.parse::<f64>() {
                    Ok(t) if t.is_finite() && t >= 0.0 => frame_time = t,
                    _ => {
                        eprintln!("ERR: --frame expects a time in seconds, got '{v}'");
                        process::exit(2);
                    }
                }
                i += 2;
            }
            "--strict" => {
                strict = true;
                i += 1;
            }
            "--no-strict" => {
                strict = false;
                i += 1;
            }
            "--no-fs" => {
                allow_fs_import = false;
                i += 1;
            }
            "--allow-import-dir" | "--fs-root" => {
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: {} requires a directory path", args[i]);
                    process::exit(2);
                }
                fs_import_root = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--critique" => {
                critique = true;
                i += 1;
            }
            "--profile" => {
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --profile requires value (general|mechanical|print)");
                    process::exit(2);
                }
                lint_profile = LintProfile::parse(&args[i + 1]).unwrap_or_else(|e| {
                    eprintln!("ERR: {e}");
                    process::exit(2);
                });
                critique = true;
                i += 2;
            }
            "--raw-box" => {
                include_raw_box = true;
                i += 1;
            }
            "--contact-tolerance" => {
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --contact-tolerance requires a length in model units");
                    process::exit(2);
                }
                match args[i + 1].parse::<f64>() {
                    Ok(t) if t.is_finite() && t > 0.0 => contact_tolerance = Some(t),
                    _ => {
                        eprintln!(
                            "ERR: --contact-tolerance must be a positive finite length (got '{}')",
                            args[i + 1]
                        );
                        process::exit(2);
                    }
                }
                i += 2;
            }
            "--report-disjoint" => {
                report_disjoint = true;
                i += 1;
            }
            "--json" => {
                as_json = true;
                i += 1;
            }
            "--scene" => {
                export_scene = true;
                i += 1;
            }
            "--pivot" => {
                if option_value(&args, i).is_none() {
                    eprintln!("ERR: --pivot requires value (origin|center|base)");
                    process::exit(2);
                }
                export_settings.pivot = sculta_core::Pivot::parse(&args[i + 1]).unwrap_or_else(|e| {
                    eprintln!("ERR: {e}");
                    process::exit(2);
                });
                i += 2;
            }
            "--smooth" => {
                let deg = args.get(i + 1).and_then(|v| v.parse::<f64>().ok()).filter(|d| d.is_finite() && *d >= 0.0);
                let Some(deg) = deg else {
                    eprintln!("ERR: --smooth requires an angle in degrees (e.g. 35; 0 = flat)");
                    process::exit(2);
                };
                export_settings.smooth_deg = Some(deg.min(180.0));
                i += 2;
            }
            arg if arg.starts_with('-') && arg != "-" => {
                eprintln!("ERR: unknown flag '{arg}'. Run `sculta --help`.");
                process::exit(2);
            }
            arg => {
                set_input_file(&mut in_file, arg);
                i += 1;
            }
        }
    }

    if is_render_cmd && render_path.is_none() {
        eprintln!("ERR: `sculta render` requires `--out preview.png`");
        process::exit(2);
    }
    if preset_option && camera_path.is_some() {
        eprintln!("ERR: --camera supplies both view and image dimensions");
        process::exit(2)
    }
    if is_draw_cmd && draw_path.is_none() {
        eprintln!("ERR: `sculta draw` requires `--out blueprint.svg`");
        process::exit(2);
    }
    if let Some(ref png) = render_path {
        require_extension(if is_render_cmd { "--out" } else { "--render" }, png, "png");
    }
    if let Some(ref svg) = draw_path {
        require_extension(if is_draw_cmd { "--out" } else { "--draw" }, svg, "svg");
    }

    let fail_io = |msg: String| -> ! {
        if as_json {
            write_stdout_line(&serde_json::json!({ "ok": false, "error": msg }).to_string());
        } else {
            eprintln!("ERR: {msg}");
        }
        process::exit(1);
    };

    let src = match in_file.as_deref() {
        None | Some("-") => {
            let mut buf = String::new();
            if let Err(e) = io::stdin().read_to_string(&mut buf) {
                fail_io(format!("stdin read failed: {e}"));
            }
            buf
        }
        Some(path) => match std::fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) => fail_io(format!("cannot read '{path}': {e}")),
        },
    };

    let mut scene = Scene::new();
    scene.strict_manifold = strict;
    scene.allow_fs_import = allow_fs_import;
    scene.fs_import_root = fs_import_root;
    // Script statements `pivot(...)` / `smooth(...)` override these command-line defaults.
    scene.export_settings = export_settings;
    if let Some(u) = unit {
        scene.unit = u;
    }

    match eval_script_typed(&mut scene, dialect, &src) {
        Ok(mut obs) => {
            let total_objs = scene.part_names().len() + scene.total_instance_count();
            let wrote_any = !out_paths.is_empty() || render_path.is_some() || draw_path.is_some();
            if !export_scene && wrote_any && total_objs > 1 {
                let last = scene.last_part_name().unwrap_or("last");
                let note = format!(
                    "scene has {total_objs} objects, but exported/rendered only the last part ('{last}') because --scene was not set. Pass --scene to export/render all {total_objs} objects together."
                );
                eprintln!("NOTE: {note}");
                // A caller that reads only the JSON on stdout must see it too.
                if as_json {
                    obs.warnings.push(note);
                }
            }
            if export_scene && wrote_any {
                let helpers = scene.consumed_helper_names();
                if !helpers.is_empty() {
                    eprintln!(
                        "NOTE: --scene includes {} consumed helper part(s) [{}]; prefix helpers with '_' or call del() to omit them from multi-part exports.",
                        helpers.len(),
                        helpers.join(", ")
                    );
                }
            }
            let fail_output = |msg: String| -> ! {
                if as_json {
                    write_stdout_line(&serde_json::json!({ "ok": false, "error": msg }).to_string());
                } else {
                    eprintln!("ERR: {msg}");
                }
                process::exit(1);
            };
            // Pose before anything reads the scene, so exports and renders agree on the
            // frame. A rig that names no existing part is reported rather than ignored: a
            // typo in a joint name would otherwise render a frozen shot that looks fine.
            if let Some(ref path) = rig_path {
                let text = match std::fs::read_to_string(path) {
                    Ok(t) => t,
                    Err(e) => fail_output(format!("cannot read rig '{path}': {e}")),
                };
                let rig = match sculta_core::rig::Rig::from_json(&text) {
                    Ok(r) => r,
                    Err(e) => fail_output(format!("rig '{path}': {e}")),
                };
                match scene.pose_in_place(&rig, frame_time) {
                    Ok(0) => fail_output(format!(
                        "rig '{path}' drives no parts in this scene; joint names are [{}], parts are [{}]",
                        rig.joints.iter().map(|j| j.name.as_str()).collect::<Vec<_>>().join(", "),
                        scene.part_names().join(", ")
                    )),
                    Ok(_) => {}
                    Err(e) => fail_output(format!("posing at t={frame_time}: {e}")),
                }
            }
            // Reject an unsupported later format before replacing any earlier output.
            if out_paths.len() > 1 {
                for out in &out_paths {
                    if out.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
                        continue; // CLI previews use the renderer, even for single parts.
                    }
                    if let Err(err) = sculta_core::export::validate_export_path(out, export_scene) {
                        fail_output(format!("{}: {err}", out.display()));
                    }
                }
            }
            for out in out_paths.iter().chain(render_path.iter()) {
                if out.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
                    // Image effects belong to the frame, not to one render entry point: the
                // free-camera path used to skip these and silently ignore --dof.
                sculta_core::render::set_light_gain(key_gain, fill_gain, env_gain);
                sculta_core::render::clear_env_sources();
                for (az, el, radius, intensity) in &softboxes {
                    sculta_core::render::add_env_source(*az, *el, *radius, *intensity);
                }
                sculta_core::render::clear_point_lights();
                for (x, y, z, intensity, range) in &lamps {
                    sculta_core::render::add_point_light(*x, *y, *z, *intensity, *range);
                }
                sculta_core::render::clear_spot_lights();
                for s in &spots {
                    sculta_core::render::add_spot_light(
                        s.0, s.1, s.2, s.3, s.4, s.5, s.6, s.8, s.7,
                    );
                }
                sculta_core::render::set_fog_density(render_fog);
                sculta_core::render::set_lens(lens);
                sculta_core::render::set_shutter(shutter_steps, shutter_travel);
    sculta_core::render::set_shutter_pan(shutter_pan);
                let res = if let Some(ref path) = camera_path {
                        camera::render(&scene, export_scene, path, out)
                    } else if export_scene {
                        scene.render_preview_scene_view(out, render_size, &render_view)
                    } else {
                        scene.render_preview_view(out, None, render_size, &render_view)
                    };
                    if let Err(e) = res {
                        fail_output(format!("render failed: {e}"));
                    }
                } else if export_scene {
                    if let Err(e) = scene.export_scene_path(out) {
                        fail_output(format!("scene export failed: {e}"));
                    }
                } else if let Err(e) = scene.export(out, None) {
                    fail_output(format!("export failed: {e}"));
                }
            }
            if let Some(ref svg) = draw_path {
                let res = if export_scene {
                    scene.export_blueprint_svg_scene(svg)
                } else {
                    scene.export_blueprint_svg(svg, None)
                };
                if let Err(e) = res {
                    fail_output(format!("draw failed: {e}"));
                }
            }
            let lint_report = if critique {
                let mut opts = LintOptions::for_profile(lint_profile);
                opts.include_raw_box = include_raw_box;
                opts.contact_tolerance = contact_tolerance;
                opts.report_disjoint = report_disjoint;
                Some(scene.lint(opts))
            } else {
                None
            };
            if is_lint_cmd {
                let rep = lint_report.expect("is_lint_cmd forces critique = true");
                if as_json {
                    let mut value = serde_json::to_value(&rep).expect("LintReport serialization is infallible");
                    if let Some(obj) = value.as_object_mut() {
                        obj.insert("warnings".into(), serde_json::json!(obs.warnings));
                        obj.insert("boolean_approximate".into(), serde_json::json!(obs.boolean_approximate));
                    }
                    write_stdout_line(&value.to_string());
                } else {
                    write_stdout_line(&rep.full_text());
                    for warning in &obs.warnings {
                        eprintln!("WARN: {warning}");
                    }
                }
            } else if as_json {
                if let Some(rep) = lint_report {
                    let mut val = serde_json::to_value(&obs)
                        .expect("Observation serialization is infallible");
                    if let Some(obj) = val.as_object_mut() {
                        obj.insert(
                            "lint".into(),
                            serde_json::to_value(&rep)
                                .expect("LintReport serialization is infallible"),
                        );
                    }
                    write_stdout_line(&val.to_string());
                } else {
                    write_stdout_line(
                        &serde_json::to_string(&obs)
                            .expect("Observation serialization is infallible"),
                    );
                }
            } else if write_stdout_line(&obs.text) {
                if let Some(rep) = lint_report {
                    if let Some(crit) = rep.critique_text() {
                        write_stdout_line(&crit);
                    }
                }
            }
            if strict && !obs.ok {
                process::exit(3);
            }
        }
        Err(e) => {
            let msg = e.to_string();
            if as_json {
                write_stdout_line(&serde_json::json!({ "ok": false, "error": msg }).to_string());
            } else {
                eprintln!("ERR: {msg}");
            }
            if strict && e.is_invariant_violation() {
                process::exit(3);
            }
            process::exit(1);
        }
    }
}

/// Exit with a usage error unless `path` ends in `.{ext}` (any case): the render path always
/// gets PNG bytes and the draw path always gets SVG, whatever the file is called.
fn require_extension(flag: &str, path: &Path, ext: &str) {
    if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)) {
        eprintln!("ERR: {flag} expects a .{ext} path (got '{}')", path.display());
        process::exit(2);
    }
}
