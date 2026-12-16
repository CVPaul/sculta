# Sculta 距 Blender 的具体差距

每条都标了**证据**（代码位置或实测），没验证的一律标「待核实」。
判据是 EEVEE，不是 Cycles：我们要的是"实时但要电影感"，不是离线路径追踪。

## 一、渲染（主要差距，也是我们的主战场）

| 能力 | Blender / EEVEE | Sculta 现状 | 证据 |
|---|---|---|---|
| 逐像素 PBR（GGX 高光） | 有 | **无**，按面着色 | `render.rs` 着色路径只有 per-face 分支 |
| 贴图采样（albedo/normal/rough/metal/emissive） | 有 | **无** | `render.rs` 内无 UV / texel 相关代码；UV 只存在于导出的 `.glb` |
| 阴影 | shadow map | **无** | 全文件无 shadow 相关实现 |
| 环境光遮蔽 | SSAO / 光线追踪 AO | **有（SSAO-lite）** | `apply_ssao_and_silhouettes`，SIMD 4-wide |
| 环境光照（IBL / HDRI） | 有 | **无**，只有半球光近似 | 着色里固定半球 + 主光 + 轮廓光 |
| 全局光照 | EEVEE 有近似的 | **无** | — |
| 线性色彩 + 色调映射 | 有，视图变换可配 | **无**，帧缓冲是 `Vec<u8>` | `struct Framebuffer { rgb: Vec<u8>, … }` |
| HDR / 16-bit 输出 | OpenEXR | **无**，只出 8-bit PNG | 同上 |
| 抗锯齿 | TAA | **有**，8×8 超采样 | `render.rs:906` 附近 |
| 任意机位 | 有 | **有** | `Camera { eye, target, up, fov_y_degrees }` |
| 景深 | 有 | **无** | — |
| 运动模糊 | 有 | **无** | — |
| 多光源 | 有 | **部分**（主光 + 半球 + 轮廓，写死） | — |

**排序**：贴图 → 逐像素着色 → 阴影 → IBL → 线性色彩/色调映射 → 景深/运动模糊。
理由：前两项决定"模型看起来有没有材质"，后两项决定"画面像不像摄影"。

## 二、建模（差距比想象的小）

| 能力 | Blender | Sculta 现状 | 证据 |
|---|---|---|---|
| 布尔 | 有 | **有，且更严格**（strict 流形回滚） | `boolean.rs` 7,483 行 |
| 倒角 / 内外偏移 / 壳 | 有 | **有** | `ops.rs` |
| Catmull-Clark 细分 | 有 | **有**（带折痕） | `subsurf(levels, crease)` |
| 参数化图元 | 有 | **有**（gear/thread/loft/pipe/text3d…） | `primitives.rs` |
| 曲线（bezier/NURBS） | 有 | **部分**（`spec --topic curves`） | 待核实：是否能直接转实体 |
| 雕刻 | 有 | **无** | — |
| 重拓扑 | 有 | **无**（上游列为 deferred） | `ROADMAP.md` |
| 骨架 / 蒙皮 / 形变键 / 动画 | 有 | **无**（上游列为配套应用） | `ROADMAP.md` |
| 程序化节点 | 有（几何节点） | **部分**（pipe 语言 + `def` 宏 + 列表推导） | `sculta-lang` |

结论：**建模侧不需要追**。真正挡住画面的是渲染侧。雕刻和动画是另一个物种的问题，
短期不碰。

## 三、IO

| 能力 | Blender | Sculta 现状 |
|---|---|---|
| glTF 导入导出 | 有 | **有**（PBR + UV + 透射扩展） |
| STEP AP214（B-Rep） | 有 | **有**（解析平面/柱/锥/球/环面） |
| OpenUSD | 有 | 规划中（`sculta-ue`） |
| Alembic | 有 | 无 |
| OpenEXR | 有 | 无 |

## 四、我对"追平 Blender"的判断

不追平的：雕刻、绑定、动画、材质节点编辑器。那些是另一个量级的产品。
要追平的：**渲染器**。而且不需要追到 Cycles 的水平——EEVEE 那一档就够让
`filmcore` 那条片子从"demo"变成"能看"。

一个可量化的验收目标（写进 `MILESTONES.md` P1）：

> 同一个 `.glb`，Sculta 渲染出来的图和 three.js 渲染的图，逐像素平均色差
> ΔE < 5，且高光位置一致。
>
> 现在做不到，因为 Sculta 根本没有贴图采样和逐像素着色。
