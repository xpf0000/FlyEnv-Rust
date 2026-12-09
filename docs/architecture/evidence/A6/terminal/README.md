# macOS 终端回归与开销

2026-12-09 在同一台 Apple M1、macOS 15.0.1、NSH 0.8.1 上比较 A0 的 `679d43e` 和 A6 工作树。两次均从 1000×800 的 AppKit dev 宿主打开 TerminalMemory，使用 stable、dev debug=0、incremental=0，先后挂载 0、1、5 个原生终端。每个终端运行一个独立的空闲 /bin/sh。每档稳定至少 2 秒，采 5 次，间隔 0.5 秒。每条样本都校验实际后代数。两项统计分别取宿主与所开 shell 合计的中位数。排除了编译器、驱动、CLI 和受管理服务。两轮各取一次宿主启动，无法估算不同启动间的随机波动。[A0 基线](../../A0/terminal/README.md) · [本轮原始样本](memory.csv) · [采样程序](../../../../evidence/terminal-memory.py)

| 终端数 | A0 footprint (MiB) | A6 footprint (MiB) | A6 减 A0 (MiB) | A0 RSS (MiB) | A6 RSS (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 18.11 | 17.91 | −0.20 | 68.52 | 64.61 |
| 1 | 22.80 | 23.16 | +0.36 | 76.39 | 68.95 |
| 5 | 35.35 | 35.83 | +0.48 | 91.17 | 84.36 |

以各自 0 会话为基准，A6 增加一个终端的 footprint 为 5.25 MiB，增加五个为 17.92 MiB。对应 A0 为 4.69 与 17.23 MiB。结束五个会话后，宿主的子进程数回到零。[运行记录](memory-run.log) · [宿主日志](host.log)

| 检查 | 操作与结果 |
| --- | --- |
| 键盘、退出与恢复 | AppKit 通过原生输入把 Ctrl+C 送至 PTY 前台作业，隐藏后恢复同一 shell，收到退出码 17。Rust 另测 TTY、环境、改变行列、字面 argv、分段 UTF-8、滞后读者、同 key 跨模块与顽固前台作业的回收。[AppKit](keyboard-appkit.log) · [Rust](pty.log) |
| 会话并发 | 创建和结束仍串行维护相同 key 的恢复顺序。注册表在启动 PTY、等待子进程以及清理所有会话时释放，其他终端仍可读取。并发测试持有生命周期锁，另一线程成功读取活动 PTY。[测试结果](pty.log) |
| macOS 中文输入法 | 获取当前百度拼音输入源与原前台窗口，向独立 AppKit 窗口的 PID 逐键发送 N、I、H、A、O、空格、回车。在真正的 /bin/cat 中断言 PTY 行规程和 cat 各产生一行「你好」。试验后验证原前台应用、窗口、输入源恢复，系统粘贴板 changeCount 未变。[输入源](ime-input-source.log) · [断言与恢复记录](ime.log) |
| 鼠标选区 | 在原生窗口的 leftabcdefghright 行中心向右拖 80 点。Retina 截图中 fghright 获得选区背景，鼠标选择边界与 A0 一致。[拖选步骤](../../../../evidence/terminal-drag-appkit.steps) · [运行日志](drag.log) · [之前](selection-before.png) · [之后](selection-after.png) |
| Unicode 粘贴 | 向 headless Terminal 粘贴 printf 命令，真实 PTY 执行后断言输出「已粘贴0039」。这条用例经过终端粘贴事件和 UTF-8 输入路径。系统剪贴板 Cmd+C/Cmd+V 往返、候选窗锚点以及跨视口拖选仍待实机验证。全程未读取或替换现有剪贴板内容。[输入脚本](../../../../evidence/terminal-paste-headless.steps) · [执行结果](paste.log) |

Homebrew 由 A5 的真实 PTY 查询版本，A4 通过产品界面切页恢复了同一查询，A3 用受控操作覆盖成功、失败、部分刷新及重复确认。系统包安装与卸载需另行授权。[版本查询](../../A5/terminal-emulator.log) · [界面恢复](../../A4/terminal-brew-appkit.log) · [后台任务](../../A3/homebrew-controller.log)
