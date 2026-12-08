# A0 终端输入与测量口径

基线为 `679d43e76334b5a41e18682ae73b8e6fc83e3aa7`。所有证据均来自 Apple M1、8 GiB、macOS 15.0.1 的这台机器。原生宿主使用系统 AppKit 及 NSH 0.8.1。终端 fixture 使用项目生产 `TerminalPanel`、真实 native bridge 和独立 shell。

## 同版本的输入与鼠标证据

以下是已保存的实机记录，本次 A0 没有再次向系统输入法发送按键。对 `3112583..679d43e` 核对 `crates/terminal`、`ext/flyenv-native`、终端 TSX、桥、UI/主题、工具链、根及 runner Cargo.lock、nsh.lock，范围内 git diff 为空。[逐文件摘要](input-provenance.tsv)

| 交互 | 可观测结果 |
| --- | --- |
| 原生键盘与恢复 | 测试输入命令，Ctrl+C 中断前台任务，隐藏后回到原会话，工作目录和历史仍在，真实 shell 给出退出码 17。[测试样本](../../../../../crates/terminal/tests/terminal.test.tsx) · [已有运行日志](../../../../evidence/terminal-ui-macos.txt) |
| 系统中文输入法 | 给独立 AppKit 测试窗口定向发送 N/I/H/A/O、空格、回车键码，百度拼音提交“你好”。运行 cat 的真实 PTY 分别显示行规程回显和 cat 输出。测试结束恢复焦点和输入源，系统剪贴板 changeCount 保持原值。[实机日志](../../../../evidence/terminal-ime-appkit.txt) |
| 鼠标单行选区 | 由给定行中心向右拖动 80 pt，松开后 fghright 有原生高亮。截图上半为操作前，下半为操作后。[鼠标截图](../../../../evidence/terminal-drag-appkit.png) · [驱动步骤](../../../../evidence/terminal-drag-appkit.steps) |
| 粘贴 | NSH headless 驱动送入中文粘贴，真实 shell 生成已粘贴0039。系统剪贴板有私有格式，系统 Cmd+C/Cmd+V 往返未测试；AppKit 测试接口受覆盖输入控件影响。IME 候选窗定位、跨视口拖选仍待验证。[粘贴记录](../../../../evidence/terminal-paste-headless.txt) · [边界记录](../../../../evidence/terminal-clipboard-boundary.txt) |

## 开销复现

从上述提交的独立 Git 归档运行 `nsh run crates/terminal/tests/TerminalMemory.tsx --target macos --background --port <空闲端口> --window-size 1000x800`。指定独立 `FLYENV_POC_HOME`，共享 A0 构建缓存，stable 工具链、dev debug=0、incremental=0。不同窗口不会共享测试会话。在同一进程依次打开 0、1、5 个可见原生终端，每个使用独立的 /bin/sh，禁用历史。每档静置至少 2 秒，用下列命令采样。

```sh
python3 docs/evidence/terminal-memory.py <AppKit宿主PID> <会话数>
```

每档采 5 次、间隔 0.5 秒，每次验证宿主后代进程数量与期望一致，计入宿主及全部空闲 shell，排除 CLI、驱动、编译器等无关进程。physical footprint 来自 Darwin proc_pid_rusage，RSS 来自 ps。两项分别计算中位数。对照更多版本时须使用相同宿主构建 profile、窗口和累计挂载次序。第一轮旧内存表仅作历史比较。[测量程序](../../../../../docs/evidence/terminal-memory.py) · [首轮样本](../../../../evidence/terminal-memory-macos.csv)

## 本次 A0 采样结果

2026-12-08 从基线归档新采集 15 个样本。宿主与子进程的合计如下，单位 MiB。系统同期还在运行其他 A0 校验。

| 挂载终端数 | 实际 shell 数 | physical footprint 中位 | 较基准增加 | RSS 中位 |
| --- | --- | --- | --- | --- |
| 0 | 0 | 18.11 | +0.00 | 68.52 |
| 1 | 1 | 22.80 | +4.69 | 76.39 |
| 5 | 5 | 35.35 | +17.23 | 91.17 |

采样结束后点击 End all terminals 并核查该宿主子进程数归零，再关闭窗口。宿主日志记录一次开发构建热刷新，采样程序逐行检查了实际 shell 数量。[全部样本](memory.csv) · [宿主日志](host.log)
