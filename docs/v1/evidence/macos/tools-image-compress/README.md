# 图片压缩 macOS 实测

2026-12-20，macOS 15.0.1、arm64。原版 FlyEnv 4.21.2，固定源码 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust 起点 `f73fff44a9978bf9c82796bd3943445866d6aa24`。使用专属临时数据根与正式 Tools 入口的 NSH AppKit 开发宿主。面板尝试的宿主报告 build 1。锁屏时开发宿主将窗口内容绘制到截图。最终冻结验收待做。

| 断言 | 结果 | 依据 |
| --- | --- | --- |
| IMG-UI-01 | PASS | 1200×800、中文浅色、正式入口、批量空态、拖入正常及损坏 PNG、基础配置。 |
| IMG-UI-02 | BLOCKED | 真实 Open 面板取消未由 AX 观察到。保存／取消和读回未执行。 |
| IMG-UI-03 | NOT_RUN | 系统目录面板之后的混合批次、Finder 及文件断言待跑。 |
| IMG-UI-04 | NOT_RUN | 系统备份面板、覆盖、重启及原始备份字节的实窗断言待跑。 |
| IMG-UI-05 | NOT_RUN | 800 点、英文深色、五种配置预览与原版同态对照待补。 |
| IMG-FILE-01 | PASS | Rust 实写备份后覆盖，备份字节与原文件逐字节一致，结果重开得到目标尺寸。 |
| IMG-FILE-02 | PASS | 两同名转换目标碰撞后无污染，独立图片成功写入。 |
| IMG-FILE-03 | PASS | JPEG、PNG、WebP、AVIF、GIF、TIFF、HEIF 逐个预览编码、按导出标识保存，实际文件重开并解码到目标宽度。 |
| IMG-TRIAL-01 | PASS | 过期试用调用返回专用错误，目标目录无输出。首次试用及重开由覆盖测试验证。 |
| IMG-ENC-01 | PASS | PNG 调色板能改变色表颜色数并真实写出 Indexed 文件。 |
| IMG-LIMIT-01 | PASS | 纵横比极端的单轴扩大和过大的双轴请求被拒绝。 |
| IMG-PIXEL-01 | PASS | 圆角、边框与透明度的成品像素通过。 |

[原版批量空态](original-batch-1200-zh-light.png) · [Rust 批量空态](rust-batch-1200-zh-light.png) · [Rust 批量混合文件](rust-batch-files-1200-zh-light.png)。原版和 Rust 均为 1200×800 中文浅色。空态可对照，原版表格位置、图标和选择框仍有差异。

- `cargo test --offline --locked -p flyenv-tools` 退出 0，29 项通过。重测因预览导出契约、编码、像素预算和路径改动。
- `python3 scripts/check-wire.py --write --self-test` 退出 0，81 个 DTO/枚举与 553 个方法匹配，生成的 TypeScript 已更新。重测因预览导出改由后端持有产物。样本还用真实好坏 PNG 通过应用入口扫描、批处理与导出。
- `nsh check` 退出 0。移除项目 NSH 类型不支持的 Text 属性后重测。最终追加配置滚动容器的测试定位符。
- `python3 scripts/check-architecture.py --runtime` 和 `--self-test` 分别通过。重测因 Tools 的生产操作与许可依赖变动。
- `python3 tests/ui/verify-tools-image-compress.py --smoke-only` 退出 0，正式入口 IMG-UI-01 可独立复跑。
- `FLYENV_IMAGE_RECORD=1 python3 tests/ui/verify-tools-image-compress.py` 新增断言覆盖 AppKit 面板及实际输出。两次前台尝试在侧栏滚动后定位不到工具箱，测试配置收窄侧栏后正常打开。后续后台和前台尝试均通过 IMG-UI-01 与宽度字段操作，并在取消 Open 面板时停止。实际会话报告 `CGSSessionScreenIsLocked=Yes`。解锁后只需重测面板依赖项与缺失的视觉断言。
- `python3 scripts/check-migration.py --self-test` 退出 0，10 项检查器测试通过。
