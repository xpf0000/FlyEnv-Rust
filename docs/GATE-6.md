# Gate 6 · 综合验收

## 质量门

macOS 15.0.1、Apple M1、Rust 1.100.1、NSH 0.8.1、ohmyrust 0.2.1。原始记录位于 evidence/。参考 [后端业务验证](backend-evidence.md) 及 [终端验收](TERMINAL-FEASIBILITY.md)。

| 已执行检查 | 观察结果 |
|---|---|
| cargo fmt --check、cargo check --workspace --all-targets --locked、cargo clippy --workspace --all-targets --locked -- -D warnings | 成功。fmt 无输出，其余各有独立命令日志 |
| cargo test --workspace --locked | 默认测试集通过。外部二进制和网络测试另选入运行，详见 Gate 2–4 的真实服务记录 |
| ohmyrust port、doctor、init --dry-run | 原项目规模适合按叶模块验证。无 Rust wrapper 冲突；doctor 列出若干缺失的可选工具。init 的建议逐项检查，未应用批量修复 |
| ohmyrust audit | 扫描生成过的工作树得到 42 条 ALLOW_WITHOUT_REASON，均位于 NSH 生成的 .nsh/rust 内。仅审计手写工程的结果为 100/100 |
| ohmyrust gate --strict | 当前含生成目录的工作树返回 2，static_audit 失败，其余五项成功。同一提交使用 git archive 解包到新目录后，未跳过任何环节，六项均成功，退出 0 |
| ohmyrust deps、cargo deny | 锁文件包含重复依赖版本，详见 evidence/ohmyrust-deps.json。初检发现 zip 8.6.0 和 serde_json 1.0.154 的公告，更新到 9.9.0、1.0.157。复检 advisories、licenses、sources 无错误，重复版本和未用许可证白名单仍有警告 |

运行完整工作树的命令为 `ohmyrust gate --cwd "$PWD" --strict --json`。干净对照在 git archive 解包目录中执行同样的命令；使用 CARGO_TARGET_DIR 复用已编译缓存。两个原始回执分别为 [工作树](evidence/ohmyrust-gate-worktree.json) 和 [干净检出](evidence/ohmyrust-gate-clean.json)。

## 实机验收边界

通过 GitHub 发布元数据核对是否有上游摘要；本次选中的旧 Nginx 1.28.0 资产没有上游 SHA-256 或单独签名，记录的 SHA-256 为本地传输摘要。测试还验证了已给出摘要时不匹配会拒绝安装。Homebrew 命令使用 PTY 仅读取版本。Homebrew 实际安装/卸载、带密码的输入、系统级中文输入法候选窗位置仍需在专用环境手工验证；百度拼音实际输入与 Shell 回显已通过。Windows/Linux 运行状态详见 [平台兼容性](PLATFORM-COMPATIBILITY.md)。

## 完整 Nginx 工作流

在全新临时目录启动真实 AppKit 应用，从版本页下载并选择 Nginx 1.28.0。在原生 Editor 粘贴包含临时监听端口的配置，Cmd+S 保存，调用 nginx -t，启动服务。独立 HTTP 客户端确认响应状态 200 和完整响应体，磁盘断言确认配置内容及 access.log 中的请求。UI 展示访问日志和错误日志路径，随后停止服务。最后在内置终端运行 brew --version，切换为简体中文、暗色和绿色强调色，启动第二个应用进程并验证持久化设置。首次和重启验证均通过。[AppKit 原始输出](evidence/native-workflow.txt) · [测试入口](../scripts/verify-workflow.py)

下载器在匿名 API 返回 403 时改从同一官方 release 的附件页核对元数据。若发现上游摘要则校验，若发现暂不支持验证的签名附件则拒绝。已知旧包在附件页未提供摘要时核对仓库固定的历史指纹。另有真实后端测试覆盖下载中断、清理、重试、确认卸载和不同主进程的回收边界。[下载与安装证据](backend-evidence.md)

编辑器在 AppKit 通过多行缩进、撤销、重做、查找计数和全部替换。独立终端测试通过键盘输入、Ctrl+C、恢复会话和退出码。GitHub 限流、订阅线程约束、macOS 快捷键保留，以及操作通知挡住底部按钮的问题均通过实际运行发现并修正。[编辑器实测](evidence/editor-commands-appkit.txt) · [终端实测](TERMINAL-FEASIBILITY.md)

## 验收判断

Gate 0 的桥接与原生组件在 macOS 成立。Gate 1 的主要界面与交互有同尺寸对照，像素级一致性有限。Gate 2 的普通用户 Nginx 生命周期通过。Gate 3 的二进制下载安装通过，系统 Homebrew 的安装和卸载留待专用账户。Gate 4 的文件、原生编辑和日志路径通过。Gate 5 的主题、语言和重启恢复通过，系统外观改变与辅助技术仍需跨机验证。Gate 6 的 macOS 业务链与发行产物已验证，Windows、Linux 与第三方插件宿主仍属于选型条件。[最终选型](FINAL-REPORT.md)

macOS 的 runner 锁文件也已提交。按 macOS 目标和实际 js、editor、highlight、term、svg 功能检查打包 runner 的依赖图。cargo-deny 报告安全公告、来源、许可检查均无错误，记录 25 条多版本警告。包清单及其声明的授权见 [依赖许可列表](evidence/macos-runner-licenses.txt) 和 [发行依赖检查](evidence/macos-runner-dependency-check.json)。

## macOS 发行包

最终归档为 [FlyEnv Native PoC macOS arm64](../dist/FlyEnv-Native-PoC-macOS-arm64.zip)，ZIP 共 18,128,051 字节。SHA-256 为 `0d071d42146a4c8bfd94c8ab319195f898f5b0b6ce5e4a052522e31068419f59`。解压后通过 codesign --verify --deep --strict 检查；可执行文件为原生 arm64 Mach-O，签名类型为 ad hoc，没有 Developer ID 或 Apple 公证。归档内附 FlyEnv 许可证和 349 个外部 Rust 依赖的来源与许可清单。解压后启动三次，均观察到本进程可见窗口。[打包输出](evidence/macos-package.txt) · [验签与启动原始数据](evidence/macos-release.txt)

默认 Rust 测试集 19 项通过，4 项显式 opt-in。Nginx 完整测试运行 14 项通过，终端完整测试运行 7 项通过；两者包含默认集中对应模块的用例。原生交互与两次应用启动另行计数。
