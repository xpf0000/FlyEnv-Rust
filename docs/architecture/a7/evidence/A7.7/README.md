# A7.7 复验入口

在仓库根使用 Rust stable、NSH 0.8.1 与新的 FLYENV_POC_HOME。发行对照还需要 A6 的 dist/architecture 和 A7 的 dist/a7。commands.tsv 每行依次为命令、真实退出码、秒数、日志文件名，保留所有失败和重试。重复短文件名的 runN 为执行次序。项目专属缓存置于工作树之外。

| 验证 | 重现 |
|---|---|
| Rust、模块及真实安装 | 按 commands.tsv 运行 workspace 及指定 crate 的 --include-ignored 命令。版本查询需要已安装的 Homebrew、Nginx、Redis，端到端安装需能访问原版目录 API、GitHub 发布 API 和发布包。 |
| AppKit 业务链 | 运行 scripts/verify-workflow.py 与 scripts/verify-redis.py，两者均指定新的 --screenshots-dir。两边真实服务通过隔离回环客户端检查。前后端的同 key 会话另可使用 verify-redis.py 的 --terminal-target macos 单独执行。 |
| 视觉、拖选及终端粘贴 | 由 nsh test --target macos App.tsx 从标准输入读取 ui/shell.steps。拖选使用同一命令指向 crates/terminal/tests/TerminalHarness.tsx 并输入 terminal/drag.steps。headless Unicode 粘贴使用同一 harness 和 docs/evidence/terminal-paste-headless.steps，省略 --target。screenshots.tsv 列出的全部原图参与计算，同尺寸按任一 RGB 通道变化统计。 |
| 终端物理占用 | nsh run crates/terminal/tests/TerminalMemory.tsx --target macos --background --port PORT，窗口 1000×800。用 nsh test --attach=PORT 点击 Add terminal，在真实会话数为 0、1、5 时分别运行 python3 docs/evidence/terminal-memory.py HOST_PID COUNT。每档稳定两秒后采五次；点击 End all terminals 后检查原宿主无子 shell。历史临时启动脚本另有日志，原始值在 terminal/memory.csv。 |
| Release 启动及内存 | scripts/measure-architecture.py 使用 --before、--after 和新的 --output。在可交互桌面运行完整模式，在锁屏时可用 --service-only。交换测量顺序使用 --reverse；每组首窗三次、空闲五次。physical footprint 另按 A7、A6、A6、A7 依次启动，各次使用独立数据根，等待四秒，以上述 terminal-memory.py 对进程采 COUNT=0，结束本次宿主。 |
| 发行包 | nsh package --target macos -o dist/a7；python3 scripts/archive-macos.py --dist dist/a7。在临时目录用 ditto 解压 ZIP，对应用执行 codesign --verify --deep --strict。release.txt 记录本次摘要与实际架构。 |

IME 日志分别保留输入源不符及目标焦点不足时的退出结果，守卫未向其他窗口发送按键。候选窗和系统粘贴板往返均需要另一次可交互桌面实测。
