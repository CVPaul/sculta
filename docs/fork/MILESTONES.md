# 里程碑

长期项目，节奏是「慢慢做」。每个阶段都有**验收条件**，没满足就不算完成。
P0 已完成；P1 是下一个动手点。

---

## P0 · 环境与基线（已完成，2026-12-16）

- [x] fork 到 `CVPaul/sculta`（上游只收 issue，不收 PR）
- [x] 克隆到 `C:\Users\xqli\WorkSpace\sculta`（WSL 里构建）
- [x] Rust 1.100.1 + `cargo build --release` 通过
- [x] 冒烟：`sculta eval --strict --scene --out --render` 出 glb + png，8.91 ms
- [x] `cargo test -p sculta-core --release` 通过
- [x] 架构地图、差距分析、本文件

**基线数据**（后续做回归对比用）：

| 指标 | 值 |
|---|---|
| 构建（release，default-members） | 见 `docs/fork/README.md` 命令 |
| `eval` 一个带孔的板 | 8.91 ms |
| 预览渲染（4 视图 PNG，23.5 KB） | 约 4 ms（README 声称 2.8 ms） |
| 单元测试 | 全绿 |

---

## P1 · 材质层：让模型有贴图

**为什么先做这个**：现在的预览渲染器不知道 UV 存在，所以模型永远纯色。
这是"demo 感"的第一来源——玩家看到的不是材质，是塑料。

要动的地方：`crates/sculta-core/src/render.rs` 的着色路径，加贴图采样。

- [ ] `Framebuffer` 前面加一层线性 HDR 缓冲（`Vec<f32>`），最后统一做色调映射
- [ ] 纹理采样：从 `MeshStandardMaterial` 的贴图表里读 albedo / normal / roughness / metalness / emissive
- [ ] 逐像素着色替换 per-face 着色（保留 per-face 作为快速路径，用开关切换）
- [ ] sRGB → 线性 → ACES → sRGB 的往返不丢信息

**验收条件**

1. 白炉测试（white furnace）：均匀环境光 + albedo=0.5 的球，输出像素值等于
   理论上限的 0.5±0.005（证明能量守恒没错）
2. 同一个 `.glb`，Sculta 与 three.js 各渲一张，逐像素平均 ΔE < 5，高光位置一致
3. 4 视图预览的耗时不超过基线的 3 倍（现在约 4 ms，上限 12 ms）

---

## P2 · 光照层：阴影与环境光

**为什么**：没有阴影，物体不落地；没有 IBL，金属是黑的。

- [ ] 阴影贴图（方向光 + 聚光），可开关
- [ ] 环境贴图（小尺寸 equirect，PMREM 预滤波）
- [ ] 多光源与区域光的近似
- [ ] 软阴影（PCF 起步）

**验收条件**

1. 一个球放在地面上，阴影方向与光源方向一致（几何校验）
2. 金属球在 IBL 下不再渲成黑色（平均亮度 > 0.05）
3. 阴影开启后，SSAO 的可视差异 < 5%（两者不打架）

---

## P3 · 相机层：镜头

**为什么**：这是"像不像摄影"的分水岭。

- [ ] 景深（CoC 由光圈与焦距推出，不是手调 blur）
- [ ] 运动模糊（子帧累积）
- [ ] 曝光、白平衡、焦距、传感器尺寸
- [ ] 序列帧渲染（同一场景 t 从 0 到 N，确定性可复现）

**验收条件**

1. 同一场景两张不同光圈，清晰范围符合薄透镜公式（±10%）
2. 同一 t 渲染两次，输出字节一致（确定性）
3. 24 fps × 5 秒序列，单帧耗时不超过静帧的 1.2 倍

---

## P4 · 集成：回到 filmcore

- [ ] `filmcore` 的 stage 从 three.js 换成 `sculta-render`
- [ ] 保留 shot list / 剪辑 / 声音那套管线
- [ ] 用同一条太空电梯的分镜对比：three.js 版 vs sculta 版

**验收条件**：同一条 15 秒片，sculta 版本在**黑位比例、高光面积、平均饱和度**
三项指标上不输 three.js 版本，且不依赖浏览器。

---

## 不做的

- 雕刻、绑定、蒙皮、动画（上游也把它们列为配套应用）
- 材质节点编辑器
- 路径追踪（Cycles 那一档）——EEVEE 那一档就够
