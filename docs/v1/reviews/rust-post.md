# Rust 独立后审

独立复核由 `dotnet_review` 执行。

固定原版为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。检查新版 Rust 工作区改动和 macOS arm64 日志，并与原版 Vue、IPC、Rust 模块及历史断言交叉核对。源文件为 `docs/v1/modules/rust.md`、`docs/v1/reviews/rust-pre.md` 和 `docs/v1/evidence/macos/original/rust-pages/`。旧版 `885e2c2b^` 的 Rust Windows 断言只借用自定义目录顺序、受管版本位置和完成前及时发布 installed 的通用要求。

## 已核实

- **RST1、RST3。** 英文 macOS 原生项目、菜单、服务、Static、Homebrew 已拍。原版与新版均 1200×800、2×、英文浅色、展开侧栏。项目七列和服务六列表头位置差约 1 pt，14 项菜单顺序相同，RustRover 位于第 12 项。菜单文字横坐标相同，纵坐标提前约 1–3 pt。Static 的 Installed、Action 约右移 7 pt，官网图标约右移 6 pt。Homebrew 已装行因共享组件显示版本及 Up to date，首行名称约低 10–12 pt。已装版本和路径在原版与新版夹具之间不同。英文真机日志验证了 Rust 1.100.1 和 1.81.0 独立运行、首项目重启、第二项目 PID 保持、日志及退出清理。Homebrew 用隔离的可执行夹具观测单一 rust 公式请求，系统包写入未在 Rust 专项执行。软件级配置、日志与启停均无单独入口，项目仍使用共享服务监管。MCP 原版支持目录和安装并排除 Rust 服务启停，宿主 MCP 联验属 W8。
- **RST2。** `rust-gate-rust5.log` 通过独立根、带空格和前后空白的环境、旧版受管布局、自定义目录、Rustup 分发代理去重、探测失败重试、指纹失效及重开，另通过共享冷组和 wire。直接运行的是固定工具链 `bin/rustc`，避免把会随默认版本变化的 dispatcher 当成可绑定的安装。
- **RST4。** Rust 1.100.1 arm64 真实官方下载通过，156,751,084 B，SHA-256 为 `d3ef86b9c27587497485824d8d485146c6759041c6f343e81f962213b3ea6752`。在私有目录执行官方预编译安装脚本，探测、重开、拒绝伪造凭据、删除已安装树并保留压缩包。新的缓存用例在同一真实发行删除 `bin/cargo` 后观察到 `installed=false`、`managed=true`，并用有效收据删除残留。缓存重装的 0 字节指归档转移，仍读取官方摘要。两个原版 on-env 查询均返回 68 条 Intel URL，修补后 1.49 起选同版本 arm64 官方发行，较早版本保留原版 Intel URL。两路各使用对应文件名、发布摘要和归档前缀。用 `xz --list` 和流式 tar 读取验证两个实包都在 256 MiB 压缩、2 GiB 展开、98,304 项界内，且没有链接。1.100.1 的解压内存门槛初次不足，132 MiB 修补后已经过端到端验证。
- **RST5、RST6 源码与接口。** Rustup 能分别读取版本和目标状态，双搜索保留原版筛选及排序，默认按钮和 Finder 使用已验证工具链。只在安装新版本需要完整列表，单个坏掉的 cargo 不应封锁其他已验证项。卸载使用原版数字参数，按 Rustup 默认 host 核对相应目录、运行使用和候选身份，稳定通道不会被替换为卸载目标。目标查询和 PTY 使用同一 cwd，并由快照携带验证过的有效工具链 ID，操作显式带 `--toolchain`。首装终态重探、确认后再刷新、命令行输出、取消和跨页 PTY 连续性皆有实现。此阶段 Rust 单测、发现、桥接、静态架构及类型日志通过。普通 Rust 项目护栏与 Rustup 卸载护栏的实际组合需以相应终态日志证明。

- **RST4 Rosetta。** Rust 1.48.0 Intel 真包官方 SHA-256 为 `33dabae51fbe01061c6ef0bffddc585a34516543e51ffff1e09e80b6245cee1b`。首跑在本机已安装 Rosetta 的状态下，受 8 秒首探约束报 `Command timed out`。首探调整为仅翻译分支 45 秒后，第二轮已发布安装，正常安装扫描未发现该 rustc。针对 1.49 前受管 Intel Rust 将普通版本探测限时设为 24 秒，保留原指纹缓存及其他平台和运行时的 5 秒探测。第三轮在 Apple Silicon 上用真实归档通过安装、版本发现、重开、cargo 缺失状态、伪造凭据拒绝和清理，零归档 HTTP 字节，47.93 秒。[Rosetta 最终日志](/tmp/flyenv-phb.BObkFnex/rust-gate-official-intel3.log)

- **RST5 英文新图。** 同为 1200×800、2×、英文浅色、展开侧栏。实际卡片从 y79 开始，原版卡头底 y138，新版 compact 卡头底 y129。原先依据 DOM 内框估出的 50 pt 未计完整卡头外边距。版本表横向列位一致，表头文字 y158→149、首行文字 y210→200。恢复约 58 pt 的外框可补回约 8 pt。原版分段从 x376.5 开始，新版 x387，`ml-6` 加共享 gap 后多约 10.5 pt。原版首列版本文字 x356，新版 x343，Element Plus 单元格内距在行首文字上仍差约 12 pt。缺失提示同 x690、上移约 5 pt。新版 compact 搜索框声明 188×26 pt，原版 DOM 实测 188×24 pt。引导终端可见真实私有夹具的命令和交互提示。该图与原版默认操作终端输入不同，只据几何位置比较。

