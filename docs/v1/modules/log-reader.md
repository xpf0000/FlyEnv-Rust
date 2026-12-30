# 模块日志阅读器

2026-12-31 按用户新要求，模块文件、应用日志与项目日志统一将查找、刷新放在右侧，左侧保留打开和清空。见[公共工具复测](../evidence/macos/file-tools-and-panels.md)。

行为 log.file-actions。通过 Nginx 错误与访问日志、Redis 日志进入。打开同一临时文件的非空、零字节、缺失、无权限四个状态，核对只读编辑器、行号、折行、定位/刷新/清空的顺序和可用性。检查对实际文件的影响、取消与失败保留内容、增量读取、轮转、文件缺失后重建、快速切换与迟到结果。确认路径来自模块，不可传入自选路径提权。前置差异及保留增强见 reviews/log-pre.md。

## macOS arm64 实测

在全新临时数据根运行 `python3 tests/ui/verify-log-files.py`。测试从 App.tsx 打开 Nginx Error Log，读取带数字、中文、长行的文件，点击系统文件定位和刷新，取消后再确认清空，切换到 Log。退出后断言 error.log 为零字节、access.log 的内容与初始字节相同。[1200 × 800 点原生窗口](../evidence/macos/log-error.png)

- `nsh test tests/ui/LogReader.test.tsx --target macos` 验证缺失、已有空文件与有内容三态、文件操作可用性、读取被拒后恢复、Cmd+F 及清空确认。底部三个图标来自原版使用的 @element-plus/icons-vue 2.3.2，许可证位于 assets/icons/element-plus/LICENSE。右侧阅读工具收起复制、查找及跟随；默认保留阅读位置。
- `cargo test --locked -p flyenv-native --lib highlight::tests` 通过 2 项。第一次实机截图中内置 INI 着色覆盖整行；首轮 Rust highlighter 按原版日志中的数字、引号、段头、键与注释分词。右侧概览按实际文本和编辑器可见范围绘制，可点击定位逻辑行。该轮语义 token 的具体色值来自 NSH 固定调色板；最新的同状态修正见下文。[前置基线](../UI-BASELINE.md)
- `cargo test --locked -p flyenv-core different_file_or_kind_resets_cursor_and_does_not_modify_either_file`、`cargo test --locked -p flyenv-application --test workflow log_cursor_tracks_rotation_truncation_utf8_and_large_files` 均通过。验证目标与模块固定路径匹配、清空后追加、另一文件不变、无效路径、链接拒绝、轮转、截断、UTF-8 和 100 MiB 稀疏文件。清空成功时以已打开的文件句柄生成提交游标，之后读失败单独反馈。
- 运行 `nsh check`、TypeScript 检查、`python3 scripts/check-architecture.py` 及 `python3 scripts/check-wire.py --self-test` 通过。Linux/Windows 文件管理器、跨平台字体以及与原版在同一隔离数据根的完整双窗配对尚待验收。AppKit 的自动化步骤实际发出定位请求，本测试没有读取 Finder 当前选中项。

全流程回归最初在错误日志页等待文件路径超时。实际日志存在，新底栏收起次级功能后失去了路径展示。将路径放入阅读工具面板；从生产页打开该面板核对 error.log。随后完整 Nginx 工作流取得 HTTP 200、配置和日志文件、停止、终端命令与重启偏好结果。

## 原版同状态复测与修正

在固定原版 `c39c72d` 的实际 Monaco 模型里，缺文件显示本地化“No Logs”，零字节文件的模型为空；两者都有第一行和 minimap。修正后的 NSH 在这两种状态都挂载 readOnly Editor 与可点击概览；仅文件确实存在且可读时可定位、刷新和确认清空。错误和载入状态独立。显示用的“No Logs”不进入文件内容、增量游标或复制源。[原版测量及同态三图](../evidence/macos/original/README.md)

| 同一英文浅色、1200 × 800 点窗口 | 原版实际面板 | AppKit 实际面板 |
| --- | --- | --- |
| 带中文、数字、方括号和长行的两行 error.log | [原版正文](../evidence/macos/original/original-log-content.png) | [原生正文](../evidence/macos/log-content-pane.png) |
| 缺少 access.log | [原版缺失](../evidence/macos/original/original-log-missing.png) | [原生缺失](../evidence/macos/log-missing-pane.png) |
| access.log 存在且为零字节 | [原版零字节](../evidence/macos/original/original-log-empty.png) | [原生零字节](../evidence/macos/log-empty-pane.png) |

