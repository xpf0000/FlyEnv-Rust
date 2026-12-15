# Git macOS 独立后置审查

独立审查 git_post。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。新版以对应原版的 Git/General.vue、Git/setup.ts、fork/module/Git/index.ts、EnvSyncLocal.ts 和 NodePTY.ts 为参照，核对当前 Git 模块、应用注册、桥和终端。前审编号 GT1–GT5。只读生产代码和实际输出，单独运行三个可控 JS 复现探针。未操作 GUI、外网、实际系统 Git 安装、Homebrew 或 MacPorts。

## 已复核及修订闭环

| 编号 | 原版行为与后置结果 |
| --- | --- |
| GT1 | Other 的 Git 排位 21，单 Git 标签。卡头、检查四列、安装表单、终端优先与 footer 已对应原版模板。首轮遗漏了 Element Plus 的 show-overflow-tooltip，最终 RowCell 根据 NSH onTextLayout 只给字段截断时提供原文 Tip。NSH 0.8.1 的 CoreText 实现报告最终行的原文 UTF-16 区间。AppKit 截断及悬停显示仍以根代理专项真实截图为准。 |
| GT2 | login shell 的 env 置于私有工作快照。显式刷新重读登录 shell，四项使用同代次的有效 PATH。应用测试对私有 .zprofile 由 1.2.3 改为 4.5.6，断言路径、SSH stderr、LFS 非零失败与旧代次拒绝，同模块测试另证只改 .zprofile 即改变路径。Apple /usr/bin/git 先通过 xcode-select -p 判断已配置，探测路径不会主动请求安装。 |
| GT3 | 普通选择分别通往固定 Git 公式的现有 Homebrew admission、MacPorts install git（系统路径经 sudo、私有夹具直接执行）、官方先 brew install git 后 Xcode 提示。首轮官方 Homebrew 通过 prerequisite 跳过 prefix/cellar 的活跃服务 gate。最终 open_prerequisite_with_brew 在 admission 内读取同一真实 brew 路径的 prefix/cellar，交给现有服务检查及启动闸门。确认不变时拒绝未明确提交的变更。根代理正在补 fixture 同前缀守卫的真实运行记录。Xcode 系统提示的出现与外部完成仍待现场验证。 |
| GT4 | 应用夹具已运行 Official/Homebrew/MacPorts 三条实际 PTY 指令，分别验证输出、退出、同 ID resume 和终止 MacPorts 夹具。现场 GUI 测试以根代理专项输出为准。初版安装中回页的旧 pending 可覆盖安装完成，最终 drained/Confirm 共享一个排到旧请求之后的新快照。初版暂时读取失败使 poll 停掉，最终回页或 Retry 用 resumeOnly 重挂同一 PTY，并保留已读 cursor；会话缺失进入可确认状态。下面单列相邻失败场景。 |
| GT5 | 宿主及前端均按 git 正常入口注册，专属能力仅 terminal，跨桥三个独立动作。保留已有模块缓存与工作流。现有原版 MCP 可查询名单中出现 Git，真实在线版本为空的历史需跟随 MCP 整体集成记录。 |

## 复现实证

- 当前阶段日志 native-module.log、app-git.log、wire.log、tsc.log、architecture.log 记录 Git 模块、应用集成、264 个 bridge 方法、TypeScript 与注册检查均通过。wire 的 Rejected drift 行为是故意负例，主命令退出 0。native-module-final.log 记录最终 Git 模块目标用例通过。
- review-refresh.cjs 曾用真实 Module.tsx 及受控桥响应复现安装中回页的旧结果被 drained/Confirm 共用，导致新安装完成后仍显示 Missing。修订后 review-refresh-final.cjs 通过，旧快照与紧随其后的新快照共两次探测，新的诊断行可见。
- review-terminal.cjs 曾用真实 InstallTerminal.ts / TerminalSession.ts 注入第一次桥读取错误，确认修订前的工作树不能恢复下次读取。修订后 review-terminal-final.cjs 三种模拟均通过。回页与显式 Retry 各只发一次 resumeOnly，从 cursor 7 读取后续输出，session_missing 不会再启动命令、不会关闭他人终端，确认可安全回到 idle。
- 两阶段测试均在 /tmp/flyenv-phb.BObkFnex/git-native-stage，脚本仅执行已转译的当前实现与手控桥回执，不启动真实 Git 终端。实际应用 PTY 证据来自 app-git.log。

## 连续两次安装的相邻时序

新 afterInstall 合并器初步只区分有无排队请求。第一次安装结束后若状态仍显示旧 Missing，用户可在第一次终态检查尚未回包时启动第二次。第二次若先完成，drained 可能复用第一次的快照。review-refresh-two-installs.cjs 以真实 Module.tsx 注入两次终态回执重现。建议终态刷新期间只暂禁再次提交安装，或令合并器按终端操作代次归属。同一次 drained/Confirm 可以共用一次检查，下一次安装须观察其自己的终态。此项不需要运行 Nginx、Redis 或完整回归。

