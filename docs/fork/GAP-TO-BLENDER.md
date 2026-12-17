# Sculta 距 Blender 的具体差距

每条都标了**证据**（代码位置或实测），没验证的一律标「待核实」。
判据是 EEVEE 的图像与材质能力，不是 Cycles；这不是纯 CPU 实时性能或功能完整性声明。

## 一、渲染（主要差距，也是我们的主战场）

| 能力 | Blender / EEVEE | Sculta 现状 | 证据 |
|---|---|---|---|
| 逐像素 PBR（GGX 高光） | 有 | **有**，PBR 路径透视正确插值；仍保留 Gouraud / 顶点色等 8-bit 分支 | `shade_pbr`、`raster_tri_shaded`、逐像素 UV / 法线求值 |
| 贴图采样（albedo/normal/ORM） | 有 | **有**：基色、切线空间法线 / `normal_scale`、粗糙度 / 金属度 ORM；**emissive 纹理尚未在这条渲染路径采样** | `prepare_render_tris` 与 `shade_pbr` 调用点的 `tex / normal_tex / orm_tex` |
| 阴影 | shadow map | **有**：主光正交图、点光 / 聚光透视图、保留发光 patch 的透视图；含 PCF / 接触硬化近似，不是光追或级联阴影 | `ShadowMap`、`LampShadow`、`gather_emitter_shadows` |
| 环境光遮蔽 | SSAO / 光线追踪 AO | **有（SSAO-lite）** | `apply_ssao_and_silhouettes`，SIMD 4-wide |
| 环境光照（IBL / HDRI） | 有 | **有**：Radiance RGBE，背景 / 反射 / 漫反射共用环境；粗糙度 mip 是近似，不是逐微表面波瓣的预滤波 | `EnvMap`、`diffuse_irradiance`、`MILESTONES.md` P1 的 5-tap 白炉测试记录 |
| 全局光照 | EEVEE 有近似的 | **默认只有受控局部点采样近似**：外法线 / 朝向聚类，L·A/π，**全局 32、每材质 8**；显式 feature + live guard 下仅符合条件的原矩形面替换局部 diffuse，仍不是完整漫反射间接 GI | `gather_emitters_with_materials`、`render/area_light.rs` 与对齐的 emitter shadow slices |
| 有限面积发光几何 | 有面光源 | **有 opt-in 数值底座与受限真实 renderer 原型**：仅在 core 的 `area-light-experiment` feature 且线程局部 live guard 同时存在时，符合“一张原始四角面完整两个三角形”的保留 patch 才调用局限漫反射积分；默认 / 无 guard 仍点采样。无默认 CLI / 电影启用 / default-members 改动；倾斜 / 非矩形、面积阴影、area GGX、间接 GI、物理透射仍未实现。96×64 单帧实测 180.43 s，不是正常生产成本 | [`sculta-area-light`](../../crates/sculta-area-light/src/lib.rs)、[`render/area_light.rs`](../../crates/sculta-core/src/render/area_light.rs)、[实接记录](AREA-LIGHT-RENDER-EXPERIMENT.md) |
| 线性色彩 + 色调映射 | 有，视图变换可配 | **有**：f32 场景线性 HDR、曝光、ACES、sRGB，以及线性光里的 bloom / 快门积分 | `Framebuffer.hdr`、resolve / shutter 路径 |
| HDR / 16-bit 输出 | OpenEXR | **内部有 f32 线性 HDR；对外仍是 8-bit PNG，没有 OpenEXR** | `HDR_CAPTURE / CAPTURED_HDR` 与 PNG 输出；内部缓冲不等于 EXR 导出 |
| 抗锯齿 | TAA | **没有已验证的 TAA**；不能再引用旧文未经验证的“8×8 超采样” | 当前 `TriCoverage` / 光栅路径；无 8×8 或 TAA 验收记录 |
| 任意机位 | 有 | **有** | `Camera { eye, target, up, fov_y_degrees }` |
| 景深 | 有 | **有**：透视机位的薄透镜 gather，在线性 HDR 中做；不是完整镜头 / 散景模拟 | `Lens`、`apply_dof_vp` |
| 运动模糊 | 有 | **有**：平移 / 旋转机位的有限子帧，在线性辐亮度中积分；采样不足仍会重影 | `set_shutter`、`set_shutter_pan` |
| 多光源 | 有 | **有**：主光 / 补光、点光、聚光、解析软箱与有预算的发光 patch | `shade_pbr` 与各 light 收集路径 |
| 透明 / 透射 | 有近似折射与混合 | **部分**：alpha / transmission 进入排序混合；**不是能量守恒的物理折射，也没有穿过介质后的发光传输** | `prepare_render_tris` 的 alpha 计算与 `blend` |
| 刚体骨架与运动 | 有骨骼、蒙皮、IK | **有刚体部件层级、关节 / 关键帧；无蒙皮、脚部 IK 或接地求解** | `rig.rs`、`Scene::pose_in_place`，P4 弯腿验证的限制说明 |

