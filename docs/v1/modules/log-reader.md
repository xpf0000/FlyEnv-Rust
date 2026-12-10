# 模块日志阅读器

行为 log.file-actions。通过 Nginx 错误与访问日志、Redis 日志进入。打开同一临时文件的非空、零字节、缺失、无权限四个状态，核对只读编辑器、行号、折行、定位/刷新/清空的顺序和可用性。检查对实际文件的影响、取消与失败保留内容、增量读取、轮转、文件缺失后重建、快速切换与迟到结果。确认路径来自模块，不可传入自选路径提权。前置差异及保留增强见 reviews/log-pre.md。

## macOS arm64 实测

在全新临时数据根运行 `python3 tests/ui/verify-log-files.py`。测试从 App.tsx 打开 Nginx Error Log，读取带数字、中文、长行的文件，点击系统文件定位和刷新，取消后再确认清空，切换到 Log。退出后断言 error.log 为零字节、access.log 的内容与初始字节相同。[1200 × 800 点原生窗口](../evidence/macos/log-error.png)

- `nsh test tests/ui/LogReader.test.tsx --target macos` 验证缺失、已有空文件与有内容三态、文件操作可用性、读取被拒后恢复、Cmd+F 及清空确认。底部三个图标来自原版使用的 @element-plus/icons-vue 2.3.2，许可证位于 assets/icons/element-plus/LICENSE。右侧阅读工具收起复制、查找及跟随；默认保留阅读位置。
- `cargo test --locked -p flyenv-native --lib highlight::tests` 通过 2 项。第一次实机截图中内置 INI 着色覆盖整行；最新实现按原版日志中的数字、引号、段头、键与注释分词。右侧概览按实际文本和编辑器可见范围绘制，可点击定位逻辑行。语义 token 的具体色值来自原生主题。[前置基线](../UI-BASELINE.md)
- `cargo test --locked -p flyenv-core different_file_or_kind_resets_cursor_and_does_not_modify_either_file`、`cargo test --locked -p flyenv-application --test workflow log_cursor_tracks_rotation_truncation_utf8_and_large_files` 均通过。验证目标与模块固定路径匹配、清空后追加、另一文件不变、无效路径、链接拒绝、轮转、截断、UTF-8 和 100 MiB 稀疏文件。清空成功时以已打开的文件句柄生成提交游标，之后读失败单独反馈。
- 运行 `nsh check`、TypeScript 检查、`python3 scripts/check-architecture.py` 及 `python3 scripts/check-wire.py --self-test` 通过。Linux/Windows 文件管理器、跨平台字体以及与原版在同一隔离数据根的完整双窗配对尚待验收。AppKit 的自动化步骤实际发出定位请求，本测试没有读取 Finder 当前选中项。

全流程回归最初在错误日志页等待文件路径超时。实际日志存在，新底栏收起次级功能后失去了路径展示。将路径放入阅读工具面板；从生产页打开该面板核对 error.log。随后完整 Nginx 工作流取得 HTTP 200、配置和日志文件、停止、终端命令与重启偏好结果。
