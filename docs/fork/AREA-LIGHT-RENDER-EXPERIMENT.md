# Finite-rectangle diffuse renderer experiment

2026-12-17 · opt-in experimental increment, **not** film-quality or global-GI completion.

## Status and scope

`sculta-core` now has an **optional** `area-light-experiment` Cargo feature and an
off-by-default, thread-local RAII runtime guard. With the feature disabled, the core does not
link `sculta-area-light` and the renderer contains the old point-sampled emissive path. With the
feature compiled but no live guard, the old path is also used. Workspace `default-members` is
unchanged, and no CLI scripting surface, camera, exposure, film render, existing PNG, or GIF was
changed.

The opt-in call is deliberately small:

```rust
let experiment = sculta_core::render::begin_rectangle_diffuse_experiment();
// Existing production mesh/camera/render calls, including their old material and light setup.
let png = sculta_core::render::render_camera_png_bytes(&mesh, &camera)?;
// Read diagnostics before dropping the guard.
let stats = sculta_core::render::rectangle_diffuse_stats();
drop(experiment);
```

The guard is thread-local and not `Send`. Its outermost `Drop` disables the experiment, clears
rectangle metadata and resets diagnostics. Nested guards do not reset the outer measurement.
No environment, emissive-gain, renderer-reset, or render-state global is changed by this runtime
switch; test setup and restoration are separate concerns.

## Actual production bridge

The live route is the inline `RenderTri` preparation in `render_framebuffer`, followed by
`gather_emitters_with_materials` and `shade_pbr`. There is no separately named production
`prepare_render_tris` function in this source revision.

A feature-enabled render adds an original face index to `RenderTri`. At emitter gathering, each
triangle can propose its real source `PolyMesh` face. A retained emitter receives rectangle
metadata **only** when its complete old cluster consists of exactly the two triangles from that
one four-corner face and their summed area agrees with the polygon area. A second face joined to
the cluster invalidates the candidate. The original ordered `f64` corners and polygon Newell
normal are retained; positions are never inferred from a bounding box or unrelated triangles.

The metadata sidecar follows the **already sorted, material-limited and globally limited** old
emitter order. The 32-global / 8-per-material budgets and their actual material IDs are not
reimplemented or relaxed. Non-retained clusters and incomplete/mixed-face clusters remain old
point patch emitters. Consequently, a mixed render is **not** automatically an integrated
area-light scene; `RectangleDiffuseStats` reports retained-source counts and rejection/fallback
counters.

### Radiance, shading and visibility

- The rectangle sidecar stores `cl.color / w`, the already prepared per-channel emissive radiance
  **L**, including material `emissive_strength * emissive_gain()` exactly once.
- The existing point emitter keeps its historical RGB `L * A / pi`; that old intensity is not
  passed to the finite-area integral as if it were radiance.
- For a supported source and receiver that enter the old centroid emitter branch, only the old
  centroid **diffuse** term is replaced. The new scalar coefficient already contains both `1/pi`
  factors, receiver `N.L`, source `(-L).emit_normal`, range window, distance softening, one
  source stand-off and uniform visibility. Receiver linear base colour and `1-metallic` multiply
  it outside once. There is no additional strength, gain, cosine or visibility multiplication.
- The existing old centroid GGX term, its old point RGB and its scale are retained unchanged.
  **This is not area-light specular.** Directly visible emissive surfaces are also unchanged.
- No shadow map is added or reindexed. The same existing per-emitter centroid shadow lookup is
  supplied as the coefficient's one `uniform_visibility` scalar and to the retained point GGX
  term. Shadow variation across the rectangle is not sampled.
- The bridge currently runs after the old centroid distance, receiving-cosine, source-cosine and
  attenuation early-outs. Those old cut-offs therefore still limit where the experimental
  integral is called. This is intentionally a scoped bridge, not a redesigned emitter backend.