- **RST1、RST3 中文复拍。** 首轮在窗口缩至 900 pt 后查找侧栏开关超时，AppShell 此时折叠侧栏并移除开关。第二轮编译耗尽 AppKit 启动等待。第三轮在 1200×800 展开的侧栏冷启动两个已登记服务，核对 PID 后组停，再缩至 900×800 复拍。中文 AppKit 双语回归与五页拍摄通过。原版和新版均为 900×800、2×、中文深色及折叠侧栏。列表水平分隔差不超过 0.5 pt，服务和 Static 表头与行分隔差约 1 pt。14 项菜单同序，左上角较原版提前约 1.5 pt。原版深色卡面和菜单底分别为 #282b3d、#3f4358，新版为 #242635、#373b4e。Homebrew 已装单行由约 49.5 pt 增至约 75 pt，新增了版本和更新状态。原版侧栏用占位，测试数据及已装态不同。新版列表带组停成功通知，服务表也发现真实本机安装，发布证据时需处理本机路径。见 `rust-projects-final/`。[第三轮窗口日志](/tmp/flyenv-phb.BObkFnex/rust-gate-projects3.log)

- **RST5、RST6 正常窗口复验。** Rustup 前两轮分别在 AppKit 建窗前被中断或等待构建超时。第三轮在真实窗口完成引导和版本显示，测试的单参数 `rustup show` 因夹具读取不存在的 `$2` 退出。修复夹具后第四轮使用私有 CARGO_HOME、RUSTUP_HOME 及模拟管理器，进入真实 macOS AppKit。引导脚本经 `/dev/tty` 提示和接收回车，回查已装，确认完成。版本 1.85.0 的两次数字卸载分别清除本机 host 版本和确认它不再存在，保留同版 stable 与异构 host。覆盖取消时跨页重挂和进程回收、失败代码 23 后重试、安装与卸载、改默认、pin 目标工具链的 add/remove、两种语言及重开。换页流程和桥接均使用正式入口。此轮执行隔离夹具，无系统级 Rustup 变更。中文版本和目标表真实复拍与英文的紧凑卡头相同，表区提前约 9 pt，行首正文约左移 12 pt。[Rustup 第四轮日志](/tmp/flyenv-phb.BObkFnex/rust-gate-rustup-ui4.log)

- **RST5 最终位置版。** 两语七张重新实拍，与第四轮相同操作脚本通过。原版卡头底 y138，最终版 y137。表头文字整体前移约 1 pt，行文字前移约 1–2 pt，动作前移约 2–3 pt。版本正文 x356 英文同位，中文 x120 比原版左 1 pt。目标正文英文 x355、中文 x120 同位。英文搜索占位文字右移 3–4 pt，目标分段文字右 4 pt，中文分段文字右约 2–3 pt。提示 `Install Rustup?` x690 同位、y426 前移 1 pt。运行终端命令 x316 同位，首字形低约 5 pt。Cancel 左约 3.25 pt、低约 1.5 pt。终端命令来自各自测试操作，文本无需相同。[最终位置版日志](/tmp/flyenv-phb.BObkFnex/rust-gate-rustup-ui5.log)
- 同期 macOS 正常 Nginx 与 Redis 工作流通过。验证包括窗口重开、偏好备注保持、包管理源、双语深色、真实 HTTP 与 RESP、Redis 配置和日志、独立停机及端口释放。[Nginx](/tmp/flyenv-phb.BObkFnex/rust-gate-nginx-workflow.log) · [Redis](/tmp/flyenv-phb.BObkFnex/rust-gate-redis-product.log)

- **RST5 最终搜索复拍。** 第六轮在最终位置版真实键入带空白的 `1.84` 与 `wasm`，分别断言非匹配行消失，清除后消失行重新出现，并完成第四轮的全部交互和双语重开。9 张图存于 `rustup-final6/`。英文过滤截图中，唯一版本 1.84.0 的文字 x356、唯一目标 wasm32-unknown-unknown 的 x355 与原版一致，正文各提前约 1–2 pt，动作位置右约 1 pt、提前约 3 pt。通过结果与截图证明过滤语义、输入/清除操作和表格几何，系统 Finder 打开与剪贴板写入仍无实测。[最终窗口日志](/tmp/flyenv-phb.BObkFnex/rust-gate-rustup-ui6.log)

## 待复测

- Rustup 的 Finder 路径定位和目标文本写入系统剪贴板未在本轮真实操作。中文版本/目标普通表已复拍，搜索截图为英文浅色。
- Intel Mac 实机仍待验。上文的 Intel 归档运行证据来自 Apple Silicon 上的 Rosetta。
- 真实 Rust 归档日志未触发坏缓存、展开中取消或运行中卸载。现有共享归档层有边界与取消回归，英文项目真机日志有两个不同编译器的服务运行证据，二者分别记录。

## 证据索引

临时日志与 AppKit 截图在 `/tmp/flyenv-phb.BObkFnex`。中英文正常页面见 `rust-projects-final`，初次英文实拍见 `rust-projects`，最终 Rustup 九图见 `rustup-final6`。新版官方冷安装、修补后缓存、首次 Intel 分别见 `rust-gate-official-live.log`、`rust-gate-official-cache3.log`、`rust-gate-official-intel.log`。项目首跑见 `rust-gate-projects.log`，Rustup 前两次尝试见 `rust-gate-rustup-ui.log` 与 `rust-gate-rustup-ui2.log`。

Apple Silicon 预编译分界依据 [Rust 1.49 发布说明](https://blog.rust-lang.org/2020/12/31/Rust-1.49.0/)。
