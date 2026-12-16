# 这个 fork 是干什么的

`CVPaul/sculta` 是 [`wrong-nebula/sculta`](https://github.com/wrong-nebula/sculta) 的 fork。
上游只收 issue、不收 PR（见 CONTRIBUTING.md 与提交 `bdf8553`），所以我们的改动留在这个 fork 里。

## 目标

Sculta 现在是一个**建模内核 + 预览渲染器**。它离 Blender 的差距主要在**渲染**那一侧，
而不在建模那一侧。这个 fork 的长期目标是把渲染这一侧补上，让 Sculta 能直接产出
接近电影质量的画面，而不需要把模型导进 Blender。

上游自己也是这么规划的：`ROADMAP.md` 把
**"Headless PBR / EEVEE-style renderer"** 明确列为「核心范围之外的独立配套应用」。
我们做的就是那个应用。

## 为什么值得做

`filmcore` 那条片子暴露的问题，根源不是几何，是渲染：

| 缺什么 | 后果 |
|---|---|
| 逐像素 PBR | 金属没有高光形状，只能靠贴图假装 |
| 阴影 | 物体不落地，像贴上去的 |
| 环境光照（IBL） | 金属没有东西可反射，渲出来是黑的 |
| 色彩管线（线性 + 色调映射） | 8-bit 直接出图，高光一压就死 |
| 景深 / 运动模糊 | 画面永远像"实时引擎截图" |

这些恰好就是 EEVEE 存在的理由：**实时但要电影感**。Sculta 已经有一个
2.8 ms 的软件预览渲染器（`crates/sculta-core/src/render.rs`，2350 行），
它已经会 Z-buffer、SSAO-lite、8x8 超采样、任意相机——地基是有的，
缺的是**材质、光照、色彩**这三层。

## 怎么开始

```bash
# 全部命令在 WSL 里跑（Windows 侧连不上 GitHub，也装不了 Rust）
wsl -e bash -c 'cd /mnt/c/Users/xqli/WorkSpace/sculta && \
  export PATH=$HOME/.cargo/bin:$PATH && cargo build --release'
```

读的顺序：`docs/fork/ARCHITECTURE.md` → `docs/fork/GAP-TO-BLENDER.md` →
`docs/fork/MILESTONES.md`。

## 边界

- **不改 core 行为**，除非是 bug。新功能放 opt-in crate（照 `sculta-print`、
  规划中的 `sculta-ue` 的先例：不进 `default-members`，对核心 0 字节影响）。
- **上游文件尽量少改**，方便将来 rebase 到新版本。
- 我们的文档全部放 `docs/fork/`，根目录只加了一个指向这里的段落。
