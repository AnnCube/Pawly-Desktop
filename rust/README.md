# Pawly 的 Rust 引擎

`cat_engine` 是 [Pawly 桌面应用](desktop/README.md) 直接引用的 Rust 库。桌面入口负责系统输入、窗口、设置和音效，引擎负责行为、姿态和渲染。

| 模块 | 负责的内容 |
| --- | --- |
| [behavior.rs](src/behavior.rs) | 追赶、刹车、拖动、翻滚、眩晕和自由活动 |
| [animation.rs](src/animation.rs) | 动作姿态、过渡和玩具位置 |
| [rig.rs](src/rig.rs) | 猫咪骨骼、身体部件、配饰和玩具几何体 |
| [gpu.rs](src/gpu.rs) 与 [cat.wgsl](src/cat.wgsl) | wgpu 渲染、材质和遮挡 |

在此目录运行引擎测试和桌面测试。部分渲染测试需要可用的 GPU 后端。

```sh
cargo test --release --locked
cargo test --release --locked --manifest-path desktop/Cargo.toml
```
