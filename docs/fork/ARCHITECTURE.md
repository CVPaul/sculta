# Sculta 代码地图

基于 `bdf8553` 实测：8 个 crate，131 个 `.rs`，约 9.4 万行。

## crate 划分

| crate | 行数 | 文件 | 职责 |
|---|---:|---:|---|
| `sculta-core` | 54,653 | 60 | 几何内核：网格、布尔、图元、算子、UV、导出、渲染 |
| `sculta-print` | 16,055 | 12 | 3D 打印配套（opt-in，不在 default-members） |
| `sculta-lang` | 13,150 | 33 | `Sculta-Pipe` 语言：词法、解析、求值、管道 |
| `sculta-cad` | 6,001 | 10 | CAD/STEP 相关 |
| `sculta-mcp` | 2,159 | 2 | MCP 服务器（4 个工具） |
| `sculta-cli` | 1,942 | 12 | CLI 入口、参数、输出编排 |
| `sculta-wasm` | 921 | 1 | WASM 绑定 |
| `sculta-server` | 857 | 1 | opt-in HTTP 服务 |

`default-members` 只有 core / lang / cli / mcp，其余要显式 `-p` 构建。

## core 模块（按体量）

| 模块 | 行数 | 职责 |
|---|---:|---|
| `boolean.rs` | 7,483 | 严格流形布尔（BVH 局部化、批量、多孔） |
| `ops.rs` | 3,671 | 倒角/挤出/内外偏移/镜像/阵列等算子 |
| `export.rs` | 2,940 | glb / step / 3mf / stl / obj / svg / blend 导出 |
| `scene.rs` | 2,814 | 命名部件、实例、分组 |
| **`render.rs`** | **2,350** | **零 GPU 软件预览渲染器** |
| `step_brep.rs` | 2,072 | 解析 B-Rep（平面/柱/锥/球/环面）导出 |
| `primitives.rs` | 1,896 | box/cyl/cone/sphere/torus/pipe/loft/gear… |
| `mesh.rs` | 1,919 | `PolyMesh` 数据结构、焊接、法线 |
| `uv.rs` | 1,779 | LSCM / triplanar 展开 |
| `import.rs` | 1,385 | glb/obj/stl 导入 |
| `features.rs` | 1,378 | 几何事实提取（平面、孔、对称、壁厚） |
| `deform.rs` | 1,168 | solidify / deform |

## 数据流

```
pipe 文本
  → sculta-lang: 词法/解析/求值（管道表达式）
  → sculta-core: primitives → ops → boolean
  → mesh::PolyMesh（水密多面体）
  → export.rs（glb/step/3mf…）  或  render.rs（PNG 预览）
```

## 渲染器现状（这是我们要动的地方）

`render.rs` 的实现要点：

- **Z-buffer 软件光栅**，SIMD（`F32x4`）化的内循环
- 着色：半球光 + 主光 + 轮廓光，**按面**（per-face）着色
- **SSAO**：4-wide SIMD 屏幕空间遮蔽 + 轮廓线（`apply_ssao_and_silhouettes`）
- **抗锯齿**：8×8 超采样（`render.rs:906` 附近）
- 相机：`render/camera.rs` 的 `Camera { eye, target, up, fov_y_degrees, ortho_height }`
  ——**任意机位是支持的**，`--view quad|iso|front…` 只是预设
- 帧缓冲：`rgb: Vec<u8>` / `alpha: Vec<u8>`——**8-bit，没有 HDR 中间缓冲**
- 输出：纯 Rust PNG 编码器（约 4 ms）

### 三个关键结论

1. **没有贴图采样**。`render.rs` 里没有 UV/texel 相关代码；贴图只存在于导出
   的 `.glb` 里（导出带 LSCM UV）。所以模型在 Sculta 自己的预览里永远是纯色。
2. **没有阴影**。没有 shadow map，也没有光线追踪阴影。
3. **着色是 per-face 不是 per-pixel**。即使加了贴图，也要同时把着色改成逐像素，
   否则曲面细分不够时会出现硬块。

这三点决定了第一步该做什么，见 `MILESTONES.md`。