- `UnsupportedNonParallel`, malformed geometry and nonconvergence return to the old point term
  and increment separate counters. They are never called successful area integration. Correct
  back-facing source geometry gives exact zero; the old receiving/source cosine checks keep light
  out of the wrong hemisphere.
- The integral evaluates in `f64`; its coefficient and production colour accumulation are cast to
  `f32`. Tests compare raw scene-linear HDR with explicit conversion/rounding tolerance, not LDR
  sRGB differences or byte identity for the opt-in result.

## Real small-scene fixture

The focused test builds a production `PolyMesh` floor and a production rectangular box. Only the
box's genuine outward `-Z` bottom face receives the emissive material. Its ordered bottom quad is
0.40 m × 0.035 m at `z=0.08`; the floor receiving normal at `z=0` is `+Z`. The original corners
therefore remain at `z=.08`, the numerical integral applies `+normal*0.02` to `z=.06`, and the old
point centroid is independently at `z=.06` (within its existing `f32` conversion error). The
source is not shifted twice.

Emission `[1.0,0.7,0.3]`, material strength 800 and shot gain 1.25 produce prepared
`L=[1000,700,300]` and the range cap 6 m. The floor uses a non-grey base colour and metallic 0.25.
Environment/key/fill/other lights are made dark by ordinary test setup, with a zero environment
map; camera and exposure are not changed between point and area measurements. The tests project
an off-axis receiver through the real camera, execute the actual raster/shader path and capture
raw linear HDR.

The focused tests also check:

1. Two default renders have equal finished PNG bytes, raw HDR and a combined PNG+HDR checksum;
   after guard `Drop`, another render restores those exact results.
2. Per-channel old RGB remains `L*A/pi`, prepared radiance is not doubled, and real opt-in HDR
   agrees with old HDR minus independently reconstructed centroid diffuse plus finite-area
   diffuse. Both off-axis cosines are spatially meaningful and positive; the reversed receiving
   normal stays dark.
3. A nonparallel receiver returns exactly the old point shading result and increments its fallback
   counter rather than becoming zero, a bounding rectangle, or a claimed integral.
4. Winding/normal mismatch and a malformed quad are rejected. A valid source viewed from its back
   returns exact zero. Two nearby but distinct same-material quads retain the old merged point
   source and are not promoted to one integrating rectangle.

## Measured one-frame result: expensive, not production-ready