正文 INI 分词源为原版 Monaco 的 basic-languages/ini，颜色来自 standalone/common/themes 与 editorBracketHighlight。浅色数字 `#098658`、一级括号 `#0431fa`、普通正文 `#000000` 与原版首行 DOM 实测一致。NSH 0.8.1 内置语义高亮将数字固定映射到浅棕色，因此日志以原生 EditorDecoration 对可见行着色，坐标使用 UTF-16；Nginx 配置继续使用自己的 Rust highlighter。窗口内正文采用原版 CSS 实际选中的系统无衬线字体、16 点字号、32 点行高。原版配置文件默认的 Menlo 字体栈在这一参考环境下被全局样式覆盖。用户自定义编辑器字体与 Monaco 专属选项未在此包验证。

原版面板坐标为 (294, 80)，884 × 700 点。NSH 为 (294, 78)，884 × 702 点。相同文本和宽度下，原版有七个可视行，原生有六个；长行第一个可视行分别容纳三个和六个 repeated。NSH 0.8.1 的 softWrap 根据实际字体与可用宽度排版，仅暴露是否折行，没有独立的列宽或逻辑换行列设置。保持软换行和原始文本后，行号、选择、复制与查找仍以原逻辑行工作。右侧 80 点概览将长行折成预览行，大文件按高度采样，点击折行片段映回原逻辑行；它的预览换行和绘制方式与 Monaco 不同。当前三图实测为 macOS 英文浅色，尚无同状态 Linux、Windows 或暗色图像结论。

`tests/ui/verify-log-files.py --screenshots-dir <temp>` 从生产 App.tsx、隔离数据目录和展开的侧栏进入，先验证缺文件，创建真实零字节文件后验证按钮启用、刷新和清空，再查有内容文件，验证取消与确认、退出后两份文件的字节。该脚本保存窗口与按实际面板位置裁剪的三态图。新增 AppKit 负例在修正前因缺文件找不到编辑器而失败；修正后检查只读首行、概览、文件动作和恢复。原有 100 MiB 稀疏文件、轮转、UTF-8、清空与身份约束的 Rust 回归复跑通过。本机截图采用 AppKit 进程内抓取，Finder 的最终选中文件仍待核实。

后续在解包的 macOS arm64 `1044e6e` 从正式 Nginx 访问日志页点击定位。Finder 新窗口包含本次日志目录的唯一标记，选中实际响应 HTTP 200 后写出的 `access.log`。关闭该测试窗口后，访问日志与定位前逐字一致。[包内验证](../evidence/macos/release-preflight-1044e6e.md)

在签名 `eae1a62` 的实际 Nginx 会话复测两个日志标签。Finder 分别选中 `access.log` 和 `error.log`，仅关闭新开的验证窗口，两份文件字节保持一致。该轮同时通过正常退出、重开及应用日志定位。[当前 macOS 预检](../evidence/macos/release-preflight-eae1a62.md)

## 清空确认期间的日志轮转

原版 `LogSetup.logDo('clean')` 从当前日志入口直接截断文件，macOS 写入失败时报告具体错误。前审要求在保留新版确认的同时，继续清空用户选中的文件。确认期间发生轮转时，文件身份校验用于履行同一个操作。[原版及历史回归](../reviews/log-pre.md)

2026-12-12，在 `eae1a62` 以真实 Nginx 和 Redis 进程复现确认期间换文件的问题。打开清空确认后，测试轮转正在查看的文件并让同一服务向替换文件写入。原包确认后修改了替换文件，两条保留字节断言分别在 Nginx 回环 61436 和 Redis 回环 61285 上失败。两份测试数据均属于隔离应用根。Nginx 正常取消和清空、权限恢复，以及清空后原 PID 继续写访问日志和错误日志，已在同一旧包通过。

Nginx 和 Redis 的原生清空确认现在沿现有 `expectedId` 契约提交打开确认时的日志身份。模块在自己的受管路径打开文件，重用现有 `clear_module_log` 在截断前比较已打开的文件身份。轮转后，同一路径的新文件需经过重新查看和确认。没有 `expectedId` 的既有调用仍按原模块路径执行。

从 `9fcd5da` 干净源码构建的 macOS arm64 签名包复跑通过。两种服务发生轮转后均保留新旧文件的原字节，Nginx 的相邻日志也保持原样。重新查看和确认后，Nginx 仅清空当前文件，原 PID 继续响应。Redis 保留原进程和已有数据，双版本 RDB 恢复与 Modern 托盘控制同时通过。独立后审已核对改动、实机红绿证据与签名包，并记录同一 inode 原地改写的行为和尚待复跑的消费者。[包内操作和校验](../evidence/macos/release-preflight-9fcd5da.md) · [定向独立后审](../reviews/log-file-actions-9fcd5da-post.md)
