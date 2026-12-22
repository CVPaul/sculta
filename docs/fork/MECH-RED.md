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

## Round 1 toward the 1:1 goal (v0.7)

- Shoulders: replaced the vertical arc slab with `pauldron_cap`, a **solid** dome lofted
  across the shoulder (local Z becomes world X), with an arching front-to-back section and a
  closing bottom chord. It spans roughly x=0.88..1.44 m at z=3.56..3.98 m. A first version
  spanning x=0.81..1.55 m with an open underside was rejected: from the low camera it read as a
  pair of red barrels with a dark slot. A later shoulder-top vent block was also removed because
  it looked like black ears. The same 201-part count is kept.
- Head: added a swept-back crest fin (`crest_fin`) over a base, a central forehead ridge, a
  slightly taller brow, and more slanted eye slits. The old single box crest and the small
  `pad_ridge` spikes are gone.
- `eval --strict --scene` and the review render both exited 0 again. The preview shows the new
  v0.7 silhouette; the head still reads as a simple helmet and the shoulder caps are smooth
  domes, not yet the reference's layered shells.

## Round 2 — custom chest plates (v0.8)

- Added `plate_xz`: a 2D polygon extruded along local Z, beveled, rotated 90° about X and
  placed so local (x,y) become world (x,z) and thickness becomes -world Y. A `mirrored`
  helper flips the outline and reverses winding for the left side.
- Replaced both rotated bevel-box pec plates with 9-point polygons: top wider than bottom,
  bottom edges sloping down toward the core, outer edge near the armpit. The old pec seam was
  re-angled; the round chest ports moved forward onto the new plate surface. Points stay
  trapped under the core ring, so the two plates read as separate armour pieces.
- Tried a smaller second shoulder cap layered on each cap (v0.9). It did not read as a layer
  in the same red material and was removed; shoulder layering is still open. The part count
  stays 201, and strict eval plus the review render both exit 0.
- The chest now has angular cut plates instead of boxes, but is still a clean blockout: no
  wear, no fine panel cuts, and shoulders remain smooth domes.

## Round 3 — shoulder cutouts and chest detail (v0.11)

- Pauldrons: added a dark front vent on each cap, sitting on the cap surface at about
  x=1.30 m, z=3.68 m, with a red_dark frame and two thin steel slats. A new red
  `shoulder_guard` sits in front of each shoulder ball below the cap, covering part of the bare
  black sphere and adding a second plate layer. Earlier attempts at shoulder-top vents looked
  like ears (v0.6); the lower surface-mounted vent reads as a cutout from the review camera.
- Chest: added a vertical panel line, a small dark inspection hatch with a steel bolt, and two
  lower-edge bolts per pec. The lower `chest_low` piece is now a 4-point trapezoid cut plate
  rather than a box.
- The model is now **221 parts**. `sculta eval --strict --scene` and the 900×1100 preview
  render both exited 0. Shoulder shells are still smooth domes; vents and bolts are still
  coarse blockout details, not the reference's fine-greeble density.

## Round 4 — abdomen mechanics and a heavier rifle (v0.14)

- Abdomen: added a central steel spine over the ribbed midsection, dark collars at both ends
  of each diagonal/vertical actuator, and one curved black hose per side with two steel clamps.
  The hoses are real `tube` sweeps, not painted lines, and sit in front of the black ribs.
- Rifle: enlarged the receiver and stock, added a red side plate with a dark inset and steel
  rib, side-mounted scope tube and cap, a red receiver shroud, thicker barrel shroud, barrel
  and muzzle brake, two steel barrel bands, a tilted magazine and a red sight block. The
  gun-side hand got its own red back-of-hand plate.
- The model is now **239 parts**. `sculta eval --strict --scene` and the 900×1100 preview
  render both exited 0. The mech still reads as a clean red robot; it is far from the reference's
  layered, weathered finish.

## Round 5 — layered leg armor (v0.18)

- Thighs: replaced the rectangular plate and three slots with an 8-point cut plate, a smaller
  6-point red_dark upper overlay, two short black slots and bolts moved back onto the new
  surfaces. The side plate stays. The outer silhouette still comes from the loft; the plates
  now step forward with a visible seam rather than sitting as one flat panel.
- Shins: 9-point cut main plate with a 6-point red_dark top overlay, two short slots, and
  bolts relocated to the new plate/overlay faces.
- Knees: box guards replaced with a 7-point pointed shield plate; the small red_dark trim stays.
- Feet: added a raised toe ridge and a red_dark heel cap on top of the existing splayed boot
  assembly. No IK or leg rig yet.
- The model is now **243 parts**. Strict eval and the 900×1100 review render both exit 0.
  The shoulder shell, hand/finger detail, weathered materials and pose remain unfinished.

## Round 6 — worn red paint (v0.21)

- New `tools/red_wear.py` writes two 1024×1024 maps: `sandbox/red_wear.png` (sRGB base
  colour) and `sandbox/red_wear_orm.png` (R unused, G roughness, B metallic). FFT-filtered
  periodic noise supplies mottling; paint chips, scratches, gouges and speckles are drawn
  wrapped on a 3×3 tile and cropped, so the maps repeat without hard seams. Chips are exposed
  grey metal with higher metallic and lower roughness in the ORM map; dirt raises roughness
  and darkens the base colour.
- The `red` material now uses a white scalar colour with both maps. Every major red-part
  helper (`bevel_box`, `loft_round`, `plate_xz`, `pauldron_cap`, plus the generic primitives)
  emits `unwrap(tile≈1.6×span)` before material assignment, so the maps actually sample.
  `red_dark` stays flat dark red as a clean contrast layer. The ground, joints, rifle, steel
  and glow materials are unchanged.
- The model is still 243 parts. Strict eval and the 900×1100 preview render exit 0; the only
  evaluator warnings are the existing clamped-bevel notices, not UV or texture failures.
  The old flat-red colour is replaced by mottled paint, chips and scratches; exposure was not
  changed. Still a blockout: there is no new rig/pose, no fine greeble density, and the
  shoulders remain smooth caps.

## Round 7 — hand armor and a rejected shoulder top plate (v0.24)

- Tried a raised red_dark top plate on each shoulder cap with two top bolts. In the review render
  the plates read as flat T-bars floating over the domes, so they and the bolts were removed. A
  thin outer rim plate at the end of each cap remains; it is subtle and mostly reads as an edge.
- Hands: the open hand now has four red_dark finger armour plates on the upper segments, a
  matching thumb plate, a knuckle plate and a steel knuckle bolt. The gun hand gained a
  red_dark knuckle plate in addition to its red back-of-hand plate.
- The model is now **253 parts**. Strict eval and the 900×1100 review render both exit 0 with the
  worn-paint maps active. Shoulders are still smooth caps; the reference layers and the pose/rig
  are still open. Still a blockout, not 1:1.

## Round 8 — new rig and a joint test pose (v0.25)

- `tools/mech_red.py` now emits `sandbox/mechR.json` (rest) and
  `sandbox/mechR-pose.json` (test pose) beside the pipe. The rig has **11 joints**:
  `head`, `upper_arm_r/l`, `forearm_r/l`, `thigh_r/l`, `shin_r/l`, `ankle_r/l`, driving
  **171 parts**; the torso, chest, pelvis, abdomen, backpack and static details are left in
  place. Each part is owned by exactly one joint or is static. The check in the generator
  reports 11 joints and 171 driven parts for both files.
- The ankle ball was renamed `ankle_r/ankle_l` so the ankle joint has a namesake part
  (otherwise `Scene::pose_in_place` stops before its carry list). Carries follow the old
  rig's one-axis-per-joint style: shoulder Y, elbow Y, hip X, knee X, ankle X; the head turns
  about Z. The rifle and gripping fingers are carried by `forearm_l`; open-hand fingers and
  armour by `forearm_r`.
- Rest check: rendering with `mechR.json` at frame 0 produced the **same SHA-256**
  (`55084056ddac09165ce10c3d5f5bff0084313bb188887dc8912b2b5181bff782`) as the unrigged
  `mechR-preview.png`. The pose test uses head +12°, right upper arm -14°, right forearm 22°,
  left upper arm +6°, left forearm 12°, right thigh -10°, right shin 20°, right ankle -10°;
  both script exits are 0. The test render (`mechR-pose.png`) shows the head, both arms, the
  rifle and the right leg following their joints.
- There is no root translation or ground-contact solve yet, so the bent right foot lifts off
  the floor; this is a rig test, not the reference stance. Still **253 parts**, no new renderer
  code, and still far from a 1:1 copy.

## Round 9 — grounded crouch with a prismatic root (v0.27)

- Added a root joint `pelvis` at the front of the rig: `kind: "prismatic"`, Z axis,
  limits −0.25..0.10 m. It drives `pelvis` itself and carries the 80 otherwise-static torso,
  chest, abdomen, neck, backpack and detail parts; every previous top-level joint is now a
  child of `pelvis`. All parts except the ground are driven: **12 joints, 252 parts**.
- Rest check still holds: with root translation 0 and all revolute joints 0, the rigged render
  is byte-identical to the unrigged preview (`55084056…1bff782`). Both render commands and the
  strict eval exit 0.
- Reference-like test crouch: both thighs −14°, both shins +28°, both ankles −14° (the sum is
  zero, so both feet stay level). The hip–knee–ankle geometry raises the ankles by
  **0.055844 m**, so the root translates by **−0.055844 m** and the feet return to the floor.
  Head +10°; upper arms −10°/+6°; forearms +14°/+8°. A wider pose camera
  (`sandbox/mechR-pose-cam.json`, FOV 33.5°, target z 2.12) frames the feet and the contact
  shadows; `mechR-pose.png` is the generated pose image.
- The legs are still symmetric (no stride or weight shift); the grounding is geometric, not an
  IK/contact solver. This is a rig/pose step, not the reference stance; the model is still a
  blockout far from 1:1.

## Round 10 — asymmetric grounded stride (v0.28)

- Replaced the symmetric crouch with a stride: the screen-left (gun-side) leg is forward and
  bends more — thigh −18°, shin +34°, ankle −16°; the screen-right leg sits back — thigh −6°,
  shin solved at **29.002926°**, ankle **−23.002926°**. All three angles sum to zero on each
  leg, so both feet stay level.
- The generator now solves the second shin so both ankles rise by the same amount:
  **0.082114725 m** on both sides (difference asserted below 1e-9), then moves the root down by
  **−0.082114725 m**. Both soles are at the same height on the floor; the feet are separated in
  depth by the stride. Head is +8°; the arm channels are unchanged.
- Rest identity still holds: rigged rest render SHA-256 equals the unrigged preview
  (`55084056…1bff782`). Strict eval, rest render and stride render all exit 0; the pose uses
  `mechR-pose-cam.json`.
- Grounding here is a closed-form leg-chain solve, not foot IK or a contact solver; the stance
  is still symmetric left-to-right in width, and shoulder/hand/armor detail is still far from
  the reference. This is a pose step, not 1:1.

## Round 11 — shoulder front plates and a center chest plate (v0.29)

- Added a 6-point red front plate on each shoulder cap, sitting proud of the dome with its own
  bevel edge and shadow; the existing vent frame, dark vent and two steel slats moved forward
  onto that plate. The outer cap rim is slightly wider. The new plate is in the upper-arm
  joint's carry list, so it moves with the arm.
- Added a 4-point red_dark plate centered below the core (z 3.08..3.24), closing the gap
  between the two pec plates and the lower chest plate.
- The model is now **256 parts**; rig checks report **12 joints, 255 driven parts** (only the
  ground is undriven). Rigged rest render once again has identical SHA-256 to the unrigged
  render (`8d768b67…fbd34d`), and strict eval/rest/stride renders all exit 0. The stride grounding
  from round 10 is unchanged.
- The shoulder fronts read as a layered panel now, but the caps are still smooth domes, the
  vents still sit awkwardly high at the front, and the detail density remains far below the
  reference. Still a blockout, not 1:1.

## Round 12 — shoulder top ridge and collar wings (v0.30)

- Added a narrow red_dark top cap on each shoulder: it uses the same transverse-arch loft as
  the main cap but spans only the middle band (about x 1.04..1.32 m), with a slightly higher
  arch, so it emerges as a ridge over the smooth dome rather than a floating plate. It is in
  the upper-arm carry list and moves with the arm.
- Added red collar wings at both sides of the neck (x ±0.31, z 3.74..3.98 m) with a red_dark
  front trim strip. They frame the head and connect the chest top to the shoulder line.
- The model is now **262 parts**; rig checks report **12 joints, 261 driven parts** (only the
  ground is undriven). Rigged rest render again has the same SHA-256 as the unrigged render
  (`acec051d…02395c7`); strict eval/rest/stride renders all exit 0. The stride root drop stays
  −0.082114725 m.
- The top ridge is still subtle and the pauldron body remains a smooth dome; the shoulder has
  not yet reached the reference's thick overlapping shell and cut-outs. Still a blockout.

## Round 13 — swept head crest, brow wings and temples (v0.31)

- Replaced the box crest fin with a single tapered loft named `crest_fin`: it runs from the
  helmet top at z=4.20 to a swept-back point at z=4.57, y offsets from 0 to 0.25 m, with the
  half-width shrinking 0.045 → 0.012 m. The small red_dark crest base stayed.
- Added two angled red brow-wing plates over the eyes and red temple plates on both helmet
  sides, each with a small dark slot. They are in the head joint's carry list and turn with the
  head. The existing ear cylinders/steel caps remain behind them.
- The model is now **268 parts**; rig checks report **12 joints, 267 driven parts** (only the
  ground is undriven). Rigged rest SHA-256 equals the unrigged preview
  (`28341ddd…f480780f`); strict eval, rest and stride renders all exit 0. The stride root drop is
  unchanged at −0.082114725 m.
- The head is more angular but still a simplified blockout; the faceplate is still a dark box
  with two slits, the crest has no fine ribs, and the reference's many small helmet pieces are
  still missing. Not 1:1.

## Round 14 — jaw plates and outer shoulder vents (v0.32)

- Face: added a red_dark angular jaw plate on each side of the mouth, two steel face bolts at
  the upper faceplate, and two dark side vents on the lower face. The jaw plates are small
  `plate_xz` pieces and sit in front of the cheek plate faces.
- Shoulders: added a dark outer-side vent block on each shoulder rim with two thin steel
  slats, giving the outer edge a readable cut-out from the 3/4 view. The whole group is in the
  upper-arm carry list; the head pieces are in the head carries.
- The model is now **280 parts**; rig checks report **12 joints, 279 driven parts** (only the
  ground is undriven). Rigged rest render equals the unrigged preview SHA-256
  (`5cecf8c8…3cad0a`); strict eval, rest and stride renders all exit 0. The stride root drop is
  still −0.082114725 m.
- The face and outer shoulder now have more pieces, but they are still coarse compared to the
  reference's dense panel breaks. Still a blockout far from 1:1.

## Round 15 — first desert hero still (v0.32 env)

- New `tools/desert_sky.py` writes a 1024×512 procedural Radiance HDR
  (`sandbox/desert_sky.hdr`, 2.10 MB): blue sky gradient, cumulus clouds from FFT-filtered
  noise, a sand-coloured lower hemisphere for bounce light, and a warm soft sun placed along
  the renderer's camera-relative key (elevation about 39° for the hero camera). Cloud
  coverage is scattered over the whole sky rather than carved at a guessed azimuth, because
  the renderer's equirect orientation did not match the preview mapping.
- New `tools/desert_scene.py` strips the studio `ground` from `sandbox/mechR.pipe` and appends
  28 environment parts: a 160 m sand plane, eight smooth lofted dunes, seven low-poly rocks
  and four shrub clusters. `sandbox/desert.pipe` has **307 parts** (279 mech + 28 env);
  `eval --strict --scene` exits 0. Environment parts are not in the rigid rig, so the pose
  file still only moves the mecha.
- Hero camera `sandbox/mechR-desert-cam.json`: 1024×1024, eye (−2, −8.4, 1.95),
  target (0, 0, 2.2), FOV 34°. The final still `sandbox/mechR-desert.png` uses the round-10
  stride (`mechR-pose.json`), `--envmap sandbox/desert_sky.hdr --env 0.55 --key 1.65
  --fill 0.09 --exposure -0.90 --fog 0.003 --white-balance 5400`; both eval and render exit 0.
- The sand is still an untextured plane and the dunes are smooth lofts, so the desert reads
  as a stylised backdrop; clouds are softer and sparser than the reference, and the model is
  still a blockout. This is a first look in target daylight, not the reference shot.

## Round 16 — wind-rippled sand detail (v0.33 env)

- New `tools/sand_texture.py` writes `sandbox/sand.png`, a 1024×1024 greyscale detail
  map (0.45 MB): periodic wind ripples (skewed sine with integer wave numbers), FFT-filtered
  broad/mid/fine noise, fine grain and sparse dark/light grit. The existing warm sand
  material colours are kept and the map multiplies them, so the overall sand tone changes
  only slightly.
- `tools/desert_scene.py` now puts `unwrap` on the 160 m ground (tile 20, about 8 m per
  repeat) and on all eight dunes (tile = longest axis / 8 m, minimum 0.5). `desert.pipe`
  remains 307 parts; `eval --strict --scene` exits 0, with UV charts generated for the
  ground and dunes.
- The hero still `sandbox/mechR-desert.png` (1024², 1.29 MB) was re-rendered with the same
  camera, sky, rig and exposure as round 15. The ground and dunes now carry visible ripples
  and grit and no obvious tiling seam. Evaluate/render both exit 0.
- This is still a greyscale colour detail map: no normal map, no strong albedo colour
  variation or pebbles, and the ripples get noisy at distance. The clouds are still softer
  than the reference and the model is still a blockout. Not 1:1.

## Round 17 — squared shoulder shells and bicep armor (v0.34)

- `pauldron_cap` now takes a superellipse `power`: the main cap uses 2.6 and the top ridge 2.4
  instead of the old ellipse (2.0), so the transverse arch has squarer shoulders and flatter
  top/side transitions. The front plate, vent and outer rim sit on the new surface without
  obvious burial.
- Added a red front bicep plate on each upper arm (0.30 × 0.08 × 0.26 m) with two dark
  vertical slots; all four new pieces are in the upper-arm carry list. The model is now
  **286 parts**; rig checks report **12 joints, 285 driven parts**.
- Rest check: rigged rest SHA-256 equals the unrigged preview (`99db9584…4d5ee38`); strict eval,
  rest and stride renders exit 0. `desert.pipe` was regenerated with the new model
  (**313 parts**: 285 mech + 28 env) and the 1024 hero still was re-rendered; both eval and
  render exit 0. The stride root drop stays −0.082114725 m.
- The shoulder is squarer but still one smooth shell plus thin panels; the reference's thick
  overlapping plates and real cut-outs are still missing. The bicep plates are simple boxes.
  Still a blockout, not 1:1.

## Round 18 — shoulder lip, sternum and hip vents (v0.35)

- Added a red_dark lower shoulder lip (`pad_lip_r/l`) with a horizontal dark slot on each
  side, bridging the front shoulder plate and the shoulder guard. The lip is in the upper-arm
  carry list, so it moves with the arm. This gives the shoulder a clear
  main-shell / front-plate / lower-lip stack.
- Added a red_dark sternum plate above the core with a steel bolt, and a dark vertical slot on
  each hip skirt trim.
- The model is now **294 parts**; rig checks report **12 joints, 293 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`17b6a8ea…e1140e21`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **321 parts** (293 mech + 28 env) and the
  1024 hero still was re-rendered; both eval and render exit 0.
- The shoulder is still one curved shell with attached panels rather than the reference's
  thick overlapping armor; the new plates are still simple polygons. Still a blockout, not 1:1.

## Round 19 — outer shoulder shell and flank armor (v0.36)

- Added a second, outer shoulder shell (`pad_outer_shell_r/l`) covering the outer half of each
  cap (x≈1.22..1.48 m) as a full red pauldron-cap loft, so the shoulder now reads as a thick
  outer shell layered over the main dome instead of a single arc. It is in the upper-arm carry
  list and moves with the arm.
- Added red flank armor plates (`flank_r/l`) at the sides of the torso below the black chest
  vents, each with a tall dark slot. The waist remains narrow; the flanks fill the previously
  mechanical gap between chest and abdomen.
- The model is now **300 parts**; rig checks report **12 joints, 299 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`71ee4336…4e83d2`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **327 parts** (299 mech + 28 env) and the
  1024 hero still was re-rendered; eval and render exit 0.
- The shoulders are bigger and layered but still smooth closed caps; there are no actual
  cut-through openings or thick overlapping plates like the reference. The flanks are simple
  bevelled boxes. Still a blockout, not 1:1.

## Round 20 — waist hardware and gun-hand armor (v0.37)

- Waist: added a red_dark belt buckle with a steel bolt, two belt pods, and a pair of steel
  waist pipes with clamps running up the front sides of the abdomen. These sit between the
  hip skirts and the abdomen ribs without covering the existing hoses.
- Gun hand: added a red_dark armour plate to each of the four gripping fingers and the thumb;
  the new pieces are in the `forearm_l` carry list. Added a small emissive orange scope lens to
  the rifle; it is listed in `GUN_PARTS` so it moves with the gun.
- The model is now **314 parts**; rig checks report **12 joints, 313 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`328753c4…4233fd`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **341 parts** (313 mech + 28 env) and the
  1024 hero was re-rendered; eval and render exit 0.
- The new waist and hand pieces are small box/tube details; the abdomen is still mostly a
  simple ribbed shell, the hands are still blocky and the gun is still a box-built rifle. Still
  a blockout far from 1:1.

## Round 21 — forearm side plates and wrist guards (v0.38)

- Added a red_dark outer side plate on each forearm (about x ±1.46 m, 0.06 × 0.34 × 0.44 m)
  with two dark horizontal slots, plus a red_dark wrist guard with a steel front bolt. Both
  groups are in the `forearm_*` carry lists.
- The model is now **324 parts**; rig checks report **12 joints, 323 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`f55c7f1e…3925af`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **351 parts** (323 mech + 28 env) and the
  1024 hero was re-rendered; eval and render exit 0.
- The arms are chunkier but still boxes-on-lofts; there are no elbow pistons or flexible
  wrist mechanisms, and the side plates are flat slabs. Still a blockout, not 1:1.

## Round 22 — abdomen hydraulics, finger joints and gun vents (v0.39)

- Abdomen: added a small steel piston with two frame collars per side (x ±0.16 m, in front of
  the ribs) and a steel manifold block at the lower end of each hose, beside the belt.
- Open hand: added a steel hinge pin between the upper and lower segment of each of the four
  fingers; the pins are in `forearm_r`'s carry list.
- Gun: added three dark horizontal vents to the front of the red shroud; they are in
  `GUN_PARTS` and move with the gun.
- The model is now **339 parts**; rig checks report **12 joints, 338 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`f28c4cf6…f4351e`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **366 parts** (338 mech + 28 env) and the
  1024 hero was re-rendered; eval and render exit 0.
- These are still small cylinders, boxes and pins on a simplified abdomen/hand/gun; the
  overall blockout-level shapes are unchanged. Not 1:1.

## Round 23 — ear rings, chin vent and crest edge (v0.40)

- Head: added a red_dark torus ring around each steel ear cap, a small black chin vent with
  two steel slats below the mouth, and a thin steel tube along the leading edge of the swept
  crest fin. All six new pieces are in the head carry list.
- The model is now **345 parts**; rig checks report **12 joints, 344 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`f41212de…ecfef3`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **372 parts** (344 mech + 28 env) and the
  1024 hero was re-rendered; eval and render exit 0.
- The face is still a single dark box with eye slits and a mouth grille; the new rings and
  strips are fine details on an otherwise simple head. Still a blockout, not 1:1.

## Round 24 — red face bars around the visor (v0.41)

- Added a red vertical face bar to each outer edge of the dark faceplate (x ±0.155 m,
  0.045 × 0.07 × 0.16 m, z 4.04..4.20 m). The steel face bolts moved onto the bars. The dark
  area is now visually a central visor framed by red side bars rather than one wide black
  rectangle. The bars are in the head carry list.
- The model is now **347 parts**; rig checks report **12 joints, 346 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`76ae214a…b794654`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **374 parts** (346 mech + 28 env) and the 1024
  hero was re-rendered; eval and render exit 0.
- The underlying faceplate is still a single dark box; there are no separate visor housing,
  cheek/visor seams or lips, and the bars are simple bevelled boxes. Still a blockout, not 1:1.

## Round 25 — head fins and upper-chest plates (v0.42)

- Head: added a swept-back red_dark fin at each side/rear of the helmet (tilted −20° about X,
  sitting at x ±0.185 m, y 0.10 m, z 4.30 m). Both fins are in the head carry list.
- Chest: added two red_dark upper-chest plates above the pecs (0.28 × 0.10 × 0.10 m,
  rotated 10° outward) with a steel bolt at each outer end. They are static root-carried parts.
- The model is now **353 parts**; rig checks report **12 joints, 352 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`a73256c4…2e7ec6`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **380 parts** (352 mech + 28 env) and the 1024
  hero was re-rendered; eval and render exit 0.
- The new head fins and chest plates are still simple bevelled boxes; the head and chest remain
  far less detailed than the reference. Still a blockout, not 1:1.

## Round 26 — reference comparison; remove fin, expose shoulder mechanics (v0.43)

- Built a local side-by-side comparison image (`sandbox/ref-vs-current.png`; not committed because
  it contains the reference art) between the reference concept and the round-25 hero. Ranked
  differences: (1) sky/clouds and warm light still much flatter; (2) camera is higher/farther,
  with a large empty sand foreground instead of the reference's low, close hero angle;
  (3) the reference has a rounded low helmet, while we had a tall swept fin; (4) the reference's
  shoulder interiors show large black mechanical clusters; (5) the reference torso tapers into a
  black, busy midriff; (6) the open hand is larger and more articulated, and the gun is held
  closer to the body; (7) the reference surface is matte, warmer and more edge-worn.
- Acting on (3) and (4): removed the tall `crest_fin` loft and `crest_edge` tube, keeping the low
  `crest_base` ridge. Changed `shoulder_guard` from red to black frame and added a red_dark lower
  trim, a steel piston and a steel hose on each shoulder front. New parts are in the upper-arm
  carries; head carries no longer list the removed fin/edge. The model is now **357 parts**;
  rig checks report **12 joints, 356 driven parts**.
- Rigged rest equals the unrigged preview SHA-256 (`a1c926c6…c882f6d9`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **384 parts** (356 mech + 28 env) and
  the hero was re-rendered; eval and render exit 0.
- Still far from 1:1; the other ranked differences (sky/light, camera, head mounting, shoulder
  interior volume, forearm/hand size, surface finish) remain open.

## Round 27 — lower hero camera, denser clouds and warmer light (v0.43 env)

- Hero camera changed to a lower, closer, wider angle: 1024², eye (−1.8, −7.6, 1.30),
  target (0, 0, 2.4), FOV 38.0°. `tools/desert_sky.py` was updated to the same camera so the
  soft sun stays aligned with the camera-relative key (elevation 33.7°).
- Sky: lowered the cloud threshold from (0.44, 1.18) to (0.22, 1.02), extended the cloud band
  nearly to the horizon, and darkened the cloud shading base to 0.70, so more cumulus appears
  in the low hero framing.
- Scene: added a low foreground dune `dune_front_low` (x −1.6, y −2.8, 2.6 × 1.2 m, h 0.28 m);
  `desert.pipe` is now **385 parts** (356 mech + 29 env). Lighting: `--env 0.50 --key 1.9
  --fill 0.06 --exposure -0.85 --fog 0.003 --white-balance 5100`. Eval and render exit 0, and the
  local reference comparison was rebuilt with the new hero.
- Model geometry was not changed this round (still 357 parts, rig 356 driven). The reference's
  much larger cloud masses, lower helmet mounting, wider hands, longer gun arm and finer panel
  density all remain open; this is still a blockout far from 1:1.

## Round 28 — larger articulated open hand and closer gun arm (v0.44)

- Open hand: the palm box is larger (0.30 × 0.34 × 0.26 m), each finger now has upper, lower and
  tip segments with two steel hinge pins, the fingers are spaced wider (y ±0.12 m), the thumb is
  larger and tilted 15°, and the hand/knuckle plates are enlarged. Eight new tip/joint parts
  are in the `forearm_r` carries; 365 parts total, rig checks report **12 joints, 364 driven
  parts**.
- Pose: the gun-side upper arm changed from +6° to −2° and its forearm from +8° to +2°, bringing
  the rifle closer to the body. The root drop and leg solve are unchanged. The stride render
  shows the gun in front of the left leg and the larger open hand hanging beside the right thigh.
- Rigged rest equals the unrigged preview SHA-256 (`2cb81016…0e7493`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **393 parts** (364 mech + 29 env) and
  the 1024 hero was re-rendered; eval and render exit 0. The local comparison image was rebuilt
  with this hero.
- The hand is still built from boxes and pins, the fingers do not curl independently and the
  gun arm is still limited to a single shoulder/elbow axis pair. Still a blockout, not 1:1.

## Round 29 — lower and embed the head (v0.45)

- Shifted the entire neck/head geometry group down by **0.08 m** by appending a `move(0, 0,
  -0.08)` to every part generated from the `neck / head` section; the head joint pivot moved from
  3.90 m to 3.82 m. The neck cylinder and neck ring moved down with the head and stay buried in
  the collar; the visible neck is effectively gone.
- Part count is unchanged at **365**; rig checks report **12 joints, 364 driven parts**. Rigged
  rest equals the unrigged preview SHA-256 (`1544c3f2…862ac8`); strict eval, rest and stride
  renders exit 0. `desert.pipe` remains **393 parts** (364 mech + 29 env) and the 1024 hero and
  local comparison image were rebuilt; eval and render exit 0.
- The head now sits between the shoulders like the reference, but the face is still a simple
  dark box with red bars and the shoulders/chest still lack the reference's dense mechanical
  detail. The gun arm is closer to the body and the open hand is larger from round 28. Still a
  blockout, not 1:1.

## Round 30 — visor band, brow hood and cheek armor (v0.46)

- Shortened the dark faceplate from 0.26 m to **0.16 m** in height (center moved to z=4.13 m),
  so it now covers the eye band only; the red helmet shell and mouth grille show below it.
- Added a red_dark brow hood (0.34 × 0.10 × 0.05 m) just above the eyes and red cheek armor
  plates at the outer edges with a small dark vent each. The new pieces are in the head carries.
- The model is now **370 parts**; rig checks report **12 joints, 369 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`3f55946a…b3a34b97`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **398 parts** (369 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The visor band, hood and cheek plates are still simple boxes with a dark rectangle instead of
  a sculpted lens/housing; the face is more helmet-like but not reference-level. Still a
  blockout, not 1:1.

## Round 31 — darker outer shoulder shells and lower-pec vents (v0.47)

- Added a new `red_mid` material: the same worn red-paint base map and ORM, tinted 0.80 grey, so
  the outer shoulder shell is a darker weathered red than the main cap. This creates a visible
  tonal step between the two shoulder layers without changing their geometry; the UV/tone
  condition in `mat` now covers both `red` and `red_mid`.
- Added a black vent with two steel slats at the lower outer corner of each pec (near x ±0.58 m,
  z 3.22 m), giving the chest more mechanical contrast below the chest plates.
- The model is now **376 parts**; rig checks report **12 joints, 375 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`41191b7e…b9ae95`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **404 parts** (375 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder is still two closed shells with a tonal step, not actual overlapping plates with
  cut-outs; the new vents are small boxes. Still a blockout, not 1:1.

## Round 32 — secondary shoulder plates and hip actuators (v0.48)

- Shoulder: added a bright red secondary plate with a dark vertical slot at the outer front of
  each shoulder (x ±1.38 m, z 3.80 m). The plate is in the upper-arm carries and sits past the
  front-panel edge, so it reads as a third layer over the red_mid outer shell.
- Waist/hips: added a black hip actuator block, a steel vertical piston and a steel bolt at each
  side above the hip skirt (x ±0.47 m, z 2.42 m), making the waist sides more mechanical.
- The model is now **386 parts**; rig checks report **12 joints, 385 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`320483f2…af8102b`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **414 parts** (385 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The plates and actuators are still small boxes/cylinders; the shoulder and hip remain simplified
  assemblies. Still a blockout, not 1:1.

## Round 33 — thicker black midriff and core conduits (v0.49)

- Added a fourth abdomen rib at z=2.94 m, two black rib-mechanical housings at the sides of
  the waist (x ±0.56 m, z 2.62 m) with steel bolts, and two steel conduits from below the core
  bezel down to the abdomen (x ±0.10..0.14 m, z 3.12..2.92 m). These widen and darken the
  midriff and add pipes below the chest core.
- The model is now **393 parts**; rig checks report **12 joints, 392 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`fd515f1d…80285a`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **421 parts** (392 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The midriff is busier but still mostly a black ribbed shell with boxes and pipes attached;
  the reference's deeper mechanical layering remains open. Still a blockout, not 1:1.

## Round 34 — rib loops and core brackets (v0.50)

- Added a steel U-shaped loop pipe on each side of the abdomen in front of the black rib
  housings (z 2.46..2.79 m), and a red_dark bracket with a steel bolt on each side of the chest
  core (x ±0.29 m, y −0.655 m, z 3.40 m). Both groups are static root-carried parts.
- The model is now **399 parts**; rig checks report **12 joints, 398 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`720ebd46…e5f73cff`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **427 parts** (398 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- These are still tubes and small boxes attached to a simplified waist and core; the
  reference's dense layered mechanical volume is not there yet. Still a blockout, not 1:1.

## Round 35 — matte, more worn red paint (v0.51)

- Reworked `tools/red_wear.py`: the base red moved from (0.60, 0.115, 0.075) to
  **(0.56, 0.145, 0.105)** — darker and less saturated. Paint wear increased: 16 chip clusters
  (was 14) with larger radii, 180 scattered chips (was 140), plus 50 elongated scuff strokes.
  Grime starts earlier and darkens more (0.90/0.70/0.46 vs 0.95/0.75/0.42), and the exposed
  metal is slightly darker.
- ORM now makes the paint substantially more matte: base roughness **0.52** (was 0.42), base
  metallic **0.18** (was 0.26); chip/scratch roughness ~0.32 and metallic ~0.74/0.58. Both
  `red` and `red_mid` parts share the regenerated `red_wear.png` / `red_wear_orm.png`, so the
  shoulder shells, thighs and chest all lose their greasy highlights.
- The hero was re-rendered with the new maps: `eval` and `render` exit 0. The local comparison
  was rebuilt. Model geometry/rig were not changed (399 parts, rig 398 driven).
- The result is darker and more matte than the reference, with visible grey chips and dirty
  patches; it is still far from the reference's painted metal finish and the underlying shapes
  remain blockout-level.

## Round 36 — brighter matte red and stronger sunlight (v0.52)

- Raised the red paint base back to **(0.60, 0.155, 0.105)** while keeping the added wear
  coverage; ORM roughness is **0.49** (was 0.52) and base metallic **0.20** (was 0.18), so the
  paint stays matte but recovers some brightness and a little warm sheen.
- Hero lighting changed to `--key 2.15 --fill 0.07 --exposure -0.80 --env 0.50
  --white-balance 5100`; the mech is visibly warmer and brighter than round 35, and the sand
  and sky lift slightly as well. Both `red_wear.png` and `red_wear_orm.png` were regenerated;
  the hero was re-rendered and the local comparison rebuilt.
- `eval` and `render` exit 0. Model geometry and rig were not changed (still **399 parts**,
  **12 joints / 398 driven**). The result is closer in temperature and brightness than round 35
  but still flatter than the reference's sunlit red; shapes remain blockout-level.

## Round 37 — outer core ring; rejected hidden shoulder seam (v0.53)

- Added a red_dark outer ring around the chest core (major radius 0.31 m, tube 0.025 m,
  y −0.635 m) behind the existing small ring, giving the core a thicker layered socket.
- Tried a narrow dark seam band around the shoulder where the main cap meets the red_mid outer
  shell. A red_dark version was nearly invisible; moving it outward and making it black still
  left it hidden behind the front plate and top ridge. The seam part and its carry entry were
  removed; the shoulder step therefore remains the tonal step from round 31.
- The model is now **400 parts**; rig checks report **12 joints, 399 driven parts**. Rigged rest
  render equals the unrigged preview SHA-256 (`454ba89a…ccdd7c6e`); strict eval, rest and stride
  renders exit 0. `desert.pipe` is regenerated at **428 parts** (399 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The core ring is still a simple torus; the shoulder still lacks a true dark seam or real
  cut-out. Still a blockout, not 1:1.

## Round 38 — upper shoulder vents; rejected floating brow (v0.54)

- Tried an overhanging shoulder brow to create a visible overhang/cut-out. A 0.42 × 0.16 × 0.06 m
  red_dark plate with two steel bolts looked like a handle; shrinking it to 0.40 × 0.12 × 0.055 m
  and removing the bolts still read as a bar; making it the same red at 0.38 × 0.10 × 0.05 m did
  not fix it. All brow/bolt parts and their carries were removed.
- Replaced it with an integrated black upper vent at the top of each shoulder front plate
  (0.20 × 0.035 × 0.06 m at x ±1.16 m, y −0.463 m, z 3.84 m) with two steel slats. The vents sit
  on the red front plate instead of floating; both groups are in the upper-arm carries.
- The model is now **406 parts**; rig checks report **12 joints, 405 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`541c16bf…0ca1da`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **434 parts** (405 mech + 29 env) and the
  1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulders still have no true dark seam or cut-through opening; the upper vents are still
  small boxes. Still a blockout, not 1:1.

## Round 39 — real boolean vents cut into the outer shoulder shells (v0.55)

- `pauldron_cap` now accepts an optional `cutouts` list; each entry emits
  `| cut(box(sx, sy, sz), at=(cx, cy, cz))` in the cap's local frame before material/UV
  assignment. This is the first real Boolean cut in the red-mecha generator.
- Each red_mid outer shoulder shell now has a 0.12 × 0.12 × 0.10 m rectangular pocket cut
  into its lower outer front (local at (−0.05, −0.40, 0.35)), plus a black backing plate inside
  the pocket (in the upper-arm carries). The pocket is a real recessed opening, not a surface
  box; the preceding upper-front vents from round 38 remain.
- The model is now **408 parts**; rig checks report **12 joints, 407 driven parts**. Strict
  `sculta eval --strict --scene` and the restored render both exit 0. A fresh unrigged preview
  matches the rigged rest render (`f8817a50…49995d`); stride render exit 0. `desert.pipe` is
  regenerated at **436 parts** (407 mech + 29 env) and the 1024 hero plus local comparison were
  rebuilt.
- Only two small pockets now exist; the shoulder still lacks the reference's large open
  mechanical voids and thick layered plates. Still a blockout, not 1:1.

## Round 40 — larger shoulder cutouts with grille slats (v0.56)

- Enlarged the Boolean pocket in each red_mid outer shoulder shell from 0.12 × 0.12 × 0.10 m to
  0.14 × 0.14 × 0.12 m (local at (−0.04, −0.40, 0.345)) and enlarged the black backing to
  0.11 × 0.06 × 0.12 m. Added two steel grille slats inside the pocket at x ±1.38 m, y −0.445 m,
  z 3.57/3.63 m; the slats are in the upper-arm carries.
- The model is now **412 parts**; rig checks report **12 joints, 411 driven parts**.
  `eval --strict --scene`, a fresh unrigged preview and the rigged rest render all pass;
  preview/rest SHA-256 is `ff0d43a3…86a5ba`, stride render exit 0. `desert.pipe` is regenerated
  at **440 parts** (411 mech + 29 env) and the 1024 hero plus local comparison were rebuilt;
  eval and render exit 0.
- The pockets are larger but still two small vents, not the reference's large dark shoulder
  interiors; the model is still a blockout far from 1:1.

## Round 41 — real Boolean recesses in the chest flanks (v0.57)

- `bevel_box` now accepts optional local `cutouts`, emitting `| cut(box(...), at=(...))` after
  the bevel and before material/UV. Used it on both red flank plates: a 0.07 × 0.14 × 0.26 m
  cutter at local (0.01, −0.17, −0.01) removes a vertical recess into the front of each flank.
- Removed the surface-mounted `flank_slot` boxes and added (per side) a black backing plate
  and a steel inner slat inside the recess. The flanks now have real cavities instead of black
  stickers.
- The model is now **414 parts**; rig checks report **12 joints, 413 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ce1cf82f…c49b9a4`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **442 parts** (413 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The recesses are narrow slots; the reference's larger open mechanical shoulder/torso volumes
  are still missing. Still a blockout, not 1:1.

## Round 42 — real hatches cut through the chest plates (v0.58)

- `plate_xz` now accepts optional local `cutouts`; after the bevel and before material/UV it
  emits `| cut(box(...), at=(...))`.
- Each red pec plate now has a 0.12 × 0.09 × 0.22 m cutter at local (0.12·side, −0.06, 0)
  cutting a real rectangular hatch through the plate at the old `pec_hatch` position. The
  surface hatch box and its steel bolt were removed; a black backing plate and a steel cross-bar
  were inserted in the opening. Both are static root-carried parts.
- The model remains **414 parts** (two old surface pieces per side replaced by two new inner
  pieces); rig checks report **12 joints, 413 driven parts**. A fresh unrigged preview matches
  the rigged rest render (`4063ed83…9adedb56`); strict eval, rest and stride renders exit 0.
  `desert.pipe` is regenerated at **442 parts** (413 mech + 29 env) and the 1024 hero plus local
  comparison were rebuilt; eval and render exit 0.
- The hatches are small rectangular openings; the chest still lacks the reference's large
  layered voids and dense mechanical inserts. Still a blockout, not 1:1.

## Round 43 — enlarged shoulder Boolean cavities (v0.59)

- Grew the local cutter in each red_mid outer shoulder shell from 0.14 × 0.14 × 0.12 m to
  **0.20 × 0.16 × 0.14 m** at local (−0.03, −0.40, 0.345), so the front-outside opening is
  roughly x 1.315..1.455 m and z 3.49..3.69 m. The black backing grew to 0.12 × 0.06 × 0.18 m
  and the two steel grille slats were lengthened and moved to z 3.54/3.64 m.
- The model remains **414 parts**; rig checks report **12 joints, 413 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`910bedce…57297c`); strict eval, rest and
  stride renders exit 0. `desert.pipe` remains **442 parts** (413 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder opening is now larger, but still far smaller than the reference's deep open
  shoulder cavities; the interior is a simple backing plus two bars. Still a blockout, not 1:1.

## Round 44 — large louvered bay in each shoulder (v0.60)

- Expanded the local shoulder cutter to **0.30 × 0.16 × 0.13 m** at (−0.10, −0.40, 0.355),
  opening the outer shell roughly from x 1.33..1.46 m and z 3.51..3.81 m. The black backing grew
  to 0.13 × 0.06 × 0.30 m and the grille now has three steel slats (z 3.58/3.68/3.77 m).
- Removed the outer secondary plate and its dark slot from each shoulder (they would have
  floated over the enlarged opening) and removed those names from the upper-arm carries. The
  model is now **412 parts**; rig checks report **12 joints, 411 driven parts**.
- A fresh unrigged preview matches the rigged rest render (`c9623a79…494a90`); strict eval, rest
  and stride renders exit 0. `desert.pipe` is regenerated at **440 parts** (411 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder now has its largest opening so far, but it is still a tall louvered slot with a
  flat backing rather than a deep mechanical bay; still a blockout far from 1:1.

## Round 45 — hoses, piston and edge trims inside the shoulder bays (v0.61)

- Inside each shoulder bay: added two steel hoses (x ±1.35/1.425 m, behind the grille slats),
  a vertical steel piston (x ±1.39 m, y −0.385 m, z 3.55..3.77 m) and red_dark trim bars at the
  top and bottom of the opening. All new parts are in the upper-arm carries.
- The model is now **422 parts**; rig checks report **12 joints, 421 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`91d4159a…5863588`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **450 parts** (421 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The bay now has hoses and a piston behind three bars, but it is still a narrow framed slot,
  not the reference's deep open shoulder cavity. Still a blockout, not 1:1.

## Round 46 — shoulder bays extended downward (v0.62)

- Deepened each shoulder cutter to **0.38 × 0.16 × 0.13 m** at local (−0.06, −0.40, 0.355),
  opening roughly x 1.33..1.46 m and **z 3.43..3.81 m** (previously z 3.51..3.81 m). Backing
  grew to 0.13 × 0.06 × 0.38 m; the grille now has four slats (z 3.50/3.61/3.71/3.79 m), the
  hoses extend down to z 3.45 m, the piston is longer (0.30 m), and the lower trim moved to
  z 3.44 m. All bay pieces are in the upper-arm carries.
- The model is now **424 parts**; rig checks report **12 joints, 423 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`0d9782b2…6cfc36`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **452 parts** (423 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The bay reaches down near the shoulder guard, but the opening is still a framed louver and the
  interior is not a deep open cavity. Still a blockout, not 1:1.

## Round 47 — open shoulder bays replace the louvers (v0.63)

- Removed all four horizontal slats from each shoulder bay. Added a third steel hose at the
  centre, a diagonal steel brace across the bay, and red_dark trim bars on the left and right
  edges (the previous top/bottom trims remain, making a full frame). The bay now shows three
  hoses, a vertical piston and a diagonal brace instead of a grille.
- All new parts are in the upper-arm carries; the model remains **424 parts**, rig checks
  report **12 joints, 423 driven parts**. A fresh unrigged preview matches the rigged rest
  render (`91f5e5b1…747d8bea`); strict eval, rest and stride renders exit 0. `desert.pipe`
  remains **452 parts** (423 mech + 29 env) and the 1024 hero plus local comparison were
  rebuilt; eval and render exit 0.
- The bay is open and framed, but still shallow; the reference's deep shoulder cavities and
  larger mechanical volume are not there yet. Still a blockout, not 1:1.

## Round 48 — deeper shoulder bays (v0.64)

- Deepened each local shoulder cutter from sy 0.16 to **0.28** at y-center −0.32, so the pocket
  runs from local y −0.46 to −0.18 instead of −0.48 to −0.32. The black backing moved back to
  y −0.21 and the vertical piston moved back to y −0.30; the hoses, diagonal brace and red frame
  remain at the front, creating front/back layering.
- Part count is unchanged at **424**; rig checks report **12 joints, 423 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`759279ab…6be88e9a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` remains **452 parts** (423 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The cavity is visibly deeper but is still a framed rectangular bay, not the reference's large
  irregular shoulder opening. Still a blockout, not 1:1.

## Round 49 — stepped upper shoulder bay corners (v0.65)

- Added a second local cutter to each shoulder shell (`0.09 × 0.28 × 0.05 m` at local
  (−0.205, −0.32, 0.315)) to remove the top-inboard corner of the bay, so the bay's upper edge
  steps down from about z 3.81 m on the outer side to z 3.72 m on the inner side. This breaks
  the previous rectangular outline.
- Shortened the top red_dark trim to 0.07 m and moved it outboard (x 1.415 m) to match the
  remaining outer top edge; shortened the left trim to 0.28 m (z 3.44..3.72 m). The asymmetric
  stepped bay is now 424 parts; rig checks still report **12 joints, 423 driven parts**.
- A fresh unrigged preview matches the rigged rest render (`3e178a08…12f04e`); strict eval,
  rest and stride renders exit 0. `desert.pipe` remains **452 parts** (423 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Only the upper-left corner is stepped; the bay is still a small framed opening, not the
  reference's large irregular shoulder cavities. Still a blockout, not 1:1.

## Round 50 — bottom shoulder bay corners stepped too (v0.66)

- Added a third local cutter to each shoulder shell (`0.07 × 0.28 × 0.05 m` at local
  (0.095, −0.32, 0.395)) to remove the bottom-outer corner, so the bay's lower edge rises from
  z 3.43 m on the inner side to z 3.50 m on the outer side. Together with round 49's top-inboard
  cut, the bay now has diagonally opposite stepped corners.
- Shortened the bottom trim to 0.08 m at x 1.37 m and the right trim to 0.30 m (z 3.50..3.80 m)
  to match the new edge. The model remains **424 parts**; rig checks report **12 joints, 423
  driven parts**.
- A fresh unrigged preview matches the rigged rest render (`091bd918…96f59e07`); strict eval,
  rest and stride renders exit 0. `desert.pipe` remains **452 parts** (423 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The bay has two stepped corners now but is still a small framed opening; the reference's
  large irregular shoulder cavities remain out of reach. Still a blockout, not 1:1.

## Round 51 — second upper vent in each shoulder (v0.67)

- Added a fourth local cutter to each shoulder shell (`0.08 × 0.28 × 0.08 m` at local
  (−0.34, −0.32, 0.37)), opening a separate rectangular vent above the main bay at roughly
  x 1.37..1.45 m, z 3.86..3.94 m. A 0.10 × 0.06 × 0.10 m black backing and a steel cross-bar
  were added inside it (upper-arm carries).
- The model is now **428 parts**; rig checks report **12 joints, 427 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`faf32f07…767655e2`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **456 parts** (427 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder now has a tall main bay plus a small upper vent, but both are still small framed
  openings rather than the reference's large irregular shoulder cavities. Still a blockout.

## Round 52 — real vent cut through each shoulder front plate (v0.68)

- Added a local cutout to each red front shoulder plate (`0.18 × 0.05 × 0.20 m` at local
  (0, 0.10, 0)) so the upper front vent is now a real rectangle cut through the plate.
- Removed the surface-mounted `pad_top_vent` box, added a black backing plate behind the cut
  and moved the two steel slats back to y −0.46 m. The upper-arm carries now reference
  `pad_top_vent_backing` instead of `pad_top_vent`.
- The model remains **428 parts**; rig checks report **12 joints, 427 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`dd74387b…502bb6dc`); strict eval, rest and
  stride renders exit 0. `desert.pipe` remains **456 parts** (427 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The upper vent is now a real opening, but the shoulder still lacks the reference's large
  irregular cavities. Still a blockout, not 1:1.

## Round 53 — a real keyway cut into the chest core seat (v0.69)

- Added optional local `cutouts` to the `cyl` and `torus` helpers (cuts emitted before the
  material block). Used them to cut matching top keyways: a 0.10 × 0.12 × 0.20 m box at local
  (0, 0.24, 0) through the red_dark core bezel, and a 0.10 × 0.10 × 0.08 m box at local
  (0, 0.30, 0) through the outer red_dark torus ring. The ring is now broken at the top, with
  the bezel notched underneath.
- Added a small black backing plate and a steel locking pin inside the keyway (root-carried).
  The model is now **430 parts**; rig checks report **12 joints, 429 driven parts**.
- A fresh unrigged preview matches the rigged rest render (`f7adf4b6…f01b1fc0`); strict eval,
  rest and stride renders exit 0. `desert.pipe` is regenerated at **458 parts** (429 mech + 29
  env) and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The keyway is a small top slot and is partly shadowed by the sternum; the chest core still
  lacks the reference's large broken socket and deep mechanical surround. Still a blockout.

## Round 54 — wider top core keyway and a matching bottom one (v0.70)

- Widened both the core bezel and outer-ring top cutters from 0.10 m to **0.14 m**, and added
  a matching pair of bottom cutters at local y −0.24 (bezel) and −0.30 (outer ring), producing
  a top and bottom keyway in the red_dark core seat. A second black backing and steel pin were
  added inside the bottom keyway (root-carried).
- The model is now **432 parts**; rig checks report **12 joints, 431 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`3056c299…eecb0b2c`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **460 parts** (431 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The top keyway is wider and the seat is broken top and bottom, but the lower notch is mostly
  hidden behind the lower chest, and the core still lacks a deep, large mechanical surround.
  Still a blockout, not 1:1.

## Round 55 — shoulder bays extended inboard beneath the lip (v0.71)

- Added a fifth outer-shell cutter (`0.14 × 0.28 × 0.14 m` at local (0.02, −0.32, 0.23)) to
  extend each main bay inboard/downward to about x 1.20..1.34 m, z 3.47..3.61 m. Cut a matching
  0.11 × 0.11 × 0.20 m hole through the lower lip at local (0.115·side, 0.005, 0); the red lip
  now opens into the same cavity.
- Added a black backing and a short steel hose inside the new inner extension (upper-arm
  carries), visually linking the main bay toward the shoulder guard area.
- The model is now **436 parts**; rig checks report **12 joints, 435 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`3ae9f74c…b394e15a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **464 parts** (435 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The extension reaches the guard's upper edge but is still a framed slot; the reference's big
  open shoulder and torso cavities remain far off. Still a blockout, not 1:1.

## Round 56 — shoulder bays cut down into the shoulder guards (v0.72)

- Added a sixth outer-shell cutter (`0.16 × 0.28 × 0.11 m` at local (0.15, −0.32, 0.235)) to
  extend the inboard bay down to about z 3.33..3.49 m; enlarged the lip opening to
  0.11 × 0.16 m (local y −0.01); and cut a matching 0.10 × 0.20 × 0.14 m notch into the black
  `shoulder_guard` at local (0.14·side, 0, 0.06). The bay now visibly reaches into the guard.
- Added a lower black backing and a short steel hose inside the new passage (upper-arm
  carries). The model is now **440 parts**; rig checks report **12 joints, 439 driven parts**.
- A fresh unrigged preview matches the rigged rest render (`985dc613…c1bc43aa`); strict eval,
  rest and stride renders exit 0. `desert.pipe` is regenerated at **468 parts** (439 mech + 29
  env) and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The bay now connects down into the guard, but the passage is still narrow and mostly black
  rather than a deep exposed mechanical bay. Still a blockout, not 1:1.

## Round 57 — larger boolean slots in the chest flanks (v0.73)

- Enlarged each flank cutter from 0.07 × 0.14 × 0.26 m to **0.12 × 0.20 × 0.32 m** at local
  (0.015, −0.20, −0.01), making the vertical side slots deeper, wider and taller. The black
  backing grew to 0.10 × 0.06 × 0.28 m and now two steel inner slats (x ±0.72/0.76 m) sit in
  the slot instead of one.
- The model is now **442 parts**; rig checks report **12 joints, 441 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`72e4f3f0…71313fcf`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **470 parts** (441 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The flank slots are larger but still narrow vertical grilles; the reference's open side
  mechanical volumes remain missing. Still a blockout, not 1:1.

## Round 58 — wider guard passage; hoses and pistons in the flank slots (v0.74)

- Widened the lower shoulder passage: outer-shell cutter grows to 0.18 × 0.28 × 0.16 m at
  local (0.15, −0.32, 0.24), the lip opening to 0.14 × 0.16 m, and the shoulder-guard notch to
  0.14 × 0.20 × 0.17 m at local (0.14·side, 0, 0.05).
- Replaced the two steel bars inside each chest flank slot with a curved steel hose and a
  vertical steel piston (r 0.02 m, h 0.26 m), so the flank slot is now a hose/piston pocket.
- The model remains **442 parts**; rig checks report **12 joints, 441 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`5175574a…4019f265`); strict eval, rest and
  stride renders exit 0. `desert.pipe` remains **470 parts** (441 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The guard connection is wider and the flank slots now hold mechanics, but the openings are
  still small relative to the reference's open shoulder/torso volumes. Still a blockout.

## Round 59 — real vents cut into the thigh and shin plates (v0.75)

- Converted the surface black slot boxes on the legs into real Boolean openings: thigh plate
  cutters 0.026 × 0.16 × 0.20 m at local (±0.055, −0.10), shin plate cutters
  0.026 × 0.20 × 0.20 m at local (±0.06, −0.06). The original `thigh_slot_*` and `shin_slot_*`
  surface boxes were removed.
- Added black backing plates behind the leg slots and one steel bar inside each hole, and
  updated the thigh/shin joint carries accordingly. The model is now **446 parts**; rig checks
  report **12 joints, 445 driven parts**.
- A fresh unrigged preview matches the rigged rest render (`379466bc…4f86c2d3`); strict eval,
  rest and stride renders exit 0. `desert.pipe` is regenerated at **474 parts** (445 mech + 29
  env) and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The leg slots are now real openings, but they are still small; the legs remain simple shells
  compared with the reference's layered armor and exposed knees. Still a blockout, not 1:1.

## Round 60 — cut an opening in each knee guard and add side plates (v0.76)

- Cut a central 0.10 × 0.12 × 0.30 m opening through each red knee guard at local (0, 0.03, 0),
  backed it with black and a single steel bar, and added a red_dark knee side plate at
  (x + 0.21·side, −0.20, 1.30). The new parts are in the shin joint carries.
- The model is now **452 parts**; rig checks report **12 joints, 451 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7c2060c5…b8d30f8a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **480 parts** (451 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The knees now have a real window and a side plate, but the leg armor remains blocky and the
  reference's layered knee mechanism is not there. Still a blockout, not 1:1.

## Round 61 — layered outer shin armor (v0.77)

- Added a red_dark base plate on the outer side of each shin (0.06 × 0.26 × 0.34 m at
  x 0.84·side, z 0.84 m), a raised red outer plate (0.035 × 0.20 × 0.26 m at x 0.875·side),
  and two steel side bolts (axis X) at y −0.09 m, z 0.93/0.79 m. All four parts per leg are
  in the shin joint carries.
- The model is now **460 parts**; rig checks report **12 joints, 459 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`5fe6a834…74930bfa`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **488 parts** (459 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The outer shins now have a layered armor stack, but the legs still lack the reference's
  multi-plate knees, exposed joints and slender proportions. Still a blockout, not 1:1.

## Round 62 — inner shin plates and outer thigh layers (v0.78)

- Added inner shin armor: a red_dark base (0.05 × 0.24 × 0.30 m at x 0.24·side, z 0.82 m) and
  a red outer plate (0.03 × 0.18 × 0.22 m at x 0.21·side, z 0.84 m). Added a red layer and two
  steel bolts on top of the existing outer thigh side armor.
- The model is now **470 parts**; rig checks report **12 joints, 469 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`9d153751…49f1c631`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **498 parts** (469 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The legs are more layered now but still far from the reference's multi-plate construction
  and slender proportions. Still a blockout, not 1:1.

## Round 63 — knee hinges and ankle windows (v0.79)

- Added black knee hinge cylinders (r 0.10 m, h 0.04 m) on both sides of each knee at
  x ±0.24·side, plus a steel axle bolt on the outer side (x + 0.265·side). The hinges are in the
  shin carries. Cut a 0.10 × 0.20 × 0.06 m window through each red ankle guard and added a steel
  bar inside it, exposing the black ankle ball; the bar is in the ankle carries.
- The model is now **478 parts**; rig checks report **12 joints, 477 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`e1cd9ae5…4b53a3e2`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **506 parts** (477 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The knees now have visible side hinges and the ankles a real window, but the legs still lack
  the reference's full mechanical structure and proportions. Still a blockout, not 1:1.

## Round 64 — real openings in the hip skirts (v0.80)

- Cut each red hip skirt and its red_dark front trim with matching openings (skirt
  0.06 × 0.26 × 0.16 m at local y −0.16; trim 0.06 × 0.20 × 0.16 m at local 0), removed the
  surface `hip_skirt_slot` boxes, and added a black backing plus a steel bar inside.
- Added a red_dark outer hip skirt plate (0.035 × 0.28 × 0.30 m at x 0.785·side, z 2.17 m) and
  two steel side bolts. The new pieces are in the thigh carries.
- The model is now **486 parts**; rig checks report **12 joints, 485 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`63b5056e…66e20da3`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **514 parts** (485 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The hip skirts now have real windows and an outer layer, but the leg length/proportion is
  still off and the hip mechanism is far simpler than the reference. Still a blockout.

## Round 65 — legs lengthened by raising the thighs/torso 0.12 m (v0.81)

- Added `LEG_LIFT = 0.12`. After building, every part except the knee, shin, calf, ankle, sole,
  foot, toe, heel, instep and ground groups is moved up 0.12 m. The hip, pelvis, torso, arms and
  head rise; the lower legs and feet stay at their old height, so only the thighs get longer.
- Rig pivots were moved up for head, upper arm, forearm and thigh; the shin/ankle pivots stay.
  `leg_ankle_rise` now uses hip_z 2.32 m, and the stride was re-solved: ankle rises
  0.087987943 m, root_z −0.087987943, right shin 29.778968°.
- Part count is unchanged at **486**; rig checks report **12 joints, 485 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`cb834c85…79cabcbd`); strict eval, rest and
  stride renders exit 0. `desert.pipe` remains **514 parts** (485 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0. The hero framing still fits
  the taller figure.
- The thighs are now 0.12 m longer; the torso/head still dominate and the proportions are only
  modestly closer to the reference. Still a blockout, not 1:1.

## Round 66 — shins lengthened 0.06 m; thighs and shins now equal (v0.82)

- Added `SHIN_LIFT = 0.06`. A second post-build pass raises every part except the ankle, sole,
  foot, toe, heel, instep and ground groups by 0.06 m, so the knee and all shin armor rise while
  the feet stay planted. The final hip/knee/ankle heights are 2.38/1.35/0.32 m, making both the
  thigh and shin about 1.03 m long.
- Rig pivots: head/arms/thighs rise by LEG_LIFT + SHIN_LIFT, shin pivots by SHIN_LIFT. The stride
  was re-solved: ankle rises 0.090312241 m, root_z −0.090312241, right shin 29.393985°.
- Part count stays **486**; rig checks report **12 joints, 485 driven parts**. A fresh unrigged
  preview matches the rigged rest render (`f35864ab…339c57c2`); strict eval, rest and stride
  renders exit 0. `desert.pipe` remains **514 parts** (485 mech + 29 env) and the 1024 hero
  plus local comparison were rebuilt; eval and render exit 0. The taller figure still fits the
  hero frame.
- Thigh and shin lengths now match, but the torso/head are still large and the proportions are
  only modestly closer to the reference. The lower ankles are more exposed. Still a blockout.

## Round 67 — torso/head/arms lowered 0.06 m (v0.83)

- Added `TORSO_DROP = 0.06`. A third post-build pass lowers every part outside the
  pelvis/hip/thigh/knee/shin/calf/ankle/foot/toe/heel/instep/ground groups by 0.06 m, bringing
  the chest, abdomen, head, arms and gun down relative to the pelvis. The head, upper-arm and
  forearm pivots were lowered by the same amount; the stride is unchanged.
- Part count stays **486**; rig checks report **12 joints, 485 driven parts**. A fresh unrigged
  preview matches the rigged rest render (`162fde45…9d32436a`); strict eval, rest and stride
  renders exit 0. `desert.pipe` remains **514 parts** (485 mech + 29 env) and the 1024 hero plus
  local comparison were rebuilt; eval and render exit 0.
- The upper body now sits lower and the waist is more compressed, but the torso/head are still
  large and the proportions only modestly closer to the reference. Still a blockout, not 1:1.

## Round 68 — thigh and shin front plates widened (v0.84)

- Widened the thigh plate outline by about 15% in X (half-width 0.22 → 0.25 m) and its
  red_dark layer accordingly; widened the shin plate by about 12% (half-width 0.20 → 0.22 m)
  and its layer. The side armor, slots and knee hinge positions are unchanged.
- Part count stays **486**; rig checks report **12 joints, 485 driven parts**. A fresh unrigged
  preview matches the rigged rest render (`8e445634…914a8cb2`); strict eval, rest and stride
  renders exit 0. `desert.pipe` remains **514 parts** (485 mech + 29 env) and the 1024 hero plus
  local comparison were rebuilt; eval and render exit 0.
- The legs are wider and read slightly heavier, but the body still has the reference's layered
  knee/shin construction and the surface detail is still sparse. Still a blockout, not 1:1.

## Round 69 — knee and shin cuffs (v0.85)

- Added a red_dark cuff above each knee guard (0.34 × 0.08 × 0.07 m at local z 1.56 m before
  the shin lift) with two small bolts, and a red_dark cuff near the lower shin / ankle
  (0.30 × 0.08 × 0.08 m at z 0.46 m) with two bolts. All are in the shin carries.
- The model is now **498 parts**; rig checks report **12 joints, 497 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`461a0b3f…12b184e4`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **526 parts** (497 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The knee/ankle transitions have trim layers now, but the legs still lack the reference's
  dense mechanical articulation. Still a blockout, not 1:1.

## Round 70 — real vents through the outer shin armor (v0.86)

- Cut matching real slots through each outer shin armor stack: the red_dark base
  (0.12 × 0.10 × 0.18 m) and the red outer plate (0.12 × 0.08 × 0.16 m). Added a black
  backing and a steel bar inside each slot; the pieces are in the shin carries.
- The model is now **502 parts**; rig checks report **12 joints, 501 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`013989ee…a94bfd9b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **530 parts** (501 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The outer shins now have real side openings through layered armor, but the leg still lacks
  the reference's heavy layered mechanical construction. Still a blockout, not 1:1.

## Round 71 — real vents through the outer thigh armor (v0.87)

- Cut matching real slots through each outer thigh stack: the red_dark base
  (0.16 × 0.08 × 0.16 m) and red outer plate (0.16 × 0.06 × 0.14 m). Added black backing and
  a steel bar inside each slot; the pieces are in the thigh carries.
- The model is now **506 parts**; rig checks report **12 joints, 505 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`2a0a5a0b…7053f9ac`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **534 parts** (505 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Both thigh and shin now have real side vents through layered armor, but the legs still lack
  the reference's dense mechanical construction. Still a blockout, not 1:1.

## Round 72 — rear knee and calf armor with real openings (v0.88)

- Added a rear knee plate (0.28 × 0.06 × 0.30 m at y 0.24, z 1.30 m) and a rear calf plate
  (0.30 × 0.06 × 0.30 m at y 0.43, z 0.84 m), each with a 0.10 × 0.20 × 0.12 m through-opening
  and a steel cross-bar. The knee ball and black calf show through the slots. A rear studio
  render was checked to confirm the plates sit correctly.
- The model is now **514 parts**; rig checks report **12 joints, 513 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7bea4196…f435ec13`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **542 parts** (513 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Rear leg coverage is improved, but the back of the torso is still a large plain shell and
  most legs remain simple shapes. Still a blockout, not 1:1.

## Round 73 — real vents cut into the backpack (v0.89)

- Cut three real vents through the red_dark backpack: a central 0.22 × 0.36 × 0.24 m opening
  at local z −0.14 and two lower side openings (0.12 × 0.36 × 0.08 m at local z −0.25). Added
  black backing plates inside and steel bars across them (central vent uses two bars; side
  vents use one each). The three openings sit below/between the existing exhaust stacks.
- The model is now **521 parts**; rig checks report **12 joints, 520 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`5b1618e6…ffae1fc7`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **549 parts** (520 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. The rear studio
  render was checked and shows the new vents in place.
- The backpack now has real vents, but the broad upper back shell is still smooth and the
  torso back below the backpack is largely bare. Still a blockout, not 1:1.

## Round 74 — real vents in the shoulder backs (v0.90)

- Added a seventh local cutout to each outer shoulder shell (`0.14 × 0.22 × 0.12 m` at local
  (0.03, 0.42, 0.32)) to open a real vent in the back of the pauldron. Added a black backing
  (0.13 × 0.06 × 0.17 m at y 0.33, z 3.53 m) and two horizontal steel bars (y 0.42, z 3.50/3.60
  m). All new pieces are in the upper-arm carries.
- The model is now **527 parts**; rig checks report **12 joints, 526 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`58b7d1fc…861fabf1`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **555 parts** (526 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. The rear studio
  render confirms both shoulder-back vents.
- Shoulder backs now have real vents, but the broad upper back shell and the torso back below
  the backpack are still mostly plain. Still a blockout, not 1:1.

## Round 75 — upper back plate, vent and backpack hoses (v0.91)

- Added a red_dark upper back plate (0.64 × 0.08 × 0.24 m at y 0.46, z 3.80 m) with a central
  0.24 × 0.20 × 0.12 m through-vent, a black backing, and two steel bars. The first
  placement at y 0.40 was buried in the chest shell; the plate/backing/hoses were moved outward
  until they read correctly in a rear render.
- Added two steel hoses routing from the top corners of the backpack to the new upper-back
  plate. All new parts are root-carried.
- The model is now **533 parts**; rig checks report **12 joints, 532 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`c5b63df6…fcad171e`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **561 parts** (532 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. The rear studio
  render confirms the plate, vent and hoses.
- The upper back is more articulated, but most of the torso back below the backpack is still
  plain and the legs still lack the reference's dense mechanics. Still a blockout, not 1:1.

## Round 76 — lower back plate, vent and hoses (v0.92)

- Added a red_dark lower back plate (0.60 × 0.08 × 0.22 m at y 0.44, z 2.92 m) with a
  0.22 × 0.20 × 0.10 m through-vent, black backing and two steel bars. Added two steel hoses
  from the bottom of the backpack down to the new plate. All pieces are root-carried.
- The model is now **539 parts**; rig checks report **12 joints, 538 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`3a9275df…cd3ddc2f`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **567 parts** (538 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. The rear studio
  render confirms the lower back plate, vent and hoses.
- The back now has upper and lower armor layers with exposed lines, but the waist sides and
  legs still lack the reference's dense mechanical detail. Still a blockout, not 1:1.

## Round 77 — real vents through the rear hip skirts (v0.93)

- Cut a real rear slot into each hip skirt (0.08 × 0.20 × 0.16 m at local y +0.08) and added a
  matching red_dark rear plate (0.18 × 0.05 × 0.30 m at y 0.21 m) with the same opening. Added
  black backing and a steel bar inside; all new pieces are in the thigh carries.
- The model is now **545 parts**; rig checks report **12 joints, 544 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a3a8d621…547ac78c`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **573 parts** (544 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. The rear studio
  render confirms the rear hip vents.
- The rear hips now have layered armor and real vents, but the waist sides and legs still lack
  the reference's dense mechanical construction. Still a blockout, not 1:1.

## Round 78 — real vents through the hip side armor (v0.94)

- Cut matching real side slots into each hip skirt (0.16 × 0.08 × 0.16 m at local
  (0.05, 0, −0.03)) and its red_dark outer plate (0.10 × 0.06 × 0.14 m). Added black backing
  and a steel bar inside; the pieces are in the thigh carries.
- The model is now **549 parts**; rig checks report **12 joints, 548 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`22f13c6e…6103ac8e`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **577 parts** (548 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The hip skirts now have front, rear and side real vents, but the waist sides and the legs
  remain far denser in the reference. Still a blockout, not 1:1.

## Round 79 — real vents through the bicep plates (v0.95)

- Cut two real vertical slots through each bicep plate (0.028 × 0.20 × 0.15 m at local
  x ±0.05), removed the surface `bicep_slot` boxes, and added black backing plus a steel bar
  inside each slot. The pieces are in the upper-arm carries.
- The model is now **551 parts**; rig checks report **12 joints, 550 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`8940c2f5…abf5174e`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **579 parts** (550 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The biceps now have real layered vents, but the arms still lack the reference's jointed,
  multi-layer mechanical construction. Still a blockout, not 1:1.

## Round 80 — real vents through the forearm plates (v0.96)

- Cut three real vertical slots through each forearm plate (0.035 × 0.20 × 0.30 m at local
  x −0.12, 0, +0.12), removed the surface `forearm_slot` boxes, and added black backing plus a
  steel bar in each slot. The pieces are in the forearm carries.
- The model is now **553 parts**; rig checks report **12 joints, 552 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`10c54921…7fd05e54`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **581 parts** (552 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The forearms now have real layered vents, but the arms still lack the reference's dense
  mechanical joints and layered armor. Still a blockout, not 1:1.

## Round 81 — elbow vents and forearm rear plates (v0.97)

- Cut a real opening through each red elbow guard (0.08 × 0.20 × 0.16 m), with black backing
  and a steel bar. Added a red_dark rear plate on each forearm (0.36 × 0.06 × 0.40 m at
  y 0.39 m) with a 0.20 × 0.20 × 0.14 m through-vent, black backing and a steel bar. The
  pieces are in the forearm carries.
- The model is now **563 parts**; rig checks report **12 joints, 562 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`0d45f5d8…f936a47b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **591 parts** (562 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. The rear render
  confirms the forearm rear plates and their vents.
- Elbows and forearms have more real depth now, but the arms still lack the reference's dense
  joint mechanics and layered surfaces. Still a blockout, not 1:1.

## Round 82 — real vents through the forearm side armor (v0.98)

- Cut two real horizontal slots through each red_dark forearm side plate
  (0.14 × 0.22 × 0.035 m at local z ±0.08), removed the surface side slot boxes, and added a
  black backing plus a steel bar in each. The pieces are in the forearm carries.
- The model is now **565 parts**; rig checks report **12 joints, 564 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`52bc040f…527f09cd`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **593 parts** (564 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The forearms now have front, side and rear real vents, but the arms still lack the
  reference's dense joint mechanics and layered surfaces. Still a blockout, not 1:1.

## Round 83 — wrist hinges and real hand vent openings (v0.99)

- Added black wrist hinge discs (r 0.07 m, thickness 0.04 m) on both sides of each wrist
  (x ± 0.16·side around the wrist) and a steel axle bolt on the outer side; all are in the
  forearm carries.
- Cut a real opening through each red hand plate (0.12 × 0.08 × 0.10 m) and added black
  backing plus a steel bar. The pieces are in the forearm carries.
- The model is now **575 parts**; rig checks report **12 joints, 574 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`b0489e0d…2714ea79`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **603 parts** (574 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The wrist/hand junction now has visible hinges and a real vent, but the hands still lack the
  reference's articulated mechanical fingers. Still a blockout, not 1:1.

## Round 84 — finger armor and a gun-grip bridge (v0.100)

- Added red_dark armor plates on the lower and tip segments of all four open-hand fingers
  and a black grip bridge (0.22 × 0.12 × 0.14 m at x 1.21·side, y −0.38, z 1.76 m) between
  the left hand and the rifle grip, closing the lateral gap found when checking the grip.
  The pieces are in the forearm carries.
- The model is now **584 parts**; rig checks report **12 joints, 583 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`8aafdfc7…5d3af446`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **612 parts** (583 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The hand has more armor and the left hand now bridges to the gun, but the fingers are still
  simple boxes and the rifle grip is not convincingly articulated. Still a blockout, not 1:1.

## Round 85 — finger joint sleeves and tip pads (v0.101)

- Added red_dark joint sleeves (0.05 × 0.022 × 0.03 m and 0.048 × 0.022 × 0.028 m) at both
  open-hand finger joints and a black tip pad (0.045 × 0.045 × 0.02 m) at each fingertip. The
  pieces are in the forearm carries.
- The model is now **596 parts**; rig checks report **12 joints, 595 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`5f4a7182…0e749b7f`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **624 parts** (595 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The open hand has more articulated finger detail, but the fingers remain boxy and the gun
  grip contact still relies on the bridge block. Still a blockout, not 1:1.

## Round 86 — grip finger wraps and a two-segment thumb (v0.102)

- Added a steel thumb joint (r 0.03 m, length 0.06 m), a second thumb segment
  (0.075 × 0.065 × 0.10 m) and its red armor on the open hand. On the gun hand, added wrap
  segments under/around the grip bridge for all four fingers, each with red armor. All new
  pieces are in the forearm carries.
- The model is now **607 parts**; rig checks report **12 joints, 606 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`95407ca3…5613fdb0`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **635 parts** (606 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The gripping fingers now wrap the bridge and the open thumb has a second segment, but the
  hands are still simple box-built shapes. Still a blockout, not 1:1.

## Round 87 — trigger guard and grip finger pins (v0.103)

- Added a black trigger guard (bottom rail and front rail) and a steel trigger to the rifle and
  added them to `GUN_PARTS`, so they move with the left forearm. Added four steel joint pins at
  the grip-hand finger/bridge junction (left-hand carries).
- The model is now **614 parts**; rig checks report **12 joints, 613 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`f319890d…00738a0c`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **642 parts** (613 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The rifle now has a trigger group and the grip hand more joint pins, but the fingers are
  still block-built and the trigger is not functionally aligned to a finger. Still a blockout,
  not 1:1.

## Round 88 — real gun-shroud vents and a trigger finger (v0.104)

- Cut three real slots through the red rifle shroud (0.12 × 0.20 × 0.025 m at local z
  +0.08/0/−0.08), removed the surface `gun_vent` boxes, and added a black backing plus steel
  bars. `GUN_PARTS` was updated so the new pieces follow the left forearm.
- Added a black trigger-finger segment and red armor from the grip hand to the trigger
  (left-hand carries), plus the gun trigger group from round 87.
- The model is now **617 parts**; rig checks report **12 joints, 616 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a182543a…1d2555c4`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **645 parts** (616 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The gun now has real shroud vents and a trigger finger, but the fingers/trigger contact is
  still approximate and the rifle remains simpler than the reference. Still a blockout.

## Round 89 — forearm stock brace and trigger-finger joint (v0.105)

- Added a black forearm-to-stock brace (0.14 × 0.18 × 0.12 m at the left forearm, y −0.18,
  z 1.92 m), a steel brace bolt, and a steel joint pin at the trigger finger base. All pieces
  are in the left forearm carries.
- The model is now **620 parts**; rig checks report **12 joints, 619 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`12c557f8…ef023d32`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **648 parts** (619 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A close crop of the
  left hand confirmed the new brace and shroud vents sit together.
- The rifle, hand and forearm now connect more mechanically, but the fingers are still blocky
  and the stock/brace is largely hidden. Still a blockout, not 1:1.

## Round 90 — rifle stock side plate and cheek rest (v0.106)

- Added a red_dark side plate on the rifle stock with a real opening, black backing and steel
  bar, two steel side bolts, and a red cheek rest on top of the stock. Added all pieces to
  `GUN_PARTS`.
- The model is now **626 parts**; rig checks report **12 joints, 625 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a7ba4ea8…16556963`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **654 parts** (625 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The rifle stock now has a red side plate and cheek rest, but much of it is hidden behind the
  arm in the hero view and the gun remains simplified. Still a blockout, not 1:1.

## Round 91 — a large real vent in each shoulder front plate (v0.107)

- Added a second local cutout to each red shoulder front plate: a 0.18 × 0.12 × 0.20 m
  opening at local (0, −0.08), with a black backing and two steel bars. The pieces are in the
  upper-arm carries.
- The model is now **632 parts**; rig checks report **12 joints, 631 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`fff644d0…69cb3800`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **660 parts** (631 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder front now has real upper and lower vents, but the shoulder interior is still
  shallow and the reference's large open cavities remain out of reach. Still a blockout, not
  1:1.

## Round 92 — main shoulder cap cut behind the front vent (v0.108)

- Cut a 0.12 × 0.28 × 0.18 m pocket into each main `pauldron` cap at local
  (−0.10, −0.32, 0.12), aligned behind the shoulder front-plate opening, and moved the black
  face-vent backing back to y −0.20 m. This deepens the visible front cavity without adding
  parts.
- The model stays **632 parts**; rig checks report **12 joints, 631 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`1ef5c610…341232bb`); strict eval, rest and
  stride renders exit 0. `desert.pipe` remains **660 parts** (631 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder front vent is deeper now, but the shoulder remains a solid shell with shallow
  recesses, not the reference's large open mechanical cavity. Still a blockout, not 1:1.

## Round 93 — shoulder front vent joined to the outer bay (v0.109)

- Added a second main-cap cutout (0.12 × 0.28 × 0.17 m at local
  (−0.10, −0.32, 0.205)) and an outer-shell cutout (0.12 × 0.28 × 0.13 m at local
  (−0.10, −0.32, 0.235)) so the front-plate opening and the tall outer bay now connect through
  the shoulder shell. Added a black bridge backing (0.12 × 0.04 × 0.14 m) and a steel bar;
  both are in the upper-arm carries.
- The model is now **636 parts**; rig checks report **12 joints, 635 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`f2f5d6c7…27d8fdc1`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **664 parts** (635 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder front and outer bay are now connected, but the cavity is still shallow relative
  to the reference's deep open shoulder interiors. Still a blockout, not 1:1.

## Round 94 — piston, collars and hose inside the shoulder cavity (v0.110)

- Added a vertical steel piston (r 0.025 m, length 0.20 m) at y −0.26, z 3.66 m inside each
  shoulder front cavity, two frame collars above/below it, and a curved steel hose; all are in
  the upper-arm carries.
- The model is now **644 parts**; rig checks report **12 joints, 643 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`90180fe5…15a303ce`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **672 parts** (643 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder cavity has a piston, collars and a hose behind its bars, but the interior is
  still shallow and mostly hidden. Still a blockout, not 1:1.

## Round 95 — shoulder front vents merged into one tall opening (v0.111)

- Added a third local cutout to each shoulder front plate (0.18 × 0.12 × 0.20 m at local
  y 0.03), joining the upper and lower vents into one continuous tall opening, and added a
  tall black backing (0.20 × 0.04 × 0.30 m at y −0.20, z 3.75 m). The backing is in the
  upper-arm carries.
- The model is now **646 parts**; rig checks report **12 joints, 645 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`f8c6bda0…20ec131b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **674 parts** (645 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder front now has a single tall opening, but the cavity remains shallow compared to
  the reference's deep open shoulder interior. Still a blockout, not 1:1.

## Round 96 — wider shoulder front opening with a diagonal stay (v0.112)

- Widened the three merged shoulder front cutouts from 0.18 m to 0.22 m in X, enlarged the
  tall black backing to 0.24 × 0.04 × 0.30 m, and added a diagonal steel stay
  (1.09→1.23 m span, z 3.61→3.85 m) behind the opening. The stay is in the upper-arm carries.
- The model is now **648 parts**; rig checks report **12 joints, 647 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`199ccdc2…cccfc9c8`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **676 parts** (647 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder opening is wider and the diagonal stay adds interior structure, but the cavity
  is still shallower than the reference's deep open shoulder. Still a blockout, not 1:1.

## Round 97 — red_dark trim frame around the shoulder front opening (v0.113)

- Added four red_dark trim bars around each tall shoulder front opening: top and bottom
  (0.26 × 0.05 × 0.025 m at y −0.45, z 3.885/3.585 m) and inner/outer (0.025 × 0.05 × 0.32 m
  at x 1.035/1.285·side, z 3.735 m). All are in the upper-arm carries.
- The model is now **656 parts**; rig checks report **12 joints, 655 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ac26c41f…2a060c29`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **684 parts** (655 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder opening now has a thick trim frame, but its interior is still shallow. Still a
  blockout, not 1:1.

## Round 98 — outer shoulder bay extended upward (v0.114)

- Added an outer-shell cutout (0.14 × 0.28 × 0.13 m at local (0.16, −0.32, 0.355)) extending
  the tall outer shoulder bay upward to roughly z 3.79 m. The existing backing and hoses
  already cover this height, so no new parts were needed.
- The model stays **656 parts**; rig checks report **12 joints, 655 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`dcddc3b1…caabd4dc`); strict eval, rest and
  stride renders exit 0. `desert.pipe` remains **684 parts** (655 mech + 29 env) and the 1024
  hero plus local comparison were rebuilt; eval and render exit 0.
- The outer shoulder bay is taller now, but the shoulder interior is still shallower than the
  reference. Still a blockout, not 1:1.

## Round 99 — outer shoulder bay extended down toward the armpit (v0.115)

- Added an outer-shell cutout (0.18 × 0.28 × 0.13 m at local (−0.30, −0.32, 0.355)) extending
  the tall outer shoulder bay down to about z 3.17 m, enlarged the black backing to
  0.13 × 0.06 × 0.68 m (centre z 3.47), and added a lower steel hose and crossbar. The hose and
  bar are in the upper-arm carries.
- The model is now **660 parts**; rig checks report **12 joints, 659 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`b6cc5594…f288911f`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **688 parts** (659 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The outer shoulder bay now runs from near the top down toward the armpit with hoses exposed,
  but the shoulder still lacks the reference's shaped inner armor. Still a blockout, not 1:1.

## Round 100 — red inner liner plates in the shoulder bay (v0.116)

- Added a red_dark inner floor plate (0.14 × 0.26 × 0.06 m at z 3.31 m) and inner wall plate
  (0.05 × 0.20 × 0.40 m at z 3.52 m) inside each outer shoulder bay; both are in the upper-arm
  carries.
- The model is now **664 parts**; rig checks report **12 joints, 663 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`f9264d08…bea9fbe6`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **692 parts** (663 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder bay now has red inner liner surfaces behind its hoses, but the interior is still
  simplified versus the reference's shaped inner armor. Still a blockout, not 1:1. This is round
  100; the model is far more detailed than the early blockout but the objective is still open.

## Round 101 — shoulder inner-wall vents and trim bolts (v0.117)

- Cut two real horizontal slots through each shoulder bay inner wall (0.12 × 0.12 × 0.035 m at
  local z ±0.08), with black backing and steel bars. Added four steel bolts at the corners of
  each shoulder opening trim frame. All pieces are in the upper-arm carries.
- The model is now **678 parts**; rig checks report **12 joints, 677 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a79fa2d0…930db13e`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **706 parts** (677 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder has more mechanical layering now, but the interior remains simplified versus the
  reference. Still a blockout, not 1:1.

## Round 102 — real head cheek and temple vents (v0.118)

- Checked the shoulder lower edge against the upper arm in the rest and stride renders; no
  visible collision.
- Cut a real opening through each cheek armor (0.035 × 0.16 × 0.06 m at local z +0.02) and
  through each temple (0.10 × 0.12 × 0.035 m at local y −0.04, z −0.02), with black backing and
  steel bars; all new pieces are in the head carries.
- The model is now **682 parts**; rig checks report **12 joints, 681 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`68cf669a…ba54982b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **710 parts** (681 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A head close crop
  confirmed the new openings.
- The head has real cheek and temple vents now, but its overall shape is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 103 — eye rims and collar trim (v0.119)

- Added red_dark upper/lower eye rims around both eyes (0.12 × 0.035 × 0.022 m and
  0.11 × 0.03 × 0.018 m) and added a red_dark collar-top trim plus two steel bolts on the
  collar front. All eye rims are in the head carries; the collar pieces are static.
- The model is now **689 parts**; rig checks report **12 joints, 688 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`29cc2a66…f979eb7a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **717 parts** (688 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A head close crop
  confirmed the eye frames.
- The head now has eye rims and the collar a trim seam, but the overall shape is still simpler
  than the reference. Still a blockout, not 1:1.

## Round 104 — mouth mask frame and ear-to-jaw hoses (v0.120)

- Added red_dark top/bottom/side frames around the mouth vent (top/bottom 0.26/0.24 × 0.04 ×
  0.025 m, side bars 0.025 × 0.04 × 0.06 m) and two steel hoses running from the ear to the
  jaw; all are in the head carries.
- The model is now **695 parts**; rig checks report **12 joints, 694 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`9dd58fb6…8f92b4c8`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **723 parts** (694 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The head has a mouth mask frame and jaw hoses now, but its overall shape is still simpler
  than the reference. Still a blockout, not 1:1.

## Round 105 — helmet crest ridge, forehead seam and neck gasket (v0.121)

- Added a black neck gasket torus (major r 0.175 m, tube r 0.022 m) at z 3.895 m, a red_dark
  forehead seam (0.018 × 0.02 × 0.15 m at y −0.352, z 4.21 m) and a crest ridge on top of the
  helmet (0.04 × 0.26 × 0.04 m at z 4.36 m). All are in the head carries.
- The model is now **698 parts**; rig checks report **12 joints, 697 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`83ea5101…41042797`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **726 parts** (697 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The head/neck junction has a gasket, and the helmet has a seam and crest ridge, but the
  overall head shape still remains simpler than the reference. Still a blockout, not 1:1.

## Round 106 — ear brackets and neck bellows (v0.122)

- Added a red_dark bracket and steel bolt behind each ear, and two black neck bellows rings
  (major r 0.16 m, tube r 0.018 m at z 3.93/3.965 m). All are in the head carries. Checked the
  head/collar junction in rest and stride; the bellows rings rotate with the head and show no
  visible interference with the static collar.
- The model is now **704 parts**; rig checks report **12 joints, 703 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`60cefe6c…84dffe99`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **732 parts** (703 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The head now has ear brackets and a bellows neck, but the overall silhouette is still simpler
  than the reference. Still a blockout, not 1:1.

## Round 107 — real vents in the chest side armor (v0.123)

- Cut three real horizontal slots through each chest side shell (0.10 × 0.20 × 0.025 m at local
  z +0.08/−0.02/−0.12), kept the steel slats as grille bars, and added a black backing plate at
  y −0.25. The backing is static with the torso.
- The model is now **706 parts**; rig checks report **12 joints, 705 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ef1be5b8…99cb5d92`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **734 parts** (705 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The chest side now has real grille slots, but the chest-abdomen transition still lacks the
  reference's organic shaping. Still a blockout, not 1:1.

## Round 108 — real slots through the abdomen ribs (v0.124)

- Added a red_dark backing plate behind the abdomen ribs (0.48 × 0.025 × 0.42 m at y −0.345,
  z 2.76 m) and cut three real vertical slots through each of the four black ribs
  (0.04 × 0.20 × 0.05 m at x ±0.16 and 0). The backing is static with the torso. The rib gaps
  now read as red between black bars, giving the chest-abdomen transition a stronger color and
  depth.
- The model is now **707 parts**; rig checks report **12 joints, 706 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ecca0fa4…6fc944bc`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **735 parts** (706 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The abdomen now has red visible through real rib slots, but the torso shape remains simpler
  than the reference. Still a blockout, not 1:1.

## Round 109 — chest-to-abdomen transition plate (v0.125)

- Added a red_dark hexagonal transition plate between the lower chest and upper abdomen
  (0.10 m thick at y −0.50, z 3.03 m) and two red_dark side links (0.18 × 0.08 × 0.10 m at
  x ±0.34, y −0.48, z 3.04 m, angled 8°). They are static with the torso.
- The model is now **710 parts**; rig checks report **12 joints, 709 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`1c0910e6…7ff223b1`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **738 parts** (709 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The chest/abdomen junction now has a layered transition plate, but the torso shape is still
  simpler than the reference. Still a blockout, not 1:1.

## Round 110 — transition-plate seam and chest-grille trim (v0.126)

- Added a vertical frame seam (0.018 × 0.02 × 0.10 m at y −0.56, z 3.03 m) and two steel
  bolts to the chest-abdomen transition plate, and a red_dark lower trim strip under each chest
  side grille (0.14 × 0.05 × 0.03 m at y −0.40, z 3.18 m). All are static with the torso.
- The model is now **715 parts**; rig checks report **12 joints, 714 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ea11dd33…6d33711a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **743 parts** (714 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The transition plate and chest grille have finishing seams and bolts, but the torso shape is
  still simpler than the reference. Still a blockout, not 1:1.

## Round 111 — shoulder outer-rim bolts (v0.127)

- Added three steel bolts along each shoulder outer rim at z 3.60, 3.68 and 3.76 m
  (x 1.49·side, r 0.02 m). They are in the upper-arm carries.
- The model is now **721 parts**; rig checks report **12 joints, 720 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a61bc379…37c863c9`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **749 parts** (720 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder outer rim now has fasteners, but the shoulder silhouette is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 112 — foot side vents and toe side plates (v0.128)

- Cut a real side vent through each foot shell (0.25 × 0.18 × 0.05 m at local x 0.11·side,
  y −0.08, z 0.03), with black backing and a steel bar, and added a red_dark side plate on each
  toe (0.04 × 0.24 × 0.10 m). All are in the ankle carries and use the foot rotation.
- The model is now **727 parts**; rig checks report **12 joints, 726 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ad6886ed…794d9862`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **755 parts** (726 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A foot close crop
  confirmed the new vent and toe plate.
- The feet have more mechanical side detail, but the foot silhouette is still simple compared
  with the reference. Still a blockout, not 1:1.

## Round 113 — toe/foot seam, sole side plate and toe lip (v0.129)

- Added a black toe/foot seam bar (0.40 × 0.035 × 0.04 m at y −0.34, z 0.21 m), a red sole
  side plate (0.03 × 0.72 × 0.08 m at x 0.79·side, y −0.14, z 0.06 m) and a steel toe lip
  (0.34 × 0.02 × 0.04 m at y −0.64, z 0.08 m). All are in the ankle carries with the foot
  rotation.
- The model is now **733 parts**; rig checks report **12 joints, 732 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`9174c0fc…6982bc7d`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **761 parts** (732 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A foot close crop
  confirmed the seam, side plate and toe lip.
- The feet now have seam, sole and lip detail, but the foot silhouette remains simple. Still a
  blockout, not 1:1.

## Round 114 — heel plate, heel brace and sole cleats (v0.130)

- Added a red_dark heel plate (0.22 × 0.04 × 0.14 m at y 0.42, z 0.12 m), a steel heel brace
  running from the heel to the ankle, and three frame sole cleats (0.03 × 0.10 × 0.06 m at
  y −0.50/−0.14/0.20, x 0.81·side). All are in the ankle carries.
- The model is now **743 parts**; rig checks report **12 joints, 742 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`2e0c8b7f…26259f16`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **771 parts** (742 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A foot close crop
  confirmed the cleats.
- The feet now have heel and sole structure, but the foot silhouette remains simple. Still a
  blockout, not 1:1.

## Round 115 — ankle hinge discs and guard trim (v0.131)

- Added black ankle hinge discs on both sides (r 0.10 m, thickness 0.05 m at x 0.74/0.34·side,
  z 0.32 m), an outer steel axle bolt (r 0.025 m, length 0.05 m) and a red_dark guard-top trim
  (0.30 × 0.04 × 0.025 m at z 0.36 m). All are in the ankle carries.
- The model is now **751 parts**; rig checks report **12 joints, 750 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7178fde1…aef4122a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **779 parts** (750 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A foot close crop
  confirmed the side hinge discs.
- The ankle now has visible hinges and guard trim, but the ankle/shin transition is still
  simpler than the reference. Still a blockout, not 1:1.

## Round 116 — boot cuff and ankle gasket (v0.132)

- Added a red_dark boot cuff torus around the lower shin (major r 0.22 m, tube r 0.035 m at
  z 0.44 m) and a black ankle gasket torus (major r 0.17 m, tube r 0.025 m at z 0.38 m). The
  cuff is in the shin carries; the gasket is in the ankle carries.
- The model is now **755 parts**; rig checks report **12 joints, 754 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`3c7a207b…71888305`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **783 parts** (754 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The ankle/shin transition now has cuff and gasket rings, but the lower leg remains simpler
  than the reference. Still a blockout, not 1:1.

## Round 117 — lower shin plate with a real slot (v0.133)

- Added a red_dark lower shin plate (0.26 × 0.10 × 0.16 m at y −0.36, z 0.60 m) with a real
  through-slot (0.10 × 0.16 × 0.05 m), black backing and a steel bar. All are in the shin
  carries.
- The model is now **761 parts**; rig checks report **12 joints, 760 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`89dd8393…fc43df03`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **789 parts** (760 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A lower-leg close
  crop confirmed the new plate and slot.
- The lower shin now has a layered front plate, but the shin silhouette still remains simpler
  than the reference. Still a blockout, not 1:1.

## Round 118 — lower shin side plates (v0.134)

- Added a red_dark lower shin side plate on each outer side (0.06 × 0.22 × 0.22 m at
  x 0.83·side, z 0.60 m) with a real through-slot (0.12 × 0.10 × 0.10 m), black backing and
  steel bar. All are in the shin carries.
- The model is now **767 parts**; rig checks report **12 joints, 766 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7aa9967c…d74d7b6c`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **795 parts** (766 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The lower shin now has front and side layered plates, but the shin silhouette still remains
  simpler than the reference. Still a blockout, not 1:1.

## Round 119 — lower knee cuff (v0.135)

- Added a red_dark lower knee cuff (0.30 × 0.08 × 0.07 m at y −0.34, z 1.10 m) below each knee
  guard with two steel bolts. The cuff and bolts are in the shin carries.
- The model is now **773 parts**; rig checks report **12 joints, 772 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`47bb6751…a6735d1a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **801 parts** (772 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A knee close crop
  confirmed the new lower cuff.
- The knee now has upper and lower cuffs, but the lower-leg/joint silhouette is still simpler
  than the reference. Still a blockout, not 1:1.

## Round 120 — lower thigh plate (v0.136)

- Added a red_dark lower thigh plate (0.26 × 0.08 × 0.14 m at y −0.34, z 1.45 m) with a real
  through-slot (0.10 × 0.16 × 0.05 m), black backing and steel bar. All are in the thigh
  carries.
- The model is now **779 parts**; rig checks report **12 joints, 778 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a2586a32…2e27296b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **807 parts** (778 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A knee close crop
  confirmed the new plate.
- The thigh now extends down to the knee cuff with an extra plate, but the leg silhouette is
  still simpler than the reference. Still a blockout, not 1:1.

## Round 121 — layered codpiece and pelvis trim (v0.137)

- Added a red codpiece top plate (0.32 × 0.06 × 0.08 m at y −0.44, z 2.34 m), two red_dark
  side plates (0.08 × 0.06 × 0.18 m at x ±0.14), a steel lower cap (0.12 × 0.03 × 0.05 m) and
  two steel bolts. All are static with the pelvis.
- The model is now **785 parts**; rig checks report **12 joints, 784 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`11e9c5fc…df4b2274`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **813 parts** (784 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A pelvis close crop
  confirmed the layered codpiece.
- The codpiece now has layered plates and bolts, but the pelvis silhouette is still simpler
  than the reference. Still a blockout, not 1:1.

## Round 122 — pelvis side plates and bolts (v0.138)

- Added a red_dark pelvis side plate on each side (0.10 × 0.22 × 0.26 m at x ±0.29, y −0.12,
  z 2.20 m) with a steel bolt (r 0.016 m at x ±0.345, z 2.28 m). All are static with the
  pelvis.
- The model is now **789 parts**; rig checks report **12 joints, 788 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`4f91402c…65955eae`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **817 parts** (788 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The pelvis now has side plates between the codpiece and hip skirts, but the pelvis silhouette
  is still simpler than the reference. Still a blockout, not 1:1.

## Round 123 — real grilles on the backpack sides (v0.139)

- Added a black side grille panel to each backpack side (0.04 × 0.22 × 0.30 m at x 0.44·side,
  y 0.57, z 3.34 m) with three real through-slots, a black backing and three steel bars. All
  are static with the torso.
- The model is now **799 parts**; rig checks report **12 joints, 798 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ce185f3b…8f09accc`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **827 parts** (798 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the new side grilles.
- The backpack now has real side grilles, but the back silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 124 — backpack top stacks and hoses (v0.140)

- Added two short exhaust stacks on top of the backpack (r 0.055 m, length 0.10 m at
  x ±0.20, y 0.60, z 3.72 m), steel rings at their upper ends, and a steel hose from each stack
  up to the upper back plate. All are static with the torso.
- The model is now **805 parts**; rig checks report **12 joints, 804 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ff39b9fe…552be785`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **833 parts** (804 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The backpack top now has stacks and hoses, but much of the back hardware is still simple.
  Still a blockout, not 1:1.

## Round 125 — rear waist manifold and hip hoses (v0.141)

- Added a black rear waist manifold (0.30 × 0.08 × 0.12 m at y 0.44, z 2.70 m) and two steel
  hoses running from it down to the rear hip skirts. Both are static with the torso.
- The model is now **808 parts**; rig checks report **12 joints, 807 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`e0a52efd…ab05cc2d`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **836 parts** (808 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the manifold and hip hoses.
- The rear waist now has a manifold and hoses, but the back silhouette is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 126 — back-shoulder mounts and hoses (v0.142)

- Added a black mount between backpack and each shoulder rear (0.12 × 0.10 × 0.16 m at
  x ±0.70, y 0.50, z 3.55 m) and a steel hose from the backpack side to the mount. Static with
  the torso; a rear render confirmed they are visible in the gap.
- The model is now **812 parts**; rig checks report **12 joints, 811 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`2a41dea2…4227ea7b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **840 parts** (811 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The back now has visible shoulder-side conduits, but the back silhouette is still simpler
  than the reference. Still a blockout, not 1:1.

## Round 127 — hose clamps and mount bolts on the back shoulder conduits (v0.143)

- Added two black clamp blocks along each back-shoulder hose (0.03 × 0.06 × 0.06 m at
  x 0.51 and 0.62·side) and a steel bolt on each mount. Static with the torso.
- The model is now **818 parts**; rig checks report **12 joints, 817 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`1a58dd12…201908db`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **846 parts** (817 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the clamps.
- The back conduits now have clamps and bolts, but the back silhouette is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 128 — upper core pipes and clamps (v0.144)

- Added a steel pipe above each side of the chest core, running from the upper chest to the
  core bracket, with a black clamp at the bend. Both are static with the torso.
- The model is now **822 parts**; rig checks report **12 joints, 821 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`3c720ebc…16093963`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **850 parts** (821 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The core top now has pipes, but the chest still lacks the reference's sculpted armor layers.
  Still a blockout, not 1:1.

## Round 129 — layered upper chest plates (v0.145)

- Replaced the single upper chest bolt with an angled red layer plate
  (0.26 × 0.08 × 0.10 m at x ±0.36, y −0.56, z 3.88 m, rotated 10°) plus a steel bolt, on each
  side. Static with the torso.
- The model is now **824 parts**; rig checks report **12 joints, 823 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`3fb77f63…3ffd9eee`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **852 parts** (823 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The upper chest now has an extra layer under the collar, but the chest is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 130 — waist side plates and chest side upper trim (v0.146)

- Added a red_dark waist side plate on each side (0.12 × 0.26 × 0.30 m at x 0.60·side,
  y −0.04, z 2.96 m) with a real through-slot, black backing and steel bar, and a red_dark
  upper trim on each chest side grille (0.14 × 0.05 × 0.03 m at y −0.40, z 3.54 m). Static with
  the torso.
- The model is now **832 parts**; rig checks report **12 joints, 831 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`cc7987a6…03e4bf68`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **860 parts** (831 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The waist and chest-side framing are now richer, but the torso silhouette is still simpler
  than the reference. Still a blockout, not 1:1.

## Round 131 — lower abdomen plate (v0.147)

- Added a red_dark lower abdomen plate (0.28 × 0.08 × 0.12 m at y −0.42, z 2.50 m) with two
  steel bolts, between the lowest rib and the codpiece top. Static with the torso.
- The model is now **835 parts**; rig checks report **12 joints, 834 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`4b0d4e77…2d7b8803`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **863 parts** (834 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A pelvis close crop
  confirmed the new plate and bolts.
- The lower abdomen is filled in, but the waist silhouette is still simpler than the reference.
  Still a blockout, not 1:1.

## Round 132 — rear pelvis plate (v0.148)

- Added a red_dark rear pelvis plate (0.34 × 0.08 × 0.22 m at y 0.30, z 2.16 m) between the
  rear hip skirts, with a real through-slot (0.14 × 0.16 × 0.06 m), black backing, steel bar
  and two steel bolts. Static with the torso. A rear render confirmed it.
- The model is now **840 parts**; rig checks report **12 joints, 839 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`730feccc…11935435`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **868 parts** (839 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The rear pelvis is no longer open between the skirts, but the back silhouette is still
  simpler than the reference. Still a blockout, not 1:1.

## Round 133 — rear hip bridge plates (v0.149)

- Added a red_dark bridge plate between the rear pelvis plate and each rear hip skirt
  (0.18 × 0.08 × 0.20 m at x ±0.48, y 0.24, z 2.22 m) with a steel bolt. Static with the torso.
- The model is now **844 parts**; rig checks report **12 joints, 843 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`eb392ef6…2210df66`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **872 parts** (843 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the bridges.
- The rear pelvis now integrates with the hip skirts, but the back silhouette remains simpler
  than the reference. Still a blockout, not 1:1.

## Round 134 — rear thigh plates (v0.150)

- Added a red_dark rear thigh plate on each side (0.28 × 0.08 × 0.20 m at y 0.33, z 1.80 m)
  with a real through-slot (0.12 × 0.16 × 0.06 m), black backing, steel bar and two steel
  bolts. All are in the thigh carries (a first pass missed the carries list and was corrected
  before verification).
- The model is now **854 parts**; rig checks report **12 joints, 853 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`8e37a54a…96a4c60f`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **882 parts** (853 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the thigh plates.
- The thigh now has a rear plate, but the leg silhouette is still simpler than the reference.
  Still a blockout, not 1:1.

## Round 135 — inner thigh plates (v0.151)

- Added a red_dark inner thigh plate on each inner side (0.06 × 0.20 × 0.26 m at 0.29 m
  inboard, z 1.70 m) with a real through-slot (0.12 × 0.10 × 0.12 m), black backing and steel
  bar. All are in the thigh carries.
- The model is now **860 parts**; rig checks report **12 joints, 859 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`195eb4cf…e70c7e1b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **888 parts** (859 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The inner thigh now has a plate, though it is largely hidden from the hero angle. Still a
  blockout, not 1:1.

## Round 136 — rear thigh hoses and clamps (v0.152)

- Added two short steel hoses per thigh, from the rear thigh plate toward the area above the
  knee, each with a black clamp. They stay in the thigh carries and do not cross the knee.
- The model is now **868 parts**; rig checks report **12 joints, 867 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`0d3ad8ea…c584b58f`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **896 parts** (867 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the hoses and clamps.
- The rear thigh has hoses now, but the leg silhouette remains simpler than the reference.
  Still a blockout, not 1:1.

## Round 137 — rear shin hoses and clamps (v0.153)

- Added two short steel hoses per lower shin, from the rear of the calf down toward the ankle
  area, each with a black clamp. They stay in the shin carries and do not cross the ankle.
- The model is now **876 parts**; rig checks report **12 joints, 875 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`c1fa9af9…a9635938`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **904 parts** (875 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the hoses and clamps.
- The rear lower leg has hoses now, but the leg silhouette remains simpler than the reference.
  Still a blockout, not 1:1.

## Round 138 — upper arm lower cuffs (v0.154)

- Added a red_dark lower upper-arm cuff above each elbow (0.28 × 0.34 × 0.06 m at z 2.86 m)
  with two steel bolts. All are in the upper-arm carries.
- The model is now **882 parts**; rig checks report **12 joints, 881 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`886898ea…bf648d54`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **910 parts** (881 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The upper arm now has a lower cuff, but the arm silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 139 — forearm lower cuffs (v0.155)

- Added a red_dark lower forearm cuff above each wrist (0.40 × 0.40 × 0.06 m at z 2.04 m) with
  two steel bolts. All are in the forearm carries.
- The model is now **888 parts**; rig checks report **12 joints, 887 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`c52cb0d9…3e98f7d8`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **916 parts** (887 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The forearm/wrist junction now has a lower cuff, but the arm silhouette remains simpler than
  the reference. Still a blockout, not 1:1.

## Round 140 — outer upper arm plates (v0.156)

- Added a red_dark outer layer on each upper arm (0.04 × 0.28 × 0.36 m at x 1.40·side,
  y −0.02, z 3.07 m) with a real through-slot (0.12 × 0.10 × 0.14 m), black backing, steel bar
  and two steel bolts. All are in the upper-arm carries.
- The model is now **898 parts**; rig checks report **12 joints, 897 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`90478be8…ff7c9356`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **926 parts** (897 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The upper arm has an outer layer now, but the arm silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 141 — rear upper arm plates (v0.157)

- Added a red_dark rear plate on each upper arm (0.26 × 0.08 × 0.30 m at y 0.28, z 3.08 m)
  with a real through-slot (0.10 × 0.16 × 0.06 m), black backing, steel bar and two steel
  bolts. All are in the upper-arm carries.
- The model is now **908 parts**; rig checks report **12 joints, 907 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`9fd03ed1…e6186bfb`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **936 parts** (907 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the plates.
- The upper arm now has front, outer and rear layers, but the arm silhouette is still simpler
  than the reference. Still a blockout, not 1:1.

## Round 142 — inner forearm plates (v0.158)

- Added a red_dark inner forearm plate on each arm (0.05 × 0.28 × 0.32 m at 0.74 m lateral,
  y −0.02, z 2.30 m) with a real through-slot (0.12 × 0.10 × 0.12 m), black backing and steel
  bar. All are in the forearm carries.
- The model is now **914 parts**; rig checks report **12 joints, 913 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7359d32b…6c739a72`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **942 parts** (913 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The inner forearm now has a plate, though it is largely hidden in the hero view. Still a
  blockout, not 1:1.

## Round 143 — wrist rings (v0.159)

- Added a red_dark torus ring around each wrist (major r 0.145 m, tube r 0.022 m at z 1.96 m);
  both are in the forearm carries.
- The model is now **916 parts**; rig checks report **12 joints, 915 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`1876aa0a…cd91c5ac`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **944 parts** (915 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The wrist has a collar now, but the hand/wrist junction is still simpler than the reference.
  Still a blockout, not 1:1.

## Round 144 — shoulder-base rings (v0.160)

- Added a red_dark torus ring around each upper-arm root (major r 0.19 m, tube r 0.03 m at
  z 3.46 m) with two steel bolts on the front. All are in the upper-arm carries.
- The model is now **922 parts**; rig checks report **12 joints, 921 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ed957536…3a7a262b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **950 parts** (921 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The upper-arm/shoulder junction now has a ring, but the joint is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 145 — armpit guards under the shoulders (v0.161)

- Added a red_dark guard under each shoulder at the armpit (0.16 × 0.20 × 0.18 m at
  x ±0.82, y −0.28, z 3.22 m) with a real through-slot, black backing and steel bar. Static
  with the torso.
- The model is now **928 parts**; rig checks report **12 joints, 927 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`29422799…f398338f`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **956 parts** (927 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The armpit now has a guard, though it is partly hidden by the shoulders in the hero view.
  Still a blockout, not 1:1.

## Round 146 — upper arm front hoses and clamps (v0.162)

- Added a steel hose per upper arm, running from the shoulder ring front down toward the bicep
  plate, with a black clamp. Both are in the upper-arm carries.
- The model is now **932 parts**; rig checks report **12 joints, 931 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`6f02ddcd…b42755ef`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **960 parts** (931 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The upper arm now has a front hose, but the arm silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 147 — upper arm rear hoses and clamps (v0.163)

- Added two short steel hoses per upper arm, from the rear plate down toward the lower cuff,
  each with a black clamp. They stay in the upper-arm carries.
- The model is now **940 parts**; rig checks report **12 joints, 939 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`07b53f1b…8ec09169`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **968 parts** (939 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the hoses.
- The upper arm now has front and rear hoses, but the arm silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 148 — forearm rear hoses and clamps (v0.164)

- Added two short steel hoses per forearm, from the rear plate down toward the lower wrist
  cuff, each with a black clamp. They stay in the forearm carries.
- The model is now **948 parts**; rig checks report **12 joints, 947 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a574e1a1…b7d901f5`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **976 parts** (947 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The forearm now has front, side, rear and inner layers plus hoses, but the arm silhouette
  remains simpler than the reference. Still a blockout, not 1:1.

## Round 149 — raised-arm clearance check and upper arm mid rings (v0.165)

- Rendered a temporary raised-arm pose (upper_arm_r −55°, upper_arm_l +45°) to a temp file.
  The shoulder shells/rings move with the upper-arm joint and the armpit guards stay static;
  no gross intersection was visible. The test pose is not committed.
- Added a red_dark mid ring around each upper arm (major r 0.285 m, tube r 0.025 m at
  x 1.10·side, y −0.02, z 3.24 m). Both are in the upper-arm carries.
- The model is now **950 parts**; rig checks report **12 joints, 949 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a7965cc8…3324e2ea`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **978 parts** (949 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The arm remains simpler than the reference, and the raised pose shows the shoulder shells
  rotating with the arm rather than staying fixed. Still a blockout, not 1:1.

## Round 150 — fixed shoulder socket rings (v0.166)

- Added a static red_dark ring around each shoulder socket (major r 0.22 m, tube r 0.03 m at
  x 0.98·side, z 3.52 m) and a steel bearing ring inside it (major r 0.17 m, tube r 0.015 m).
  Both are static with the torso, so they stay put while the shoulder shell rotates with the
  upper arm. Re-ran the raised-arm test to confirm.
- The model is now **954 parts**; rig checks report **12 joints, 953 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`00ca419f…4cd9cdac`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **982 parts** (953 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The fixed socket rings help the raised-arm gap, but the shoulder shells still rotate with the
  arm; this remains a structural difference from a real shoulder rig. Still a blockout, not 1:1.

## Round 151 — shoulder shells fixed to the torso (v0.167)

- Moved all shoulder shells, pad armor, sockets and pad hardware out of the upper-arm carries;
  they now stay static on the torso. Only the upper-arm loft/plates/cuffs/hoses rotate with the
  shoulder joint. Rig still reports **12 joints, 953 driven parts**; model remains **954 parts**.
- Re-checked the raised-arm pose with the new rig: the shells and socket rings stay fixed while
  the arms rotate inside them, which removes the previous "whole shoulder turns" artifact. The
  rest pose is unchanged (preview/rest SHA `00ca419f…4cd9cdac`); the stride pose SHA is now
  `7cce4fa9…288feb`. Strict eval, rest and stride renders exit 0. `desert.pipe` stays **982
  parts** (953 mech + 29 env) and the 1024 hero plus local comparison were rebuilt; eval and
  render exit 0.
- The shoulder now behaves more like a real socket, though the shells are still primitive and
  the arm can lift out of the shell at extreme angles. Still a blockout, not 1:1.

## Round 152 — fixed under-shoulder rings and liners (v0.168)

- Added a static red_dark ring under each shoulder shell (major r 0.30 m, tube r 0.03 m at
  x 1.08·side, z 3.33 m) and a black inner liner ring inside it (major r 0.27 m, tube
  r 0.015 m at z 3.32 m). Both are static on the torso; the raised-arm test was rerun and they
  stay put under the shells.
- The model is now **958 parts**; rig checks report **12 joints, 957 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`430ca56f…598c1bc6`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **986 parts** (957 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The under-shoulder rings close the lower look a little, but the arm can still expose the
  empty shell at high angles. Still a blockout, not 1:1.

## Round 153 — collar-to-chest hoses (v0.169)

- Added a steel hose per side running from the collar down to the upper pectoral plate, with a
  black clamp at the bend. Both are static with the torso.
- The model is now **962 parts**; rig checks report **12 joints, 961 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`6ed3c327…c0dce71c`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **990 parts** (961 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The collar/chest junction now has visible hoses, but the torso shape is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 154 — lower pec trim plates (v0.170)

- Added a red_dark trim plate under each pectoral plate (0.40 × 0.03 × 0.04 m at
  x ±0.40, y −0.565, z 3.12 m, rotated 8°) with two steel bolts. Static with the torso.
- The model is now **968 parts**; rig checks report **12 joints, 967 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`97d07f23…f45c54fa`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **996 parts** (967 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The pecs now have a lower edge trim, but the chest still lacks the reference's sculpted
  armor. Still a blockout, not 1:1.

## Round 155 — inner upper arm plates (v0.171)

- Added a red_dark inner upper arm plate per arm (0.05 × 0.26 × 0.30 m at x 0.82·side,
  y −0.02, z 3.07 m) with a real through-slot (0.12 × 0.10 × 0.12 m), black backing and steel
  bar. All are in the upper-arm carries.
- The model is now **974 parts**; rig checks report **12 joints, 973 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`6fa1f778…311b2043`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1002 parts** (973 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The inner upper arm now has a plate, but it is mostly hidden in the hero view. Still a
  blockout, not 1:1.

## Round 156 — outer core ring bolts (v0.172)

- Added eight steel bolts around the outer chest-core ring at radius 0.31 m, 45° apart. Static
  with the torso; the core now has a second ring of fasteners outside the existing six.
- The model is now **982 parts**; rig checks report **12 joints, 981 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`8e587e84…ff28530b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1010 parts** (981 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The core housing has more visible fasteners, but the chest still lacks deep sculpted layering.
  Still a blockout, not 1:1.

## Round 157 — shin panel seams (v0.173)

- Added a horizontal frame seam across each main shin plate at z 0.88 m with two steel rivets
  at its ends. All are in the shin carries.
- The model is now **988 parts**; rig checks report **12 joints, 987 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`3fb39ce5…f9893d15`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1016 parts** (987 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shin now reads as multiple plates rather than one shell, but the leg proportions are still
  different from the reference. Still a blockout, not 1:1.

## Round 158 — thigh panel seams (v0.174)

- Added a horizontal frame seam across each main thigh plate at z 1.52 m with two steel rivets
  at its ends. All are in the thigh carries. (The first edit added the carries names before the
  parts; the generator caught the missing names and the definitions were added before checks.)
- The model is now **994 parts**; rig checks report **12 joints, 993 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`dac8c394…9ba3b2d4`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1022 parts** (993 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The thigh now reads as multiple plates, but the leg proportions remain different from the
  reference. Still a blockout, not 1:1.

## Round 159 — forearm panel seams (v0.175)

- Added a horizontal frame seam across each forearm plate above the slots at z 2.50 m with two
  steel rivets at its ends. All are in the forearm carries.
- The model is now **1000 parts**; rig checks report **12 joints, 999 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`6ce25f35…8d7555d9`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1028 parts** (999 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The forearm now reads as separate plates, but arm proportions are still different from the
  reference. Still a blockout, not 1:1.

## Round 160 — upper arm panel seams (v0.176)

- Added a horizontal frame seam across each bicep plate above the vertical slots at z 3.16 m
  with two steel rivets at its ends. All are in the upper-arm carries.
- The model is now **1006 parts**; rig checks report **12 joints, 1005 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`2d93f136…abb37137`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1034 parts** (1005 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The upper arm now reads as separate plates, but arm proportions are still different from the
  reference. Still a blockout, not 1:1.

## Round 161 — thigh side seams (v0.177)

- Added a vertical frame seam on the outer side of each main thigh plate at z 1.64 m with one
  steel rivet at its lower end. All are in the thigh carries.
- The model is now **1010 parts**; rig checks report **12 joints, 1009 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`081fea74…716cee75`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1038 parts** (1009 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The thighs now have a cross seam and an outer seam, but leg proportions remain different from
  the reference. Still a blockout, not 1:1.

## Round 162 — shin side seams (v0.178)

- Added a vertical frame seam on the outer side of each main shin plate at z 0.84 m with one
  steel rivet at its lower end. All are in the shin carries.
- The model is now **1014 parts**; rig checks report **12 joints, 1013 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7872960d…7104860a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1042 parts** (1013 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shins now have a cross seam and an outer seam, but leg proportions remain different from
  the reference. Still a blockout, not 1:1.

## Round 163 — backpack rear braces (v0.179)

- Added a red_dark vertical brace along each rear edge of the backpack (0.05 × 0.04 × 0.40 m
  at x ±0.36, y 0.72, z 3.34 m) with a steel bolt at the upper end. Static with the torso.
- The model is now **1018 parts**; rig checks report **12 joints, 1017 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`c7485067…e5fe1f76`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1046 parts** (1017 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the braces.
- The backpack now has an edge frame, but the back silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 164 — backpack rear top rail (v0.180)

- Added a horizontal frame rail between the two backpack rear braces at z 3.55 m, with two steel
  bolts near its ends. Static with the torso.
- The model is now **1021 parts**; rig checks report **12 joints, 1020 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`f46d3682…99629ffb`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1049 parts** (1020 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the rail.
- The backpack rear now reads as a framed panel, but the back silhouette remains simpler than
  the reference. Still a blockout, not 1:1.

## Round 165 — backpack rear spine (v0.181)

- Added a black vertical spine on the backpack rear between the top rail and the central vent
  (0.06 × 0.03 × 0.24 m at y 0.73, z 3.43 m), with two steel bolts. Static with the torso.
- The model is now **1024 parts**; rig checks report **12 joints, 1023 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`1f9dc6e3…7a6db947`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1052 parts** (1023 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the spine.
- The backpack rear now has an H-frame, but the back silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 166 — lowback seams (v0.182)

- Added a vertical frame seam on each side of the lowback plate at x ±0.22 m and z 2.92 m, with
  a steel bolt at the lower end. Static with the torso.
- The model is now **1028 parts**; rig checks report **12 joints, 1027 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ee7f3628…e136065d`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1056 parts** (1027 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the seams.
- The lowback vent now has a frame, but the torso silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 167 — rear head plate (v0.183)

- Added a red_dark head rear plate at y 0.20, z 4.14 m with a real through-slot, black backing,
  steel bar and two steel bolts. All are in the head carries.
- The model is now **1033 parts**; rig checks report **12 joints, 1032 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`fc185064…e748d4f4`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1061 parts** (1032 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the head plate.
- The back of the head now has a vent plate, but the head silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 168 — rear head hoses (v0.184)

- Added two short steel hoses from under the rear head plate down toward the rear neck, each
  with a black clamp. All are in the head carries.
- The model is now **1037 parts**; rig checks report **12 joints, 1036 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`4edec371…1ca1d700`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1065 parts** (1036 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the hoses.
- The rear head now has a vent plate and hoses, but the head silhouette is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 169 — backpack top sensor pod (v0.185)

- Added a red_dark sensor pod between the two backpack top stacks (0.16 × 0.18 × 0.10 m at
  y 0.58, z 3.72 m), a black end cap and a steel lens. Static with the torso.
- The model is now **1040 parts**; rig checks report **12 joints, 1039 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`fe2f6b5f…c4152776`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1068 parts** (1039 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the pod.
- The backpack top now has a central sensor as well as the two stacks, but the back silhouette
  remains simpler than the reference. Still a blockout, not 1:1.

## Round 170 — backpack pod hoses (v0.186)

- Added two short steel hoses linking the backpack top sensor pod to the two top stacks. Static
  with the torso.
- The model is now **1042 parts**; rig checks report **12 joints, 1041 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`b7e31dfd…866ebc9b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1070 parts** (1041 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the hoses.
- The backpack top now has a connected sensor pod, but the back silhouette remains simpler than
  the reference. Still a blockout, not 1:1.

## Round 171 — rear lower shoulder guards (v0.187)

- Added a red_dark guard under the rear of each shoulder shell (0.26 × 0.06 × 0.14 m at
  x 1.15·side, y 0.32, z 3.34 m) with a real through-slot, black backing, steel bar and two
  steel bolts. Static with the torso (the shoulder shells are static).
- The model is now **1052 parts**; rig checks report **12 joints, 1051 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`4056302a…20766e8d`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1080 parts** (1051 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the guards.
- The back of the shoulders now has a lower guard, but the overall silhouette remains simpler
  than the reference. Still a blockout, not 1:1.

## Round 172 — rear shoulder hoses (v0.188)

- Added two short steel hoses per shoulder from the rear lower guard up toward the rear vent,
  each with a black clamp. Static with the torso.
- The model is now **1060 parts**; rig checks report **12 joints, 1059 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`75985dcd…88a34ab6`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1088 parts** (1059 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the hoses.
- The rear shoulders now have guard, vent and hose layers, but the overall silhouette remains
  simpler than the reference. Still a blockout, not 1:1.

## Round 173 — gun barrel and muzzle rings (v0.189)

- Added two more steel bands on the gun barrel and a steel ring around the muzzle. All three are
  in `GUN_PARTS`, so they move with the gun hand.
- The model is now **1063 parts**; rig checks report **12 joints, 1062 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`6fa6c1a8…d6ffb60c`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1091 parts** (1062 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The gun barrel now has more bands, but the gun silhouette is still simpler than the reference.
  Still a blockout, not 1:1.

## Round 174 — gun ejection port and charging handle (v0.190)

- Added a black ejection port on the gun receiver, a steel charging handle and a red_dark knob
  on its outer side. All three are in `GUN_PARTS` and move with the gun hand.
- The model is now **1066 parts**; rig checks report **12 joints, 1065 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7c516db4…efcdac46`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1094 parts** (1065 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The gun now has more side hardware, but the gun silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 175 — gun stock butt plate (v0.191)

- Added a red_dark butt plate at the rear of the gun stock (0.15 × 0.04 × 0.26 m) with two
  steel bolts. All are in `GUN_PARTS` and move with the gun hand.
- The model is now **1069 parts**; rig checks report **12 joints, 1068 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`e8486c78…c32756ac`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1097 parts** (1068 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The gun stock now has a proper butt plate, but the gun silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 176 — magazine ribs (v0.192)

- Added three steel grip ribs on the outer face of the gun magazine (0.015 × 0.18 × 0.02 m,
  rotated with the magazine). All are in `GUN_PARTS` and move with the gun hand.
- The model is now **1072 parts**; rig checks report **12 joints, 1071 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`cf36b33d…be067ad3`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1100 parts** (1071 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The magazine has ribs now, but it is mostly hidden in the hero view. Still a blockout, not
  1:1.

## Round 177 — scope turrets and lens rim (v0.193)

- Added top and side steel adjustment turrets on the gun scope and a steel rim around the scope
  lens. All are in `GUN_PARTS` and move with the gun hand.
- The model is now **1075 parts**; rig checks report **12 joints, 1074 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`3e98d0eb…dc8687b0`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1103 parts** (1074 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The scope now has turrets, but it is small and not very visible in the hero view. Still a
  blockout, not 1:1.

## Round 178 — gun foregrip (v0.194)

- Added a black foregrip under the gun barrel shroud, with a frame mount and a steel end cap.
  All are in `GUN_PARTS` and move with the gun hand.
- The model is now **1078 parts**; rig checks report **12 joints, 1077 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`d1d49b56…118e8f98`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1106 parts** (1077 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The gun has a foregrip now, but it is partly hidden in the hero view. Still a blockout, not
  1:1.

## Round 179 — knuckle plate bolts (v0.195)

- Added two more steel bolts on each hand's knuckle plate. All are in the forearm carries.
- The model is now **1082 parts**; rig checks report **12 joints, 1081 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`acf8f875…4623948a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1110 parts** (1081 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The hands have more fasteners, but the overall hand silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 180 — inner wrist hinge bolts (v0.196)

- Added a steel bolt on the inner wrist hinge of each arm, completing the pair with the existing
  outer hinge bolt. Both are in the forearm carries.
- The model is now **1084 parts**; rig checks report **12 joints, 1083 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`fdbf596b…af8c567b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1112 parts** (1083 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Both wrist hinges now have matching bolts, but the wrist assembly remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 181 — elbow guard bolts (v0.197)

- Added two steel bolts on the outer face of each elbow guard. All are in the forearm carries.
- The model is now **1088 parts**; rig checks report **12 joints, 1087 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a3e0b578…09e909df`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1116 parts** (1087 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The elbow guard now has fasteners, but the elbow silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 182 — knee guard bolts (v0.198)

- Added two steel bolts on the front of each knee guard, one on each side of the vent slot. All
  are in the shin carries.
- The model is now **1092 parts**; rig checks report **12 joints, 1091 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`29dcc965…44cbca7a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1120 parts** (1091 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The knee guard now has fasteners, but the leg silhouette is still simpler than the reference.
  Still a blockout, not 1:1.

## Round 183 — ankle guard bolts (v0.199)

- Added two steel bolts on the front of each ankle guard, one on each side of the window. All
  are in the ankle carries. (The carries names were added before the definitions; the generator
  caught the missing parts and the definitions were added before checks.)
- The model is now **1096 parts**; rig checks report **12 joints, 1095 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`17675037…16e7dfbf`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1124 parts** (1095 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The ankle guard now has fasteners, but the foot silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 184 — heel plate bolts (v0.200)

- Added two steel bolts on each heel plate. All are in the ankle carries.
- The model is now **1100 parts**; rig checks report **12 joints, 1099 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`1f5cd2e5…5eb05e18`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1128 parts** (1099 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the heel bolts.
- The heel plate now has fasteners, but the foot silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 185 — toe ridge bolts (v0.201)

- Added two steel bolts on each toe ridge. All are in the ankle carries.
- The model is now **1104 parts**; rig checks report **12 joints, 1103 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`eb6dadf5…cc9d34cd`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1132 parts** (1103 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The toe ridge now has fasteners, but the foot silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 186 — codpiece top bolts (v0.202)

- Added two steel bolts on the codpiece top plate. Static with the torso.
- The model is now **1106 parts**; rig checks report **12 joints, 1105 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a4760610…2b5113f7`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1134 parts** (1105 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The codpiece now has four visible fasteners, but the pelvis silhouette is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 187 — hip skirt top caps (v0.203)

- Added a red_dark cap on top of each hip skirt (0.16 × 0.30 × 0.04 m at x 0.66·side,
  z 2.415 m) with two steel bars on top. All are in the thigh carries.
- The model is now **1112 parts**; rig checks report **12 joints, 1111 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`bb8262e5…9718be43`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1140 parts** (1111 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The hip skirts now have a top cap, but the pelvis silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 188 — hip skirt rear bolts (v0.204)

- Added two steel bolts on each rear hip skirt plate. All are in the thigh carries.
- The model is now **1116 parts**; rig checks report **12 joints, 1115 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`97a38d9c…0491e977`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1144 parts** (1115 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the bolts.
- The rear hip skirts now have fasteners, but the pelvis silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 189 — rear waist manifold bolts (v0.205)

- Added two steel bolts on the rear waist manifold. Static with the torso.
- The model is now **1118 parts**; rig checks report **12 joints, 1117 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`b64d902f…57252352`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1146 parts** (1117 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The rear waist manifold now has fasteners, but it is partly hidden by the backpack/rear plates
  in the back view. Still a blockout, not 1:1.

## Round 190 — backpack side panel bolts (v0.206)

- Added two steel bolts on each backpack side grille panel. Static with the torso.
- The model is now **1122 parts**; rig checks report **12 joints, 1121 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ab0d4f49…3bfe0f45`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1150 parts** (1121 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The backpack side panels now have fasteners, but they are side-facing and only partly visible
  in the back view. Still a blockout, not 1:1.

## Round 191 — collar seams (v0.207)

- Added a vertical frame seam on each side of the collar front plate and a steel bolt at its
  lower end. Static with the torso.
- The model is now **1126 parts**; rig checks report **12 joints, 1125 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`8771baa5…3d708c07`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1154 parts** (1125 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The collar now reads as a paneled part, but the torso silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 192 — chest side upper trim bolts (v0.208)

- Added two steel bolts on each chest side upper trim, framing the side vent. Static with the
  torso.
- The model is now **1130 parts**; rig checks report **12 joints, 1129 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`e8107a43…6483c9f9`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1158 parts** (1129 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The chest side vent now has upper fasteners, but the torso silhouette remains simpler than
  the reference. Still a blockout, not 1:1.

## Round 193 — chest side lower trim bolts (v0.209)

- Added two steel bolts on each chest side lower trim, completing the pair with the upper trim
  bolts. Static with the torso.
- The model is now **1134 parts**; rig checks report **12 joints, 1133 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`603523c6…7eee27d5`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1162 parts** (1133 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Both chest side trims now have matching fasteners, but the torso silhouette remains simpler
  than the reference. Still a blockout, not 1:1.

## Round 194 — inner knee and ankle hinge bolts (v0.210)

- Added a steel bolt on the inner knee hinge and on the inner ankle hinge of each leg, pairing
  with the existing outer hinge bolts. They are in the shin and ankle carries respectively.
- The model is now **1138 parts**; rig checks report **12 joints, 1137 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ba045698…47e72ea5`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1166 parts** (1137 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The knee and ankle hinges now have matching inner bolts, but the leg silhouette remains
  simpler than the reference. Still a blockout, not 1:1.

## Round 195 — inner elbow bolts (v0.211)

- Added a steel bolt on the inner side of each elbow joint, pairing with the outer elbow guard
  bolts and the wrist hinge bolts. Both are in the forearm carries.
- The model is now **1140 parts**; rig checks report **12 joints, 1139 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`d57af62a…afaca166`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1168 parts** (1139 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The elbow now has inner and outer fasteners, but the arm silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 196 — lower chest bolts (v0.212)

- Added two steel bolts on the central lower chest plate. Static with the torso.
- The model is now **1142 parts**; rig checks report **12 joints, 1141 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`531bd2f4…bdcdc32c`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1170 parts** (1141 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The lower chest now has fasteners, but the chest remains simpler than the reference's
  sculpted armor. Still a blockout, not 1:1.

## Round 197 — inner upper chest layer bolts (v0.213)

- Added a second bolt on the inner end of each tilted upper chest layer plate, pairing with the
  outer bolt. Static with the torso.
- The model is now **1144 parts**; rig checks report **12 joints, 1143 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`eaaf264b…addceb9a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1172 parts** (1143 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Both ends of the upper chest layer now have fasteners, but the chest remains simpler than the
  reference's sculpted armor. Still a blockout, not 1:1.

## Round 198 — forehead bolts (v0.214)

- Added two steel bolts on the forehead plate, one on each side of its central seam. Both are
  in the head carries.
- The model is now **1146 parts**; rig checks report **12 joints, 1145 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a218e219…5dd2eec8`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1174 parts** (1145 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The forehead now has fasteners, but the head silhouette is still simpler than the reference.
  Still a blockout, not 1:1.

## Round 199 — brow wing bolts (v0.215)

- Added a small steel bolt on each brow wing. Both are in the head carries.
- The model is now **1148 parts**; rig checks report **12 joints, 1147 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`cf276118…88919c1b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1176 parts** (1147 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The brow wings now have fasteners, but the head silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 200 — chin bolts (v0.216)

- Added two small steel bolts on the chin plate. Both are in the head carries.
- The model is now **1150 parts**; rig checks report **12 joints, 1149 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`f5e7bf91…58867375`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1178 parts** (1149 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Round 200 milestone: 1,150 parts, 29 hoses, 230+ bolts and dozens of layered plates. The model
  remains a blockout relative to the reference, especially in overall silhouette and head/chest
  sculpture; still not 1:1.

## Round 201 — cheek armor bolts (v0.217)

- Added two small steel bolts on each cheek armor plate, above and below the vent. All are in
  the head carries.
- The model is now **1154 parts**; rig checks report **12 joints, 1153 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a816b327…3ccba2bb`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1182 parts** (1153 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The cheeks now have fasteners, but the head silhouette is still simpler than the reference.
  Still a blockout, not 1:1.

## Round 202 — neck ring bolts (v0.218)

- Added two steel bolts on the sides of the neck ring. Static with the torso/neck assembly.
- The model is now **1156 parts**; rig checks report **12 joints, 1155 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`6e38efdc…7b6fa326`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1184 parts** (1155 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The neck ring now has side fasteners, but they are largely hidden by the head/collar. Still a
  blockout, not 1:1.

## Round 203 — shoulder top crests (v0.219)

- Added a curved red_dark ridge across the top of each shoulder shell, following the crown
  from front to back. Static with the torso.
- The model is now **1158 parts**; rig checks report **12 joints, 1157 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`5e785946…53f54852`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1186 parts** (1157 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder tops now have a ridge, though it is subtle from the hero angle; the overall
  silhouette remains simpler than the reference. Still a blockout, not 1:1.

## Round 204 — shoulder crest end caps (v0.220)

- Added a steel end cap at the front and rear end of each shoulder top crest. Static with the
  torso.
- The model is now **1162 parts**; rig checks report **12 joints, 1161 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`b7c4138a…c4fa4286`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1190 parts** (1161 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The crest now has finished ends, though it is still subtle from the hero angle. Still a
  blockout, not 1:1.

## Round 205 — shoulder crest bolts (v0.221)

- Added three steel bolts along each shoulder top crest, front to back. Static with the torso.
- The model is now **1168 parts**; rig checks report **12 joints, 1167 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ea689de2…8af14e75`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1196 parts** (1167 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The crest now has fasteners, though they sit on top and are mostly hidden from the hero angle.
  Still a blockout, not 1:1.

## Round 207 — shoulder outer lower trim (v0.222)

- Added a red_dark trim along the lower outer edge of each shoulder shell (0.04 × 0.28 ×
  0.05 m at x 1.42·side, z 3.30 m) with two steel bolts. Static with the torso.
- The model is now **1174 parts**; rig checks report **12 joints, 1173 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`9f928a82…03a71f4b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1202 parts** (1173 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The outer shoulder now has a lower trim, but the overall silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 208 — gun shroud vents (v0.223)

- Added a black vent backing plate and three steel grille bars on the front of the gun barrel
  shroud. All are in `GUN_PARTS` and move with the gun hand.
- The model is now **1178 parts**; rig checks report **12 joints, 1177 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`c30fd8a7…bfe37758`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1206 parts** (1177 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The barrel shroud now has grille detail, but it is partly hidden in the hero view. Still a
  blockout, not 1:1.

## Round 209 — gun rail teeth (v0.224)

- Added four steel teeth on top of the gun top rail to break it into rail segments. All are in
  `GUN_PARTS` and move with the gun hand.
- The model is now **1182 parts**; rig checks report **12 joints, 1181 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ac66bde3…8c7ee85b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1210 parts** (1181 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The rail now has teeth, but the gun and overall model remain simpler than the reference. Still
  a blockout, not 1:1.

## Round 210 — gun iron sights (v0.225)

- Added a rear sight and a front sight on the gun top rail as backup to the optical scope. Both
  are in `GUN_PARTS` and move with the gun hand.
- The model is now **1184 parts**; rig checks report **12 joints, 1183 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a6c58c82…f48242c9`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1212 parts** (1183 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The gun now has backup iron sights, but they are largely hidden in the hero view. Still a
  blockout, not 1:1.

## Round 211 — calf rear bolts (v0.226)

- Added two steel bolts on each rear calf plate. All are in the shin carries.
- The model is now **1188 parts**; rig checks report **12 joints, 1187 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a8b35494…ea2d8baf`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1216 parts** (1187 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the bolts.
- The calf rear plate now has fasteners, but the leg silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 212 — lower shin bolts (v0.227)

- Added two steel bolts on each lower shin front plate, above the ankle. All are in the shin
  carries.
- The model is now **1192 parts**; rig checks report **12 joints, 1191 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`41f00cc6…ce7553f4`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1220 parts** (1191 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The lower shin now has fasteners, but the leg silhouette is still simpler than the reference.
  Still a blockout, not 1:1.

## Round 213 — thigh layer bolts (v0.228)

- Added two steel bolts on each upper thigh layer plate. All are in the thigh carries.
- The model is now **1196 parts**; rig checks report **12 joints, 1195 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7e48717f…9e6d66b9`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1224 parts** (1195 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The thigh layer now has fasteners, but the leg silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 214 — waist side bolts (v0.229)

- Added two steel bolts on the outer face of each waist side plate, above the slots. Static with
  the torso.
- The model is now **1200 parts**; rig checks report **12 joints, 1199 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7d180e54…fc290f37`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1228 parts** (1199 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The waist side plates now have fasteners, but they are mostly hidden by the arms in the hero
  view. Still a blockout, not 1:1.

## Round 215 — side chest-to-waist hoses (v0.230)

- Added a steel hose per side running from the lower chest side toward the top of the waist side
  plate, with a black clamp at the bend. Static with the torso.
- The model is now **1204 parts**; rig checks report **12 joints, 1203 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`31358ad5…d8e88bf0`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1232 parts** (1203 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The side torso now has a hose connection, but it is partly hidden by the arms in the hero
  view. Still a blockout, not 1:1.

## Round 216 — rear collar plate (v0.231)

- Added a red_dark plate behind the neck at the rear of the collar (0.46 × 0.10 × 0.10 m at
  y 0.20, z 3.82 m) with two steel bolts. Static with the torso.
- The model is now **1207 parts**; rig checks report **12 joints, 1206 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`329d200d…87c67205`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1235 parts** (1206 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The collar now closes at the back, but the plate is mostly hidden by the head and backpack.
  Still a blockout, not 1:1.

## Round 217 — upper temple plates (v0.232)

- Added a red_dark side plate above each temple (0.04 × 0.14 × 0.08 m at x 0.23·side, z 4.25 m),
  adding angularity to the head silhouette. Both are in the head carries.
- The model is now **1209 parts**; rig checks report **12 joints, 1208 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`ce108e2d…1fad5cce`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1237 parts** (1208 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The head now has upper side armor, but its overall shape is still simpler than the reference.
  Still a blockout, not 1:1.

## Round 218 — temple upper bolts (v0.233)

- Added a small steel bolt on the outer face of each upper temple plate. Both are in the head
  carries.
- The model is now **1211 parts**; rig checks report **12 joints, 1210 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`1acdc21a…50038731`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1239 parts** (1210 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The upper temples now have fasteners, but the head silhouette is still simpler than the
  reference. Still a blockout, not 1:1.

## Round 219 — crest ridge bolts (v0.234)

- Added three small steel bolts along the top central crest ridge. All are in the head carries.
- The model is now **1214 parts**; rig checks report **12 joints, 1213 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`8dacff49…0afc63d6`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1242 parts** (1213 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The crest ridge now has fasteners, but they sit on top and are mostly hidden from the hero
  view. Still a blockout, not 1:1.

## Round 220 — back shoulder mount bolts (v0.235)

- Added a steel bolt on each rear shoulder mount block. Static with the torso.
- The model is now **1216 parts**; rig checks report **12 joints, 1215 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`781b095c…c4f84878`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1244 parts** (1215 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the bolts.
- The rear shoulder mounts now have fasteners, but the back silhouette is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 221 — rear shoulder mount bolt fix (v0.236)

- Corrected the rear shoulder mount bolt added in Round 220: it overlapped the existing
  `back_shoulder_bolt` at the same location. Moved it to the upper mount position (z 3.61 m)
  and added a lower bolt at z 3.49 m, so the mount now has center, upper and lower bolts.
- The model is now **1218 parts**; rig checks report **12 joints, 1217 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`adfebed1…50015b41`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1246 parts** (1217 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The rear shoulder mount is now properly populated; the back silhouette remains simpler than
  the reference. Still a blockout, not 1:1.

## Round 222 — backpack top rear rail (v0.237)

- Added a horizontal steel rail at the rear edge of the backpack top (0.56 × 0.03 × 0.025 m at
  y 0.68, z 3.78 m) with two steel bolts. Static with the torso.
- The model is now **1221 parts**; rig checks report **12 joints, 1220 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`4dbb7446…53dec6fd`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1249 parts** (1220 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the rail.
- The backpack top now has a rail, but the back silhouette remains simpler than the reference.
  Still a blockout, not 1:1.

## Round 223 — backpack top rail caps (v0.238)

- Added a steel end cap at each end of the backpack top rear rail. Static with the torso.
- The model is now **1223 parts**; rig checks report **12 joints, 1222 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`4ba41dd5…7b6dd2e8`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1251 parts** (1222 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  confirmed the caps.
- The backpack rail now has finished ends, but the back silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 224 — backpack top rail brackets (v0.239)

- Added two frame brackets under the backpack top rear rail at x ±0.18 m, tying the rail into
  the backpack top. Static with the torso.
- The model is now **1225 parts**; rig checks report **12 joints, 1224 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`3048656c…c6fb9ee6`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1253 parts** (1224 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The rail now has supports, but the back silhouette remains simpler than the reference. Still
  a blockout, not 1:1.

## Round 225 — lower waist side bolts (v0.240)

- Added two steel bolts on the lower half of each waist side plate, below the slots. Static with
  the torso.
- The model is now **1229 parts**; rig checks report **12 joints, 1228 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`d2c9c603…37e12e2d`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1257 parts** (1228 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Both halves of the waist side plates now have fasteners, but they are mostly hidden by the
  arms in the hero view. Still a blockout, not 1:1.

## Round 226 — hip skirt seams (v0.241)

- Added a vertical frame seam on each hip skirt outer plate (0.012 × 0.02 × 0.26 m at x
  0.805·side, z 2.17 m) with two small steel bolts. All are in the thigh carries.
- The model is now **1235 parts**; rig checks report **12 joints, 1234 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`f6561569…4d6f6b1e`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1263 parts** (1234 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The hip skirts now have seams and bolts, but they are mostly hidden by the arms in the hero
  view. Still a blockout, not 1:1.

## Round 227 — thigh layer seams (v0.242)

- Added a vertical frame seam down the center of each upper thigh layer plate (0.012 × 0.02 ×
  0.18 m at z 1.80 m), between the two bolts. Both are in the thigh carries.
- The model is now **1237 parts**; rig checks report **12 joints, 1236 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`14f9f156…5c4128ce`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1265 parts** (1236 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The thigh layer now has a center seam, but the overall leg silhouette is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 228 — lower shin seams (v0.243)

- Added a vertical frame seam down the center of each lower shin front plate (0.012 × 0.02 ×
  0.12 m at z 0.60 m), between the two bolts. Both are in the shin carries.
- The model is now **1239 parts**; rig checks report **12 joints, 1238 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`dabef066…dd1750f0`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1267 parts** (1238 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The lower shin now has a center seam, but the overall leg silhouette is still simpler than
  the reference. Still a blockout, not 1:1.

## Round 229 — thigh rear lower bolts (v0.244)

- Added two steel bolts on the lower half of each rear thigh plate, below the two upper bolts.
  All are in the thigh carries.
- The model is now **1243 parts**; rig checks report **12 joints, 1242 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`8250a9ea…1f9d5f07`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1271 parts** (1242 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- Both halves of the rear thigh plate now have fasteners, but the leg silhouette remains
  simpler than the reference. Still a blockout, not 1:1.

## Round 230 — calf rear lower bolts (v0.245)

- Added two steel bolts on the lower half of each rear calf plate, below the two upper bolts.
  All are in the shin carries.
- The model is now **1247 parts**; rig checks report **12 joints, 1246 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`95acc614…a04f3313`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1275 parts** (1246 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- Both halves of the rear calf plate now have fasteners, but the leg silhouette remains simpler
  than the reference. Still a blockout, not 1:1.

## Round 231 — lower shin side bolts (v0.246)

- Added two steel bolts on each lower shin outer side plate. All are in the shin carries.
- The model is now **1251 parts**; rig checks report **12 joints, 1250 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`6337db14…e8d03847`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1279 parts** (1250 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The lower shin sides now have fasteners, but the leg silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 232 — hip skirt cap bolts (v0.247)

- Added a steel bolt at the center of each hip skirt top cap. Both are in the thigh carries.
- The model is now **1253 parts**; rig checks report **12 joints, 1252 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`e7a20e66…81582fff`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1281 parts** (1252 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The hip skirt cap now has a central fastener, but it is mostly hidden by the arms in the hero
  view. Still a blockout, not 1:1.

## Round 233 — upper collar seam bolts (v0.248)

- Added a small steel bolt at the top of each collar seam, pairing with the existing lower bolt.
  Static with the torso.
- The model is now **1255 parts**; rig checks report **12 joints, 1254 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`87484851…d679cea5`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1283 parts** (1254 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The collar seams now have upper and lower fasteners, but they are partly hidden by the head
  and chest in the hero view. Still a blockout, not 1:1.

## Round 234 — collar side bolts (v0.249)

- Added a steel bolt on the outer face of each collar side plate. Static with the torso.
- The model is now **1257 parts**; rig checks report **12 joints, 1256 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`e41e8a4e…b1ac4bda`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1285 parts** (1256 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The collar sides now have fasteners, but they are partly hidden by the head and pauldrons in
  the hero view. Still a blockout, not 1:1.

## Round 235 — collar front trim bolts (v0.250)

- Added two small steel bolts on the collar front trim bar at x ±0.10 m. Static with the torso.
- The model is now **1259 parts**; rig checks report **12 joints, 1258 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`442107da…57a9db55`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1287 parts** (1258 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The collar front trim now has fasteners, but they are partly hidden by the head and chest in
  the hero view. Still a blockout, not 1:1.

## Round 236 — backpack stack bolts (v0.251)

- Added a steel bolt on the rear lower side of each backpack top sensor stack. Static with the
  torso. The generator initially failed on a mis-indented line after the insert; fixed and
  re-ran all checks.
- The model is now **1261 parts**; rig checks report **12 joints, 1260 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`0afd95f7…ea58dac6`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1289 parts** (1260 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The top stacks now have fasteners, but they are small in the hero view. Still a blockout, not
  1:1.

## Round 237 — codpiece lower bolts (v0.252)

- Added a steel bolt on the lower half of each codpiece side plate, below the existing upper
  bolts. Static with the torso.
- The model is now **1263 parts**; rig checks report **12 joints, 1262 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`c36a8570…2481edd5`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1291 parts** (1262 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Both halves of the codpiece side plates now have fasteners, but the pelvis region remains
  simpler than the reference. Still a blockout, not 1:1.

## Round 238 — codpiece lower cap bolts (v0.253)

- Added two small steel bolts at the ends of the codpiece lower steel cap. Static with the torso.
- The model is now **1265 parts**; rig checks report **12 joints, 1264 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`a7966730…ac214a1b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1293 parts** (1264 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The codpiece lower cap now has fasteners, but the pelvis region remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 239 — codpiece ridge bolts (v0.254)

- Added two small steel bolts along the central codpiece ridge at z 2.14 and 2.26 m. Static
  with the torso.
- The model is now **1267 parts**; rig checks report **12 joints, 1266 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`d148e942…3e81fc45`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1295 parts** (1266 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The codpiece ridge now has fasteners, but the pelvis region remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 240 — backpack pod side bolts (v0.255)

- Added a small steel bolt on each side of the backpack top sensor pod. Static with the torso.
- The model is now **1269 parts**; rig checks report **12 joints, 1268 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`7e47e578…3b828ba4`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1297 parts** (1268 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The sensor pod now has side fasteners, but the back silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 241 — backpack pod hose clamps (v0.256)

- Added a black clamp at the midpoint of each backpack top sensor pod hose. Static with the
  torso.
- The model is now **1271 parts**; rig checks report **12 joints, 1270 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`4c46a1d8…182784d8`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1299 parts** (1270 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The pod hoses now have clamps, but they are small in the hero view. Still a blockout, not 1:1.

## Round 242 — backpack lens ring (v0.257)

- Added a steel retaining ring around the backpack top sensor lens. Static with the torso.
- The model is now **1272 parts**; rig checks report **12 joints, 1271 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`8d7c36a7…4544474c`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1300 parts** (1271 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The sensor lens now has a retaining ring, but the back silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 243 — exhaust cap bolts (v0.258)

- Added two small steel bolts on each backpack exhaust cap. Static with the torso.
- The model is now **1276 parts**; rig checks report **12 joints, 1275 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`c8c58fe2…c5160af2`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1304 parts** (1275 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The exhaust caps now have fasteners, but they are small in the hero view. Still a blockout,
  not 1:1.

## Round 244 — exhaust vent cores (v0.259)

- Added a dark circular vent core on top of each backpack exhaust cap, giving the cap a center
  opening. Static with the torso.
- The model is now **1278 parts**; rig checks report **12 joints, 1277 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`0c14920b…e244cfb2`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1306 parts** (1277 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The exhaust caps now read as openings, but the back silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 245 — exhaust vent rings (v0.260)

- Added a steel ring around each backpack exhaust vent core, stepping the opening with a metallic
  lip. Static with the torso.
- The model is now **1280 parts**; rig checks report **12 joints, 1279 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`de51f81b…ff10d758`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1308 parts** (1279 mech + 29 env) and
  the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render was
  checked.
- The exhaust openings now have a stepped metal lip, but the back silhouette remains simpler
  than the reference. Still a blockout, not 1:1.

## Round 246 — backpack top hose clamps (v0.261)

- Added a black clamp at the midpoint of each backpack top main hose. Static with the torso.
- The model is now **1282 parts**; rig checks report **12 joints, 1281 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`192d92ac…7d6c650b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1310 parts** (1281 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The top main hoses now have clamps, but they are small in the hero view. Still a blockout, not
  1:1.

## Round 247 — backpack hose clamp bolts (v0.262)

- Added a small steel bolt on each backpack top main hose clamp. Static with the torso.
- The model is now **1284 parts**; rig checks report **12 joints, 1283 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`e4aadc57…213529fd`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1312 parts** (1283 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The hose clamps now have fasteners, but they are small in the hero view. Still a blockout,
  not 1:1.

## Round 248 — pod hose clamp bolts (v0.263)

- Added a small steel bolt on each backpack top sensor pod hose clamp. Static with the torso.
- The model is now **1286 parts**; rig checks report **12 joints, 1285 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`91c298bb…b40c90e7`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1314 parts** (1285 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A rear render
  was checked.
- The pod hose clamps now have fasteners, but they are small in the hero view. Still a
  blockout, not 1:1.

## Round 249 — knee hinge rings (v0.264)

- Added a steel ring around the outer and inner knee hinge faces, suggesting a bearing seat.
  All four are in the shin carries. A carry registration edit initially missed; fixed and
  re-ran the checks.
- The model is now **1290 parts**; rig checks report **12 joints, 1289 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`153c7857…d3a1413e`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1318 parts** (1289 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The knee hinges now have bearing rings, but the leg silhouette remains simpler than the
  reference. Still a blockout, not 1:1.

## Round 250 — ankle hinge rings (v0.265)

- Added a steel ring around the outer and inner ankle hinge faces, matching the knee treatment.
  All four are in the ankle carries. A carry registration edit initially missed; fixed and
  re-ran the checks.
- The model is now **1294 parts**; rig checks report **12 joints, 1293 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`6a30e8bf…5d8febb4`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1322 parts** (1293 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- Round 250 milestone: 1,294 parts. The ankle hinges now have bearing rings, but the model is
  still a blockout relative to the reference. Still not 1:1.

## Round 251 — wrist hinge rings (v0.266)

- Added a steel ring around the outer and inner wrist hinge faces, matching the knee and ankle
  treatment. All four are in the forearm carries. A carry registration edit initially missed;
  fixed and re-ran the checks.
- The model is now **1298 parts**; rig checks report **12 joints, 1297 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`dc8936f1…1a7fe01e`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1326 parts** (1297 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The wrist hinges now have bearing rings, but the arm and overall silhouette remain simpler
  than the reference. Still a blockout, not 1:1.

## Round 252 — elbow ball rings (v0.267)

- Added a steel ring around the equator of each elbow ball joint. Both are in the forearm
  carries. A carry registration edit initially missed; fixed and re-ran the checks.
- The model is now **1300 parts**; rig checks report **12 joints, 1299 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`09f0ca86…644edc9f`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1328 parts** (1299 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The elbow balls now have rings, but the arm and overall silhouette remain simpler than the
  reference. Still a blockout, not 1:1.

## Round 253 — shoulder ball rings (v0.268)

- Added a steel ring around the equator of each shoulder ball joint. Both are in the shoulder
  carries. The generator initially failed on a mis-indented line; fixed and re-ran the checks.
- The model is now **1302 parts**; rig checks report **12 joints, 1301 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`b0501098…9b1fc4a3`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1330 parts** (1301 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The shoulder balls now have rings, but they are partly hidden under the pauldrons and the
  overall silhouette remains simpler than the reference. Still a blockout, not 1:1.

## Round 254 — hip ball rings (v0.269)

- Added a steel ring around the equator of each hip ball joint. Both are in the thigh carries.
  The generator initially failed on a mis-indented line; fixed and re-ran the checks.
- The model is now **1304 parts**; rig checks report **12 joints, 1303 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`0089afa7…a5bc700a`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1332 parts** (1303 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0.
- The hip balls now have rings, but they are mostly hidden by the hip skirts in the hero view.
  Still a blockout, not 1:1.

## Round 255 — side-view audit (v0.270)

- Rendered a side 3/4 view (`sandbox/mechR-side.png`, local) with the studio lighting to check
  depth, floating parts and silhouette. No detached or floating parts were found; the gun,
  hand, hip skirts, backpack and feet read as attached. The audit did confirm the main
  remaining gaps are sculptural rather than broken geometry: the torso/backpack depth is
  boxy, the head is small and simple in profile, the hip skirts read as flat plates, and the
  hands are still blockout hands.
- No geometry changes this round. Model is still **1304 parts**; rig **12 joints, 1303 driven**.
  `desert.pipe` remains **1332 parts** (1303 mech + 29 env).

## Round 256 — final state review

- Added `docs/fork/MECH-RED-REVIEW.md` with the state after 256 rounds: model remains a
  blockout relative to the reference, not 1:1. It records current assets, part counts,
  validation, ranked gaps and the recommended next phase (shape/proportion rebuild before
  more micro detail).
- No geometry changes. Model remains **1304 parts**; rig **12 joints, 1303 driven**;
  `desert.pipe` **1332 parts**.

## Round 257 — continuous head visor (v0.271)

- Resumed after the user reset the goal (max rounds raised to 512). Replaced the read of two
  separate eyes with a continuous visor: added a central glow bridge between the eyes plus
  upper and lower dark bridge rims. All are in the head carries.
- The model is now **1307 parts**; rig checks report **12 joints, 1306 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`51655249…d7f543d5`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1335 parts** (1306 mech + 29 env)
  and the 1024 hero plus local comparison were rebuilt; eval and render exit 0. A head crop was
  checked to confirm the visor reads as one bar.
- This is closer to the reference's single glowing visor than two independent eyes. Still far
  from 1:1, and the head silhouette remains simpler than the reference. Not complete.

## Round 258 — broader, flatter shoulder tops (v0.272)

- Shape pass: widened the pauldron top shell front-to-back (b_base 0.36 → 0.40, b_bump 0.06 →
  0.10) and lowered/softened the dome slightly (h_base 0.38 → 0.36, h_bump 0.10 → 0.09), so the
  shoulders read wider and flatter instead of tall and round. No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`1671d6f3…0fb9c24f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front, back and side views were checked; no
  new gaps or floating parts.
- This is only a small silhouette step toward the reference's broad, flat pauldrons. The torso
  and head still need shape work; not 1:1.

## Round 259 — wider upper head (v0.273)

- Shape pass: widened the upper head loft (z 4.27 m half-width 0.21 → 0.23, top 0.11 → 0.13)
  so the helmet reads broader, closer to the reference's fuller head. No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`38b6091a…8a5df69f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. A head crop and the side view were checked.
- The head is slightly fuller but still much simpler than the reference; not 1:1.

## Round 260 — chest V taper (v0.274)

- Shape pass: narrowed the lower chest loft (z 3.14 half-width 0.76 → 0.72, z 3.34 0.86 →
  0.84) and broadened the upper chest (z 3.72 0.80 → 0.84, z 3.84 0.64 → 0.70), so the torso
  tapers from waist toward shoulders. No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c722954c…ace62854`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The torso now has a clearer V, but it still lacks the reference's sculpted chest armor and
  narrower waist; not 1:1.

## Round 261 — broader, flatter outer pauldrons (v0.275)

- Shape pass: widened and lowered the outer pauldron shell (h_base 0.36 → 0.32, h_bump 0.06
  → 0.04, b_base 0.39 → 0.43, b_bump 0.06 → 0.08), continuing the wide/flat shoulder read.
  No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0ab07acd…c3fc1a29`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front, back and side views were checked.
- The pauldron is now a broader slab, closer to the reference's flat shoulder shells, but the
  chest/backpack depth and head still need work; not 1:1.

## Round 262 — taller head crown (v0.276)

- Shape pass: raised the head crown (new intermediate loft point at z 4.33, top at 4.39; was
  4.34) and moved the central crest ridge and its three bolts up to match. No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`21a9384e…0f04200a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. A head crop and side view were checked.
- The head is now wider and taller, but its structure is still much simpler than the
  reference. Not 1:1.

## Round 263 — narrower waist (v0.277)

- Shape pass: moved the waist side plate assembly inward by 3.5 cm per side (plate, backing,
  bar and four bolts) and re-routed the side waist hose/clamp to meet the new plate. No new
  parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fad60aca…ea231c85`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The waist is slightly narrower and the chest/waist/hourglass reads better, but the pelvis
  and legs still need more shaping; not 1:1.

## Round 264 — thicker thighs (v0.278)

- Shape pass: thickened the thigh loft by about 2 cm (half-widths 0.24/0.29/0.32/0.33/0.28 →
  0.26/0.31/0.34/0.35/0.30, front-back similarly), giving the legs closer to the reference's
  heavy thigh mass. No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`8ba2f100…3853d9a8`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Thighs are bulkier; shins, knees and feet still need stronger sculpting. Not 1:1.

## Round 265 — thicker shins (v0.279)

- Shape pass: thickened the shin loft by about 2 cm (half-widths 0.21/0.24/0.28/0.32/0.31/0.27
  → 0.23/0.26/0.30/0.34/0.33/0.29, front-back similarly), matching the heavier thighs. No new
  parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`d6b6a372…fc95fe0b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Legs now read heavier overall, but knees, feet and sculpted armor detail still lag the
  reference. Not 1:1.

## Round 266 — larger knee guards (v0.280)

- Shape pass: enlarged the knee guard polygon by about 3 cm in width/height (roughly ±0.18 →
  ±0.23 wide, top 0.26 → 0.30 high), matching the heavier thighs and shins. No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0d3c1a6f…51abdd56`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Knees are now more prominent; they still read as flat plates rather than the reference's
  sculpted knee shells. Not 1:1.

## Round 267 — larger hands (v0.281)

- Shape pass: enlarged both hand blocks by about 2 cm and the hand back plate (0.05×0.22×0.18
  → 0.06×0.26×0.22), making the hands read heavier like the reference. No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`efa47807…ac2e3e82`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Hands are now larger, but the fingers still read blocky; not 1:1.

## Round 268 — cleaner, brighter red paint (v0.282)

- Surface pass: raised the base red slightly (0.60/0.155/0.105 → 0.64/0.165/0.105) and reduced
  paint-chip / scratch / speck density by roughly 30% (clusters 16→12, scattered chips 180→130,
  scuffs 50→35, scratches 190→150, specks 520→360). The red now reads closer to the reference's
  brighter, cleaner paint while keeping scuffs and wear.
- Regenerated `sandbox/red_wear.png` and `sandbox/red_wear_orm.png`; generator re-ran with the
  new maps. Geometry and part counts are unchanged: **1307 parts**, rig **12 joints / 1306
  driven parts**. A fresh unrigged preview matches the rigged rest render (`bedb1953…16ccb4`);
  strict eval, rest and stride renders exit 0. `desert.pipe` remains **1335 parts** (1306 mech
  + 29 env); the 1024 hero and local comparison were rebuilt; eval and render exit 0.
- This is a material-appearance improvement, not shape work. The model is still a blockout and
  not 1:1.

## Round 269 — squarer shoulder caps (v0.283)

- Shape pass: raised the pauldron superellipse exponents (top 2.4 → 2.9, outer shell 2.6 →
  2.9), making the shoulder caps flatter and more slab-like. No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`b9414675…0607d9a1`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The shoulders now read more angular, closer to the reference's shoulder shells, but the
  chest/backpack depth and overall finish still differ. Not 1:1.

## Round 270 — shorter toes (v0.284)

- Shape pass: shortened the toe box (depth 0.40 → 0.34, width 0.44 → 0.42), moved its ridge and
  bolts back, and pulled the front lip from y −0.64 to −0.58 m, making the feet more compact.
  No new parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`21bbffa8…5e67e00f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The feet are shorter and less boot-like; they still are simple blocks. Not 1:1.

## Round 271 — deeper, more forward chest (v0.285)

- Shape pass: moved the chest loft section centers forward (z 3.14/3.34/3.55/3.72 offsets
  −0.01/−0.02/−0.02/0.00 → −0.04/−0.06/−0.06/−0.03) and increased the base-front depth at
  z 3.00 (y radius 0.42 → 0.46), so the chest projects further forward in profile. No new
  parts.
- Model remains **1307 parts**; rig **12 joints, 1306 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0d2169e9…51adf131`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1335 parts** (1306 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The chest now has more forward mass; it still lacks the reference's sculpted chest armor.
  Not 1:1.

## Round 272 — bigger visible shoulder vents (v0.286)

- Reference-feature pass: enlarged the upper outer shoulder vent backing (0.10×0.06×0.10 →
  0.16×0.06×0.14) and added a second steel slat, making the black grille read on the top-front
  shoulder face. An earlier attempt at the inner top vent was hidden from the hero angle and
  was reverted.
- Model is now **1309 parts**; rig checks report **12 joints, 1308 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`6cd8e32f…f036b88b`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1337 parts** (1308 mech + 29 env);
  the 1024 hero and local comparison were rebuilt; eval and render exit 0. Front, back and
  side views were checked.
- The shoulder vents are now a more visible reference feature, but the overall model is still
  a blockout. Not 1:1.

## Round 273 — hip skirts moved outboard and angled lower edge (v0.287)

- Shape pass: the thickened thighs had buried the hip skirt plates, so the outer skirt assembly
  was moved out to x 0.915 m (plate, seam, bolts, side backing/bar) and a tilted lower flange
  (0.035×0.25×0.09 m, −15°) was added at the skirt bottom. No other parts changed.
- Model is now **1311 parts**; rig checks report **12 joints, 1310 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`071b5094…bf276984`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1339 parts** (1310 mech + 29 env);
  the 1024 hero and local comparison were rebuilt; eval and render exit 0. An arms-raised pose
  was rendered to confirm the hip skirt is attached and reads on the thigh.
- The hip skirts now sit outside the thigh and have an angled lower edge, closer to the
  reference; the arms still cover them in the default hero pose. Not 1:1.

## Round 274 — slimmer upper arms (v0.288)

- Shape pass: pulled the upper arm outer plate group in by 2 cm (plate 0.16→0.14 wide and
  x 1.30→1.29; outer plate/backing/bar/bolts inward 0.02), so the upper arm is slightly
  slimmer than the forearm. No new parts.
- Model remains **1311 parts**; rig **12 joints, 1310 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a7d8398a…6484b8cf`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1339 parts** (1310 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The upper arm is slimmer; arms still read as blocky versus the reference's layered gauntlet
  structure. Not 1:1.

## Round 275 — rounder knee guard edges (v0.289)

- Shape pass: increased the knee guard bevel from 0.05 to 0.085 m so its edges read rounder
  and closer to the reference's rounded knee shell. No new parts.
- Model remains **1311 parts**; rig **12 joints, 1310 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e936123d…0da09ef9`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1339 parts** (1310 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The knee edges are rounder; the shape is still a simple shield rather than the reference's
  sculpted knee assembly. Not 1:1.

## Round 276 — lower head and neck (v0.290)

- Shape pass: increased `HEAD_DROP` from 0.08 to 0.12, lowering the whole head/neck group by
  another 4 cm so the head sits closer to the shoulder line, as in the reference. No new parts.
- Model remains **1311 parts**; rig **12 joints, 1310 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`956c0600…6457c30b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1339 parts** (1310 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The head now sits lower relative to the shoulders; it is still a simpler helmet than the
  reference. Not 1:1.

## Round 277 — more toe-out feet (v0.291)

- Shape pass: increased the foot toe-out from 8° to 12° per side (`foot_rot`), making the
  planted feet read wider and more stable in the reference stance. No new parts.
- Model remains **1311 parts**; rig **12 joints, 1310 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`5d32f287…9d36284a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1339 parts** (1310 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The feet now angle outward like the reference; the stance is still narrow because the rig has
  no hip abduction. Not 1:1.

## Round 278 — hip abduction joints and wider stance (v0.292)

- Rig/pose pass: added a `hip_roll` joint per side between pelvis and thigh (axis Y, limits
  ±20°), with a tiny hidden namesake part so the rig owns it. Hero pose now sets hip roll
  −6°/+6°, spreading the legs into a wider stance closer to the reference. Thigh/shin/ankle
  children follow the new joints.
- Model is now **1313 parts**; rig checks report **14 joints, 1312 driven parts**. A fresh
  unrigged preview matches the rigged rest render (`b2678dc5…7888ee4d`); strict eval, rest and
  stride renders exit 0. `desert.pipe` is regenerated at **1341 parts** (1312 mech + 29 env);
  the 1024 hero and local comparison were rebuilt; eval and render exit 0. The hero pose shows
  both feet still planted.
- The stance is wider and more reference-like; this is a rig/pose step, not an armor-sculpt
  step. Not 1:1.

## Round 279 — chest lights lowered to flank the core (v0.293)

- Reference pass: moved the two chest glow slits from the upper chest (z 3.70 m, y
  −0.55/−0.585 m) down to z 3.55 m and forward to y −0.60/−0.635 m, so they flank the core
  like the reference instead of sitting near the collarbones. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`36c06b96…04684e54`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The chest light placement is closer to the reference; the core itself is still larger and
  whiter than the reference. Not 1:1.

## Round 280 — smaller, warmer chest core (v0.294)

- Reference pass: shrank the core inner ring, glow disc and hot spot (ring 0.205→0.18,
  glow 0.16→0.13, hot 0.075→0.055) so the core reads as a smaller orange emitter in its red
  housing instead of the large white jet-engine disc. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`ab79aca6…a54e48a7`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The core is smaller and warmer; the outer bezel is still larger than the reference's.
  Not 1:1.

## Round 281 — slimmer forearms (v0.295)

- Shape pass: reduced the forearm loft radii by 3 cm across all stations (max 0.37×0.39 →
  0.34×0.36 m), leaving the outer/rear/inner armor plates still overlapping the surface. No
  new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`3bd904e7…8941fa59`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The forearms are slimmer; they still read as cylindrical barrels rather than the
  reference's tapered, layered gauntlets. Not 1:1.

## Round 282 — thicker fingers (v0.296)

- Shape pass: thickened the four finger columns (upper 0.075→0.085 m, lower 0.068→0.078,
  tip 0.056→0.066) with matching thicker armor sleeves, tip pads and grip blocks; finger
  positions and spacing are unchanged. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`25d46542…34792d27`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Fingers read thicker and less wire-like, but the open hand is still too splayed and simple
  versus the reference's articulated hand. Not 1:1.

## Round 283 — thicker thumbs and grip wraps (v0.297)

- Shape pass: completed last round's finger work by thickening the thumb (0.085→0.095 m,
  tip 0.075→0.085), thumb armor/grip blocks, and the four finger grip wraps
  (0.07→0.08 m). No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`35391991…c249c77d`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The whole hand now has consistent thickness; finger articulation is still static. Not 1:1.

## Round 284 — smaller outer core bezel (v0.298)

- Reference pass: shrank the core bezel, outer ring, bolt circles and side brackets (bezel
  0.27→0.23, outer ring 0.31→0.265, bolts 0.235/0.31→0.20/0.265, brackets 0.29→0.25 m) so the
  whole core assembly is closer to the reference's proportions. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`04fa914c…2822c287`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The core assembly is smaller and more proportional; the chest still lacks the reference's
  angular pectoral armor. Not 1:1.

## Round 285 — steeper chest light angle (v0.299)

- Reference pass: tilted both chest glow slits from −16° to −24°, so they slope down toward
  the core like the reference. Tried adding two large raised pectoral slabs first (30×24 cm
  then 26×18 cm) but both read as flat tiles and were reverted; model is back to **1313
  parts**, rig **14 joints, 1312 driven parts**.
- A fresh unrigged preview matches the rigged rest render (`74105824…383a334a`); strict eval,
  rest and stride renders exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env);
  the 1024 hero and local comparison were rebuilt; eval and render exit 0. Front and side
  views were checked.
- The chest lights now angle like the reference; the angular pectoral armor is still missing.
  Not 1:1.

## Round 286 — head group scaled up 15% (v0.300)

- Proportion pass: the reference's head is much larger relative to its shoulders and chest.
  Applied a Sculta `scale(1.15, 1.15, 1.15)` to the whole head/neck group about z 4.15 m
  before the existing head drop, so skull, visor, ears, jaw and neck all grow together.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`36d996d0…4b8f49da`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked; the
  enlarged neck still seats in the collar.
- Head-to-shoulder ratio is closer to the reference; head detail is still a simpler helmet,
  and the shoulder/chest mass remains larger than the reference. Not 1:1.

## Round 287 — head group scaled to 1.25 (v0.301)

- Proportion pass: raised the head/neck group scale from 1.15 to 1.25 (about 9% larger than
  round 286) about z 4.15 m, to close the remaining head-to-shoulder gap. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c0efe719…83eda6e8`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked; the
  thick neck still seats in the collar.
- Head-to-shoulder ratio is now much closer to the reference; the higher scale starts to make
  the neck read heavy, so further head growth may need a matching collar redesign. Not 1:1.

## Round 288 — raise the enlarged head 5 cm (v0.302)

- Proportion pass: with the head now 1.25×, the collar was hiding the enlarged jaw. Raised
  the head/neck group by 5 cm (`HEAD_DROP` 0.12 → 0.07), so more of the jaw and neck ring
  shows above the collar. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`4ba41e69…c71a77b9`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The larger head now sits higher and reads more prominently; the neck is still too thick
  compared with the reference. Not 1:1.

## Round 289 — neck excluded from head scale (v0.303)

- Proportion pass: the 1.25× head group was also thickening the neck. Now every head part
  except the `neck*` parts is scaled; the neck column, ring, gasket and bellows stay at their
  original size (and still get the 5 cm head raise), so the enlarged head sits on a slimmer
  mechanical neck. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c9a83a82…3cc3b74f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked; the
  head still seats on the neck without a visible gap.
- The neck is slimmer under the larger head; collar and head shape are still simpler than the
  reference. Not 1:1.

## Round 290 — narrower chest group (v0.304)

- Proportion pass: added a chest-section marker and applied `scale(0.95, 1, 1)` to the
  chest/collar/backpack group, narrowing the torso 5% in X while leaving the shoulder
  pads/arms in place. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`5441665f…147446b0`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked; the
  shoulder balls still overlap the narrower chest.
- The chest/shoulder width balance is closer to the reference; the torso is still blockier
  than the reference's sculpted chest and abdomen. Not 1:1.

## Round 291 — shoulder pads narrowed 5% in X (v0.305)

- Proportion pass: with the chest narrowed, the pauldrons read even wider. Applied
  `scale(0.95, 1, 1)` to every `pad_*` shoulder component, pulling the pads slightly inward
  without moving the arm/shoulder joint. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fa450f6e…e179ac72`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked; pads
  still cover the shoulder balls.
- Shoulder/head/chest balance is closer to the reference; the torso still lacks the
  reference's sculpted surface. Not 1:1.

## Round 292 — steeper V visor (v0.306)

- Reference pass: with the enlarged head, the flat eye angle became more obvious. Increased
  both eye glow and eye socket rotation from ±14° to ±22°, giving a steeper V shape like the
  reference. No new parts.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`dfa970fd…1565f1de`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The visor reads as a V; the helmet still has more mechanical clutter than the reference's
  smooth dome. Not 1:1.

## Round 293 — warmer orange glow (v0.307)

- Material pass: shifted the shared `glow` material toward orange (color 0.95/0.26/0.04,
  emissive 1.0/0.26/0.05) and reduced emission strength from 4.5 to 3.4, so eyes, chest slits,
  core rim and gun scope read orange like the reference instead of pale yellow-white. The
  `glow_hot` core center stays white. No geometry changes.
- Model remains **1313 parts**; rig **14 joints, 1312 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a028414f…b50612c8`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1341 parts** (1312 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0.
- Emitters are more orange and less blown out; surface sculpt and head cleanliness still lag.
  Not 1:1.

## Round 294 — cleaner forehead (v0.308)

- Head cleanup: removed eight small central clutter parts — the forehead seam, two forehead
  bolts, three crest-ridge bolts and two temple-upper bolts — so the enlarged helmet face reads
  cleaner, closer to the reference's smooth dome. Their carries entries were removed too.
- Model is now **1305 parts**; rig **14 joints, 1304 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`b6712122…0e200adb`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1333 parts** (1304 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The forehead is cleaner; the helmet is still more mechanical than the reference. Not 1:1.

## Round 295 — shins slimmed 2 cm (v0.309)

- Shape pass: returned the shin loft radii to their pre-thickening values (half-widths
  0.23/0.26/0.30/0.34/0.33/0.29 → 0.21/0.24/0.28/0.32/0.31/0.27 m), while leaving the
  heavier thighs in place. The thicker shins read oversize now that the head is larger and
  the chest narrower. No new parts.
- Model remains **1305 parts**; rig **14 joints, 1304 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`3af8c155…7317984e`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1333 parts** (1304 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shin/thigh proportion is closer to the reference; legs still read as smooth barrels rather
  than layered armor. Not 1:1.

## Round 296 — thigh-top armor cuffs (v0.310)

- Shape pass: added a red armor cuff (torus radius 0.31 m, tube 0.030 m) and a thin steel
  ring (0.315/0.012 m) around each thigh top at z 2.03/2.065 m, breaking the smooth
  thigh-to-hip transition and adding a layered rim like the reference. Both are registered in
  the thigh carries list.
- Model is now **1309 parts**; rig **14 joints, 1308 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`3548bfc0…99a8683b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1337 parts** (1308 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The thigh tops now read as segmented armor; the leg shells are still smooth. Not 1:1.

## Round 297 — face bolts removed (v0.311)

- Head cleanup: removed ten exposed face bolts — two face bolts, four cheek-armor bolts, two
  brow-wing bolts and two ear-bracket bolts — and their head-carries entries. The enlarged
  head now reads closer to a smooth painted helmet instead of a studded mechanical face.
- Model is now **1299 parts**; rig **14 joints, 1298 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`6963e24c…df2e1bef`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1327 parts** (1298 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The face is cleaner; the helmet is still blockier than the reference's smooth dome. Not 1:1.

## Round 298 — longer forearms/hands/gun (v0.312)

- Proportion pass: the reference's hands hang lower. Stretched the forearm/wrist/hand/finger/
  thumb/grip/trigger/elbow/gun group 8% in Z about the elbow (z 2.90 m), lowering the hands
  and gun muzzle while leaving shoulder and upper arm untouched; the rig pivot stays at the
  elbow. No new parts.
- Model remains **1299 parts**; rig **14 joints, 1298 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a1e8121e…2f34cb10`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1327 parts** (1298 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The hands now reach lower on the thighs and the gun is longer; the arms still lack the
  reference's articulated wrist/finger pose. Not 1:1.

## Round 299 — chest narrowed to 0.92 (v0.313)

- Proportion pass: increased the chest-group X squeeze from 0.95 to 0.92 (8% narrower than
  the original), retaining the same chest/placement markers. No new parts.
- Model remains **1299 parts**; rig **14 joints, 1298 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`bcd9eafc…e2de9304`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1327 parts** (1298 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked; shoulder
  balls still overlap the narrower chest.
- The torso is narrower and more reference-like; it still lacks the reference's sculpted
  chest/abdomen. Not 1:1.

## Round 300 — brow wings removed (v0.314)

- Head cleanup: removed the left/right `brow_wing` plates and their head-carries entries. The
  forehead is now more integrated with the visor hood, less like a separate brow bar.
- Model is now **1297 parts**; rig **14 joints, 1296 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`57066b25…eea22ea7`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1325 parts** (1296 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The face is smoother and less busy; the helmet silhouette still differs from the reference.
  Not 1:1.

## Round 301 — head scaled to 1.35 (v0.315)

- Proportion pass: raised the head shell/features scale from 1.25 to 1.35 about z 4.15 m
  while still excluding the neck parts, to bring the head-to-chest ratio closer to the
  reference. No new parts.
- Model remains **1297 parts**; rig **14 joints, 1296 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e0bb542c…e9feaae5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1325 parts** (1296 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked; the
  neck remains slim under the bigger head.
- The head/chest ratio is closer; the helmet still has a boxier face than the reference. Not
  1:1.

## Round 302 — slimmer helmet brow (v0.316)

- Shape pass: reduced the helmet brow from 0.37×0.16×0.10 m to 0.37×0.14×0.075 m and raised it
  slightly (z 4.23→4.235), so the brow reads as a thin ridge over the visor instead of a thick
  bar. No new parts.
- Model remains **1297 parts**; rig **14 joints, 1296 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`4747a28a…95e5d8fb`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1325 parts** (1296 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The face is closer to a smooth helmet; the lower jaw/cheek structure is still busier than the
  reference. Not 1:1.

## Round 303 — mouth slats removed (v0.317)

- Head cleanup: removed the three horizontal `mouth_slat_*` bars and their head-carries
  entries, leaving the black `mouth_vent` recess and its frame. The lower face now reads as
  a single dark mouth opening, closer to the reference's clean faceplate.
- Model is now **1294 parts**; rig **14 joints, 1293 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a975ff33…5a7e7952`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1322 parts** (1293 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The lower face is cleaner; the jaw frame is still busier than the reference. Not 1:1.

## Round 304 — outer core bolts removed (v0.318)

- Chest cleanup: removed the eight `core_outer_bolt_*` bolts around the shrunken core outer
  ring, keeping the six inner bolts and side brackets. The bezel ring now reads cleaner.
- Model is now **1286 parts**; rig **14 joints, 1285 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`f52e0be2…2398d511`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1314 parts** (1285 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The core housing is less studded; the chest still has much more small detail than the
  reference. Not 1:1.

## Round 305 — left arm posed outward (v0.319)

- Pose pass: set `upper_arm_l` from −2° to −8° (first tried +8°, which pulled the left arm
  inward; the rig sign is opposite). Both arms now sit slightly away from the torso, closer to
  the reference stance, and the open hand and gun hang clear of the thighs. Only pose changed.
- Model remains **1286 parts**; rig **14 joints, 1285 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`f52e0be2…2398d511`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1314 parts** (1285 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The stance is more open; arms still hang straight and lack a bent-elbow action pose. Not 1:1.

## Round 306 — left forearm bent inward (v0.320)

- Pose pass: with `upper_arm_l` at −8°, the forearm hung too far out. Set `forearm_l` from
  2° to 12°, bending the elbow so the open hand comes back toward the thigh, closer to the
  reference's bent-arm stance. Pose only.
- Model remains **1286 parts**; rig **14 joints, 1285 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`f52e0be2…2398d511`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1314 parts** (1285 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The open hand now reads as a bent arm; the gun arm is still straighter and the fingers are
  static. Not 1:1.

## Round 307 — right forearm bent to 20° (v0.321)

- Pose pass: set `forearm_r` from 14° to 20°, so the gun arm bends a little more at the elbow
  like the reference; the gun muzzle stays clear of the ground and thigh. Pose only.
- Model remains **1286 parts**; rig **14 joints, 1285 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`f52e0be2…2398d511`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1314 parts** (1285 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Both elbows now have a slight bend; the hands are still static and the gun-hand grip is
  straight. Not 1:1.

## Round 308 — red eye divider (v0.322)

- Reference pass: the `eye_bridge` center was still emissive, making the eyes one continuous
  yellow band. Changed it from `glow` to `red_dark`, so two separate slanted orange eyes now
  read with a red center divider, as in the reference. No new parts.
- Model remains **1286 parts**; rig **14 joints, 1285 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`ce5ca476…0984b76c`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1314 parts** (1285 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The visor now reads as two eyes; the helmet is still more angular than the reference's dome.
  Not 1:1.

## Round 309 — cheek/temple slots removed (v0.323)

- Head cleanup: removed eight small side details — two cheek-vent backings, two cheek-vent
  bars, two temple-slot backings, two temple-slot bars — plus their head-carries entries. The
  enlarged helmet sides are cleaner, keeping the ear rings, cheek plates and hoses.
- Model is now **1278 parts**; rig **14 joints, 1277 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c7f8d977…3684e8f2`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1306 parts** (1277 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The head sides are less busy; the front face is still more mechanical than the reference.
  Not 1:1.

## Round 310 — shoulder-top crest tubes removed (v0.324)

- Shoulder cleanup: removed the paired `pad_top_crest` tubes, their end caps and three bolts
  per side (12 parts total). The shoulder top now reads as a clean armor shell instead of a
  handled pipe.
- Model is now **1266 parts**; rig **14 joints, 1265 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`176068c7…8867b12f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1294 parts** (1265 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The shoulder tops are cleaner; the pads are still much blockier than the reference's
  angular shells. Not 1:1.

## Round 311 — head side fins removed (v0.325)

- Head cleanup: removed the paired `head_fin` and `temple_upper` plates plus their
  head-carries entries, softening the helmet silhouette toward the reference's round shell.
- Model is now **1262 parts**; rig **14 joints, 1261 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`2c7fb89e…763ab8df`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1290 parts** (1261 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The helmet sides are rounder; the front face is still more mechanical than the reference.
  Not 1:1.

## Round 312 — chest hatches and under-vents removed (v0.326)

- Chest cleanup: removed ten small dark fittings — the per-side `pec_hatch_backing/bar` and
  `pec_under_vent` plus its two slats — leaving the round ports, seams, glow slits and lower
  trim. The pectoral area now reads as a cleaner armor plate.
- Model is now **1252 parts**; rig **14 joints, 1251 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`2e7904eb…5a16a6d8`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1280 parts** (1251 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The chest is less busy; the torso still lacks the reference's sculpted surface. Not 1:1.

## Round 313 — squarer shoulder shells (v0.327)

- Shape pass: raised both shoulder-cap superellipse exponents from 2.9 to 3.4, flattening the
  dome toward the reference's slab-like pauldrons. No new parts.
- Model remains **1252 parts**; rig **14 joints, 1251 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`56a1397d…ea925539`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1280 parts** (1251 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The shoulders are flatter and more angular; the overall chest/abdomen still lacks the
  reference's sculpted forms. Not 1:1.

## Round 314 — eye rim strips removed (v0.328)

- Head cleanup: removed the six thin red rim strips around the eyes — `eye_bridge_rim_top/
  bottom` and both sides' `eye_rim_top/bottom` — and the matching head-carries entries. The
  visor now reads as eyes in sockets under the brow rather than a layered goggle frame.
- Model is now **1246 parts**; rig **14 joints, 1245 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`ba6e576a…9fbc6a25`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1274 parts** (1245 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The eye area is simpler; the overall face still has more bars than the reference's clean
  visor slit. Not 1:1.

## Round 315 — chest bolts removed (v0.329)

- Chest cleanup: removed 14 small bolt parts — two `chest_low_bolt`, four `pec_lower_trim_bolt`,
  four `pec_lower` and four `bolt_pec` — leaving the six core inner bolts, the side brackets and
  the port rings. The chest armor now reads as plates and seams instead of studs.
- Model is now **1232 parts**; rig **14 joints, 1231 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0fc9131c…8b6a0336`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1260 parts** (1231 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The chest is cleaner; it still lacks the reference's sculpted muscle plates. Not 1:1.

## Round 316 — straighter, taller stride (v0.330)

- Pose pass: reduced the left stride from thigh −18°/shin 34° to −12°/24°, and the right thigh
  from −6° to −4°, so the legs are less crouched and the body stands taller; the matching right
  shin is solved to 20.52°, with the root drop recomputed to −0.0450 m. Pose only.
- Model remains **1232 parts**; rig **14 joints, 1231 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0fc9131c…8b6a0336`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1260 parts** (1231 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The stance now reads taller and more upright; the flat-footed stride is less dynamic than a
  deep lunge but closer to the reference's standing pose. Not 1:1.

## Round 317 — head slightly taller than wide (v0.331)

- Proportion pass: kept the head's X/Y scale at 1.35 but raised its Z scale to 1.45 about
  z 4.15 m, making the helmet taller/more oval like the reference. Neck parts are still excluded
  from the head scale. No new parts.
- Model remains **1232 parts**; rig **14 joints, 1231 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`3b29b864…47450c05`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1260 parts** (1231 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The head is taller and more helmet-like; the lower jaw still looks busier than the reference.
  Not 1:1.

## Round 318 — mouth frame and chin slats removed (v0.332)

- Head cleanup: removed the mouth frame (top, bottom, both sides) and two chin slats, plus their
  head-carries entries. The lower face now is a black mouth vent and chin vent without a
  protruding red frame.
- Model is now **1226 parts**; rig **14 joints, 1225 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`1f2193f3…8990d7c5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1254 parts** (1225 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The lower face is simpler; it now reads as a dark vent rather than a detailed grille. Not 1:1.

## Round 319 — central forehead and nose plates removed (v0.333)

- Head cleanup: removed the large vertical `forehead` plate and `nose_ridge` plate with their
  head-carries entries, leaving the smooth dome, brow, red eye dividers and mouth vent.
- Model is now **1224 parts**; rig **14 joints, 1223 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fc0522fc…0b052d17`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1252 parts** (1223 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The forehead is now a smooth dome with just a brow; the face is simpler but still not a true
  V slit. Not 1:1.

## Round 320 — larger shoulder-top vents with three slats (v0.334)

- Reference feature: enlarged the shoulder-top vent backing from 16×14 cm to 20×18 cm, widened
  the steel bars to 16 cm, and added a third slat per side. The vent now reads as a real grille.
- Model is now **1226 parts**; rig **14 joints, 1225 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`ac02466e…08a1cad9`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1254 parts** (1225 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The shoulder vents are more prominent; the pad shells still read boxier than the reference.
  Not 1:1.

## Round 321 — thighs narrowed 5% in X/Y (v0.335)

- Proportion pass: scaled every `thigh_*` part 0.95× in X/Y about its own leg centre (±0.54 m
  X), leaving the thighs' length, hip/knee pivots, shins and feet unchanged. The legs read
  slightly less heavy under the larger head and narrower chest. No new parts.
- Model remains **1226 parts**; rig **14 joints, 1225 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fb8040fe…e66a9892`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1254 parts** (1225 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The thighs are slightly slimmer; the leg shells still read as simple barrels. Not 1:1.

## Round 322 — head enlarged another 5% (v0.336)

- Proportion pass: raised the head shell/features scale from (1.35,1.35,1.45) to
  (1.42,1.42,1.52) about z 4.15 m, neck still excluded. The head now reads closer to the
  reference's large helmet. No new parts.
- Model remains **1226 parts**; rig **14 joints, 1225 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c0c0b804…01ef97fa`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1254 parts** (1225 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Head/chest ratio is closer; further growth risks a bobblehead look. Not 1:1.

## Round 323 — upper-arm bolts removed (v0.337)

- Arm cleanup: removed the eight front/rear upper-arm bolt parts (two `upper_rear_bolt`, two
  `upper_seam_bolt` per side) and their upper-arm carries entries. Backing, seam, vent, hose
  and cuff details remain.
- Model is now **1218 parts**; rig **14 joints, 1217 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e2914df7…f7e8eb0f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1246 parts** (1217 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The upper arms are cleaner; they still lack the reference's sculpted plate transitions. Not 1:1.

## Round 324 — forearm bolts removed (v0.338)

- Arm cleanup: removed the eight forearm bolt parts (two `forearm_seam_bolt`, two
  `forearm_lower_bolt` per side) and their forearm carries entries. Seams, venting, side plates,
  hoses and cuffs remain.
- Model is now **1210 parts**; rig **14 joints, 1209 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`9415c60d…2ccb6b96`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1238 parts** (1209 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The forearms are cleaner; the arm shells still lack the reference's layered armor. Not 1:1.

## Round 325 — thigh plate bolts removed (v0.339)

- Leg cleanup: removed the eight front thigh plate bolts (two `thigh_layer_bolt`, two
  `thigh_seam_bolt` per side) and their thigh carries entries. The layer, seams and top bolt
  remain.
- Model is now **1202 parts**; rig **14 joints, 1201 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`97e122d5…20d76b5a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1230 parts** (1201 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The thigh plates are cleaner; they still lack the reference's sculpted armor layering. Not 1:1.

## Round 326 — head shifted 4 cm forward (v0.340)

- Pose/shape pass: moved the non-neck head parts 4 cm forward (−Y) after the 1.42/1.52 scaling,
  leaving the neck, head pivot, chest and collar untouched. The helmet now leans slightly ahead
  of the torso as in the reference.
- Model remains **1202 parts**; rig **14 joints, 1201 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`04dda585…1516af25`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1230 parts** (1201 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The head is more forward-leaning; neck/collar still covers the join. Not 1:1.

## Round 327 — hip skirts narrowed 5% with thighs (v0.341)

- Proportion pass: applied the same 0.95 X/Y thigh scaling to `hip_skirt_*` parts about each
  leg centre, so the hip armor no longer out-bulks the slimmed thigh. Length, pivots and all
  other leg parts unchanged. No new parts.
- Model remains **1202 parts**; rig **14 joints, 1201 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`abbb366f…ab83c0fc`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1230 parts** (1201 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Hip/tigh transition is more continuous; the skirts still read as flat plates. Not 1:1.

## Round 328 — feet narrowed 10% in X (v0.342)

- Proportion pass: scaled foot parts (`boot_*`, `sole_*`, `toe_*`, `heel_*`, `foot_*`,
  `instep_*`) 0.90× in X about each foot centre (±0.54 m). Foot length, height, ankle position
  and ground contact unchanged. No new parts.
- Model remains **1202 parts**; rig **14 joints, 1201 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c9a2af8c…c83931ad`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1230 parts** (1201 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Feet are less slab-like; they still read as simple blocks. Not 1:1.

## Round 329 — shin bolts removed (v0.343)

- Leg cleanup: removed the eight shin bolt parts (two `shin_seam_bolt`, two `shin_lower_bolt`
  per side) and their shin carries entries. Seams, plates, vents, side bolts and knee bolts
  remain.
- Model is now **1194 parts**; rig **14 joints, 1193 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`8d1bd107…b97376d0`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1222 parts** (1193 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The shins are cleaner; they still lack the reference's layered calf armor. Not 1:1.

## Round 330 — shins lengthened 8% (v0.344)

- Proportion pass: scaled `shin_*`, `calf_*`, `knee_*` parts 1.08× in Z about the ankle
  (z 0.32 m), shifting thighs, pelvis, torso, arms and head up by `SHIN_EXT` = 0.0824 m.
  Feet, ankles and ground stayed fixed. Rebuilt the knee/hip/arm/head rig pivots and
  `leg_ankle_rise` defaults; the solved root drop is now −0.0486 m. Cameras were reframed for
  the taller silhouette (`mechR-cam`, `mechR-pose-cam` target z 2.38, `mechR-desert-cam`
  target z 2.48).
- Model remains **1194 parts**; rig **14 joints, 1193 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0b27a02d…c72b829`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1222 parts** (1193 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Legs are now longer relative to the torso; the silhouette is closer to the reference's
  standing proportions, though the armor still reads simple. Not 1:1.

## Round 331 — thighs lengthened 5%, cameras reframed (v0.345)

- Proportion pass: scaled `thigh_*` and `hip_skirt_*` parts 1.05× in Z about the knee
  (z `SHIN_KNEE_Z` 1.4324 m), lifting pelvis, torso, arms and head by `THIGH_EXT` = 0.0455 m.
  Shin/calf/knee, ankle, feet and ground stayed fixed. Rebuilt hip/arm/head rig pivots and
  `leg_ankle_rise`; solved root drop is now −0.0488 m.
- Reframed both studio cameras to 35° FOV at target z 2.42 (previous framing clipped the feet)
  and the desert hero camera to 39° FOV at target z 2.53.
- Model remains **1194 parts**; rig **14 joints, 1193 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c81f6d30…7b9bc202`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1222 parts** (1193 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The legs now read longer and more athletic; joint armor still lacks the reference's layered
  detail. Not 1:1.

## Round 332 — lower arms lengthened another 4% (v0.346)

- Proportion pass: scaled the elbow/forearm/wrist/hand/finger/thumb/knuckle/grip/trigger/gun
  group 1.04× in Z about the raised elbow z (2.90 + `SHIN_EXT` + `THIGH_EXT`). Builds on the
  existing 1.08 arm stretch; upper arms and shoulder pivots unchanged. No new parts.
- Model remains **1194 parts**; rig **14 joints, 1193 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0cd291d7…6baccfc6`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1222 parts** (1193 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Hands now hang lower; the gun muzzle still clears the ground. Arm armor still reads simpler
  than the reference. Not 1:1.

## Round 333 — toe and heel bolts removed (v0.347)

- Foot cleanup: removed the eight toe/heel bolt parts (two `toe_ridge_bolt`, two
  `heel_plate_bolt` per side) and their foot carries entries. Toe plate, heel plate, cap,
  brace, cleats and ankle guard remain.
- Model is now **1186 parts**; rig **14 joints, 1185 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c88839f1…53e520c7`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1214 parts** (1185 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The feet are cleaner; their silhouette is still blocky. Not 1:1.

## Round 334 — paint wear increased about 20% (v0.348)

- Surface pass: regenerated the worn-paint maps with clusters 12→14, scattered chips
  130→155, scuffs 35→42, scratches 150→180 and specks 360→430. Base red colour, brightness
  and material definitions are unchanged, so exposure stays as tuned.
- Model remains **1186 parts**; rig **14 joints, 1185 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`640dc2ec…2ab8743d`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1214 parts** (1185 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Scratches and chipped paint are more visible, closer to the reference's used finish; the
  overall read is still cleaner/brighter than the concept art. Not 1:1.

## Round 335 — shoulder top shells flattened (v0.349)

- Shape pass: raised only the shoulder-top cap exponent from 3.4 to 3.8. Setting the outer
  shell to 3.8 first produced a boolean-approximation error and strict eval rolled back
  (`pad_outer_shell_r`, displaced tool), so that shell stays at 3.4 and the top alone is
  flatter. No new parts.
- Model remains **1186 parts**; rig **14 joints, 1185 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`4783f331…40e5bd9e`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1214 parts** (1185 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder tops are flatter; the outer shells remain rounded. Not 1:1.

## Round 336 — longer, narrower eye slits (v0.350)

- Reference feature: eye sockets now 0.145×0.070 (was 0.13×0.075), glow eye slits 0.10×0.028
  (was 0.09×0.032), both rotated ±26° (was ±22°). No new parts.
- Model remains **1186 parts**; rig **14 joints, 1185 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`5d02e95c…4cf808ca`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1214 parts** (1185 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The eyes read as longer V-like slits; the surrounding brow/jaw remains more mechanical than
  the reference. Not 1:1.

## Round 337 — shoulder bay interior simplified (v0.351)

- Shoulder cleanup: removed the paired `pad_bay_hose_b`, `pad_bay_hose_d` and `pad_bay_brace`
  parts (three per side, six total) plus their pad carries entries. Hoses a/c, piston, inner
  wall, lower bar and trims remain.
- Model is now **1180 parts**; rig **14 joints, 1179 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`42a7be9d…ce0d5ea7`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1208 parts** (1179 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The shoulder bays are less busy; the pad silhouette is unchanged. Not 1:1.

## Round 338 — red paint made more matte (v0.352)

- Material pass: `red` and `red_mid` roughness 0.44→0.50, metallic 0.32→0.28; `red_dark`
  roughness 0.50→0.54, metallic 0.40→0.34. Base colours and textures unchanged.
- Model remains **1180 parts**; rig **14 joints, 1179 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`dff65dd3…eea90279`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1208 parts** (1179 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Highlights are broader/softer, closer to the reference's matte paint; it is still cleaner
  and more saturated than the concept art. Not 1:1.

## Round 339 — outer shoulder shells at power 3.5 (v0.353)

- Shape pass: raised the outer shoulder-shell exponent from 3.4 to 3.5 (the shoulder top is
  already 3.8). 3.8 on the outer shell previously failed boolean approximation; 3.5 passes
  strict eval. No new parts.
- Model remains **1180 parts**; rig **14 joints, 1179 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c9ecce94…855fa0d1`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1208 parts** (1179 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Outer shoulder faces are slightly flatter; still rounder than the reference pads. Not 1:1.

## Round 340 — ankle guard bolts removed (v0.354)

- Tried outer shoulder power 3.6 first; strict eval again rejected it with a boolean
  approximation error, so outer stays at 3.5. Fallback cleanup: removed the four ankle-guard
  bolts (two `ankle_guard_bolt` per side) and their ankle carries entries; guard plate, window
  bar and trim remain.
- Model is now **1176 parts**; rig **14 joints, 1175 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`97da8571…1ba1e5e1`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1204 parts** (1175 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Ankles are cleaner; the foot/ankle silhouette still reads simple. Not 1:1.

## Round 341 — brow changed to dark red (v0.355)

- Material pass: the `brow` bar changed from `red` to `red_dark`; geometry, size and position
  unchanged. The eye slits now read more strongly against the visor shade.
- Model remains **1176 parts**; rig **14 joints, 1175 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e870c0c3…b2c3fdfd`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1204 parts** (1175 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The brow is less of a bright plank; the face still has more parts than the reference. Not 1:1.

## Round 342 — orange glow deepened (v0.356)

- Material pass: `glow` colour (0.95,0.26,0.04) → (1.0,0.20,0.03), emissive (1.0,0.26,0.05)
  → (1.0,0.20,0.04), strength 3.4 → 3.0. `glow_hot` remains unchanged for the core centre.
- Model remains **1176 parts**; rig **14 joints, 1175 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e96f374c…3b0007c3`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1204 parts** (1175 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Eyes and chest slits are deeper orange and less yellow-white; still not the reference's exact
  glow. Not 1:1.

## Round 343 — shoulder cap bulges reduced (v0.357)

- Shape pass: reduced the cap bulges — shoulder top `h_bump` 0.09→0.06, `b_bump` 0.10→0.08;
  outer shell `h_bump` 0.04→0.03, `b_bump` 0.08→0.07. Powers stay 3.8 / 3.5. This lowers the
  dome without raising the boolean-risk exponent. No new parts.
- Model remains **1176 parts**; rig **14 joints, 1175 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`ce1cc442…087f3b8d`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1204 parts** (1175 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder shells are a little slimmer/flatter; still rounder than the reference. Not 1:1.

## Round 344 — shoulder face bolts removed (v0.358)

- Shoulder cleanup: removed the four face-corner bolts per side (`pad_face_bolt_tl/tr/bl/br`,
  eight total) and their pad carries entries. The rim bolts, vents and bay trims remain.
- Model is now **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`aa8fb360…2b07c0d6`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1196 parts** (1167 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The pad faces are less studded; their outline is unchanged. Not 1:1.

## Round 345 — outer shoulder vents enlarged to three slats (v0.359)

- Reference feature: `pad_outer_vent` height 0.10→0.14, slats widened to 0.18 and a third
  slat added at z 3.68 (per side, two new parts). Matches the three-slot outer pad grille in
  the reference.
- Model is now **1170 parts**; rig **14 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`370a86f6…69b02d04`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1198 parts** (1169 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Outer shoulder vents are more visible; pad silhouette still differs from the reference. Not 1:1.

## Round 346 — shoulder front vents now three slats (v0.360)

- Reference feature: `pad_vent` height 0.085→0.10 and a third slat `pad_slat_c` added at
  z 3.68 (per side, two new parts), matching the three-slot front pad vent.
- Model is now **1172 parts**; rig **14 joints, 1171 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`96a7a84e…4b583424`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1200 parts** (1171 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Front shoulder vents now mirror the three-slot outer vents; pad shells remain rounder than
  the reference. Not 1:1.

## Round 347 — free arm opened slightly outward (v0.361)

- Pose pass: first tried `upper_arm_l` −16° / `forearm_l` 8°, which moved the free hand
  inward across the body; corrected to `upper_arm_l` −4° / `forearm_l` 12° (vs −8°/12°).
  Other channels unchanged. Pose only.
- Model remains **1172 parts**; rig **14 joints, 1171 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`96a7a84e…4b583424`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1200 parts** (1171 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The free hand clears the thigh a little more, closer to the reference open-hand silhouette;
  the arm is still nearly vertical. Not 1:1.

## Round 348 — shoulder pads tilted outward 6° (v0.362)

- Reference feature: all `pad_*` parts were rotated about each shoulder axis (x ±1.03,
  z 3.55) by ±6° in Y, lowering the outer lip while keeping the inner edge nearly fixed.
  This slopes the pauldrons like the reference; no new parts.
- Model remains **1172 parts**; rig **14 joints, 1171 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`5f9c513f…0e1e4e20`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1200 parts** (1171 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The shoulder line now runs down and out; pads still overlap arms but no visible clash. Not 1:1.

## Round 349 — shoulder tilt 9°, bay side trims removed (v0.363)

- Shape pass: raised the shoulder-pad tilt from 6° to 9° about the same shoulder axis.
  The steeper tilt exposed the vertical `pad_bay_trim_left/right` bars above the pad; both
  trims per side were removed (four parts total) and the pad profile is clean again.
- Model is now **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`29979c50…f1766da9`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is regenerated at **1196 parts** (1167 mech + 29 env); the 1024 hero
  and local comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The shoulder line slopes down and out more strongly, closer to the reference; the inner
  bay is cleaner. Pads still overlap the upper arms. Not 1:1.

## Round 350 — head raised 2 cm to show neck (v0.364)

- Pose/shape pass: non-neck head parts now get `move(0,-0.04,0.02)` instead of
  `move(0,-0.04,0)`; the head pivot, neck and collar are untouched, exposing a little more of
  the neck above the collar. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`20199323…51a7e657`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The head sits a touch higher and the collar no longer swallows the chin; the neck remains
  mostly hidden. Not 1:1.

## Round 351 — collar lowered 3 cm; ankle-rise offset fixed (v0.365)

- Shape/correctness pass: all `collar_*` parts moved down 3 cm, exposing more neck above the
  chest; head and chest untouched. Also fixed a duplicated `THIGH_EXT` in the `leg_ankle_rise`
  hip default (one extra term), which had been over-estimating the ankle rise slightly.
  Solved root drop is now −0.0478 m and right shin 20.39°.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c2214da4…b11a7e41`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- More neck shows and the collar sits lower; the collar still overlaps the chest top. Not 1:1.

## Round 352 — hip skirts splayed outward 6° (v0.366)

- Reference feature: all `hip_skirt_*` parts rotated ±6° about each hip axis (x ±0.47,
  current hip height), flaring the skirt bottoms outward while the top stays on the hip.
  No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`88a4f580…2b08019a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Hip skirts now flare like the reference; they clear the hands/gun. Pad/hip armor still
  simpler than the concept. Not 1:1.

## Round 353 — gun arm pitched forward about X (v0.367)

- Pose pass: the gun-arm shoulder (`upper_arm_l`) now uses an X axis instead of Y, with its
  pose angle changed −4°→−12° so the whole gun arm pitches forward. First tried the same on
  `upper_arm_r`, but that side is the free arm and it crossed the body; reverted. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`88a4f580…2b08019a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The gun arm now reaches slightly forward; gun muzzle still clears the ground. Arm still
  lacks the reference's diagonal elbow bend. Not 1:1.

## Round 354 — gun elbow bent forward about X (v0.368)

- Pose pass: the gun-arm forearm (`forearm_l`) now also uses an X axis instead of Y, with
  its angle changed 12°→−20°, so the elbow folds toward the camera instead of sideways. The
  upper arm keeps its −12° forward pitch; the free arm is unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`88a4f580…2b08019a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The gun arm now has a visible forward elbow bend, closer to the reference hold; the gun
  itself still hangs near vertical. No visible clipping with the leg. Not 1:1.

## Round 355 — free arm opened another 4° (v0.369)

- Pose pass: free-arm shoulder angle `upper_arm_r` −10°→−14° (still about Y); the hand now
  hangs clearly outside the hip/thigh silhouette. No other channel or part changed.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`88a4f580…2b08019a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Free hand is more readable against the leg, closer to the reference open-hand stance; still
  not a bent-forward elbow. Not 1:1.

## Round 356 — forearm negative range enabled; both elbows bend forward (v0.370)

- Rig/pose fix: forearm joint limits were `[0,115]`, so the previous negative gun-elbow and
  free-elbow angles were silently clamped to 0. Changed both forearm limits to `[-100,115]`;
  the gun elbow −20° and free elbow −6° now actually bend forward. Both forearm axes are X;
  free upper arm keeps its Y-axis outward angle.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`88a4f580…2b08019a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Gun arm now visibly folds forward at the elbow; free arm has a small forward bend. No
  visible clipping. The gun still hangs steeply down rather than diagonally across the chest.
  Not 1:1.

## Round 357 — knee guards sharpened (v0.371)

- Shape pass: knee-guard bevel reduced 0.085→0.05; the outline points, thickness and position
  are unchanged. The knee plates now read with crisper edges like the reference. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`1ad57945…dd80745e`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Knees are less pill-like; the guard silhouette is still simpler than the reference. Not 1:1.

## Round 358 — free-hand fingers lengthened 10% (v0.372)

- Detail pass: all `finger_*_r*` and `thumb_*_r*` parts (the open hand) scaled 1.10× in Z
  about z 1.72, keeping the knuckle line attached while extending the fingers by about 3–4 cm.
  Gun-hand fingers unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a6fd3d1f…baf7c1bf`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The open hand is more readable; fingers still point straight down rather than splayed. Not 1:1.

## Round 359 — thigh and shin plate bevels sharpened (v0.373)

- Shape pass: main thigh and shin plate bevels reduced 0.05→0.04; outline and thickness
  unchanged. Matches the sharper knee-guard treatment from the previous round. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`2de5eff6…5e8e0585`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Leg plates read crisper; their shapes are still simpler than the reference. Not 1:1.

## Round 360 — rifle tilted outward 12° about the forearm mount (v0.374)

- Shape/pose pass: all `gun_*` parts except the `gun_forearm_mount_*` pieces were rotated
  12° about Y around the current forearm-mount point (local x −1.20, z 1.927). The rifle now
  angles down and outward like the reference; the mount, hand and forearm are unchanged.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`588c4694…8b70fc3b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The rifle reads diagonally now; the grip/mount junction is still a simple black bracket.
  Not 1:1.

## Round 361 — shoulder vents reoriented as vertical slots (v0.375)

- Reference feature: shoulder front and outer vent bars were changed from horizontal slats
  to three vertical bars each, with both openings raised to 0.14 height and the front backing
  enlarged. Bar count is unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`d5f24d35…0ee72add`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Vents now read as vertical slots, closer to the reference; they are still small relative to
  the pad shells. Not 1:1.

## Round 362 — open fingers tilted forward 6° (v0.376)

- Detail pass: each open-hand right finger was rotated −6° about X around its own root
  (y per finger, z 1.72), moving the straight-hanging fingers slightly toward the palm; the
  palm and gun hand are unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`dc067c62…b704512a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Fingers now angle slightly forward instead of hanging plumb; no joint separation. Still a
  straight finger pose, not a curled grasp. Not 1:1.

## Round 363 — open fingers get a two-segment curl (v0.377)

- Detail pass: each right open-hand finger has its lower+tip segment rotated −5° about the
  first joint (x-axis, z 1.6293 at that build stage) and its tip segment an extra −8° about
  the (moved) second joint; the palm, upper segments and gun hand are unchanged. This is the
  first real finger curl rather than a whole-hand tilt. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a8774916…f2798e9a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Fingers now curl slightly toward the palm with joints still joined; the pose is still a
  loose open hand rather than a grasp. Not 1:1.

## Round 364 — per-finger curl angles varied (v0.378)

- Detail pass: open-hand fingers no longer share one curl angle. Finger 1–4 lower segments
  bend −4/−5/−6/−7° about the first joint and tips add −7/−8/−9/−10° at the second, producing
  a more natural fan of bends. Palm, thumb and gun hand unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`2ad8f268…ca18c7ce`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The open hand reads slightly more organic; it is still a loose open hand, not a grasp. Not 1:1.

## Round 365 — head crest ridge raised above the dome (v0.379)

- Shape pass: `crest_ridge` enlarged from (0.04,0.26,0.04) to (0.04,0.28,0.06) and raised
  z 4.41→4.42 so it clears the 1.52-scaled head dome instead of being buried in it. Other head
  parts unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`dd64ade9…4b290eda`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- A low central ridge now shows on the helmet; the reference's ridge is subtler and cleaner.
  Not 1:1.

## Round 366 — right thumb tip bent 10° (v0.380)

- Detail pass: the right open-hand `thumb_tip_r` / `thumb_tip_armor_r` were rotated −10° about
  X around the thumb's second joint (y −0.22, z 1.6815 at the build stage); thumb root and glove
  unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`70ea13b6…d4e16fca`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The thumb tip angles toward the palm slightly; hand still reads as an open loose hand. Not 1:1.

## Round 367 — arm lofts squared to power 4.0 (v0.381)

- Shape pass: upper-arm and forearm loft exponents raised 3.0→4.0, matching the torso/leg
  sections and making the arm cross-sections more slab-like. Plates and joints unchanged. No
  new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`108d4f7a…c250264a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Arm sections now look chunkier/faceted; armor plates still sit cleanly. Arms are still
  simpler than the reference. Not 1:1.

## Round 368 — open fingers spread 10% in Y (v0.382)

- Detail pass: right open-hand `finger_*_r1..4` parts scaled 1.10× in Y about the palm
  centre y −0.03, spreading the four fingers apart and widening their cross-section slightly;
  thumb, grip and gun hand unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`3053fd2b…96f06c37`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The fingers are more separated, closer to the open hand in the reference; still no true
  grasp. Not 1:1.

## Round 369 — hip skirts splayed to 8° (shoulder 12° rejected) (v0.383)

- Shape pass: tried shoulder pads at 12° plus hip skirts at 8°; at 12° a small inner pad flap
  re-emerged above the shoulder shell, so shoulder tilt was returned to 9°. The hip-skirt
  splay was kept at 8° (from 6°), widening the skirt flare a little further. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a48515d9…a7465860`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Hips flare slightly more and still clear the hands; shoulders stay at the known-clean 9°.
  Not 1:1.

## Round 370 — hip roll widened to ±9° (v0.384)

- Pose pass: left/right `hip_roll` channels widened from ±6° to ±9°, giving the reference's
  wider, more angular leg stance. Nothing else in the pose or geometry changed. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a48515d9…a7465860`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Legs open wider from the hip and the feet still read as planted; the foot roll is still not
  solved perfectly for the wider stance. Not 1:1.

## Round 371 — right knee bent deeper (v0.385)

- Pose pass: `STRIDE_R_THIGH` −4°→−8°; the existing matching solver recomputed the right shin
  as 22.89° so the ankle rise and root height stay the same. Left leg and other channels
  unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a48515d9…a7465860`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The right knee now bends more like the reference crouch while the foot still meets the
  ground; stance still reads slightly stiff. Not 1:1.

## Round 372 — rifle tilted to 16° (shoulder 11° rejected) (v0.386)

- Shape pass: tried shoulder pads at 11°; a torn top edge on the far shoulder still appeared,
  so shoulder tilt returned to 9°. The rifle was instead tilted from 12° to 16° about its
  forearm-mount pivot. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0af65ffc…0e80f3e1`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- The rifle is more diagonal and closer to the reference carry; shoulder shells stay clean at
  9°. Not 1:1.

## Round 373 — chest loft squared to power 5.0 (v0.387)

- Shape pass: the main chest loft exponent raised 4.2→5.0, making the torso cross-section
  flatter/slab-like like the reference; chest plates, core and collar unchanged. No new parts.
- Model remains **1168 parts**; rig **14 joints, 1167 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`874cc19f…575509cb`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1196 parts** (1167 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Torso now reads a little more faceted; the front plates still sit on the shell. Chest still
  lacks the reference's V-taper. Not 1:1.

## Round 374 — foot roll joints added (v0.388)

- Rig pass: added `foot_roll_l/r` joints (Y axis at the ankle, range ±30°) parented under each
  ankle, with a small hidden pivot sphere as each namesake part. The foot/sole/boot parts were
  moved from the ankle carries list to the new foot-roll carries list; ankle guards and hinges
  stay on the ankle. Pose channels `foot_roll_l/r` are set to opposite ±9° to cancel the hip
  roll so the soles sit flat. No visible new geometry.
- Model is now **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`766d7653…35049900`); strict eval, rest and stride renders
  exit 0. `desert.pipe` is now **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Feet now sit level under the wider stance; the foot-roll correction is a fixed pose offset
  rather than solved from the hip roll. Not 1:1.

## Round 375 — red paint base darkened 8% (v0.389)

- Material pass: wear-texture base red changed from (0.64, 0.165, 0.105) to (0.59, 0.15, 0.095)
  and `red_wear.png` / `red_wear_orm.png` regenerated, bringing the overall red closer to the
  reference's deeper, more muted paint. Wear, scuffs and scratches are unchanged.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`edb884af…2ebf5fad`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Paint reads slightly deeper without going muddy; gloss/roughness unchanged. The reference
  still has more localized dirt and edge wear. Not 1:1.

## Round 376 — helmet loft squared to power 3.2 (v0.390)

- Shape pass: head loft exponent 2.4→3.2, flattening the helmet sides into a more faceted
  shell; head scale/move and all brow, eye, cheek, ear plates unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`48ec14f0…8075900b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet reads more angular while the face plates still sit cleanly; the dome is still rounder
  than the reference. Not 1:1.

## Round 377 — pauldron shell squared to power 3.0 (v0.391)

- Shape pass: main `pauldron_*` shell exponent 2.6→3.0, giving the shoulder pad a more
  faceted base; cutouts and all vents/trim remain. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fa6aed42…811f3a49`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder pads are a little more slab-like while their vents still sit in the cutouts; still
  rounder than the reference. Not 1:1.

## Round 378 — hip-skirt and chest-plate bevels sharpened (v0.392)

- Shape pass: hip-skirt main box bevel 0.05→0.04 and chest pec plate bevel 0.04→0.03; outlines,
  thicknesses, positions and cutouts unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`254f7e3e…23b6e201`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Hip armor and chest plates read crisper; the overall forms are still simpler than the
  reference. Not 1:1.

## Round 379 — shoulder pads tilted to 10° (v0.393)

- Shape pass: shoulder-pad tilt 9°→10°. The top rim still closes cleanly at 10°, while 11°
  had exposed the inner opening, so 10° is the current clean limit. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`aee1dac7…bfb77499f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulders slope a touch more than the 9° state while staying closed; still less sloped than
  the reference. Not 1:1.

## Round 380 — helmet loft squared further to power 3.6 (v0.394)

- Shape pass: head loft exponent 3.2→3.6, giving the helmet a flatter, more faceted dome;
  face plates, ears, crest and head transforms unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a9711e06…1db286e7`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet is now more angular; face plates still sit cleanly. Still rounder than the reference.
  Not 1:1.

## Round 381 — hip roll widened to ±10° (v0.395)

- Pose pass: `hip_roll_l/r` ±9°→±10° with `foot_roll_l/r` compensation moved ±9°→±10°,
  keeping the wider stance and flat soles. No geometry changes. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a9711e06…1db286e7`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Legs open one degree wider with level feet; still not the reference's full V pose. Not 1:1.

## Round 382 — shoulder-pad top shell squared to power 4.0 (v0.396)

- Shape pass: `pad_top_*` cap exponent 3.8→4.0; the outer shell remains 3.5 (boolean limit) and
  the pad tilt stays 10°. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`904d0b8a…11a81161`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pad tops are a little flatter; top vents sit cleanly. Still softer than the reference.
  Not 1:1.

## Round 383 — pauldron shell squared further to power 3.4 (v0.397)

- Shape pass: main `pauldron_*` exponent 3.0→3.4; cutouts, vents and 10° tilt unchanged. The
  strict boolean check passes. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`284fc966…1cb37578`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pads now read closer to flat armored slabs; still softer than the reference's angular shells.
  Not 1:1.

## Round 384 — pauldron shell squared to power 3.6 (v0.398)

- Shape pass: main `pauldron_*` exponent 3.4→3.6; strict boolean still passes. Cutouts, vents
  and 10° tilt unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`10cf2af4…3fa14ec508`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder shells are now closer to the reference's slab armor; still softer. Not 1:1.

## Round 385 — pauldron shell squared to power 3.8 (v0.399)

- Shape pass: main `pauldron_*` exponent 3.6→3.8; strict boolean passes. Cutouts, vents and
  10° tilt unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`9991160a…c10b7aeee`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder shells read harder/faceted now; still a little softer than the concept. Not 1:1.

## Round 386 — pauldron shell squared to power 4.0 (v0.400)

- Shape pass: main `pauldron_*` exponent 3.8→4.0; strict boolean still passes. Cutouts, vents
  and 10° tilt unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`5c5da707…ae1647c1`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder shells now have hard slab faces; still slightly rounder than the concept. Not 1:1.

## Round 387 — pauldron shell squared to power 4.2 (v0.401)

- Shape pass: main `pauldron_*` exponent 4.0→4.2; strict boolean still passes. Cutouts, vents
  and 10° tilt unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`ade7aba0…0474c348`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder shells are nearly slab armor now; still softer than the concept. Not 1:1.

## Round 388 — pauldron shell squared to power 4.4 (v0.402)

- Shape pass: main `pauldron_*` exponent 4.2→4.4; strict boolean still passes. Cutouts, vents
  and 10° tilt unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`5abad25c…0647aecd9`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder shells are now hard slab armor; further squaring risks a boxy read, so 4.4 is the
  practical stop. Not 1:1.

## Round 389 — leg lofts squared further (v0.403)

- Shape pass: thigh loft exponent 4.2→4.6 and shin 4.0→4.4, making the leg cross-sections
  more slab-like and consistent with the arms/shoulders. Leg plates, knees and ankles unchanged.
  No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`eba838fc…7050af0d9`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Legs read more faceted while armor plates still fit; still softer than the reference. Not 1:1.

## Round 390 — chest loft squared to power 5.4 (v0.404)

- Shape pass: main chest loft exponent 5.0→5.4, flattening the torso further; pectoral
  plates, core and collar unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`676e2b5b…53d212c3`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Torso is flatter/more armored; chest plates still sit cleanly. Still no reference V-taper.
  Not 1:1.

## Round 391 — lower chest narrowed for V-taper (v0.405)

- Shape pass: chest profile at z 3.14 narrowed 0.72→0.69 and at z 3.34 0.84→0.82, tightening
  the lower torso while leaving shoulder width, plates and side vents unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`4bf031c6…54fac7a6b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Lower torso tapers toward the waist a little more; the chest plates still sit cleanly.
  Not 1:1.

## Round 392 — lower chest narrowed further (v0.406)

- Shape pass: chest profile z 3.14 width 0.69→0.66 and z 3.34 0.82→0.80, strengthening the
  V-taper again; plates and side vents still sit on the shell. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`77c6be6c…e3dd86e3`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Waist-to-chest taper is more pronounced; further narrowing would risk pinching the chest.
  Not 1:1.

## Round 393 — thighs and hip skirts widened 3% (v0.407)

- Proportion pass: the X/Y scale for `thigh_*` and `hip_skirt_*` went 0.95→0.98 about x ±0.54,
  restoring some of the mass the reference thighs carry while keeping the narrowed feet. No
  new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`20325a25…0b3af311`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Thighs/hip skirts are a little fuller; legs still clear the hands and each other. Not 1:1.

## Round 394 — thighs and hip skirts restored to full width (v0.408)

- Proportion pass: thigh/hip-skirt X/Y scale 0.98→1.00 (original width restored) about x ±0.54,
  giving the thighs the mass the reference carries without the earlier 5% shrink. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`6e295f95…f3d67b50`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Thighs are now fuller; hip skirts still clear the hands. Not 1:1.

## Round 395 — feet widened to X 0.95 (v0.409)

- Proportion pass: foot-part X scale 0.90→0.95 (`boot_`, `sole_`, `toe_`, `heel_`, `foot_`,
  `instep_`), giving the boots more width under the restored thighs. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`8a39983a…3ab81ef2`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Boots are wider and read more planted; the ankle/boot transition still looks clean. Not 1:1.

## Round 396 — feet restored to full width (v0.410)

- Proportion pass: foot-part X scale 0.95→1.00 (original width restored), completing the
  return of the thigh/foot masses after the earlier narrowing experiments. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`53381e60…d9425c3b6`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Boots are full width under the thighs and still sit level on the ground. Not 1:1.

## Round 397 — chest depth increased 2 cm (v0.411)

- Shape pass: all six chest loft depth radii increased by 0.02 (0.46/0.46/0.50/0.54/0.50/0.42
  → 0.48/0.48/0.52/0.56/0.52/0.44), thickening the torso front-to-back; widths/heights and all
  plates unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`5fb4c615…13e0720b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Chest has more front-to-back volume while the pectoral plates and core still read; the side
  profile is fuller. Not 1:1.

## Round 398 — chest depth increased another 2 cm (v0.412)

- Shape pass: chest loft depth radii 0.48/0.48/0.52/0.56/0.52/0.44 →
  0.50/0.50/0.54/0.58/0.54/0.46; widths/heights and all plates unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`9e2e1cc9…852c6de5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Chest volume is deeper again; core and pectoral plates still read. Further depth would start
  burying the surface details. Not 1:1.

## Round 399 — helmet loft squared to power 3.8 (v0.413)

- Shape pass: head loft exponent 3.6→3.8; face plates, ears, crest and head transforms
  unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`144cdd6e…2d4e1a417`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet reads harder/more faceted; plates remain attached. Still rounder than the reference.
  Not 1:1.

## Round 400 — helmet loft squared to power 4.0 (v0.414)

- Shape pass: head loft exponent 3.8→4.0; face plates, ears, crest and head transforms
  unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`b2148435…08f20b6b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet shell is now strongly faceted; still more rounded than the reference's crisp
  hard-surface helmet. Not 1:1.

## Round 401 — thigh and shin lofts squared further (v0.415)

- Shape pass: thigh loft 4.6→4.8 and shin 4.4→4.6; leg plates, knees and ankles unchanged. No
  new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`13e324b0…a9c24f83`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Legs are harder/more faceted; armor still fits. Still rounder than the reference. Not 1:1.

## Round 402 — arm lofts squared to power 4.4 (v0.416)

- Shape pass: upper-arm frame loft and forearm loft exponents 4.0→4.4, matching the shoulder
  shell family; plates, elbows and wrists unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0efe7af1…3c4d56e4`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Arms read more slab-like and now match the torso/leg hard-surface treatment. Still rounder
  than the reference. Not 1:1.

## Round 403 — arm lofts squared to power 4.8 (v0.417)

- Shape pass: upper-arm frame and forearm loft exponents 4.4→4.8, matching the harder leg
  shells; plates, elbows and wrists unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a1b833df…b8af8167f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Arms are now hard slab sections; still a touch rounder than the reference. Not 1:1.

## Round 404 — head widened and shortened (v0.418)

- Proportion pass: head scale changed from (1.42, 1.42, 1.52) to (1.47, 1.47, 1.47), making
  the helmet about 3.5% wider and 3.3% shorter in Z; position, forward shift and all head parts
  otherwise unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`f3755676…224bb483`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet is now broader/shorter like the reference dome; ears still clear the shoulder pads.
  Not 1:1.

## Round 405 — shoulder vertical vents enlarged (v0.419)

- Detail pass: front and outer shoulder vent openings raised from 0.14 to 0.18 height; their
  three vertical bar slats lengthened 0.10→0.13 and the front frame backing 0.16→0.20. No new
  parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`124e3738…912c7d8d`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Vertical shoulder slots are now much more legible, closer to the reference pad vents. Not 1:1.

## Round 406 — more large paint chips and scuffs (v0.420)

- Material pass: wear-texture clusters 14→20, scattered chips 155→200 and scuff strokes
  42→55; fine scratches/specks and base red unchanged. `red_wear.png`/ORM regenerated.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c0d0f70f…b81ad6a5f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Larger chipped areas now show on chest/shoulders/thighs, closer to the reference's worn
  paint; not overdone. Not 1:1.

## Round 407 — chest section X scale widened to 0.96 (v0.421)

- Proportion pass: the chest-section X scale (from `chest_start`, covering chest/backpack
  geometry) went 0.92→0.96, restoring about 4.3% torso width that had been hidden by the early
  8% squeeze; pad scale stayed 0.92. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`4f953267…0ccc2eea`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Chest reads broader and closer to the reference mass; plates, collar and arm gaps are clean.
  Not 1:1.

## Round 408 — shoulder pad X scale widened to 0.96 (v0.422)

- Proportion pass: `pad_*` X scale 0.92→0.96 (about 4.3% wider), matching the newly widened
  chest section; pads still tilt 10° and all vents/trim unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c00f9836…bef888ff5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder silhouette is broader and closer to the reference's mass; head/upper-arm gaps stay
  clean. Not 1:1.

## Round 409 — shoulder pad X scale restored to 1.00 (v0.423)

- Proportion pass: `pad_*` X scale 0.96→1.00, fully restoring the shoulder pads' original
  width; the chest section remains 0.96. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`6bde141f…83c64e05`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder mass is now close to the reference's broad pads; head/arm gaps still clean. Not 1:1.

## Round 410 — chest section X scale restored to 1.00 (v0.424)

- Proportion pass: chest-section X scale 0.96→1.00, fully restoring the torso's original
  width after the shoulder pads; the 0.92/0.96 squeeze experiments are now fully unwound. No
  new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`50582b2a…afa7f944`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Torso now has the intended full width; collar/plates still sit cleanly. Not 1:1.

## Round 411 — head widened/shorter again; pad 11° rejected (v0.425)

- Shape pass: retried shoulder-pad tilt at 11° on the widened pads; the inner top flap still
  emerged, so pads returned to 10°. Head scale then went (1.47,1.47,1.47) → (1.50,1.50,1.44),
  about 2% wider and 2% shorter. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a9b00b4e…9883dc8b3`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet is closer to the reference's squat dome; pads stay at the known-clean 10°. Not 1:1.

## Round 412 — pad 11° with 10° top caps still fails; head widened (v0.426)

- Test/pass: tried 11° pads while holding `pad_top_*` caps at 10°; the inner top flap remained,
  so all pads returned to 10° (the `tilt` variable now resolves to 10.0 everywhere). Head scale
  then went (1.50,1.50,1.44) → (1.53,1.53,1.42), about 2% wider and 1.4% shorter. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`ebf23cd3…2355a237`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet is again a little wider/lower; pads stay clean at 10°. Not 1:1.

## Round 413 — shoulder vertical vents enlarged again (v0.427)

- Detail pass: front/outer shoulder vent openings 0.18→0.22 height, three vertical slats
  0.13→0.16, and front frame backing 0.20→0.24. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`d5bb4a10…41c906a5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder slots are now prominent dark openings similar to the reference pads. Not 1:1.

## Round 414 — free elbow bent to −10° (v0.428)

- Pose pass: `forearm_r` −6°→−10°, bringing the open hand a little forward like the reference
  free arm; the shoulder stays −14° outward. No geometry changes. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`d5bb4a10…41c906a5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Free hand hangs slightly forward and still clears the thigh. Not 1:1.

## Round 415 — free elbow bent to −14° (v0.429)

- Pose pass: `forearm_r` −10°→−14°; shoulder stays −14° outward. No other channels change.
  No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`d5bb4a10…41c906a5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Open hand now reaches a little further forward and still clears the thigh. Not 1:1.

## Round 416 — free elbow bent to −18° (v0.430)

- Pose pass: `forearm_r` −14°→−18°; shoulder stays −14° outward. No geometry changes. No new
  parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`d5bb4a10…41c906a5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Open hand reaches further forward without touching the thigh. Not 1:1.

## Round 417 — head pitched down 4° (v0.431)

- Pose/shape pass: non-neck head parts now receive a −4° X rotation about the neck pivot
  (z 4.0) after the head scale/move, so the helmet/eyes angle slightly downward; neck and body
  untouched. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`71e6df28…1e5abfeb`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet now has a slight forward/down pitch, closer to the reference's intent gaze; the neck
  seam still reads clean. Not 1:1.

## Round 418 — head moved 2 cm further forward (v0.432)

- Shape pass: non-neck head translation changed (0,−0.04,0.02)→(0,−0.06,0.02); head scale,
  −4° pitch, neck and collar unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`50883c69…c90c5e6df5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Head projects a little further forward under the brow; neck/collar seam stays clean. Not 1:1.

## Round 419 — head pitch increased to −6° (v0.433)

- Shape pass: non-neck head rotation about the neck z=4.0 pivot changed −4°→−6°; y/z moves,
  scale and all parts otherwise unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`ac80cbd8…51daf388`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet has a stronger downward gaze; the neck seam still reads clean. Not 1:1.

## Round 420 — shoulder shells at 11°, top caps/trim kept at 10° (v0.434)

- Shape pass: pad shells returned to 11° while `pad_top_*` caps and `pad_face_trim_top_*` stay
  at 10°. The remaining small inner-top protrusion reads as a hinge/latch detail; the overall
  pad slope is closer to the reference. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`079e6c38…d5c8e3c4`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulders now slope a degree more; the top latch is small and reads as hardware. Not 1:1.

## Round 421 — shoulder shells tilted to 12° (v0.435)

- Shape pass: pad shell tilt 11°→12° while `pad_top_*` caps and `pad_face_trim_top_*` stay at
  10°; the inner top detail still reads as a latch. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0941d6af…96e18b4`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pad slope is now stronger; the top latch is larger but still reads as hardware. Not 1:1.

## Round 422 — shoulder shells tilted to 13° (v0.436)

- Shape pass: pad shell tilt 12°→13° while `pad_top_*` and `pad_face_trim_top_*` remain at
  10°. The top latch grows but still reads as hardware. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a40673a5…69163a66`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pad slope is now clearly closer to the reference's wedge shoulders; 13° is a practical
  limit before the latch dominates. Not 1:1.

## Round 423 — free shoulder opened to −16° (v0.437)

- Pose pass: `upper_arm_r` −14°→−16° (Y axis), moving the whole free arm 2° further outward;
  free elbow stays −18° and the gun arm is untouched. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a40673a5…69163a66`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Free arm hangs wider and still clears the thigh; silhouette is closer to the reference's
  open stance. Not 1:1.

## Round 424 — gun shoulder pitched forward to −16° (v0.438)

- Pose pass: `upper_arm_l` −12°→−16° (X axis), moving the gun arm 4° further forward; the
  elbow stays −20° and the gun/free arm are otherwise unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a40673a5…69163a66`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Gun arm reaches further forward; gun muzzle still clears the ground and thigh. Not 1:1.

## Round 425 — gun elbow bent to −24° (v0.439)

- Pose pass: `forearm_l` −20°→−24° (X axis), folding the gun arm further forward; the upper
  arm stays −16° and the free arm is untouched. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a40673a5…69163a66`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Gun arm folds further forward; muzzle clears ground and thigh. Not 1:1.

## Round 426 — rifle tilted to 20° (v0.440)

- Shape pass: gun-body Y rotation about the forearm-mount pivot 16°→20°, increasing the
  outward/diagonal slope; the mount, hand and forearm are unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`078e21a6…1269b872f`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Rifle reads more diagonal across the left side; stock still meets the mount. Not 1:1.

## Round 427 — rifle tilted to 24° (v0.441)

- Shape pass: gun-body Y rotation about the forearm mount 20°→24°, angling the barrel further
  outward/down; mount, hand and arm unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`83d7164e…3690cc725`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Rifle now sits diagonally across the left side; stock still reads as attached. Not 1:1.

## Round 428 — rifle tilted to 28° (v0.442)

- Shape pass: gun-body Y rotation about the forearm mount 24°→28°, angling the barrel further
  outward/down; mount, hand and arm unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e9322c66…e02e9b5b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Rifle sits at a clear diagonal across the left side; stock still meets the mount. Not 1:1.

## Round 429 — free arm brought in, elbow bent more (v0.443)

- Pose pass: `upper_arm_r` −16°→−14° (closer to the body) and `forearm_r` −18°→−22°
  (more forward); the hand stays forward without touching the thigh. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e9322c66…e02e9b5b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Free arm sits closer like the reference while the open hand angles forward. Not 1:1.

## Round 430 — rifle tilted to 32° (v0.444)

- Shape pass: gun-body Y rotation about the forearm mount 28°→32°, making the barrel more
  diagonal; mount, hand and arm unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fdc21188…20696160`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Rifle now reads strongly diagonal; stock still sits at the forearm mount. Not 1:1.

## Round 431 — free elbow bent to −26° (v0.445)

- Pose pass: `forearm_r` −22°→−26°; shoulder stays −14°. No geometry changes. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fdc21188…20696160`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Open hand lifts/advances slightly without contacting the thigh; pose reads more engaged.
  Not 1:1.

## Round 432 — free elbow bent to −30° (v0.446)

- Pose pass: `forearm_r` −26°→−30°; shoulder stays −14°. No geometry changes. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fdc21188…20696160`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Open hand advances a little further; still clears the thigh and reads as an open gesture.
  Not 1:1.

## Round 433 — rifle tilted to 36° (v0.447)

- Shape pass: gun-body Y rotation about the forearm mount 32°→36°, further increasing the
  diagonal hold; mount, hand and arm unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`99e75027…4fe37d0`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Rifle is strongly diagonal; stock still sits at the forearm mount without a visible gap.
  Not 1:1.

## Round 434 — gun 40° rejected; head pitch to −8° (v0.448)

- Test/pass: gun tilt 36°→40° put the muzzle at/over the hero's left frame edge, so it was
  returned to 36°. Head pitch then went −6°→−8° about neck z=4.0; the neck/collar were untouched.
  No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`12f9ff02…696ccb8ac6`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Downward gaze is stronger; the rifle stays inside the hero frame. The studio pose render
  crops the muzzle at this angle (view-only). Not 1:1.

## Round 435 — free fingers spread further in Y (v0.449)

- Detail pass: the Y-spread of right open-hand fingers 1.10→1.15 about the palm centre
  y −0.03; palm, thumb and gun hand unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e29d310f…3b584a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Open fingers are now more clearly splayed like the reference hand; joints stay joined. Not 1:1.

## Round 436 — finger curl deepened; studio views widened to FOV 40 (v0.450)

- Detail pass: right open-hand fingers curl 1° more per segment (lower `-(4+j)`, tip
  `-(7+j)`), keeping the 1.15 Y spread. Studio cameras `sandbox/mechR-cam.json` and
  `sandbox/mechR-pose-cam.json` went FOV 35°→40° so the 36° rifle muzzle is no longer cropped
  in rest/pose previews. Hero camera unchanged.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c725b084…435b1ce`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Fingers now curve slightly more; studio framing shows the complete rifle. Not 1:1.

## Round 437 — rifle returned to 38° now that studio views are wider (v0.451)

- Shape pass: with studio FOV at 40°, gun-body Y rotation went 36°→38°; the hero still shows
  the full muzzle (left edge ~15 px clear), so 38° is kept. Mount, hand and arm unchanged. No
  new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a1fd85f4…c406f3c`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Rifle is now slightly more diagonal and fully in frame in both studio and hero views. Not 1:1.

## Round 438 — helmet loft power softened to 3.3 (v0.452)

- Shape pass: the head shell loft power 4.0→3.3, rounding the dome while scale, pitch, head
  position and all face hardware stay unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`244e9413…16f6b9`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet dome is now visibly more rounded like the reference; brow/eyes still sit cleanly.
  Not 1:1.

## Round 439 — chest loft power softened to 4.6 (v0.453)

- Shape pass: the chest-section loft power 5.4→4.6, rounding the pec slab edges while chest
  width/depth, core and attachments stay unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fa2baec8…90aa4249`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Chest corners are more rounded, closer to the reference's curved pec shell; core still seats
  cleanly. Not 1:1.

## Round 440 — shoulder main/top shells softened to power 3.6 (v0.454)

- Shape pass: pauldron main power 4.4→3.6 and top shell power 4.0→3.6; outer shell stays
  3.5, vents/trim/latches/scale/tilt unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`23a61afa…0001acbb`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pads are now less cubic; vents and top trim still sit on the shells. Not 1:1.

## Round 441 — thigh/shin loft powers softened to 4.0 (v0.455)

- Shape pass: thigh loft power 4.8→4.0 and shin loft power 4.6→4.0; plates, knee parts,
  joints, scales and all hardware unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`34b001ec…94d61d39`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Leg shells are rounder; knee/guard hardware still seats cleanly. Not 1:1.

## Round 442 — upper-arm frame/forearm powers softened to 4.0 (v0.456)

- Shape pass: upper-arm frame loft power 4.8→4.0 and forearm red loft power 4.8→4.0;
  arm plates, joints, hands and pose unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`7e0c1582…3c126464`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Arm shells are rounder; plates and elbow joints still read cleanly. Not 1:1.

## Round 443 — chest loft power softened to 4.0 (v0.457)

- Shape pass: chest-section loft power 4.6→4.0; chest width/depth, core and hardware unchanged.
  No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`31c7ca3e…31072acc`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pec shell is rounder still; core and collar still down cleanly. Not 1:1.

## Round 444 — shoulder main/top shells softened to power 3.2 (v0.458)

- Shape pass: pauldron main and top shell powers 3.6→3.2; outer shell stays 3.5, vents, trim,
  latch, tilt and scale unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a157bf28…1aa99fa`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pads are rounder and read more like curved shells; vents/trim still seat cleanly. Not 1:1.

## Round 445 — shoulder outer shell softened to power 3.2 (v0.459)

- Shape pass: `pad_outer_shell_*` power 3.5→3.2 to match the main/top shells; cuts, vents,
  trim and tilt unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`7dade1e6…5992f85b`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Outer pad caps now curve with the main shells; vents/cutouts stay seated. Not 1:1.

## Round 446 — foot/toe bevels increased (v0.460)

- Shape pass: `foot_*` bevel 0.08→0.10, `toe_*` 0.06→0.08, toe ridge and heel cap
  0.03→0.04; position, size, sole, cleats and tread unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`4fdd7906…43702887`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Foot/toe edges are rounder; sole still sits on the ground and treads remain. Not 1:1.

## Round 447 — red paint ORM made more matte (v0.461)

- Material pass: the paint roughness/metallic scalars are driven by `red_wear_orm.png`; ORM
  base roughness went 0.49→0.56 and base metallic 0.20→0.16, with the scalar values restored
  to 0.50/0.28. Both wear PNGs were regenerated. No geometry/new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c121c764…2dc07082`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Red paint reads more like aged matte lacquer; chips still pick up metal specular. Not 1:1.

## Round 448 — red base shifted toward a muted brick (v0.462)

- Material pass: `red_wear.py` base red (0.59,0.15,0.095)→(0.55,0.18,0.115), slightly darker
  and less saturated; wear maps regenerated. No geometry/new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`d01f5fb1…17f57f0eb`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Red paint now sits closer to the reference's muted brick red; metal chips still read. Not 1:1.

## Round 449 — shoulder shells tilted to 14° (v0.463)

- Shape pass: pad shell tilt 13°→14° while top caps and top trim stay 10°; the inner latch
  grows slightly and still reads as hardware. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`3a5ba6b0…78d3ca76a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pad slope is closer to the reference wedge shoulder; 14° remains just short of the latch
  dominating. Not 1:1.

## Round 450 — shoulder shells tilted to 15° (v0.464)

- Shape pass: pad shell tilt 14°→15° while top caps/trim stay 10°; the inner latch remains
  readable as hardware. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`f95b2cae…b45f3c7`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder slope is closer still; 15° approaches the point where the latch would dominate.
  Not 1:1.

## Round 451 — free hand scaled 10% about the wrist (v0.465)

- Proportion pass: free-hand `hand_*`/`finger_*`/`thumb_*` parts scaled uniformly by 1.10
  about the wrist pivot (x 1.10, z 1.927), making the open hand read larger like the
  reference. Wrist guard/rings, forearm and gun hand unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`bfe35f49…fb9f1722`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Open palm/fingers are larger and more prominent; wrist still meets the hand and the thigh
  clearance remains. Not 1:1.

## Round 452 — wear map density increased one step (v0.466)

- Material pass: scattered chips 200→220, scuff clusters 55→65, scratches 180→220, specks
  430→480, and large cluster count 20→22; base colour and ORM logic otherwise unchanged. Wear
  PNGs regenerated. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`d493a614…2364fe6`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Chips and scratches are denser, closer to the reference's heavily worn paint. Not 1:1.

## Round 453 — helmet narrowed and heightened (v0.467)

- Proportion pass: head scale (1.53,1.53,1.42)→(1.35,1.35,1.46), about 12% narrower and 3%
  taller relative to the body; head position, −8° pitch and face hardware unchanged. No new
  parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fdf16ff2…50cb04e2c`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Head now reads smaller/taller under the shoulder mass, closer to the reference's head/shoulder
  ratio; neck still seats cleanly. Not 1:1.

## Round 454 — shoulder pad group compressed 12% in Z (v0.468)

- Proportion pass: after tilt, each `pad_*` part gets a Z-scale 0.88 about z=3.55 (same
  shoulder axis), shortening the tall silo-like pads while width, tilt and vents stay. No new
  parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0563516f…bb5c7bc`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pads now sit lower/shorter over the shoulder, exposing more inner mechanics and reading less
  like vertical silos. Not 1:1.

## Round 455 — gun elbow bent to −28° (v0.469)

- Pose pass: `forearm_l` −24°→−28°, folding the gun arm closer to the torso; upper arm stays
  −16° and gun tilt remains 38°. No geometry changes. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0563516f…bb5c7bc`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Rifle stock sits closer to the waist/chest; muzzle still clears ground and frame. Not 1:1.

## Round 456 — chest core bezel/rings/glow shrunk in XZ (v0.470)

- Proportion pass: `core_bezel`, `core_ring`, `core_outer_ring`, `core_glow`, `core_hot` and
  `core_bolt_*` scaled 0.88 in X/Z about z=3.40; core keys, brackets and pipes unchanged.
  No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e57d53b4…edc60584`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Central light/ring reads smaller against the pec plates, closer to the reference's core
  proportion; brackets still frame it. Not 1:1.

## Round 457 — helmet narrowed further in XY (v0.471)

- Proportion pass: head scale (1.35,1.35,1.46)→(1.18,1.18,1.46), narrowing XY by about 13%
  while keeping height; head position, −8° pitch and face hardware unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`fe0d0b00…1899a769a`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Head is now smaller/taller relative to the shoulder mass, closer to the reference's head
  ratio; neck/collar still seat cleanly. Not 1:1.

## Round 458 — free hand scale eased back to 1.05 (v0.472)

- Proportion correction: the free-hand post-scale went 1.10→1.05 about the wrist, trimming
  ~5% after the head/shoulder proportions changed; fingers/curl/spread and wrist unchanged.
  No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`61b1006d…745d2846`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Open hand is now closer to head/forearm scale while still clearly splayed. Not 1:1.

## Round 459 — free shoulder brought in to −12° (v0.473)

- Pose pass: `upper_arm_r` −14°→−12°, bringing the free hand slightly closer to the body;
  elbow stays −30°, hand scale 1.05 and all fingers unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`61b1006d…745d2846`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Free arm sits closer like the reference while the open hand still clears the thigh. Not 1:1.

## Round 460 — shortened pad shells tilted to 16° (v0.474)

- Shape pass: pad shell tilt 15°→16° while caps/trim remain 10°. Because the group is already
  Z-compressed 0.88, the exposed latch stays comparable to the pre-compression 15° look. No
  new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`66d1fcc3…46997a5d`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder slope is stronger again while keeping the shorter pad height. Not 1:1.

## Round 461 — chest section narrowed 3% (v0.475)

- Proportion pass: chest-section X scale 1.00→0.97; shoulder pads, head and limbs unchanged
  so the pads read a little more dominant. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c20ab9df…7edbbd5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Chest broadness is closer to the reference ratio while collar/ports stay seated. Not 1:1.

## Round 462 — chest section narrowed to 0.94 X (v0.476)

- Proportion pass: chest-section X scale 0.97→0.94 (about 6% narrower than full width);
  collar/ports/pads unchanged. No new parts.
- Model remains **1170** parts; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`3596a668…dcdcf8dd`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Chest-to-pad ratio is closer to the reference; ports/collar still align. Not 1:1.

## Round 463 — rifle tilt reduced to 24° (v0.477)

- Shape correction: gun-body Y rotation 38°→24°, letting the muzzle hang more vertically as
  in the reference instead of stretching toward the hero's left edge. Arms/mount unchanged.
  No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`48f2712d…28838d2`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Rifle now hangs more vertically across the left side; stock still meets the mount. Not 1:1.

## Round 464 — red base darkened a further ~9% (v0.478)

- Material pass: `red_wear.py` base red (0.55,0.18,0.115)→(0.50,0.15,0.100); wear maps
  regenerated; matte ORM and wear counts unchanged. No geometry/new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`08a9039a…2ca4bdce`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Paint reads deeper, closer to the reference's dark brick; chips remain bright metal. Not 1:1.

## Round 465 — rifle tilt reduced to 20° (v0.479)

- Shape correction: gun-body Y rotation 24°→20°, hanging the rifle closer to vertical as in
  the reference; arm/mount/hand unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e1c5b6ce…70842bc1`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Muzzle points more downward; stock still meets the mount and clears the ground. Not 1:1.

## Round 466 — pad shells tilted to 17°; finger-thickening test reverted (v0.480)

- Test/pass: a finger X-thickness test (1.12 about the hand centre) exposed gaps between
  finger armor and joints, so it was fully reverted. Pad shells then went 16°→17° with caps
  and top trim still at 10°. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e494736c…cf31cf`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pad slope is closer to the reference wedge; the inner latch is at its readable limit. Fingers
  remain as in Round 465. Not 1:1.

## Round 467 — shoulder pad group narrowed 3% in X (v0.481)

- Proportion pass: each `pad_*` group scaled X 0.97 about x=±1.03 after the Z compression/tilt;
  height, tilt and vents unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`4e9ef704…03fc3335`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Shoulder mass eases in with the narrower chest; arm gaps remain clean. Not 1:1.

## Round 468 — hip skirt group narrowed 4% in X (v0.482)

- Proportion pass: `hip_skirt_*` group scaled X 0.96 about x=±0.47 after the existing −8°
  skirt rotation; central codpiece, thighs and joints unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`47bf71a3…4da9b1`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Hips read a little narrower under the waist; skirt-to-thigh gap stays clean. Not 1:1.

## Round 469 — thigh groups narrowed 4% in X (v0.483)

- Proportion pass: `thigh_*` groups (main shell, plates, bolts) scaled X 0.96 about their
  centers x=±0.54; knees, shins and hip skirts unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`3f5dd9b8…5ec050`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Thighs lean down slightly against the shortened hip skirts; knee joints still seat. Not 1:1.

## Round 470 — shin/calf groups narrowed 4% in X (v0.484)

- Proportion pass: `shin_*`/`calf_*` groups scaled X 0.96 about their centers x=±0.54;
  knees, ankles and feet unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`1b9885e3…3495a29c`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Lower legs are slimmer under the knee, closer to the reference's tapered shin; guards remain
  seated. Not 1:1.

## Round 471 — foot group narrowed 4% in X (v0.485)

- Proportion pass: foot/sole/toe/heel/instep group scaled X 0.96 about x=±0.54; ankle
  hardware unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`91819b69…d30af00c2`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Feet sit a little slimmer under the ankles; sole/tread stay grounded. Not 1:1.

## Round 472 — restore bulk: undo recent width reductions (v0.486)

- Proportion correction after side-by-side review: the reference is stocky and the recent
  narrow passes had made the model lanky. Restored head XY 1.18→1.35, chest X 0.94→1.00,
  pad X 0.97→1.00, hip skirt X 0.96→1.00, thigh X 0.96→1.00, shin/calf X 0.96→1.00 and foot
  X 0.96→1.00. Lighting, paint, tilts, Z compressions and poses unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`a02f8e0f…e4a5e432`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Body mass reads closer to the reference's wide chassis; gaps remain clean. Not 1:1.

## Round 473 — head raised 4 cm to expose the neck (v0.487)

- Shape pass: non-neck head translation z 0.02→0.06, raising the helmet 4 cm and revealing
  more of the black neck bellows; head XY scale 1.35, −8° pitch, y −0.06 unchanged. No new
  parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`6905e2c0…d0dcbe56`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet now sits higher; neck reads as a distinct joint like the reference. Not 1:1.

## Round 474 — head raised another 3 cm (v0.488)

- Shape pass: non-neck head z 0.06→0.09, revealing more neck bellows; XY 1.35, −8° pitch and
  y −0.06 unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`4e898e1a…cc62c44`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Neck/head separation is clearer; collar still cradles the neck. Not 1:1.

## Round 475 — head scale restored to 1.47 XY (v0.489)

- Proportion pass: head scale (1.35,1.35,1.46)→(1.47,1.47,1.44), restoring about 9% width
  after the bulk restoration; head height (0.09), pitch and y unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`4fcedb68…807d0753`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet/neck balance now reads closer to the reference's head-to-shoulder ratio. Not 1:1.

## Round 476 — head narrowed and heightened (v0.490)

- Proportion pass: head scale (1.47,1.47,1.44)→(1.35,1.35,1.55), about 8% narrower and 8%
  taller, to match the reference's tall helmet; head height 0.09, pitch and y unchanged. No
  new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`f9acb979…3ecdc828d`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet is now taller/narrower, matching the reference's head silhouette better. Not 1:1.

## Round 477 — shoulder pad height eased back to 0.94 Z (v0.491)

- Shape pass: pad group Z compression 0.88→0.94 about z=3.55 (about 7% taller after
  compression); tilt, width and vents unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`ebe6f51f…41d6bee6`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pads regain mass; the top latch is still exposed at 17°. Not 1:1.

## Round 478 — shoulder pad Z compression fully removed (v0.492)

- Shape pass: pad group Z scale 0.94→1.00 about z=3.55; the pads regain their original height
  while keeping the 17° tilt, 0.97 X group scale and vents. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`b5608dbd…91c284f76`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pads now read as full-height wedge shells; latch stays exposed at 17°. Not 1:1.

## Round 479 — red base darkened another ~6% (v0.493)

- Material pass: `red_wear.py` base red (0.50,0.15,0.100)→(0.47,0.14,0.095); wear maps
  regenerated. Matte ORM and wear counts unchanged. No geometry/new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`96d2334e…6dea7180`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Red paint is deeper and closer to the reference's dark brick under the same lighting. Not 1:1.

## Round 480 — wear maps denser again (v0.494)

- Material pass: clusters 22→24, scattered 220→240, scuffs 65→75, scratches 220→250, specks
  480→520; wear maps regenerated. Base colour and ORM logic unchanged. No geometry/new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`988b4178…f70fd6ab`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Wear density is closer to the reference's heavily used finish. Not 1:1.

## Round 481 — shoulder pad loft powers raised to 3.6 (v0.495)

- Shape pass: pad main/top/outer loft powers 3.2→3.6, giving harder panel edges while keeping
  the full-height, 0.97-X, 17° shells and vents. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`b2ef6a51…7c2a80d5`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Pads read as faceted wedge shells rather than soft cylinders; hardware still fits. Not 1:1.

## Round 482 — chest loft power hardened to 4.4 (v0.496)

- Shape pass: chest loft power 4.0→4.4, giving harder pec panel edges; shell width/depth, core,
  ports and pads unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`9580cb68…33d3ea828`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Chest reads more faceted/hard-surface; core and ports stay clean. Not 1:1.

## Round 483 — limb loft powers hardened to 4.4 (v0.497)

- Shape pass: upper-arm frame, forearm, thigh and shin loft powers 4.0→4.4, making the limb
  shells consistent with the newly hardened chest/pads; all dimensions and plates unchanged.
  No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`604d7320…716aa83d9`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Limbs read as harder plated shells, closer to the reference's panel look; guards still seat.
  Not 1:1.

## Round 484 — helmet loft power hardened to 3.6 (v0.498)

- Shape pass: head shell loft power 3.3→3.6, matching the limb/chest hardening; head scale,
  height, pitch and face hardware unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`98d3540b…5bea890f7`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Helmet is now more faceted, matching the rest of the hard-surface shell. Not 1:1.

## Round 485 — side-view verification; side camera added (v0.499)

- Verification: added `sandbox/mechR-side-cam.json` (gun-side profile) and rendered
  `sandbox/mechR-side.png` with the same studio lighting as the pose. No geometry change.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` remains
  **1198 parts**. Side check shows shoulder pad, gun arm, back mounts, hip skirt and ankle/foot
  connectivity clean; no floating shells or visible gaps. Strict eval/render prior results
  unchanged.
- This is an evidence artifact for the long 1:1 pass, not a completion claim.

## Round 486 — free fingers curled another 2° per joint (v0.500)

- Detail pass: right open-hand finger lower segments `-(6+j)` and tip segments `-(9+j)`
  (each 2° deeper than Round 436); spread, scale and thumb unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`8ae4bed7…7a7cedd`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Open hand now closes into a more claw-like curve like the reference; finger joints stay
  connected. Not 1:1.

## Round 487 — collar group narrowed 8% in X (v0.501)

- Proportion pass: `collar_*` group scaled X 0.92 about x=0 after the existing 3 cm drop;
  collar height, head position and chest mounts unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`d647d7b1…1aa22df0`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Collar mass is slimmer around the neck; hose/clamp attachment still holds. Not 1:1.

## Round 488 — overcast warm sky pass (v0.502)

- Environment pass: `desert_sky.py` zenith (0.16,0.38,0.95)→(0.27,0.31,0.42), horizon
  (0.90,1.02,1.20)→(1.04,0.97,0.85), cloud threshold (0.22,1.02)→(0.10,0.95), cloud colour
  warmed to (2.35,2.22,2.05), sun warmed to (1.00,0.78,0.52). Sky HDR regenerated and hero
  re-rendered. Model geometry unchanged.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  Sky generation exit 0; hero eval/render exit 0. Cloud/overcast mood is closer to the
  reference while the red paint stays readable. Not 1:1.

## Round 489 — back-view verification (v0.503)

- Verification: added `sandbox/mechR-back-cam.json` and rendered the back profile locally.
  The dark area between the shoulder blades is the `backpack` (0.82×0.28×0.60) rendered in
  `red_dark`, with vent backing/bars, not a hole; both fuel cylinders, back shoulder mounts,
  low-back plate, hip skirts and rear legs are connected. No geometry change.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  Back render exit 0; prior strict eval/renders unchanged. Evidence artifact only.

## Round 490 — backpack shell changed to red_mid (v0.504)

- Material pass: `backpack` main shell `red_dark`→`red_mid`; the back-lit render confirms
  the dark center is its large vent backing/bars, not a hole. No geometry change.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  Rest/pose/front hashes unchanged (`d647d7b1…`, `75f56172…`); back view uses mirrored lamps
  for a fair read. Eval/renders exit 0.
- Backpack reads as red structure rather than a black cavity under back lighting. Not 1:1.

## Round 491 — chest section narrowed 3% again (v0.505)

- Proportion pass: chest X scale 1.00→0.97 with bulk/limbs/head/pads unchanged; shoulder mass
  reads slightly more dominant. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`34dfada5…47b19d49d`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts** (1169 mech + 29 env); the 1024 hero and local
  comparison were rebuilt; eval and render exit 0. Front and side views were checked.
- Chest/shoulder ratio is closer to the reference; collar/ports still seat. Not 1:1.

## Round 492 — hero light adjusted; reproducible hero script added (v0.506)

- Lighting pass: hero key 2.15→2.35, exposure −0.80→−0.72, white balance 5100→5300; sky and
  model unchanged. Added `tools/render_mech_hero.sh` with the exact eval/render command.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  The new script runs eval_exit=0 and render_exit=0; the brighter key restores paint/chip
  detail under the overcast sky. Not 1:1.

## Round 493 — sky blue gaps and brighter clouds (v0.507)

- Environment pass: zenith (0.27,0.31,0.42)→(0.22,0.38,0.68), horizon→(1.05,1.00,0.90),
  cloud threshold (0.10,0.95)→(0.14,0.98), clouds→(2.45,2.35,2.20), sun→(1.00,0.80,0.55).
  HDR regenerated and hero rebuilt via `tools/render_mech_hero.sh`. Model unchanged.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  Sky generator and hero script both exit 0; hero eval/render exit 0.
- Background now has blue breaks and brighter warm clouds like the reference; model counts and
  geometry untouched. Not 1:1.

## Round 494 — lower chest/ab transition plates brightened to red (v0.508)

- Material pass: `chest_low` and `ab_transition` `red_dark`→`red`, letting the red lower-chest
  V read like the reference instead of blending into black; shapes/sizes unchanged. No new
  parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`0c78ca2e…39d2222`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; hero re-rendered via tracked script (exit 0).
- Lower-chest V is more visible while black rib mechanics stay exposed. Not 1:1.

## Round 495 — hero camera widened to FOV 42° (v0.509)

- Camera pass: `sandbox/mechR-desert-cam.json` fov 39°→42°, reducing the figure by about 8%
  in frame to match the reference's more open sky/dune composition. Model and lights
  unchanged.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  Hero script eval/render exit 0; muzzle and feet remain inside the frame.
- Composition reads less cramped, closer to the reference's figure-to-environment ratio. Not 1:1.

## Round 496 — helmet scaled down to 1.20/1.45 (v0.510)

- Proportion pass: head (1.35,1.35,1.55)→(1.20,1.20,1.45), about 11% narrower and 6%
  shorter; head height offset, pitch and neck unchanged. With the restored bulk, the head is
  now closer to the reference's head-to-shoulder ratio. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`c2f9e615…6e82254`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; hero re-rendered via tracked script (exit 0).
- Head reads small under the wide shoulders; neck still seats. Not 1:1.

## Round 497 — helmet scale set to 1.30/1.52 (v0.511)

- Proportion pass: head (1.20,1.20,1.45)→(1.30,1.30,1.52), an 8% width / 5% height
  compromise after comparing the two extremes; existing XY/Z proportions and neck/pitch
  unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`b9ea4d2e…f4c5e2c`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; hero re-rendered via tracked script (exit 0).
- Helmet sits at the measured mid-point under the shoulder mass; neck fits. Not 1:1.

## Round 498 — knee guard outline enlarged 8% (v0.512)

- Detail pass: `knee_pts` scaled 1.08 about the knee centre (width 0.46→0.50, height
  0.48→0.52); cutout/bolts/positions unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`75c8045d…5f7fab63`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; hero re-rendered via tracked script (exit 0).
- Kneecaps read larger against the thigh/shin; guards still seat on the joint. Not 1:1.

## Round 499 — four-view turnaround sheet (v0.513)

- Verification: added `tools/make_mech_turnaround.py`, which composes current front/pose,
  gun-side, back and hero renders into `sandbox/mechR-turnaround.png`. Side and back were
  re-rendered against the latest knee/head/collar/chest changes. No model geometry change.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  The sheet shows no new holes or broken joints; current back view uses the back-lit setup.
- Evidence artifact for the ongoing 1:1 pass; not a completion claim.

## Round 500 — cloud detail and contrast increased (v0.514)

- Environment pass: cloud noise weights 9.0→0.50 and 3.5→0.25, cloud shade 0.70/0.30→
  0.65/0.35; zenith/horizon/cloud colours unchanged. HDR regenerated; hero re-rendered.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  Sky/hero script exit 0; picture retains blue breaks and warmer clouds with more structure.
- Not 1:1.

## Round 501 — pelvis front/codpiece group reduced 8% (v0.515)

- Proportion pass: `pelvis_front` and `codpiece_*` scaled X/Z 0.92 about z=2.20; hip skirts,
  thighs and pelvis side plates unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`8b5eabfd…b4d6035`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; hero re-rendered via tracked script (exit 0).
- Center groin plate is less dominant; leg root still covered. Not 1:1.

## Round 502 — finger cross-sections thickened ~12% (v0.516)

- Detail pass: finger lower/tip boxes and their armors/pads widened in X/Y at creation (e.g.
  0.078/0.055→0.088/0.062), keeping centres and joints unchanged; both hands. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`96463a10…f2ed872`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; hero re-rendered via tracked script (exit 0).
- Fingers are chunkier and still read as jointed segments; palm/thumb unchanged. Not 1:1.

## Round 503 — thumb cross-sections thickened ~12% (v0.517)

- Detail pass: thumb base/tip and armor pads widened in X/Y at creation (e.g. 0.095/0.075→
  0.108/0.085), matching the Round-502 fingers; joints/positions unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`56f21357…9a61dca223`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; hero re-rendered via tracked script (exit 0).
- Thumb reads heavier and matches the claw; palm/wrist unchanged. Not 1:1.

## Round 504 — thumb tip curls 6° further (v0.518)

- Detail pass: right thumb tip post-rotation −10°→−16° (total tip bend about 31° with the
  built-in −15°); thumb base/pad/position unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`cdf8f407…92852c4`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; hero re-rendered via tracked script (exit 0).
- Thumb hooks inward more like the reference claw; still clears palm/index. Not 1:1.

## Round 505 — glowing eyes enlarged ~20% (v0.519)

- Detail pass: `eye_*` box (0.10,0.028,0.028)→(0.12,0.028,0.034), about +20% X/Z; position,
  material and 26° cant unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`e2225759…24deec75`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; hero re-rendered via tracked script (exit 0).
- Eye slits read wider/brighter in front; brow and mouth still clear. Not 1:1.

## Round 506 — end-of-window audit (v0.520)

- Re-rendered current gun-side and back, rebuilt the four-view turnaround with the latest
  hands/eyes/codpiece; sheet and front pose hash checked. No geometry change.
- Current invariants: model **1170 parts**; rig **16 joints / 1169 driven**; `desert.pipe`
  **1198 parts** (1169 mech + 29 env). Front/pose, strict eval and tracked hero script were
  last verified at Round 505.
- Known gaps to 1:1: hand/palm simplification, face/helmet sculpt, shoulder-pad wedge shape,
  panel-line density, simplified pelvis/abdomen, procedural clouds/ground rather than concept
  painting. The model remains a blockout; goal stays active.

## Round 507 — hero output raised to 2048 (v0.521)

- Presentation pass: `mechR-desert-cam.json` output 1024²→2048² (FOV/eye/target unchanged).
  `tools/render_mech_hero.sh` now writes a 2048² hero; comparison still resizes for layout.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  Hero script eval/render exit 0; 2048×2048 output confirmed.
- No geometry change; high-resolution proof for the final image.

## Round 508 — helmet crest ridge enlarged (v0.522)

- Detail pass: `crest_ridge` (0.04,0.28,0.06)→(0.05,0.32,0.10); centre z unchanged, base
  crest unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**. A fresh unrigged preview
  matches the rigged rest render (`845f6d45…cda79d9da`); strict eval, rest and stride renders
  exit 0. `desert.pipe` remains **1198 parts**; 2K hero re-rendered (exit 0).
- Top fin reads taller/longer; helmet still seats in collar. Not 1:1.

## Round 509 — final-window turnaround refresh (v0.523)

- Re-rendered gun-side/back and rebuilt the four-view sheet with the larger crest and 2K
  hero; no geometry change.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  Turnaround hash 27ac4227…43bdc4f7. All recent strict eval and renders remained green.
- Known 1:1 gaps unchanged (hand/palm, face sculpt, pad wedge, panel density, pelvis/abdomen,
  procedural environment). Goal remains active.

## Round 510 — consolidated view-render script (v0.524)

- Tooling: added `tools/render_mech_views.sh`, which renders rest, pose/front, gun side,
  back (back-side lamps) and the 2K hero in one pass. Same cameras/lights as the validated
  probes; no geometry change.
- A full run exits 0 for rest/pose/side/back/eval/render/hero; fresh preview equals rigged
  rest (`845f6d45…cda79d9da`), pose `0e7673b5…2f5144d98`; turnaround rebuilt.
- Model **1170 parts**; rig **16 joints, 1169 driven**; `desert.pipe` **1198**. Goal active;
  known gaps unchanged.

## Round 512 — upper-chest circular ports enlarged (v0.525)

- Detail pass: `pec_port_frame` radius 0.085→0.100 and `pec_port_ring` 0.055→0.065 at the
  existing upper-chest positions; materials and centres unchanged. No new parts.
- Model remains **1170 parts**; rig **16 joints, 1169 driven parts**; `desert.pipe` **1198**.
  The consolidated view script exits 0 for rest/pose/side/back/eval/render/hero; preview and
  rest match (`e0fad82e…cc70fe0`). 2K hero and turnaround refreshed.
- Window 512 ends here with the objective still **active**: this remains a blockout, far from
  1:1. Known gaps: hand/palm, face/helmet sculpt, shoulder-pad wedge, panel-line density,
  pelvis/abdomen simplification, procedural sky/ground. Do not mark complete.

## Round 513 — thigh/shin shells widened 4% (v0.526)

- New window (goal resumed after the 512-round limit). Proportion pass: thigh and shin shells
  X scale 1.00→1.04 about each leg centre; no new parts.
- Model **1170 parts**; rig **16 joints, 1169 driven**; `desert.pipe` **1198**. Preview equals
  rigged rest (`644976a8…e613938`); strict eval, full view script and 2K hero exit 0. Legs read
  stockier against the torso; knee/ankle joins still seat. Not 1:1; goal active.

## Round 514 — main pauldron cap flattened/hardened (v0.527)

- Shape pass: main `pauldron_*` cap `h_bump` 0.10→0.06 and power 3.6→4.0; top cap, outer shell,
  vents and latch hardware unchanged. No new parts.
- Model **1170 parts**; rig **16 joints, 1169 driven**; `desert.pipe` **1198**. Preview equals
  rigged rest (`811f346d…e3650cb0a`); strict eval, full views and 2K hero exit 0. Pads read
  flatter and more plate-like against the collar. Not 1:1; goal active.

## Round 515 — all pauldron parts unified at 20° roll (v0.528)

- Pose/shape pass: pad group roll 17°→20° for all parts, including the former 10° top cap and
  face trim top; no split angle, so the lid gap closes. No new parts.
- Model **1170 parts**; rig **16 joints, 1169 driven**; `desert.pipe` **1198**. Preview equals
  rigged rest (`8c8a46fc…4359e7e7f`); strict eval, full views and 2K hero exit 0. Shoulder pads
  read as a more continuous downward wedge; latch/vent hardware still seats. Not 1:1.

## Round 516 — lower chest section narrowed (v0.529)

- Shape pass: chest loft widths at z=3.00/3.14/3.34 reduced 0.64→0.60, 0.66→0.62,
  0.80→0.76; upper chest, core, shoulders and abdomen parts unchanged. No new parts.
- Model **1170 parts**; rig **16 joints, 1169 driven**; `desert.pipe` **1198**. Preview equals
  rigged rest (`0e64bc25…d0660b1dd0`); strict eval, full views and 2K hero exit 0. Lower torso
  tapers more into the waist; pec plates still seat. Not 1:1; goal active.

## Round 517 — helmet raised to 1.36/1.58 (v0.530)

- Proportion pass: head scale 1.30/1.30/1.52→1.36/1.36/1.58, a small +4.6% width / +3.9%
  height correction under the larger pads; height offset/pitch/neck unchanged. No new parts.
- Model **1170 parts**; rig **16 joints, 1169 driven**; `desert.pipe` **1198**. Preview equals
  rigged rest (`21126551…9637ccc1`); strict eval, full views and 2K hero exit 0. Head reads
  less dwarfed by the 20° pads. Not 1:1; goal active.

## Round 518 — remove raised pad lip hardware (v0.531)

- Detail pass: removed `pad_lip_*` (2 parts, the protruding C/latch ring at the inner pad top);
  retained `pad_top` cap and its vents after confirming they otherwise float. No new parts.
- Model **1168 parts**; rig **16 joints, 1167 driven parts**; `desert.pipe` **1196** (1167 mech
  + 29 env). Preview equals rigged rest (`8ee97dd8…93266718`); strict eval and full views exit
  0. Shoulder tops read cleaner; no C-ring. Not 1:1; goal active.

## Round 519 — shoulder pad group narrowed 5% in X (v0.532)

- Proportion pass: all pad parts scale X 1.00→0.95 about the shoulder pivot (x=±1.03),
  reducing total shoulder span while keeping the 20° roll and hardware; no new parts.
- Model **1168 parts**; rig **16 joints, 1167 driven**; `desert.pipe` **1196** (1167 mech +
  29 env). Preview equals rigged rest (`93b5f7d9…d4043ca5915`); strict eval, full views and
  2K hero exit 0. Shoulder silhouette is less broad. Not 1:1; goal active.

## Round 520 — fix mirrored pad side matching (v0.533)

- Bug fix: the pad and hip-skirt mirror passes used `"_l" in name`, which also matched `_lower`.
  Right-side `pad_lower_*` / `pad_lower_rear_*` and `hip_skirt_lower_r` were therefore rotated
  about the opposite shoulder pivot. The detached vent/guard cluster beside the right shoulder
  was this group, not missing hardware. Side detection now uses `_l` at the end of the name
  (optionally with a digit suffix); all other pad and hip-skirt parts are unchanged.
- Model **1168 parts**; rig **16 joints, 1167 driven**; `desert.pipe` **1196** (1167 mech +
  29 env). Preview equals rigged rest (`fa37cf87…ec03e82e`); strict eval, full views and 2K
  hero exit 0. Right pad hardware sits flush again; no floating pieces. Not 1:1; goal active.

## Round 521 — lower the helmet crest and roof block (v0.534)

- Detail pass: `crest_ridge` 0.32×0.10 → 0.30×0.055, dropped to z=4.38; `crest_base` height
  0.10 → 0.08, dropped to z=4.29. The top fin that made the head read as a horned cap is gone
  and the helmet dome is the highest point. Head scale, tilt, face and all other parts unchanged.
- Model **1168 parts**; rig **16 joints, 1167 driven**; `desert.pipe` **1196** (1167 mech +
  29 env). Preview equals rigged rest (`f4123d3d…d3786125`); strict eval, full views and 2K
  hero exit 0. Helmet top reads rounder. Not 1:1; goal active.

## Round 522 — slim the helmet brow ledge (v0.535)

- Detail pass: `brow` 0.37×0.14×0.075 → 0.34×0.11×0.055 at y=-0.19, z=4.225; `visor_hood`
  0.34×0.10×0.05 → 0.32×0.07×0.035 at y=-0.285, z=4.175. The overhanging cap above the eyes is
  thinner, so the dome and faceplate read more continuously. No new parts.
- Model **1168 parts**; rig **16 joints, 1167 driven**; `desert.pipe` **1196** (1167 mech +
  29 env). Preview equals rigged rest (`dea5ff2b…618f7e06`); strict eval, full views and 2K
  hero exit 0. Not 1:1; goal active.

## Round 523 — hexagonal chest core frame (v0.536)

- Detail pass: the round `core_outer_ring` torus is replaced by a flat-top hexagonal
  `core_hex_frame` (outer radius 0.30, 0.205 bore, 0.11 thick, 0.02 bevel) with a new
  `hex_ring_xz()` helper. The inner `core_ring`, glow, six bolts and bezel are unchanged.
  The chest core now reads as a hexagonal housing instead of a second circle.
- Model **1168 parts** (one ring swapped, not added); rig **16 joints, 1167 driven**;
  `desert.pipe` **1196** (1167 mech + 29 env). Preview equals rigged rest
  (`ffe30b34…0eea9a42`); strict eval, full views and 2K hero exit 0. Not 1:1; goal active.

## Round 524 — dark-red faceplate (v0.537)

- Material pass: `faceplate` changed from `frame` to `red_dark`, so the face reads as a red
  mask with black eye sockets, mouth vent and chin vent instead of one large dark block.
  Geometry and all other head parts unchanged; no new parts.
- Model **1168 parts**; rig **16 joints, 1167 driven**; `desert.pipe` **1196** (1167 mech +
  29 env). Preview equals rigged rest (`b145b4d2…3a4722c1`); strict eval, full views and 2K
  hero exit 0. Not 1:1; goal active.

## Round 525 — clean up red paint wear density (v0.538)

- Surface pass in `red_wear.py`: chip clusters 24→18, scattered chips 240→150, scuffs
  75→60, scratches 250→180, specks 520→380. Chipped-metal base 0.45→0.36 grey, chip
  roughness 0.32→0.40 and chip metallic 0.74→0.62, so bare-metal spots stop reading as
  white dots under the key lights. No geometry change.
- Model **1168 parts**; rig **16 joints, 1167 driven**; `desert.pipe` **1196** (1167 mech +
  29 env). Preview equals rigged rest (`6f2c43c1…5bd624`); strict eval, full views and 2K
  hero exit 0. Red panels read cleaner with wear still present. Not 1:1; goal active.

## Round 526 — widen and lengthen the feet (v0.539)

- Proportion pass: the foot group (`boot_`, `sole_`, `toe_`, `heel_`, `foot_`, `instep_`)
  scales X 1.08 / Y 1.06 about each foot center instead of 1.00. Boots now overhang the
  shin edges more and the toe/heel reach reads heavier, matching the planted stance better.
  Ankles, shins and ground untouched; no new parts.
- Model **1168 parts**; rig **16 joints, 1167 driven**; `desert.pipe` **1196** (1167 mech +
  29 env). Preview equals rigged rest (`b17a2d5a…0fccce8`); strict eval, full views and 2K
  hero exit 0. Not 1:1; goal active.

## Round 527 — round the shoulder shell sections (v0.540)

- Shape pass: cross-section exponent of the three shoulder shells lowered — main
  `pauldron` 4.0→3.2, `pad_top` 3.6→3.2, `pad_outer_shell` 3.6→3.2. The superellipse
  corners soften while the width/depth extents and the 20° roll stay put. Pad vents,
  trims and guards still seat. No new parts.
- Model **1168 parts**; rig **16 joints, 1167 driven**; `desert.pipe` **1196** (1167 mech +
  29 env). Preview equals rigged rest (`a4be66fe…2c65c9af`); strict eval, full views and
  2K hero exit 0. Shoulder caps read less slab-like. Not 1:1; goal active.

## Round 528 — float the pec armor plates forward (v0.541)

- Layering pass: every `pec_*` part translates 0.055 forward in -Y after the chest X
  scale. The pec plates (and their vents, ports, seams, glow strips and bolts) now sit
  proud of the chest loft instead of being buried just inside it, giving the chest a
  second armor layer with a readable shadow edge. No new parts; no changes elsewhere.
- Model **1168 parts**; rig **16 joints, 1167 driven**; `desert.pipe` **1196** (1167 mech +
  29 env). Preview equals rigged rest (`db771b10…3e1377`); strict eval, full views and 2K
  hero exit 0. Not 1:1; goal active.

## Round 529 — add upper helmet ear pods (v0.542)

- Feature pass: two round ear-pod housings added above the existing ear cylinders at
  z=4.21, x=±0.285, y=0.03 — red_dark cylinder r=0.075, steel ring r=0.070, frame cap
  r=0.040. They join the head transform and the head joint's carry list, so the dome now
  has the reference's headphone-like side pods. Six new parts; old ears retained.
- Model **1174 parts**; rig **16 joints, 1173 driven**; `desert.pipe` **1202** (1173 mech +
  29 env). Preview equals rigged rest (`43cf747c…b85e68c`); strict eval, full views and 2K
  hero exit 0. Not 1:1; goal active.

## Round 530 — drop the head 0.10 into the collar (v0.543)

- Proportion pass: `HEAD_DROP` 0.07→0.17, lowering the whole head group (helmet, face,
  ear pods, neck trims) by 0.10 while keeping the head pitch and scale. The head joint
  pivot is recomputed from the constant, so the rig follows. The head now sits closer
  to the shoulder line instead of on a tall neck; no part count change.
- Model **1174 parts**; rig **16 joints, 1173 driven**; `desert.pipe` **1202** (1173 mech +
  29 env). Preview equals rigged rest (`aabb3ff2…b0f01c3`); strict eval, full views and 2K
  hero exit 0. Head integrates better with the collar. Not 1:1; goal active.

## Round 531 — lift the shoulder pads 0.15 (v0.544)

- Proportion pass: all `pad_*` parts move up 0.15 after the roll/X-scale. The pad tops
  now sit above eye level and closer to the reference's wide, high shoulders; the
  shoulder ball and mechanical socket stay exposed below as in the concept. Pads remain
  attached through their own brackets; no new parts.
- Model **1174 parts**; rig **16 joints, 1173 driven**; `desert.pipe` **1202** (1173 mech +
  29 env). Preview equals rigged rest (`2a84859e…d4e4297a`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 532 — thin the helmet top ridge (v0.545)

- Detail pass: `crest_ridge` 0.06×0.30×0.055 → 0.035×0.30×0.030, bevel 0.012→0.010,
  moved to z=4.385. The raised block on the crown becomes a narrow seam just above the
  dome; the dome now reads smoother. No new parts.
- Model **1174 parts**; rig **16 joints, 1173 driven**; `desert.pipe` **1202** (1173 mech +
  29 env). Preview equals rigged rest (`2e917d66…f77ee5c56`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 533 — real ring ports with dark cores (v0.546)

- Detail pass: each chest intake's solid steel `pec_port_ring` cylinder is now a torus
  (major 0.065, tube 0.012, 40×16) with a black `pec_port_core` disc behind it. The ports
  read as deep dark intakes with a metal rim instead of flat grey buttons. Adds two
  small parts; both inherit the pec forward move and root rig carry.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`ba24a107…e87706e5`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 534 — pointed pelvis front plate (v0.547)

- Shape pass: `pelvis_front` changes from a 0.44×0.14×0.34 bevel box to a plate_xz
  five-sided shield (0.44 wide at the top, tapering to a point 0.20 below center),
  0.12 thick with a 0.04 bevel. The existing codpiece ridge, side plates, top plate and
  bolts stay in front. No new parts.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`a1079f04…b76e4e34`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 535 — widen the helmet crown (v0.548)

- Shape pass: the head loft's top two rings widen — z=4.33 from 0.18×0.20 to 0.21×0.22,
  z=4.39 from 0.12×0.14 to 0.16×0.17. The dome is less conical and stays 0.77 tall; brow,
  pods, neck and all other head parts unchanged. No new parts.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`3244fceb…38ecf790`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 536 — tilt the shoulder pads out to 26° (v0.549)

- Proportion pass: shoulder pad roll 20°→26° about the shoulder pivot. The outer edge
  drops and the inner edge lifts, giving the caps a more cape-like outward slope like the
  concept. Pad hardware rolls with them; the 0.15 lift, 5% X narrowing and rounded
  sections are unchanged. No new parts.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`85dd3b8d…81ce76e3`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 537 — steel finger and thumb segments (v0.550)

- Material pass: the free and gripping hand's `finger_upper/lower/tip`, `thumb`, `thumb_tip`,
  `finger_grip`, `thumb_grip`, `finger_grip_wrap` and `finger_trigger` segments change from
  dark `frame` to bright `steel`. The palm stays dark and the red armor plates stay red, so
  the fingers now read as separate metal digits like the concept instead of a dark mass.
  No geometry change.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`6bcda2f8…ee269eb1`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 538 — thicken the upper arms (v0.551)

- Proportion pass: every `upper_*` and `bicep_*` part scales X/Y 1.08 about the upper-arm
  axis (x=±1.08, side from the `_l/_r` suffix), after the existing arm stretch. The bicep
  plates, cuffs, vents, hoses and bins all grow together; the elbow ball, forearm and pad
  are untouched, so the arm reads thicker between shoulder and elbow. No new parts.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`7ffe3051…a2937063`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 539 — slim the rifle barrel and muzzle (v0.552)

- Proportion pass: `gun_barrel_shroud` 0.085→0.075, `gun_barrel` 0.045→0.040,
  `gun_muzzle` 0.075→0.062 (length 0.14→0.16), the four barrel bands 0.062→0.052 and the
  muzzle ring 0.080→0.066. The front assembly is more like the concept's slender barrel
  while the receiver, stock, magazine and red side plates stay. No new parts.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`29f94422…8f231e`); strict eval, full views and 2K
  hero exit 0. Not 1:1; goal active.

## Round 540 — flare the hip skirts outward (v0.553)

- Proportion pass: the hip-skirt group's post-roll X scale 1.00→1.10 about the hip
  pivot (x=±0.47), on top of the existing 8° roll. The skirt plates, trim, rear plates
  and their bolts flare outward a little, giving the waist a broader armored hip line.
  Thighs, pelvis and legs untouched; no new parts.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`40546e18…b7523986`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 541 — shrink the mouth and chin vents (v0.554)

- Detail pass: `mouth_vent` 0.22×0.06×0.045 → 0.15×0.05×0.030 (bevel 0.010), `chin_vent`
  0.12×0.03×0.04 → 0.10×0.03×0.032 (bevel 0.007). The face keeps more red around the
  mouth and the lower helmet reads as a red jaw instead of a black band. No new parts.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`a46f8186…f1566bc9`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 542 — lift the dark frame material (v0.555)

- Material pass: `frame` base colour 0.07/0.075/0.085 → 0.10/0.105/0.12, roughness
  0.48→0.50, metallic unchanged. The abdomen, joints, gun body, hoses and inner mechanics
  read as dark gray metal instead of a black void while staying darker than steel. No
  geometry change, no new parts.
- Model **1176 parts**; rig **16 joints, 1175 driven**; `desert.pipe` **1204** (1175 mech +
  29 env). Preview equals rigged rest (`6e76c916…3c33d8d2`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 543 — bridge the head-shoulder gap with yokes (v0.556)

- Structure pass: new `shoulder_yoke_*` assembly per side — a 0.50×0.24×0.14 frame bridge
  at x=±0.62, y=0.08, z=3.98, a red_dark 0.38×0.18×0.05 cap over it, and a steel hose
  across the front. It fills the empty area between the lowered head and the raised pads,
  making the upper torso read as one armored mass. Six new parts, root-carried and never
  moved by the head or pad transforms.
- Model **1182 parts**; rig **16 joints, 1181 driven**; `desert.pipe` **1210** (1181 mech +
  29 env). Preview equals rigged rest (`a664a98a…255fb274`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 544 — add the upper chest grille (v0.557)

- Detail pass: new `chest_vent_frame` (0.22×0.04×0.12, frame), `chest_vent_backing`
  (0.17×0.02×0.08, black) and three `chest_vent_slat_*` bars at z=3.71/3.75/3.79. It sits
  on the sternum under the chin, giving the reference's black slatted intake above the
  core. Five new parts; root-carried.
- Model **1187 parts**; rig **16 joints, 1186 driven**; `desert.pipe` **1215** (1186 mech +
  29 env). Preview equals rigged rest (`530b15c2…d5c806a1`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 545 — white-hot eyes (v0.558)

- Material pass: the two `eye_*` bars switch from `glow` (orange, strength 3.0) to
  `glow_hot` (yellow-white, strength 6.5) while the chest strips and gun lens keep
  `glow`. The face now has the concept's hot white slits with a visible bloom halo. No
  geometry change, no new parts.
- Model **1187 parts**; rig **16 joints, 1186 driven**; `desert.pipe` **1215** (1186 mech +
  29 env). Preview equals rigged rest (`9b4a22b6…fb4d5106`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 546 — paint normal map (v0.559)

- Material pass: `red_wear.py` now derives a tangent-space normal map from the paint
  relief (chips lowered 0.55, scratches 0.35, specks 0.12; wrapped gradients ×1.2) and
  writes `sandbox/red_wear_normal.png`. Both `red` and `red_mid` load it with
  `normal_map=... normal_scale=0.8`. Scratches and chipped edges now catch light as
  shallow relief instead of only colour. No geometry or part-count change.
- Model **1187 parts**; rig **16 joints, 1186 driven**; `desert.pipe` **1215** (1186 mech +
  29 env). Preview equals rigged rest (`5534b3fe…cb2c52bb`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 547 — narrow the face mask 10% (v0.560)

- Shape pass: the face parts (faceplate, brow, chin, jaws, face bars/vents, cheeks, eye
  sockets and eyes, mouth vent, visor hood) scale X 0.90 about the head centreline before
  the head transform. The eyes move closer, the chin/jaw taper, and more of the side
  temple/helmet stays visible, so the mask no longer spans the full dome. Ear pods,
  temples, neck and skull loft untouched. No new parts.
- Model **1187 parts**; rig **16 joints, 1186 driven**; `desert.pipe` **1215** (1186 mech +
  29 env). Preview equals rigged rest (`1076ef0d…ae8b2dfe`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 548 — add the front helmet seam (v0.561)

- Detail pass: new `head_seam_front` tube (r=0.009, red_dark) follows the dome from the
  brow at z=4.24 up to the crown at z=4.395, joining the existing crest ridge. It is part
  of the head transform and the head joint's carry list, so the centre seam now reads
  from the face to the top. One new part.
- Model **1188 parts**; rig **16 joints, 1187 driven**; `desert.pipe` **1216** (1187 mech +
  29 env). Preview equals rigged rest (`2c12a912…375d86e1`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 549 — narrower white eye slits (v0.562)

- Detail pass: `eye_*` bars 0.12×0.028×0.034 → 0.115×0.026×0.028, bevel 0.008→0.007,
  keeping the 26° cant and the white-hot `glow_hot` material. The eye slits read sharper
  and leave more black socket around them. No new parts.
- Model **1188 parts**; rig **16 joints, 1187 driven**; `desert.pipe` **1216** (1187 mech +
  29 env). Preview equals rigged rest (`42d144ba…78fef85c`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 550 — widen the thighs a little more (v0.563)

- Proportion pass: thigh X scale 1.04→1.08 about the thigh axis (x=±0.54). Thigh lofts,
  front/side/rear plates, vents and bolts all widen together while the knee, shin, hip
  skirts and pelvis stay. No new parts.
- Model **1188 parts**; rig **16 joints, 1187 driven**; `desert.pipe` **1216** (1187 mech +
  29 env). Preview equals rigged rest (`ec408625…622f7113`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 551 — add the face centre ridge (v0.564)

- Detail pass: new `face_ridge` bevel box (0.016×0.025×0.20, red) runs down the centre of
  the mask from the brow to above the mouth, covering the old dark eye bridge and joining
  the forehead seam. It is in the face-narrow group, the head transform and the head
  joint's carries. One new part.
- Model **1189 parts**; rig **16 joints, 1188 driven**; `desert.pipe` **1217** (1188 mech +
  29 env). Preview equals rigged rest (`c9e09433…50c8ad`); strict eval, full views and 2K
  hero exit 0. Not 1:1; goal active.

## Round 552 — shoulder stay and hose transition (v0.565)

- Structure pass: new `shoulder_stay_*` frame block (0.10×0.20×0.36) at x=±0.80, y=0.06,
  z=3.96 with a red_dark trim and a steel hose running from the shoulder-ball level up to
  the yoke. It bridges the lower gap between the chest, shoulder ball and the existing
  upper yoke. Six new parts, root-carried; no change to the pad or arm sets.
- Model **1195 parts**; rig **16 joints, 1194 driven**; `desert.pipe` **1223** (1194 mech +
  29 env). Preview equals rigged rest (`1f257fbb…f59d7138`); strict eval, full views and 2K
  hero exit 0. Not 1:1; goal active.

## Round 553 — slope the shoulder yokes into a V collar (v0.566)

- Shape pass: the `shoulder_yoke_*` bridge and its red cap get a ±8° roll (inner end
  higher, outer end lower). The two bars now rise toward the head as a V-shaped collar
  around the lowered head; the yoke hose and the new shoulder stays keep their positions.
  No new parts.
- Model **1195 parts**; rig **16 joints, 1194 driven**; `desert.pipe` **1223** (1194 mech +
  29 env). Preview equals rigged rest (`1bea5337…0ed76e7aae`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 554 — add yoke ridge and bolts (v0.567)

- Detail pass: each `shoulder_yoke_cap` gets a raised bright-red center strip
  (0.30×0.07×0.025) with the same 8° roll and two steel bolts on its front face. The new
  V collar now has a layered highlight and fasteners. Six new parts; root-carried.
- Model **1201 parts**; rig **16 joints, 1200 driven**; `desert.pipe` **1229** (1200 mech +
  29 env). Preview equals rigged rest (`811ba43d…c305f3b7`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 555 — widen the upper chest grille (v0.568)

- Detail pass: `chest_vent_frame` 0.22×0.12 → 0.28×0.13 at z=3.76, backing 0.17×0.08
  → 0.22×0.09, and the three steel slats 0.16→0.20 wide. The slatted intake now spans
  more of the sternum, like the concept's wide upper-chest vent. No new parts.
- Model **1201 parts**; rig **16 joints, 1200 driven**; `desert.pipe` **1229** (1200 mech +
  29 env). Preview equals rigged rest (`e46bf0f5…dfecd708b`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 556 — deepen the red paint toward crimson (v0.569)

- Material pass: `base_red` 0.47/0.14/0.095 → 0.44/0.115/0.080. The albedo texture
  regenerated; ORM and normal map are unchanged. The red armor is now a deeper, less
  orange crimson that matches the concept's shadow tone better while the key light still
  produces warm highlights. No geometry change.
- Model **1201 parts**; rig **16 joints, 1200 driven**; `desert.pipe` **1229** (1200 mech +
  29 env). Preview equals rigged rest (`01f78700…a344fbbd`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 557 — bulge the shoulder pad shells (v0.570)

- Shape pass: pauldron cap bumps raised — main `h_bump` 0.06→0.09 and `b_bump`
  0.12→0.15, `pad_top` 0.06/0.08→0.08/0.10, `pad_outer_shell` 0.03/0.07→0.05/0.09.
  The shells bulge more toward the middle, giving the pads a rounder cast volume; all
  vents, trims and hardware still follow the transformed parts. No new parts.
- Model **1201 parts**; rig **16 joints, 1200 driven**; `desert.pipe` **1229** (1200 mech +
  29 env). Preview equals rigged rest (`093dc459…9155a0c4`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 558 — taper the forearm plates (v0.571)

- Shape pass: the big `forearm_plate_*` box becomes a six-sided `plate_xz` outline — 0.42
  wide at the top, 0.28 at the bottom, 0.52 tall — keeping the three vertical through
  slots (0.035×0.30) and the 0.045 bevel at the same y=-0.40 front plane. The forearms
  now taper toward the wrist instead of ending in a square slab. One part replaced per side,
  count unchanged.
- Model **1201 parts**; rig **16 joints, 1200 driven**; `desert.pipe` **1229** (1200 mech +
  29 env). Preview equals rigged rest (`1b9fbef2…91d37b8d`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 559 — reduce white paint speckle (v0.572)

- Material pass: chip clusters 18→15, scattered chips 150→100, scuffs 60→50, scratches
  180→150, specks 380→300. Chipped-metal base 0.36→0.32 grey, chip roughness 0.40→0.43
  and chip metallic 0.62→0.56. The albedo, ORM and normal maps regenerate; the red panels
  read cleaner while edge wear and scratches remain. No geometry change.
- Model **1201 parts**; rig **16 joints, 1200 driven**; `desert.pipe` **1229** (1200 mech +
  29 env). Preview equals rigged rest (`5298add4…7704e5f0`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 560 — taper the shin plate hems (v0.573)

- Shape pass: `shin_pts` bottom edge narrowed from ±0.16 to ±0.12 and the lower mids from
  ±0.21 to ±0.19, keeping the pointed top (0, 0.30) and 0.14 thickness. The big shin
  plates now narrow toward the boot tops, giving the lower legs a stronger taper. One
  outline per side changed, no part count change.
- Model **1201 parts**; rig **16 joints, 1200 driven**; `desert.pipe` **1229** (1200 mech +
  29 env). Preview equals rigged rest (`d3cd42ce…002bc103`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 561 — front ankle transition plates (v0.574)

- Structure pass: new `ankle_front_plate_*` (0.30×0.10×0.20, red_dark) spans the front
  between the shin plates and boot tops at z=0.35–0.55, with a `ankle_front_trim_*` red
  strip and two steel bolts. The pieces join the ankle joint's carries so they follow
  foot roll; eight new parts, no change to other leg armor.
- Model **1209 parts**; rig **16 joints, 1208 driven**; `desert.pipe` **1237** (1208 mech +
  29 env). Preview equals rigged rest (`4d5aaa70…4caad3eb`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 562 — taper the upper-arm outer plates (v0.575)

- Shape pass: the upper-arm outer plate becomes a rotated six-sided `plate_xz` — 0.32
  deep at the top, 0.26 at the bottom, 0.44 tall, 0.14 thick — centered on the old
  1.29×−0.02×3.07 position with a 0.05 bevel. The plate now narrows toward the elbow in
  the side profile. One part replaced per side; no count change.
- Model **1209 parts**; rig **16 joints, 1208 driven**; `desert.pipe` **1237** (1208 mech +
  29 env). Preview equals rigged rest (`e15a10bc…512de5c5`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 563 — steel hand palms (v0.576)

- Material pass: the `hand_*` palm block changes from dark `frame` to `steel`, matching
  the steel finger and thumb segments. The red hand plates, dark vents and knuckle armor
  stay; the open hand now reads as a full metal manipulator like the concept. No geometry
  change, no new parts.
- Model **1209 parts**; rig **16 joints, 1208 driven**; `desert.pipe` **1237** (1208 mech +
  29 env). Preview equals rigged rest (`3a273cab…9f423cd5`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 564 — warm-orange glow strips (v0.577)

- Material pass: `glow` emissive strength 3.0→2.4 (colour/emissive unchanged). The chest
  bars and core halo sit more orange instead of clipping toward yellow-white; the
  `glow_hot` eyes still stay white-hot. No geometry change, no new parts.
- Model **1209 parts**; rig **16 joints, 1208 driven**; `desert.pipe` **1237** (1208 mech +
  29 env). Preview equals rigged rest (`a638a5da…05b6f41d`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 565 — lift the dark-red secondary armor (v0.578)

- Material pass: `red_dark` 0.40/0.06/0.04 → 0.43/0.085/0.06, roughness 0.54→0.52,
  metallic 0.34→0.36. The secondary plates, brow, yoke caps, trim and forearm panels
  read as dark red armor instead of near-black, separating them from the black
  mechanical recesses. No geometry change, no new parts.
- Model **1209 parts**; rig **16 joints, 1208 driven**; `desert.pipe` **1237** (1208 mech +
  29 env). Preview equals rigged rest (`3b184586…392f0b97f`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 566 — forearm plate bolts (v0.579)

- Detail pass: two steel bolts per side on the upper corners of the tapered forearm plates
  at z=2.52, just above the seam. The new `forearm_plate_bolt_*` names are in the forearm
  joint's carries, so they follow the arm stretch and pose. Four new parts.
- Note: an earlier attempt to give `frame`/`steel` a metal albedo and normal map had no
  render effect because `mat()` only emits `unwrap()` for `red`/`red_mid`; that experiment
  was reverted. Future metal maps must add an unwrap for those keys too.
- Model **1213 parts**; rig **16 joints, 1212 driven**; `desert.pipe` **1241** (1212 mech +
  29 env). Preview equals rigged rest (`91aaed2b…72925882`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 567 — enlarge the knee guards (v0.580)

- Proportion pass: the knee-guard heptagon grows 8% about its centre — top point
  0.324→0.350, half-width 0.248→0.268, bottom −0.194→−0.210 — keeping the plate
  thickness, cutout and bolts. The knee armor reads more substantial between thigh and
  shin. One outline per side changed; no new parts.
- Failed experiment noted: extending `unwrap()` to `frame`/`steel` and adding a metal
  albedo/normal map did render, but made a single 900×1100 view take ~80 s (vs seconds)
  for a very small visual gain; all of that was reverted, so `mat()` still unwraps only
  red/red_mid.
- Model **1213 parts**; rig **16 joints, 1212 driven**; `desert.pipe` **1241** (1212 mech +
  29 env). Preview equals rigged rest (`4f82a8f1…6203facb`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 568 — enlarge the cheek vents (v0.581)

- Detail pass: `face_vent_*` 0.035×0.02×0.06 → 0.05×0.03×0.10 at y=-0.31, bevel
  0.008→0.010. The dark cheek slots are now readable under the eyes, matching the
  concept's face vents. No new parts.
- Model **1213 parts**; rig **16 joints, 1212 driven**; `desert.pipe` **1241** (1212 mech +
  29 env). Preview equals rigged rest (`52310699…08ee8342`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 569 — vertical mouth grille (v0.582)

- Detail pass: three steel bars (`mouth_vent_bar_1..3`, 0.008×0.03×0.026) inside the
  black mouth vent. They are in the face-narrow group and the head joint's carries, so
  they scale and pose with the face. Three new parts.
- Model **1216 parts**; rig **16 joints, 1215 driven**; `desert.pipe` **1244** (1215 mech +
  29 env). Preview equals rigged rest (`6459f4ec…17be5b18a`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 570 — red front bicep plates (v0.583)

- Structure pass: new `upper_front_plate_*` (0.26×0.08×0.30, red) on the front of each
  upper arm at y=-0.24, z=3.13, covering the dark bicep tube with armor. It is in the
  upper-arm joint carries and receives the arm stretch/thickening. Two new parts.
- Model **1218 parts**; rig **16 joints, 1217 driven**; `desert.pipe` **1246** (1217 mech +
  29 env). Preview equals rigged rest (`d3c5bd88…840cd128`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 571 — bicep vent slots (v0.584)

- Detail pass: two black vertical vents per side (`upper_front_vent_a/b`, 0.035×0.02×0.14)
  cut into the new red front bicep plate, x=±0.07 from the arm axis. They are in the upper
  arm joint carries and scale with the arm. Four new parts.
- Model **1222 parts**; rig **16 joints, 1221 driven**; `desert.pipe` **1250** (1221 mech +
  29 env). Preview equals rigged rest (`cc131c8a…23c41544`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 572 — pec plate bolts (v0.585)

- Detail pass: two steel bolts per side on the lower corners of the pectoral plates at
  x=0.18/0.62, z=3.20, y=-0.585 (pre-pec-move), so they follow the forward pec offset.
  The chest plates now have visible fasteners under the ports and glows. Four new parts.
- Model **1226 parts**; rig **16 joints, 1225 driven**; `desert.pipe` **1254** (1225 mech +
  29 env). Preview equals rigged rest (`ee5691f2…27af8546`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 573 — thigh plate bolts (v0.586)

- Detail pass: two steel bolts per side on the upper corners of the thigh plates at
  x=±0.15, z=1.86, y=-0.405. They are in the thigh joint carries and pick up the thigh X
  widening. Four new parts.
- Model **1230 parts**; rig **16 joints, 1229 driven**; `desert.pipe` **1258** (1229 mech +
  29 env). Preview equals rigged rest (`351b157c…9991b568`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 574 — hex-frame corner bolts (v0.587)

- Detail pass: six small steel bolts (`core_bolt_hex_0..5`, r=0.010, h=0.014) on the
  corners of the hexagonal core frame at radius 0.27, matching the six edge bolts already
  on the inner ring. They join the `core_bolt_` transform and get the core scale. Six new
  parts.
- Model **1236 parts**; rig **16 joints, 1235 driven**; `desert.pipe` **1264** (1235 mech +
  29 env). Preview equals rigged rest (`82a239b4…34f1416`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 575 — toe ridge bolts (v0.588)

- Detail pass: two small steel bolts per side on top of the toe ridge at x=±0.10 from the
  foot centre, y=-0.47, z=0.27 (z-axis cylinders). They are in the foot joint carries and
  get the foot width scaling. Four new parts.
- Model **1240 parts**; rig **16 joints, 1239 driven**; `desert.pipe` **1268** (1239 mech +
  29 env). Preview equals rigged rest (`bd54a260…a715d2d3`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 576 — taper the bicep front plates (v0.589)

- Shape pass: the `upper_front_plate_*` box becomes a six-sided `plate_xz` — 0.26 wide
  at the top, 0.28 at mid, 0.20 at the elbow end, 0.30 tall, 0.08 thick — with the same
  0.03 bevel and front plane at y=-0.24. The black vent slots remain. One part replaced
  per side; no count change.
- Model **1240 parts**; rig **16 joints, 1239 driven**; `desert.pipe` **1268** (1239 mech +
  29 env). Preview equals rigged rest (`71fc3531…a32c81ae`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 577 — chest intake bolts (v0.590)

- Detail pass: two small steel bolts at the upper corners of the chest intake frame,
  x=±0.115, y=-0.660, z=3.80. The wide upper grille now has visible fasteners. Two new
  parts, root-carried.
- Model **1242 parts**; rig **16 joints, 1241 driven**; `desert.pipe` **1270** (1241 mech +
  29 env). Preview equals rigged rest (`d266bddc…07bf5cd`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 578 — V brow plates (v0.591)

- Face pass: two angled `brow_v_l/r` plates (0.16×0.08×0.045, ±18°) over the brow line at
  x=±0.10, y=-0.205, z=4.235, leaving a gap for the central face ridge. They join the
  `brow` prefix carries and the face-narrow group. Two new parts.
- Model **1244 parts**; rig **16 joints, 1243 driven**; `desert.pipe` **1272** (1243 mech +
  29 env). Preview equals rigged rest (`73c9a3f3…3c59bcdce`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 579 — shin plate bolts (v0.592)

- Detail pass: two steel bolts per side on the shin front plate at x=±0.15 from the shin
  axis, y=-0.44, z=0.80, flanking the two vertical slots. They are in the shin joint
  carries. Four new parts.
- Model **1248 parts**; rig **16 joints, 1247 driven**; `desert.pipe` **1276** (1247 mech +
  29 env). Preview equals rigged rest (`3031cbd6…d5fc3771`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 580 — shoulder rim bolts (v0.593)

- Detail pass: two more steel bolts per pad on the outer rim at y=±0.12, z=3.68, x=1.49
  (x-axis cylinders), flanking the existing vertical row. They are in the pad carries
  and follow the roll/lift. Four new parts.
- Model **1252 parts**; rig **16 joints, 1251 driven**; `desert.pipe` **1280** (1251 mech +
  29 env). Preview equals rigged rest (`d6f68cfa…975a0ead6`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 581 — abdomen side bolts (v0.594)

- Detail pass: two steel bolts per side on the outer face of the abdominal side plates
  at x=±0.57, y=-0.08/0.04, z=2.76 (x-axis cylinders). They are in the chest scale group
  and root-carried. Four new parts.
- Model **1256 parts**; rig **16 joints, 1255 driven**; `desert.pipe` **1284** (1255 mech +
  29 env). Preview equals rigged rest (`8d9b62d4…7d5102a6`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 582 — shoulder vent corner bolts (v0.595)

- Detail pass: four steel bolts per pad at the corners of the front vent — x=1.22/1.38,
  z=3.60/3.76, y=-0.485 (pre-pad-transform). They are in the pad carries and follow the
  roll/lift. Eight new parts.
- Model **1264 parts**; rig **16 joints, 1263 driven**; `desert.pipe` **1292** (1263 mech +
  29 env). Preview equals rigged rest (`cafbc571…f4c4ae6`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 583 — rounder shoulder shell (v0.596)

- Shape pass: shoulder caps `power` 3.2 → 2.8 for the main pauldron, top cap and outer
  shell. The superellipse cross-section is less boxy, so the pads round off at the
  top/front while the rim, vents and corner bolts still sit on the shell. No count change.
- Model **1264 parts**; rig **16 joints, 1263 driven**; `desert.pipe` **1292** (1263 mech +
  29 env). Preview equals rigged rest (`a8a78717…0dde5b8c`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 584 — ear pod hub bolts (v0.597)

- Head pass: one small steel bolt per ear pod hub, at x=±0.352, y=0.03, z=4.21 (x-axis
  cylinders), on the outer face of the existing pod cap. Added explicitly to the head
  carries. Two new parts.
- Model **1266 parts**; rig **16 joints, 1265 driven**; `desert.pipe` **1294** (1265 mech +
  29 env). Preview equals rigged rest (`5b77590f…60e7ef`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 585 — abdomen side vents (v0.598)

- Structure pass: each abdominal side plate now has a recessed-look outer vent
  (`ab_side_vent_backing_*` + three steel slats) and a narrow front vent
  (`ab_side_front_vent_*` + one steel slat), so the flanks read structurally from the
  side and the front edge. Twelve new parts, in the chest scale group and root-carried.
- Model **1278 parts**; rig **16 joints, 1277 driven**; `desert.pipe` **1306** (1277 mech +
  29 env). Preview equals rigged rest (`bdbf050e…24526292`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 586 — lower-chest V plate (v0.599)

- Shape pass: a central `chest_v_plate` (plate_xz, 0.44 wide, 0.36 tall, 0.06 thick,
  red_dark) at y=-0.58, z=3.10, pointing down to the abdomen. It reads as the lower
  chest shield under the core and covers the top of the rib gap. One new part, in the
  chest scale group.
- Model **1279 parts**; rig **16 joints, 1278 driven**; `desert.pipe` **1307** (1278 mech +
  29 env). Preview equals rigged rest (`de838509…67be588`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 587 — restore the codpiece scale (v0.600)

- Proportion pass: the pelvis/codpiece group returns from 0.92 to 1.0 about z=2.20, so
  the codpiece ridge, top plate, side plates and pelvis V shield read larger and fill the
  crotch gap. No count change; belt and thighs still clear.
- Model **1279 parts**; rig **16 joints, 1278 driven**; `desert.pipe` **1307** (1278 mech +
  29 env). Preview equals rigged rest (`c0831f5a…f4a2236`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 588 — widen the shoulder pads (v0.601)

- Proportion pass: the pad group X scale returns from 0.95 to 1.0, keeping the 26° roll,
  0.15 lift and 2.8 cross-section power. The shoulders read broader and closer to the
  concept's massive pauldrons; hardware moves with the group. No count change.
- Model **1279 parts**; rig **16 joints, 1278 driven**; `desert.pipe` **1307** (1278 mech +
  29 env). Preview equals rigged rest (`06c3659f…d5c45b`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 589 — widen the chest (v0.602)

- Proportion pass: the chest/pec group X scale returns from 0.97 to 1.0. The broad
  breastplate now matches the widened shoulders better; pecs, core, side vents and pecs'
  bolts all move with the chest. No count change.
- Model **1279 parts**; rig **16 joints, 1278 driven**; `desert.pipe` **1307** (1278 mech +
  29 env). Preview equals rigged rest (`adc214a7…65bffb`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 590 — V plate fasteners (v0.603)

- Detail pass: three steel bolts on the lower-chest V plate — two at x=±0.16, z=3.12 and
  one at the tip x=0, z=2.96, y=-0.615. The V shield now reads as bolted armor. Three new
  parts, in the chest scale group.
- Model **1282 parts**; rig **16 joints, 1281 driven**; `desert.pipe` **1310** (1281 mech +
  29 env). Preview equals rigged rest (`03b95807…1392025d`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 591 — enlarge the head (v0.604)

- Proportion pass: head group scale 1.36/1.36/1.58 → 1.42/1.42/1.64 about z=4.15. The
  helmet now fills more of the collar between the enlarged shoulders; all face plates,
  brow plates, ear pods and the mouth grille scale together. No count change.
- Model **1282 parts**; rig **16 joints, 1281 driven**; `desert.pipe` **1310** (1281 mech +
  29 env). Preview equals rigged rest (`bee7b92b…5335b29`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 592 — muzzle brake ports (v0.605)

- Gun pass: three black port blocks on the muzzle — two on the front face at
  x=±0.022, y=-0.072, z=0.37 and one on the outer side at x=-0.072, y=-0.01, z=0.37,
  all 0.07 tall. They join GUN_PARTS and the gun group transform. Three new parts.
- Model **1285 parts**; rig **16 joints, 1284 driven**; `desert.pipe` **1313** (1284 mech +
  29 env). Preview equals rigged rest (`d28a1558…6408fc24`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 593 — knee-guard top bolts (v0.606)

- Detail pass: one steel bolt per knee guard at the upper centre, x=shin axis, y=-0.36,
  z=1.58. The knee guard now has its two side bolts plus a top fastener. Two new parts,
  in the shin joint carries.
- Model **1287 parts**; rig **16 joints, 1286 driven**; `desert.pipe` **1315** (1286 mech +
  29 env). Preview equals rigged rest (`e1447c75…f43b3c78`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 594 — straighter gun mount (v0.607)

- Pose/mount pass: gun group Y rotation 20° → 12°, still pivoting at (1.20, 0, 1.927).
  The barrel hangs closer to vertical like the concept's rifle; the hand still sits over
  the receiver and the grip reads held. No count change.
- Model **1287 parts**; rig **16 joints, 1286 driven**; `desert.pipe` **1315** (1286 mech +
  29 env). Preview equals rigged rest (`cf474ade…74f1e2a`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 595 — red hand guards (v0.608)

- Hand pass: a red_dark guard (0.24×0.04×0.16) on the back of each hand at
  y=hand_y-0.20, z=1.98, leaving the silver fingers and edges. It cuts the large bright
  palm plate and echoes the concept's red wrist/hand armor. Two new parts, in the forearm
  carries.
- Model **1289 parts**; rig **16 joints, 1288 driven**; `desert.pipe` **1317** (1288 mech +
  29 env). Preview equals rigged rest (`08b60ed8…f926424c`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 596 — free arm closer to the body (v0.609)

- Pose pass: `upper_arm_r` -12° → -4°. The free arm now hangs under the shoulder
  instead of out to the side, matching the concept's hand position near the hip. The rest
  geometry is unchanged; only `mechR-pose.json` changes. No count change.
- Model **1289 parts**; rig **16 joints, 1288 driven**; `desert.pipe` **1317** (1288 mech +
  29 env). Rest/preview still `08b60ed8…f926424c`; hero pose changed. Strict eval and
  full views exit 0. Not 1:1; goal active.

## Round 597 — larger pad-top vent (v0.610)

- Detail pass: `pad_top_vent_backing_*` 0.18×0.05×0.06 → 0.22×0.05×0.09; slats lengthened
  0.14→0.18 and a third slat added at z=3.890, with the two existing at 3.855/3.820. The
  pad-top opening now reads bigger like the concept's deep shoulder vents. Two new parts.
- Model **1291 parts**; rig **16 joints, 1290 driven**; `desert.pipe` **1319** (1290 mech +
  29 env). Preview equals rigged rest (`2c5a83f6…40dbe5`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 598 — angle the pectoral plates (v0.611)

- Shape pass: each pec group gets a 4° yaw about a vertical axis at its inner edge
  (x=±0.07), outer edge swept back. The chest now has a V-shaped, less slab-like front;
  ports, glows, seams and bolts rotate with the plates. No count change.
- Model **1291 parts**; rig **16 joints, 1290 driven**; `desert.pipe` **1319** (1290 mech +
  29 env). Preview equals rigged rest (`71a490fd…c93fe6c`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 599 — angle the thigh front plates (v0.612)

- Shape pass: the thigh front plate, hex layer, seams and their bolts get a 3° yaw about
  a vertical axis at the inner thigh edge (x=±0.27), outer edge swept back. The thigh
  armor wraps the leg more like the concept's rounded shells. No count change.
- Model **1291 parts**; rig **16 joints, 1290 driven**; `desert.pipe` **1319** (1290 mech +
  29 env). Preview equals rigged rest (`21dbcfea…6f1f980b`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 600 — angle the forearm front plates (v0.613)

- Shape pass: the forearm front plate, seam, bolts, vent backing and the three inner
  bars get a 3° yaw about a vertical axis at the inner edge (x=±0.89), outer edge swept
  back. The forearm armor now wraps the arm; the slot hardware stays aligned. No count
  change.
- Model **1291 parts**; rig **16 joints, 1290 driven**; `desert.pipe` **1319** (1290 mech +
  29 env). Preview equals rigged rest (`d2c84e8d…26fe6786`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 601 — angle the shin front plates (v0.614)

- Shape pass: the shin front plate, upper layer, seams, bolts and the two slot bars get
  a 2.5° yaw about a vertical axis at the inner edge (x=±0.32), outer edge swept back.
  The shin armor wraps the calf more like the concept's shells. No count change.
- Model **1291 parts**; rig **16 joints, 1290 driven**; `desert.pipe` **1319** (1290 mech +
  29 env). Preview equals rigged rest (`ffbfd4cc…79bfb8d4c`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 602 — splay the free-hand fingers (v0.615)

- Pose detail: the four right-hand fingers rotate about Y at the palm base
  (x=1.21, z=1.85) by -8°, -3°, +3°, +8°, so they fan open like the concept's claw.
  Finger armor, joints and pads all turn together; the thumb and hand guard stay. No
  count change.
- Model **1291 parts**; rig **16 joints, 1290 driven**; `desert.pipe` **1319** (1290 mech +
  29 env). Preview equals rigged rest (`b293c9ff…0fe4c4`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 603 — curl the free-hand fingers (v0.616)

- Pose detail: the free-hand finger curls deepen from 7–10°/10–13° to 12–18°/16–22°
  at the two joints (first and second). Combined with the 8°/3° splay, the hand now
  forms a claw closer to the concept. No count change.
- Model **1291 parts**; rig **16 joints, 1290 driven**; `desert.pipe` **1319** (1290 mech +
  29 env). Preview equals rigged rest (`eeebe530…36983c2b`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 604 — angle the upper-arm front plates (v0.617)

- Shape pass: the upper-arm front plate and its two vent slots get a 2.5° yaw about the
  inner edge (x=±0.95), outer edge swept back. The bicep armor now wraps like the
  forearm, thigh and shin. No count change.
- Model **1291 parts**; rig **16 joints, 1290 driven**; `desert.pipe` **1319** (1290 mech +
  29 env). Preview equals rigged rest (`2eb7c824…95a15d70`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 605 — hand-guard vents (v0.618)

- Hand pass: each red hand guard gets a black vent (0.08×0.02×0.10) and one steel bar
  (0.012×0.012×0.07) on its outer face. The large red guard now reads as a mechanical
  plate rather than a plain slab. Four new parts, in the forearm carries.
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`9a062dce…6267fd9f`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 606 — forward thumb (v0.619)

- Hand pose: the right thumb group rotates -15° about X at its base (y=-0.20,
  z=1.93), swinging the tip forward and out. Together with the splayed fingers it reads
  as an open claw. No count change. (First generator run had a syntax slip; fixed before
  rendering.)
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`318157ed…8138ea9`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 607 — red-paint hand guards (v0.620)

- Material pass: `hand_guard_*` switches from red_dark to the primary red paint, so the
  back-of-hand armor matches the bright red claws around it. Vent and steel bar stay.
  No count change.
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`348b9648…0dc30bc7`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 608 — red-paint finger armor (v0.621)

- Material pass: free-hand finger upper/lower/tip armor and the thumb armor switch from
  red_dark to the primary red paint, matching the red hand guard; steel joints and black
  pads remain. No count change.
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`755296ee…f07b27db3`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 609 — red wrist guards (v0.622)

- Material pass: `wrist_guard_*` switches from red_dark to the primary red paint, so the
  forearm cuff joins the red hand guard and finger armor; the wrist ring stays dark for
  contrast. No count change.
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`32d00ba3…421e061`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 610 — steeper shoulder pads (v0.623)

- Proportion pass: pad group tilt 26° → 30°. The outer edges drop and the inner edges
  lift, giving the pauldrons the concept's stronger down-and-out slope; hardware moves
  with the group. No count change.
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`b5bce703…da8cd90c`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 611 — brighter pad top caps (v0.624)

- Material pass: the `pad_top_*` overlay switches from red_dark to red_mid, bringing the
  shoulder-pad crowns up to the concept's bright red while the outer shell and wheel
  hardware keep their edges. No count change.
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`217de372…96db6c2`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 612 — redder lower-chest V (v0.625)

- Material pass: `chest_v_plate` switches red_dark → red_mid, so the central V reads as
  part of the red breastplate while its bevel and three bolts keep the shape. No count
  change.
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`a5eeccec…c252ba8`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 613 — brighter collar caps (v0.626)

- Material pass: `shoulder_yoke_cap_*` switches red_dark → red_mid. The V-collar bars
  behind the head now read as red armor like the concept, with the dark base and bright
  ridge still giving depth. No count change.
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`638b0af3…ede650e3a`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 614 — wider red helmet crest (v0.627)

- Head shape: `crest_ridge` 0.035×0.30×0.030 → 0.055×0.34×0.040 and red_dark → red. The
  crown now has a broader raised centre ridge, like the concept helmet, without reading
  as a fin. No count change.
- Model **1295 parts**; rig **16 joints, 1294 driven**; `desert.pipe` **1323** (1294 mech +
  29 env). Preview equals rigged rest (`dd70cefc…c72aeea94`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 615 — brow plate bolts (v0.628)

- Detail pass: one small steel bolt at the centre of each V brow plate (x=±0.10,
  y=-0.25, z=4.235). The brow pieces now read as bolted face armor above the eye
  sockets. Two new parts, carried by the head through the brow prefix.
- Model **1297 parts**; rig **16 joints, 1296 driven**; `desert.pipe` **1325** (1296 mech +
  29 env). Preview equals rigged rest (`bb8b11f2…0d5b91a0d`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 616 — toe front seams (v0.629)

- Foot pass: a narrow frame seam (0.018×0.02×0.14) splits each toe front at the centre,
  rotated with the foot's 12° stance. The toe now reads as two armour panels. Two new
  parts, in the foot joint carries.
- Model **1299 parts**; rig **16 joints, 1298 driven**; `desert.pipe` **1327** (1298 mech +
  29 env). Preview equals rigged rest (`1d556275…f12fa97cd7`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 617 — export the GLB (v0.630)

- Deliverable: `sandbox/mechR.glb` exported with `sculta eval --strict --scene --out
  sandbox/mechR.glb < sandbox/mechR.pipe` (1.52 s, 7,943,588 bytes). `sculta inspect`
  reads it back as V=86,296 F=168,076 WT=ok and lists the named part tree. The source
  pipes remain the editable source; the GLB is the transfer file for Blender / three.js.
- Model **1299 parts**; rig **16 joints, 1298 driven**; `desert.pipe` **1327** (1298 mech +
  29 env). Preview equals rigged rest (`1d556275…f12fa97cd7`); strict eval and full views
  exit 0. Not 1:1; goal active.

## Round 618 — red-paint gun-hand armor (v0.631)

- Material pass: left/gun-hand grip armor, thumb guard, wrap armor and trigger guard
  switch from red_dark to the primary red paint. Both hands now share the same red armor
  treatment. No count change.
- Model **1299 parts**; rig **16 joints, 1298 driven**; `desert.pipe` **1327** (1298 mech +
  29 env). Preview equals rigged rest (`2b052f10…f99397b5`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 619 — pad-top vent end bolts (v0.632)

- Detail pass: two small steel bolts on each pad-top vent at x=1.07/1.25, y=-0.48,
  z=3.84, framing the three slats. Four new parts, in the pad carries. No count change
  other than those four.
- Model **1303 parts**; rig **16 joints, 1302 driven**; `desert.pipe` **1331** (1302 mech +
  29 env). Preview equals rigged rest (`bb17996d…6277ae79`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 620 — refresh GLB and turnaround (v0.633)

- Deliverable refresh: re-exported `sandbox/mechR.glb` from the current pipe (2.09 s,
  7,995,128 bytes; includes the red hand armor and pad-top bolts). `sculta inspect`
  reads V=86,392 F=168,252 WT=ok. Rebuilt the local `sandbox/mechR-turnaround.png`
  (rest/side/back/pose, 2,000,081 bytes).
- Model **1303 parts**; rig **16 joints, 1302 driven**; `desert.pipe` **1331** (1302 mech +
  29 env). Geometry unchanged; preview equals rigged rest (`bb17996d…6277ae79`); strict
  eval and full views exit 0. Not 1:1; goal active.

## Round 621 — redder forearm side plates (v0.634)

- Material pass: `forearm_side_plate_*` switches red_dark → red_mid, so the outer forearm
  armor joins the red front plate; the dark vent bars and cuff keep the contrast. No
  count change.
- Model **1303 parts**; rig **16 joints, 1302 driven**; `desert.pipe` **1331** (1302 mech +
  29 env). Preview equals rigged rest (`301f6205…6fa3fe208`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 622 — redder upper-arm outer plates (v0.635)

- Material pass: `upper_outer_plate_*` switches red_dark → red_mid, matching the red
  bicep front and forearm side armor; the dark backing and vents remain. No count change.
- Model **1303 parts**; rig **16 joints, 1302 driven**; `desert.pipe` **1331** (1302 mech +
  29 env). Preview equals rigged rest (`47c126ad…17d61779`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 623 — face the head straight (v0.636)

- Pose pass: `head` yaw 8° → 0°. The visor now faces the camera squarely like the
  concept; rest geometry is unchanged, only `mechR-pose.json`. No count change.
- Model **1303 parts**; rig **16 joints, 1302 driven**; `desert.pipe` **1331** (1302 mech +
  29 env). Rest/preview still `47c126ad…17d61779`; hero pose changed. Strict eval and full
  views exit 0. Not 1:1; goal active.

## Round 624 — broader, lower shoulder pads (v0.637)

- Proportion pass: pad group X scale 1.0 → 1.05 and Z scale 1.0 → 0.96, keeping the 30°
  tilt and 0.15 lift. The pads read broader and a little shorter, closer to the concept's
  wide sloped pauldrons; all hardware scales with them. No count change.
- Model **1303 parts**; rig **16 joints, 1302 driven**; `desert.pipe` **1331** (1302 mech +
  29 env). Preview equals rigged rest (`51ea18c0…12f0626`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 625 — brighter visor hood (v0.638)

- Material pass: `visor_hood` switches red_dark → red_mid; the visible brow band above
  the eye sockets now matches the red helmet instead of reading as a black slot. No
  count change.
- Note: trying the same change on `brow`/`brow_v_l/r` produced no image-hash change
  (they sit inside/behind the visor), so those edits were reverted; only the visor hood
  is changed.
- Model **1303 parts**; rig **16 joints, 1302 driven**; `desert.pipe` **1331** (1302 mech +
  29 env). Preview equals rigged rest (`541f733e…fc6fbcf9d5`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 626 — redder ear pods (v0.639)

- Material pass: `ear_pod_*` switches red_dark → red_mid; the ear pod shells now join the
  red helmet while the steel rings and frame caps keep their contrast. No count change.
- Model **1303 parts**; rig **16 joints, 1302 driven**; `desert.pipe` **1331** (1302 mech +
  29 env). Preview equals rigged rest (`c8c59d7c…b56b89fb3`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 627 — three-slot bicep grille (v0.640)

- Detail pass: a third black vent (`upper_front_vent_c_*`) at the centre of each
  upper-arm front plate, x=1.10, y=-0.285, z=3.14. The bicep plate now has a three-slot
  grille like the forearm. Two new parts, in the upper-arm carries.
- Model **1305 parts**; rig **16 joints, 1304 driven**; `desert.pipe` **1333** (1304 mech +
  29 env). Preview equals rigged rest (`9fe14f88…5cb8b4f71`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 628 — refresh GLB and turnaround (v0.641)

- Deliverable refresh: re-exported `sandbox/mechR.glb` from the current pipe (1.94 s,
  8,030,288 bytes; includes the red ear pods, visor, bicep grille, broad shoulder pads).
  `sculta inspect` reads V=86,488 F=168,436 WT=ok. Rebuilt the local
  `sandbox/mechR-turnaround.png` (rest/side/back/pose, 2,022,287 bytes).
- Model **1305 parts**; rig **16 joints, 1304 driven**; `desert.pipe` **1333** (1304 mech +
  29 env). Geometry unchanged; preview equals rigged rest (`9fe14f88…5cb8b4f71`); strict
  eval and full views exit 0. Not 1:1; goal active.

## Round 629 — redder shoulder rims (v0.642)

- Material pass: `pad_rim_*` switches red_dark → red_mid, so the outer shoulder frame
  joins the red pad top and shell while its five steel bolts keep the edge detail. No
  count change.
- Model **1305 parts**; rig **16 joints, 1304 driven**; `desert.pipe` **1333** (1304 mech +
  29 env). Preview equals rigged rest (`35174102…0f80a9548`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 630 — primary-red pad outer shells (v0.643)

- Material pass: `pad_outer_shell_*` switches red_mid → red, so the outer shoulder shell
  reaches the bright primary red of the concept; the rim, top cap and wheel hardware keep
  their stepped values. No count change.
- Model **1305 parts**; rig **16 joints, 1304 driven**; `desert.pipe` **1333** (1304 mech +
  29 env). Preview equals rigged rest (`e85a6282…2e036b5a`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 631 — refresh GLB after pad material pass (v0.644)

- Deliverable refresh: re-exported `sandbox/mechR.glb` from the current pipe (1.83 s,
  8,036,968 bytes; includes the red ear pods, visor, pad rims, outer shells and bicep
  grille). `sculta inspect` reads V=86,488 F=168,436 WT=ok. Rebuilt the local
  `sandbox/mechR-turnaround.png` (2,026,043 bytes).
- Model **1305 parts**; rig **16 joints, 1304 driven**; `desert.pipe` **1333** (1304 mech +
  29 env). Geometry unchanged; preview equals rigged rest (`e85a6282…2e036b5a`); strict
  eval and full views exit 0. Not 1:1; goal active.

## Round 632 — deeper pec V (v0.645)

- Shape pass: pectoral yaw 4° → 6° about the inner edge (x=±0.07). The outer edges
  recede more, deepening the V-shaped chest front; the ports, glow strips and bolts
  rotate with the plates. No count change.
- Model **1305 parts**; rig **16 joints, 1304 driven**; `desert.pipe` **1333** (1304 mech +
  29 env). Preview equals rigged rest (`f3b6b918…d520caa92`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 633 — V plate centre spine (v0.646)

- Detail pass: a narrow red_dark spine (0.022×0.03×0.22) runs down the centre of the
  lower-chest V shield, y=-0.615, z=3.11. The V now reads as a crested shield instead of
  a flat field. One new part, in the chest scale group.
- Model **1306 parts**; rig **16 joints, 1305 driven**; `desert.pipe` **1334** (1305 mech +
  29 env). Preview equals rigged rest (`58aaa8e9…f720b98b`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 634 — redder codpiece sides (v0.647)

- Material pass: `codpiece_side_r/l` switch red_dark → red_mid, so the pelvis shield
  sides join the red codpiece ridge and top plate; the steel lower cap still separates
  the crotch. No count change.
- Model **1306 parts**; rig **16 joints, 1305 driven**; `desert.pipe` **1334** (1305 mech +
  29 env). Preview equals rigged rest (`20b7a5f1…0185c0b5`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 635 — refresh GLB and turnaround (v0.648)

- Deliverable refresh: re-exported `sandbox/mechR.glb` from the current pipe (1.76 s,
  8,048,440 bytes; includes the deeper pec V, V-shield spine and red codpiece sides).
  `sculta inspect` reads V=86,536 F=168,528 WT=ok. Rebuilt the local
  `sandbox/mechR-turnaround.png` (2,028,142 bytes).
- Model **1306 parts**; rig **16 joints, 1305 driven**; `desert.pipe` **1334** (1305 mech +
  29 env). Geometry unchanged; preview equals rigged rest (`20b7a5f1…0185c0b5`); strict
  eval and full views exit 0. Not 1:1; goal active.

## Round 636 — redder hip-skirt trims (v0.649)

- Material pass: `hip_skirt_trim_*` switches red_dark → red_mid; the upper front hip
  trim now joins the red skirt, while the outer plate, cap and lower flap keep their
  darker values. No count change.
- Model **1306 parts**; rig **16 joints, 1305 driven**; `desert.pipe` **1334** (1305 mech +
  29 env). Preview equals rigged rest (`41869012…033f7531`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 637 — refresh GLB with the hip trim (v0.650)

- Deliverable refresh: re-exported `sandbox/mechR.glb` from the current pipe (1.83 s,
  8,055,784 bytes; includes the red hip-skirt trims). `sculta inspect` reads V=86,536
  F=168,528 WT=ok. Rebuilt the local `sandbox/mechR-turnaround.png` (2,033,402 bytes).
- Model **1306 parts**; rig **16 joints, 1305 driven**; `desert.pipe` **1334** (1305 mech +
  29 env). Geometry unchanged; preview equals rigged rest (`41869012…033f7531`); strict
  eval and full views exit 0. Not 1:1; goal active.

## Round 638 — V spine bolt and core test sweep (v0.651)

- Detail pass: one small steel bolt at the centre of the V spine (0, -0.635, 3.12),
  making a clean left/centre/right row with the two upper V bolts. One new part.
- QA: `cargo test -p sculta-core --release` is green (11 tests, 0 failures) and the
  active goal revision is 8/640.
- Model **1307 parts**; rig **16 joints, 1306 driven**; `desert.pipe` **1335** (1306 mech +
  29 env). Preview equals rigged rest (`836b3c31…a9669f97`); strict eval, full views and
  2K hero exit 0. Not 1:1; goal active.

## Round 639 — refresh GLB with the V spine bolt (v0.652)

- Deliverable refresh: re-exported `sandbox/mechR.glb` from the current pipe (2.08 s,
  8,058,284 bytes; includes the V spine bolt). `sculta inspect` reads V=86,560 F=168,572
  WT=ok. Rebuilt the local `sandbox/mechR-turnaround.png` (2,033,415 bytes).
- Model **1307 parts**; rig **16 joints, 1306 driven**; `desert.pipe` **1335** (1306 mech +
  29 env). Geometry unchanged; preview equals rigged rest (`836b3c31…a9669f97`); strict
  eval and full views exit 0. Not 1:1; goal active.

## Final state (round 640)

- Model: **1,307 parts**; rig: **16 joints, 1,306 driven**; `desert.pipe`: **1,335**
  (1,306 mech + 29 env). Generators: `tools/mech_red.py`, `tools/desert_scene.py`.
- Deliverables: `sandbox/mechR.glb` (8,058,284 bytes, V=86,560 F=168,572, WT=ok),
  `sandbox/mechR.pipe`, `sandbox/mechR.json`, `sandbox/mechR-pose.json`,
  `sandbox/desert.pipe`, local `sandbox/mechR-turnaround.png`, `sandbox/ref-vs-current.png`.
- Verified: `cargo test -p sculta-core --release` green (11 tests); strict eval, rest /
  pose / side / back views, 2K hero and preview all exit 0; preview = rigged rest
  (`836b3c31…a9669f97`).
- Honest gaps: the reference is concept art with no mesh source, so this is a procedural
  approximation, not a measured 1:1 copy. The shoulder-pad silhouette, chest depth,
  finger/gun grip and surface wear still differ. P1's 4-view ≤12 ms target and the
  three.js comparison remain open; GI is P2. The goal stays active.

## Next passes

1. Shoulder and chest layering: outer rim, inset panels, cut-outs; reduce the slab read.
2. Hands, rifle and feet: visible grip, more distinct thumb/fingers, heavier toe and heel.
3. Surface pass: reusable red paint / worn metal texture, more panel seams, bolts and vents.
4. Rig and pose: new `mechR.json`, head/arm channels and a bent-knee test; then a hero still.