The figures in this section are the original pre-optimization measurements. A later
bookkeeping change was remeasured on the real bridge: 96×64 is now **25.343 s** and 32×24 is
**4.533 s**; see [Bookkeeping optimization](#bookkeeping-optimization-post-delivery-2026-12-17).
Even the improved numbers remain too slow for production use.

The explicitly named, ignored `one_frame_area_experiment_96x64` test measured one opt-in frame at
**96×64**, one shutter sample, one retained emissive patch and one supported rectangle. The full
correctness check also rendered the default twice and once after guard restoration; no movie or
validated movie output was generated. Timing below is one measured default repeat and the one
opt-in frame on this WSL host, not a benchmark distribution.

| Observation | Measured value |
|---|---:|
| Default repeated render | 6.383 ms |
| Opt-in frame | **180,429.517 ms (180.43 s)** |
| Supported retained rectangle patches | 1 |
| Integral calls in opt-in frame | 6,144 |
| Total leaf cells in opt-in frame | 22,777,766 |
| Nonparallel / invalid / nonconvergence fallbacks | 0 / 0 / 0 |
| Receiver `(0.305,-0.045,0)` | pixel centre `(78.5,36.5)` |
| Coefficient at receiver | `8.33096143577278614e-4` |
| Receiver coefficient error estimate / leaves | `8.331e-14` / 3,758 |
| Default raw RGB | `[0.0366809, 0.06062987, 0.04899977]` |
| Opt-in raw RGB | `[0.084998734, 0.141718, 0.114874676]` |
| Maximum actual vs expected `f32` channel error | `1.490e-8` |
| Repeated/default-and-restored combined checksum | `e7783625fb6de018` |

The opt-in RGB values are a numeric A/B observation, **not an improvement percentage or a claim
about perceived image quality**. The default/restore checksum compares repeated runs of the same
fixture; it is not a replacement for original movie acceptance frames.

The exact routine feature command was:

```bash
cargo test -p sculta-core --release --offline --features area-light-experiment \
  area_light::tests -- --nocapture --test-threads=1
```

It exited **0**, reporting **3 passed and 1 ignored**; the ignored 96×64 case is not included in
that pass count. The routine correctness test uses the same production scene at 32×24 and receiver
`(0.31,-0.05,0)` so ordinary feature test runs do not repeat the three-minute frame. Its final
release run also passed (3 passed, 1 ignored), with 768 integral calls, 4,166,060 total leaf cells,
zero nonparallel/invalid/nonconvergence fallbacks, and a 62,590.863 ms opt-in frame (3.868 ms for
the measured default repeat). The direct coefficient was `7.63767280903948479e-4` with 3,420
leaves; maximum actual versus expected `f32` channel error was `7.451e-9`. Default raw RGB was
`[0.034551993,0.0571236,0.04616959]`, opt-in raw RGB was
`[0.07794781,0.12995148,0.10533398]`, and the repeated/default-restored checksum was
`974004be1e977b90`. This run's complete focused test time was 62.64 s; smaller does not mean cheap,
and the leaf count was not proportional to pixel count. The ignored 96×64 path must be requested
explicitly:

```bash
cargo test -p sculta-core --release --offline --features area-light-experiment \
  one_frame_area_experiment_96x64 -- --ignored --nocapture --test-threads=1
```

**Performance conclusion:** about 180 seconds for one tiny frame is far too costly for normal
Sculta work. No integration tolerance, production early-out, camera, exposure, or default-renderer
threshold was loosened to make this look faster. Leaf-cell behaviour and a useful area-light
sampling/caching design remain future work; the existing two-/eight-point (per axis) difference
remains an error estimate, not a rigorous production bound.

Source inspection explains the dominant bookkeeping cost of that original implementation. Its
adaptive loop recomputed the coefficient sum, error-estimate sum and maximum-error cell index with
three linear `Vec` scans on every split. For a final `N`-leaf call its repeated list visits were
therefore `3*N*(N-1)/2`, while its two new children per split require `136*(N-1)` tensor
quadrature density evaluations (4 coarse + 64 fine tensor points per new cell). At this fixture's
receiver, `N=3758` means **21,178,209 repeated list visits versus 510,952 new density
evaluations**. The implementation and original error controls were left intact in that delivery;
replacing the scans is a separate, validated increment described below.

## Delivery validation

On the stable source used for this delivery:

- The routine feature command shown above exited **0**: **3 passed, 1 ignored**; the active
  lib-test phase took **62.64 s**. The ignored case was not counted as a routine pass.
- `cargo test --workspace --release --offline` exited **0**. Every reported test result was `ok`
  with zero failures, including ordinary feature-disabled `sculta-core` **122 passed** and
  `sculta-area-light` **7 + 7 passed**. Cargo reported the release compile/link phase at **6m18s**.
- `cargo build --release --offline` exited **0** (final build phase **0.91 s**).
- `cargo tree -p sculta-core --offline -e normal` listed only the previous normal dependencies and
  **no `sculta-area-light`**, confirming that the optional experiment is not linked into ordinary
  core builds.

The WSL commands ran from the repository root in checked scripts with real exit codes. Existing
compiler warnings were not represented as newly fixed. No movie was rendered and no optional PNG
or HDR file is offered as validated movie output.

## Bookkeeping optimization (post-delivery, 2026-12-17)

The adaptive refinement now keeps the aggregate value, aggregate error estimate and maximum-error
cell in `O(log N)` state instead of rescanning a `Vec` three times per split. A `BinaryHeap`
orders by total error, then the **current** physical slot, then a generation serial, so later
physical slots still win ties exactly like the original `max_by`. `swap_remove` moves the last
slot into the split slot and pushes an updated generation; stale entries are discarded lazily.
Left and right children are still pushed in that order. The numerical cell evaluator, midpoint
and axis choice, geometry/orientation checks, early-outs, tolerances, finite checks and the
65,536-leaf cap are unchanged. Value and error sums are now Neumaier-compensated incremental
remove-parent/add-left/add-right sums, so their rounding is not bitwise identical to the old
physical-order left fold.

Validation in the isolated A/B workspace (see `sculta-validation/area-quadrature-bookkeeping/REPORT.md`
outside the repository):

- **20/20** tests pass: the original 14 unchanged tests, 5 ordering/trace unit tests and 1
  independent midpoint test for the exact real-direct-96 geometry. Midpoint 128 result
  `8.33023223342712824e-4`, delta `7.292e-8`, unchanged convergence criteria.
- Across eight valid public cases the leaf count and error-estimate bits are identical; the
  maximum absolute relative coefficient difference is `5.19e-15`, and converted `f32` value bits
  are identical in these cases. All 3,757 splits of the real-direct-96 case match the original
  scan loop cell-for-cell (bounds, coarse and fine values); another traced case is the cyclic
  winding control. Other benchmark cases have final value/estimate/leaf comparisons, not an
  asserted full trace, and no all-input late-stopping proof is claimed. Invalid orientations still
  return their original errors.
- Four fresh-process medians per implementation (release, same binary configuration):
  real-direct-32 `19.665 → 4.029 ms` (4.88×), real-direct-96 `22.414 → 4.575 ms` (4.90×),
  15,256-leaf case `329.152 → 19.354 ms` (17.01×), near-edge `77.927 → 10.105 ms` (7.71×).
  The 27-leaf far-field case got slower, `33.80 → 37.55 µs` (11.1%; microsecond scale). One
  whole-process peak-RSS measurement was `3,680 → 4,280 KiB` (+600 KiB, not a renderer total).

Real-bridge remeasurement with the optimized crate (same scene, same camera, same one-frame
checks) exited **0**:

| Fixture | Pre-optimization | Post-optimization | Default repeat (post, one measurement) |
|---|---:|---:|---:|
| 32×24 opt-in frame | 62,590.863 ms | **4,532.668 ms** | 2.018 ms |
| 96×64 opt-in frame | 180,429.517 ms | **25,342.913 ms** | 7.758 ms |

The 32×24 run reported 768 integral calls / 4,166,060 leaves, default checksum
`974004be1e977b90`, coefficient `7.63767280903947395e-4`, max expected-vs-actual `f32` error
`7.451e-9`, and zero fallbacks. The 96×64 run reported 6,144 calls / 22,777,766 leaves,
checksum `e7783625fb6de018`, coefficient `8.33096143577279264e-4`, max `f32` error `1.490e-8`,
and zero fallbacks. These match the pre-optimization runs; the `f64` coefficient's last bits
differ. The 96×64 ignored experiment is still explicitly named and remains too slow for normal
work — 25 s for a 96×64 frame is not acceptable production performance. The optimization removed
the measured `O(N²)` scans; it did not change geometry coverage or add any missing lighting
component.

## Residual limits

This increment does **not** provide general tilted or malformed polygon area integration, complete
mesh-to-area-light conversion, every-retained-patch integration, GGX-area specular, real varying
area shadows, multi-bounce diffuse GI, physical transmission/refraction, foot IK, an
EEVEE-equivalent renderer, or film-grade quality/performance. The original 848×356, 132-frame,
24 fps film acceptance state and files are untouched. The experiment produces no new validated
movie output.
