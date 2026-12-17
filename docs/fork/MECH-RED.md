# Red mecha rebuild — modeling log

Goal: replace the box-built grey mech with a red heavy-assault mech in the spirit of the
user-supplied reference image (red armor over a graphite frame, large pauldrons, glowing core
and visor, heavy forearms and legs, gun in the screen-left hand). The reference is concept art
with many fine AI greebles; the target is its design language and silhouette, not an exact copy.
The image is not committed to the repository.

## First read of the reference

- Proportions: about seven to eight heads tall, narrow waist under a broad chest, shoulders
  noticeably wider than the hips, large forearms and thighs, compact head.
- Shapes: overlapping red armor plates with chamfered edges and dark gaps, not one smooth
  volume per limb. Black/graphite joints and pistons show between the plates.
- Light: orange chest core (hot white centre, orange ring), two angled collar vents, two narrow
  visor slits, a few small indicators; the rest is dark red/graphite.
- Extras: long rifle in the screen-left hand, open five-finger hand on the other side, layered
  knee caps and shin plates, big boots.
- Surface later: chipped red paint, dirt in recesses, subtle panel seams and bolts (not yet in
  this blockout).

## Blockout v0.3 (2026-12-17)

Files:

- `tools/mech_red.py` — generator, independent of `tools/mech.py`
- `sandbox/mechR.pipe` — generated pipe, **201 parts**, all strict-checked
- `sandbox/mechR-cam.json` — review camera (900×1100, slight low angle)
- `sandbox/mechR-preview.png` — gitignored render, regenerate with the commands below

Implemented in the blockout: superellipse lofts for chest, abdomen, helmet, forearms, thighs
and shins; curved loft pauldrons; beveled chest plates, collar, hip skirts, gaiters and boots;
spheres/cylinders for shoulders, elbows, hips, knees and ankles; horizontal collar vents and
round chest ports; six-bolt core housing; glowing core and eye slits; backpack/exhausts; fingers,
thumb and a rifle.

Regenerate and check:

```bash
python tools/mech_red.py
./target/release/sculta eval --strict --scene < sandbox/mechR.pipe
./target/release/sculta render --scene --camera sandbox/mechR-cam.json \
  --envmap sandbox/studio.hdr --key 1.0 --fill 0.35 --env 0.5 \
  --lamp 0.9,-3.2,7.2,180.0,8.5 --lamp 2.2,-4.6,1.2,35.0,9.0 \
  --lamp 0.0,4.0,5.5,80.0,9.0 --exposure 0.0 --shutter 1 \
  --out sandbox/mechR-preview.png < sandbox/mechR.pipe
```

Both commands exited 0 at v0.3. The old grey mech, its rig, all shots and the renderer are
unchanged.

## Known gaps in v0.3 (not a finished model)

- Pauldrons still read as wide curved slabs; the reference has thicker layered shells with
  cut-outs and a defined outer rim.
- Armor plates are clean and mostly flat; layered under-plates, panel cuts, more bevels and
  greebles are missing.
- The rifle is partly hidden behind the large forearm; its silhouette and the gripping hand
  need another pass.
- Poses are static and symmetric. A new rig with pivots matching these parts, plus a bent-knee
  and shoulder test, comes after the shape is stable.
- Materials are flat colors. Chipped red paint, dark recesses, edge wear and roughness variation
  are the next surface pass.

## Next passes

1. Shoulder and chest layering: outer rim, inset panels, cut-outs; reduce the slab read.
2. Hands, rifle and feet: visible grip, more distinct thumb/fingers, heavier toe and heel.
3. Surface pass: reusable red paint / worn metal texture, more panel seams, bolts and vents.
4. Rig and pose: new `mechR.json`, head/arm channels and a bent-knee test; then a hero still.