**有限面积数学底座与受限实接仍不是 EEVEE 面光源**：新系数复用严格平行矩形 / 法线绕序 / 半球校验，
把旧点 patch 的 `L·dA/π`、接收 Lambertian `1/π`、接收与出射两个余弦、range window、
`r²+0.05 m²` 软化与 `+normal·0.02 m` stand-off 积到同一约定；已准备发光色的
`emissive_strength × emissive_gain()` 仍只应用一次。它按每单位已准备源辐亮度给出当前
Sculta 校准系数，不是普适单位 irradiance，不含 base / metallic / GGX。
uniform visibility 只是旧质心对照用的常数，不是真面积阴影。求积最多 65,536 叶单元，
每轴 2 点 / 8 点（8 点为 4 个正节点加正负号）求积差是**误差估计而非截断不连续处的严格
数学界**；独立 16→128 中点细化、远场 / 小 patch 与近场实测见 `MILESTONES.md`。
保留一个矩形点云不等于每个 patch 都被一致积分。逐轮全量扫描的簿记已用最大误差堆和
补偿增量求和替换（真实 opt-in 96×64 从 180.430 s 降到 25.343 s，32×24 从 62.591 s
降到 4.533 s），但每帧仍远慢于生产可用，且只覆盖合格平行矩形。

在前述数学底座之后，`area-light-experiment` 和 live guard 的组合现已走真实
`RenderTri → emitter → shade_pbr → raster → 线性 HDR` 路径：仅替换合格者旧 centroid diffuse，
保留旧 centroid GGX 和同一 scalar shadow visibility，source stand-off / strength / gain 均只一次。
这是**新实接事实，不改写上述数学验证，也不扩大其定义域**。严格原始四角保留、`f64→f32`
误差、默认 off / guard Drop 等价、fallback 计数与 32×24 / 96×64 实测见
[`AREA-LIGHT-RENDER-EXPERIMENT.md`](AREA-LIGHT-RENDER-EXPERIMENT.md)。普通 feature 测试仍会跑
32×24，但更重 96×64 只归 `--ignored` 命名实验，不能算作普通快速回归通过。

**后续排序**：面积光与多次漫反射、物理透射 / 介质内光传输 → 更精确的 IBL 预滤波与抗锯齿 → 同场景图像对比。
这里说的是画质和材质里程，不是把纯 CPU 软件渲染包装成 EEVEE 级实时性能。现有 50 ms
时序断言附近宿主敏感且余量很低；本次也没有生成电影帧或做画质 / 性能完成验收。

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
| 骨架 / 蒙皮 / 形变键 / 动画 | 有 | **刚体 rig 已有**；无角色蒙皮 / 形变键，关节动画已有但无脚部 IK / 接地求解 | `rig.rs`、P4 刚体关节与弯腿验证 |
| 程序化节点 | 有（几何节点） | **部分**（pipe 语言 + `def` 宏 + 列表推导） | `sculta-lang` |

结论：**建模侧不需要全面追**。当前主要差距仍在渲染侧。雕刻、角色蒙皮与非刚体角色动画是另一个量级的问题，短期不碰。

## 三、IO

| 能力 | Blender | Sculta 现状 |
|---|---|---|
| glTF 导入导出 | 有 | **有**（PBR + UV + 透射扩展） |
| STEP AP214（B-Rep） | 有 | **有**（解析平面/柱/锥/球/环面） |
| OpenUSD | 有 | 规划中（`sculta-ue`） |
| Alembic | 有 | 无 |
| OpenEXR | 有 | 无 |

## 四、我对"追平 Blender"的判断

不追平的：雕刻、角色蒙皮、非刚体角色动画、材质节点编辑器。那些是另一个量级的产品。
要继续追的是**渲染图像与材质质量**，判据是 EEVEE 那一档，不是 Cycles，也不是纯 CPU 实时性能或"功能完整"声明。

已经有一个真实、可量化的 BRDF 数值校验（`MILESTONES.md` P1）：

> `tools/refcheck.py` 用独立蒙特卡洛积分检查同一套微表面 BRDF，再套同样的 ACES + sRGB；
> 均匀环境下 0.5 反照率镜面金属的平均 **ΔE 为 3.78**。这还推动了 split-sum LUT 的能量修正。

**这条证据的边界**：它不是同一场景、同一相机的 Blender / EEVEE 截图对比，不能据此说画面已经追平。
同一 `.glb` 与 three.js / EEVEE 在明确场景与机位下的图像验收仍待做；旧的"因为没有逐像素管线所以无法比较"已经不符合现状。
