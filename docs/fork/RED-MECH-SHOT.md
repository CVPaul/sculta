# Red mech — first desert shot

A 3.0 s, 24 fps, 848×356 (2.39:1) low three-quarter push-in on the red mech in the
desert set. This is a film-track test, not more model cleanup: the model is frozen
and the camera, a small head/free-arm beat and depth of field carry the shot.

- Master: `sandbox/film/red-shot/f0000.png` … `f0071.png` (72 frames).
- Review GIFs: `sandbox/film/red-shot.gif` (848×356, 24 fps, 8.3 MB) and
  `sandbox/film/red-shot-review.gif` (424×178, 12 fps, 1.3 MB); contact sheet:
  `sandbox/film/red-shot-contact.png` (0.66 MB).
- Camera: eye `(-3.80,-10.30,1.02)` → `(-1.95,-7.75,1.38)`, target
  `(0,0,2.5)`, fov `38°` → `36.5°`; one Hermite path, whole-shot eased.
- Performance: head yaw `0° → -6° → 0°`; free-arm `upper_arm_r` `-4° → -9° → -4°`.
  The gun arm stays in the reference pose.
- Render: `python tools/shot_red.py` (writes `sandbox/mechR-shot.json` and
  `sandbox/film/red-shot/render.sh`), then
  `bash sandbox/film/red-shot/render.sh`. The renderer is ~single-threaded per
  frame; the script runs six frames at a time (20 cores available).
- Lighting: the existing desert hero setup — `desert_sky.hdr`, env 0.50, key 2.35,
  fill 0.07, exposure -0.72, fog 0.003, white balance 5300, 35 mm f/4 DOF.
- Assemble: `python tools/encode.py --dir sandbox/film/red-shot --fps 24 --scale 1
  --out sandbox/film/red-shot.gif`.

Known limits: no motion blur yet (`--shutter` was disabled because the 8-sample
shutter at this scene size measured ~125 s/frame); the 3 s length is a tease, not a
finished scene; only one gesture, no walk cycle or muzzle flash; the 1307-part
scene re-evaluates every frame; there is no MP4 path because this machine has no
ffmpeg, so the review copy is GIF. Next film actions: measure motion blur on a
smaller scene, extend to 8–12 s or cut two shots, then add a dirt/dust plate in
compositing.
