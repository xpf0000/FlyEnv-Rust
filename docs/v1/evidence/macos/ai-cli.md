# AI 编码客户端 · macOS arm64

[原版 106 张](original/ai-cli/README.md) · [原生窗口 130 张](ai-cli/) · [独立后审](../../reviews/ai-cli-post.md)

运行于 macOS arm64，使用隔离应用根、空白 HOME、临时二进制替身、临时配置、真实 JSONL 和 SQLite 文件。执行了真实 NSH 窗口、Rust 桥接、进程监管和 PTY。未调用真实第三方安装器、远程 MCP、真实用户账号、Finder 或 Terminal.app。照片中的命令输出和列表是测试数据。

- cargo test --offline --locked -p flyenv-ai-cli --lib 通过 44 项，cargo clippy --offline --locked -p flyenv-ai-cli --tests --no-deps -- -D warnings 通过。另跑 cargo test --offline --locked -p flyenv-git --lib，共享登录路径改动关联的 1 项通过。只使用临时 .zprofile。覆盖缓存、重扫、文件替换、数据库提交后清理、同 ID 去重、配置冲突、兼容字段、凭据脱敏和含空格的命令参数等。
- 真实应用桥接的 python3 scripts/check-wire.py --write --self-test 对齐 63 个 DTO/枚举及 435 个方法，包括六个客户端的临时命令、导出、技能、日志与插件终端。架构 runtime 和 self-test、TypeScript noEmit 均通过。
- nsh test tests/ui/文件名.test.tsx --target macos 分别运行 AiCliSessions、AiCliMcp、AiCliSkills、AiCliStats 各 3 项和关联的 ConfigActionsReview 1 项。13 项通过。
- 第一轮窗口覆盖共享页。补全专属页后分客户端复拍。Claude 首次 stdio 替身没有写配置，切换到原客户端支持的 HTTP 文件路径。Claude 和 Codex 首次进入插件页时有成功提示遮挡页签，测试改为先关闭提示再点。两个英文插件页重跑通过。全套中文通过。英文 1200×800 浅色和中文 900×800 深色各 65 张，归档缩到逻辑窗口尺寸。英文 Kimi、OpenCode、Antigravity、Copilot 的首次完整流程早于共享登录 PATH 抽取，后续中文和隔离登录回归覆盖最新实现。
- Kimi 安装退出 7、切页查看日志、Codex 切页重挂并取消、首次刷新发现、命令展开、常用配置和源码、会话目录展开、MCP 空态/填写/确认/列表。英文 Codex 立即切源码保存后实际文件保留注释，继续上次参数写入替身并真实删除临时会话。两客户端插件列表切换与 PTY、两类技能预览、OpenCode 统计与提供商。不同客户端和原版样本条数有差异，未核实真实应用发行版的交互式 CLI 输出及系统接管。
- 重现全套可运行下列脚本，--client 可重复，--skills-only 仅验证两个技能页，--language en 或 zh 选择语种。测试在临时资料中操作，退出自动删除。

```sh
python3 -B tests/ui/verify-ai-cli.py --screenshots-dir "$OUTPUT"
```
