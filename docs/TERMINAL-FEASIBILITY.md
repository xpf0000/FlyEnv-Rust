# 内置终端可行性

Native Shell 0.8.1 自带桌面可嵌入的 `nsh/base.Terminal`。它用 Rust 的 `vte` 解析控制序列，用平台文字引擎绘制终端行。FlyEnv PoC 使用此控件并连接真实的系统伪终端。TUI backend 是让整个 NSH 程序在外部终端中运行的另一种宿主。可核对标签 `v0.8.1` 下的 [Terminal 实现](https://github.com/longbridge/nsh/tree/v0.8.1/crates/nsh-base/src/term)、[公开 TSX 接口](https://github.com/longbridge/nsh/blob/v0.8.1/website/elements/terminal.md) 和 [TUI 宿主](https://github.com/longbridge/nsh/tree/v0.8.1/crates/nsh-tui-host)。

## 原项目与迁移位置

| 原 FlyEnv 源码 | 现有行为 | PoC 实现 |
| --- | --- | --- |
| `src/main/core/NodePTY.ts` | 创建、读写、调整 PTY，检测退出并返回真实退出状态 | `crates/terminal/src/session.rs` 通过 portable-pty 创建系统 TTY，以子进程句柄管理退出 |
| `src/render/util/XTerm.ts`、`XTermExec.ts` | XTerm 渲染、键盘输入、粘贴、浏览历史、视口尺寸和主题 | `src/Terminal.tsx` 连接官方 Terminal 的 write、onData、onResize、focus |
| `src/render/components/VersionManager/brew/{PackageTerminal.vue,Controller.ts,setup.ts}` | 公共终端、可见安装任务、切页后可恢复、结束后刷新 | `src/Versions.tsx` 显示确认，`src/FlyEnv.tsx` 打开终端并处理退出，`crates/terminal/src/lib.rs` 按会话 key 保留进程 |

原项目支持用户配置的代码字体、WebGL 渲染和光标样式。PoC 使用 NSH 的平台等宽字体，正文 14 点、行高 17 点、跟随应用的背景和前景色。ANSI 16 色采用框架终端调色板，256 色与 truecolor 来自程序输出。

## 实现和行为

- Unix 打开 Shell 使用用户登录 shell，调用方可提交绝对工作目录和环境变量。Homebrew 使用用户登录环境，在该环境中查找 brew，随后尝试用户配置的 Homebrew 前缀和平台默认位置，两种 Mac 架构分别确定回退优先级。Windows 走 portable-pty 的 ConPTY 路径，包管理入口仅在 Unix 提供。[portable-pty](https://docs.rs/portable-pty/0.9.0/portable_pty/)
- Homebrew 操作固定为 `brew --version`、`brew install nginx`、`brew uninstall nginx`。后两项经过 UI 确认，服务端要求明确的确认字段。同一时间允许一个安装或卸载任务。固定脚本按实参执行 brew，操作状态来自该进程的退出码。
- 每个会话持有真实子进程、主 PTY 与后台读取线程。视图卸载时停掉自己的读取定时器。用同一个 key 回到对应入口可恢复会话。恢复请求携带 resumeOnly，已结束会话的旧入口只能返回会话不存在，不能重新触发系统包操作。同一应用进程中限制为 16 个会话。关闭窗口前可用 `terminal.closeAll` 清理。“结束会话”释放一个会话。“隐藏”保留正在运行的前台作业。
- 当前桥按 UTF-8 字符边界将数据送入 Terminal。一个活跃视图空闲时每 45 ms 取一次增量，落后时连续分批追赶，每批约 64 KiB。每个会话保留最多 2 MiB 最近输出用于重连，控件保留 3,000 行滚动历史。超出重放容量时明确显示提示。长时间离开后，只有完整历史能精确重建任意交互程序的原屏幕状态。缩放历史也不会逐次重演。历史中的设备查询会再次经过控件的模拟器，全屏应用离开后恢复需逐个验证。
- AppKit 输入、选区、粘贴和光标属于 NSH 控件。官方源码将虚拟行包装为可跨行选择的区域，并用原生输入法控件处理 composition 和 bracketed paste。终端在呈现控制序列时自行回复设备查询。跨平台一次搜索或读取一行无法代替真实键鼠验证。

## 备选方案

| 方案 | 负责的层次 | 本次取舍 |
| --- | --- | --- |
| portable-pty | Linux/macOS PTY、Windows ConPTY、读写和尺寸 | 已集成。该 crate 采用 MIT 许可 |
| NSH Terminal / VtEmulator | 虚拟原生行、选择、输入法、vte 解析及屏幕 | 已集成。NSH 为 Apache-2.0，vte 为 Apache-2.0 或 MIT |
| alacritty_terminal | Rust 终端网格和状态、选区、事件循环和 TTY | 可实现 NSH TerminalEmulator 接口。本次未构建替代适配器。[接口](https://docs.rs/alacritty_terminal/latest/alacritty_terminal/) |
| libghostty-vt | C API 提供屏幕、滚动历史、光标和协议状态 | 可通过 Rust FFI 实现同一 emulator factory。需增加 ABI、分发和每个平台构建验证。[官方库文档](https://lib.ghostty.org/vt/index.html) |
| Zed GPUI Terminal | GPUI 原生渲染与 Zed 的终端领域模型、按键映射 | 需要选择 GPUI 宿主并适配 Zed 的视图与领域模型。当前 PoC 用 AppKit 宿主。[Zed terminal_view](https://github.com/zed-industries/zed/blob/main/crates/terminal_view/README.md) |
| NSH native component / Canvas | NSView、HWND、GTK widget 或自绘绘图 | 可替换渲染器。定制绘图还需承担选区、可访问性、输入法定位及字体测量等工作。[原生扩展](https://nsh.dev/docs/native-components/) · [Canvas](https://nsh.dev/docs/canvas/) |

## 可复现验证

在项目根目录使用 `rust-toolchain.toml` 指定的工具链。以下 Cargo 命令会调用本机 Homebrew 读取版本。

```sh
cargo test -p flyenv-terminal -- --include-ignored --nocapture
nsh test crates/terminal/tests/TerminalHarness.tsx < docs/evidence/terminal-paste-headless.steps
nsh test --target macos crates/terminal/tests/terminal.test.tsx
nsh test --target macos crates/terminal/tests/TerminalHarness.tsx < docs/evidence/terminal-macos.steps
```

| 项目 | 实际证据 |
| --- | --- |
| 真实 PTY、TTY 身份、cwd/env、resize、Ctrl+C、真实退出码 17 | macOS 集成测试使用独立环境和真实 shell。Shell 检查 stdin/stdout 均为 TTY，`stty size` 得到 31 × 95，成功中断 30 秒的前台 sleep。见[测试源码](../crates/terminal/tests/pty.rs)和[运行日志](evidence/terminal-pty.txt) |
| UTF-8、错误字节、跨块数据及有界重放 | 测试按字节拆开“中”，验证无损拼合、无效字节处理和重放截断标记。[输出缓冲测试](../crates/terminal/src/output.rs) |
| PTY → 实际 NSH 模拟器 | 真实 PTY 输出送入生产版本 VtEmulator，验证超出三行的历史、SGR 红色属性、中文、CR、清行和光标移动。[自动化测试](../crates/terminal/tests/pty.rs) |
| 实际 Homebrew | 本机 PTY 执行 `brew --version` 返回 `Homebrew 7.0.17`，退出码 0。系统软件的实际安装和卸载留给已获授权的人工验收。[运行日志](evidence/terminal-pty.txt) |
| 未确认的系统修改 | Rust 拒绝未带确认字段的 install/uninstall。测试在创建子进程之前结束操作 |
| 出现原生窗口后的端到端交互 | [测试文件](../crates/terminal/tests/terminal.test.tsx)复用生产 TerminalPanel 和 nshm 桥。AppKit 已实际通过键盘输入、Ctrl+C 中断、隐藏/恢复后工作目录和历史保留、进程退出码 17。视觉确认了真实 Homebrew 输出与退出码 0。[AppKit 日志](evidence/terminal-ui-macos.txt) · [Homebrew 截图](evidence/terminal-homebrew-macos.png) · [截图对应日志](evidence/terminal-homebrew-macos.txt) |

## 中文输入与鼠标选区

- **macOS 中文输入法提交通过。** 在独立 AppKit 窗口的真实 PTY 运行 `cat`，用系统已启用的百度拼音键入 `nihao`、空格、回车。驱动逐次核对前台 PID，以物理键码向该窗口投递，无 Unicode 字符注入。终端先显示 TTY 回显的「你好」，再显示 `cat` 输出的「你好」。测试结束后核对了原前台程序、原聚焦窗口、原输入法及系统剪贴板的更改计数。候选窗相对于光标的位置尚未测量。[实机日志](evidence/terminal-ime-appkit.txt)
- **AppKit 单行鼠标拖选通过。** 在独立原生窗口的 `echo leftabcdefghright` 输出行向右拖动 80 点，原生高亮覆盖 `fghright`。截图上半幅为拖动前，下半幅为松开鼠标后。[截图](evidence/terminal-drag-appkit.png) · [复现步骤](evidence/terminal-drag-appkit.steps)
- **粘贴到 PTY 在 headless 通过。** 生产终端收到中文命令后由真实 shell 输出「已粘贴0039」。AppKit 的独立测试粘贴接口要求命中仅 1 点宽的原生输入控件，当前版本在提示符及空白输入行均报告绘制行遮挡。另一次 headless 拖选后 `mod+c` 未取得复制文本。[粘贴复现步骤](evidence/terminal-paste-headless.steps) · [粘贴运行记录](evidence/terminal-paste-headless.txt) · [复制粘贴测试边界](evidence/terminal-clipboard-boundary.txt)
- **系统剪贴板往返待验证。** 本次剪贴板含 HTML 和 Chromium 私有格式，只枚举类型。保护原内容的条件下，尚无 Cmd+C 后 Cmd+V 传回终端的系统级实测结果。跨多行和跨视口拖选也需单独验收。

Nginx 的「版本管理 → Homebrew」现使用[目录行操作](v1/evidence/macos/module.nginx/brew-footer.md)。旧版验证用的「检查 Homebrew」与独立 shell 按钮已从该页移除，登录 shell 从全局终端打开。在独立且明确允许改动的 Homebrew 环境点击安装，核对确认对话框、实时输出、成功退出码及刷新后的已安装列表。卸载测试限于同一环境内刚才安装的 Nginx，核对取消确认以及确认后的实际结果。需要人工验证真实系统安装/卸载、密码交互、鼠标长选区跨视口、系统复制菜单和不同输入法候选窗。

## AppKit 进程内存

同一个 1000 × 800 点窗口按顺序挂载 0、1、5 个实际可见的 TerminalPanel。每个终端运行独立的 /bin/sh，工作目录为 /tmp，禁用历史。每档静置约 2 秒后每隔 0.5 秒测一次，共 5 次，报告中位数。这是 Apple M1、8 GB、macOS 15.0.1 的同一次开发宿主运行。统计宿主和全部子进程，排除 CLI、测试驱动、编译器与 Nginx。同期机器还在构建发布包，RSS 会随内存回收波动。[测量入口](../crates/terminal/tests/TerminalMemory.tsx) · [采样脚本](evidence/terminal-memory.py) · [全部 15 个样本](evidence/terminal-memory-macos.csv)

| 真实终端 | Darwin physical footprint 合计 | 相对同一宿主零终端 | `ps` RSS 合计 |
| --- | ---: | ---: | ---: |
| 0 | 18.25 MiB | 基准 | 68.53 MiB |
| 1 | 23.77 MiB | +5.52 MiB | 66.78 MiB |
| 5 | 37.08 MiB | +18.83 MiB | 75.48 MiB |

physical footprint 来自 `proc_pid_rusage(RUSAGE_INFO_V0).ri_phys_footprint`。两项指标各自独立统计。测试完成后关闭五个会话并结束测试宿主。重做时启动 `nsh run crates/terminal/tests/TerminalMemory.tsx --target macos --port 0`，找到该 host 的 PID。用「Add terminal」增加会话，每档执行 `python3 docs/evidence/terminal-memory.py <PID> <会话数>`。最后点「End all terminals」。

## 选型边界

当前 backend 可以替代旧组件的 PTY 与命令退出检测路径。系统包变更、Windows ConPTY、Linux GTK 和跨平台键盘布局仍需要对应系统实测。NSH 0.8.1 的网格每格保存单个字符并跳过零宽字符，组合附加符和部分 emoji 序列的忠实显示有实质差距。面向任意全屏终端程序也需要专项兼容测试。应用退出后的外部守护程序、显式脱离 shell 的进程不属于终端会话进程。可依据真实失败用例决定是否引入替代 emulator。[上游 VT 网格实现](https://github.com/longbridge/nsh/blob/v0.8.1/crates/nsh-base/src/term/vt.rs)