最终修订已经关闭这一用户操作路径。Module.tsx 的 checkingAfterInstall 从提交终态刷新起覆盖旧请求及其后的新环境探测，General.tsx 将它传给 Install，Action 再交给原生 Button 的 disabled。独立 review-install-guard.cjs 在真实 Module.tsx 和 General.tsx 上保留旧的待处理请求并延迟新探测，确认排队与检测期间 Install 始终禁用，成功或失败后恢复，普通 Refresh 在原有状态下仍可用，单次终态只发送一个后继请求。Root 专项 AppKit 证据仍单独记录。

组装方法、实际 shell 网络与系统开发工具安装提示保留已有边界。原版窗口在诊断时保留已成功的旧行，当前实现失败时也保留。应用级代理设置在原 Electron 会显式叠加，新 Git 命令继承应用进程环境，当前 Rust 设置未发现同等全局代理入口。本次不应宣称已验旧版代理设置迁移。

## 正常 AppKit 双语截图对照

原版固定提交由 `docs/v1/evidence/macos/original/git` 的 EN 浅色 1200 × 800 pt、ZH 深色 900 × 800 pt 实图和 `renderer.log` 提供。当前以 `git-native-stage/native` 的同尺寸实图为准。两边运行受控 CLI 的命令与输出字面有差异，以下只比较 UI。`git-native-stage/visual-post` 保留上原版、下 AppKit 的等比例截图裁片。根代理 `native-appkit.log` 通过诊断、登录 PATH 刷新、安装夹具、返回页面与取消。

| 区域 | 对照结果 |
| --- | --- |
| 卡头 | 卡片与头部区线在两种宽度均对齐，卡头高度为 59 pt，刷新图标仍位于右端。标题原版 14 pt，当前 `text-base` 为 16 pt 且截图字重偏大。原版刷新图标颜色偏中性，当前带主题蓝。 |
| 四列 | 表头 53 pt、数据行 49 pt，列宽和后三列的文字起点与原版吻合。第一列表头和四个项目均比原版向左 12 pt，中英文同样。当前 `fixedItem` 的 `px-3 pl-6` 在 NSH 结果中左侧只生效了 12 pt。原版列表头用次要文字色，当前使用前景色。 |
| 缺失安装页 | 标题、标签、三段选择和按钮的次序一致，段控件尺寸接近，垂直位置约低 2 pt。原版英语标题 `Install Git` 有可见词间距，当前两个相邻控件显示为 `InstallGit`。中文原版与当前均紧邻。原版 Install 宽 71.5 pt（中文 60.6 pt），当前约 59 pt（中文约 50 pt），高度 32 pt。 |
| 终端与底栏 | 终端文本、卡底栏分隔线（约 y710）和左侧按钮的位置吻合。原版 Cancel 宽 77.4 pt（中文 60.6 pt），当前约 65 pt（中文约 50 pt），高度 32 pt。原版正在运行截图右边保留一条窄的滚动条轨道，原生未绘制同样的常驻轨道。英文结束按钮原版为 `OK`、宽 52.0 pt，当前为 `Confirm`、宽约 72 pt。原版中文结束按钮为 `确定`，此次当前截图有中文运行态，没有中文结束态。 |

需先修正第一列内边距、英文安装标题的词间距及英文终态按钮文案。按钮和卡头字体尺寸可在 Git 模块内对齐，避免影响其他模块。此轮只读截图和源码，没有启动 GUI 或额外测试。

## 修订后的 AppKit 最终复审

独立查看 `git-native-stage/aligned` 中 EN 1200 × 800 pt 和 ZH 900 × 800 pt 的诊断、缺失、运行和结束八张真实 AppKit 图，并使用后一轮 `git-native-stage/final/{en,zh}-diagnostics.png` 核实第一列。等比例对照片保存在 `git-native-stage/visual-post-aligned`。`aligned.log` 记录原有 Git 专项通过。本次只读源码和现成截图。

- `aligned` 中原始的 12 pt 第一列位移仍在。原版 Element Plus `.cell` 为 12 pt 内边距，第一列内层再加 24 pt。后一轮将总左内边距对齐为 36 pt。`final` 显示 EN 和 ZH 的第一列表头及四行项目均与原版水平起点重合，后三列、53 pt 表头和 49 pt 数据行基本保持。卡头标题回到 14 pt，表头回到次要文字色。各自 fixture 路径或错误较长时都在 Result 列末尾省略。
- 双语缺失页的标题、选择组和按钮顺序及横向锚点吻合。英文已显示 `Install Git`，中文 `安装Git` 保持紧邻，`Official` 与 `官方` 对应。选择组和安装按钮较原版低约 2 pt，宽度和 32 pt 按钮高度近似。Git 链接在 AppKit 稍宽。
- 两种语言的终端底栏分隔和左侧按钮达到原版位置。运行显示 `Cancel`、`取消`，结束显示 `OK`、`确定`。四个按钮高度约 32 pt，宽与原版约差 0–2 pt。中英文都有独立结束图。
- 可见余差包括原生字重与圆角略重、刷新图标保持主题蓝、终端第一行字形约低 4 pt、原版 xterm 的常驻细滚动轨道在 AppKit 无同样绘制。当前截图也保留了原生 PTY 的块光标。没有发现待纠正的 Git 模块模板层级、列锚点、按钮位置或双语文案。
