# 通用设置页中的帮助程序与 Windows 授权方式独立增量后审

2026-12-28，审查人 `/root/privilege_post`。范围为 `setting.FlyEnvHelper` 的 HLP01.forward、HLP01.reverse 与 `setting.WindowsElevationMethod` 的 HLP05.forward、HLP05.reverse，包含同一页的启动行和两项开关分工。按[本轮前审](helper-settings-context-pre.md)、[初审](helper-pre.md)、[设置页证据](../evidence/macos/helper.md#设置页和折叠侧栏)交叉复核。

**结论保持 OPEN。** 正式 macOS 设置页多余卡片、滚动区偏移、中文页签宽度及 Windows 状态说明换行均有对应修订和反例。指定窗口、默认字体和受控状态下，未发现这次修改引入新的安装、权限请求、业务阻断或串动两项开关。真实已健康 macOS 的入口和操作有记录。Windows 和 Linux 的本组同态截图均在 macOS 上模拟，整页相邻项目、其他系统实际操作、字体和输入边界仍有缺口。不能据此签收全部设置、授权流程或跨平台一比一完成。

## 审查基线和材料

- 原版取相邻 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust `main` 的 HEAD 与任务起点同为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。从根目录核 `git status --short --branch`、相对起点的差异及未跟踪源码。任务开始 `/tmp/flyhelper.start` 111 行已有 UI Buttons、FileSearchRefresh、其他模块与 PTY 等修改。不能把公共 UI 相对 HEAD 的所有变化归给设置补改。
- 起点已有窗口、侧栏、六页签、基本设置、主题与偏好。对照补前审时点，`App.tsx`、`src/modules/Setup/AutoStartService.tsx` 的 SHA-256 前 16 位仍是 `e5ce0c70677df353`、`2d7c0b9198d8cd5a`。`Setup/Index.tsx` 从 `09526dbd7878bfcf` 变为 `feac81c911809e2d`。当前 `Setup/Layout.tsx` 为 `a4daedac1a9ad7fe`，`FlyEnvHelper/{Windows.tsx,WindowsController.ts,Index.tsx,Controller.ts}` 依次为 `cd0f353f24ce04c4`、`edc757f0751f3113`、`a984910fab68bd22`、`fcafc53db9b1f2cd`。以上为未提交工作区核查点。
- 以下编号均为 `/tmp/flyhelper-` 后缀。对照端 `orig531/helper-renderer.log`，正式 App `healthy546.log`，状态对照 `context545.log`，普通设置和弹层以 `native-log547.log` 与 `native547/` 为准。540 是页签样式前一版，不能替代最终 tracking 类的复拍。542 为消息。独立读取现有材料，解析几何、颜色、开关状态、文字边界和文件哈希。未启动应用或测试，未构建、执行登录项、授权、读取系统受保护文件内容或写入系统。
- 对 `docs/v1/evidence/macos/helper/` 的留档按 SHA-256 逐图核实。`original` 与 `native` 分别匹配 531 与 547 各 66 张。`windows-context` 匹配 531 与 545 各 21 张。`app` 匹配 546 的 14 张，其中 1519 顶部与滚动后相同，13 种不同内容。`messages` 匹配 531 与 `msg542` 的 57 张，属消息回归，未计入设置框数。

## 正式入口和滚动祖先

### 从原版到 NSH

1. 原版 `src/render/App.vue → components/Main.vue → Aside/Index.vue → /setup → Setup/Index.vue`。底部入口，默认 base。页签在 `.main-block` 外，顺序为通用、模块、UI、许可、关于、插件。Common 在 base 挂载，内部 `el-scrollbar → .setup-common` 统一滚动。原版顶部拖动层和左右两栏不是正文的一部分。
2. 新版 `App.tsx → src/app/AppShell.tsx → layout/Aside.tsx` 的 settings 项，右侧 `layout/Main.tsx → Router.tsx → src/modules/Setup/Module.ts` 选择已注册页面。默认信号 base，正式 `Setup/Index.tsx` 的六个条件内容按原版顺序挂在 `SettingsLayout`。切到 UI 页签卸载 Appearance，返回重新挂载。全窗手工安装和 Windows 首次选择由各自 owner 持有，不能把切换设置页签当成取消安装。
3. 原版 `Setup/Index.vue` 页签顶距来自右区上 8 加页签容器 12，页签后到正文为 20。新版 Main 提供上 20、左右 14 和 22、下 20。局部 `SettingsLayout` 沿用公共 Segments，页签外层不收缩。gap-3 与 `BaseScroll` 的 mt-2 合计 20。BaseScroll 仅供通用页，已移除这一层原有卡片的圆角和边框，使用画布底色和内层 Scroll。页签不随正文滚动，所有目标行在同一 Scroll 中。未替换公共 panel 或其他页签内容。前审所见正文卡片来自 Rust 已有 Appearance。
4. `Setup/Common.vue` 的语言、主题、独占代理行后再接三个平台文件。macOS 还含软件源，各端强启与 AI、工具与更新、登录项与启动服务、自动隐藏与托盘、帮助程序或授权方式依次排列。固定提交末行在左半，右列留空。新版三端的启动服务保留在右列，Windows 登录项在左列。托盘、主题色、macOS 导入入口在启动和维护之间，末行为 Unix HelperSettings 或 WindowsSettings，右列同样留空，垂直顶对齐、两列等宽且 min-w-0，间距 30。
5. **邻项差异。** 原版 Unix 开机启动独立调用系统接口，macOS 入页还会回读状态，本次左列仅 Windows 有开关。新版保留产品标志、纵排语言和主题、托盘下拉、色板与 macOS 旧偏好及软件版本导入。代理、软件源、强启、AI、工具、更新与自动隐藏等相邻行和原版不齐。首次可见内容、滚动总长及开关与末行的间隔有差异。没有为夹具补空行或给 Unix 放无效开关，这些差异不因本轮面板对齐而消失。

### 断点、主题和文案

- 原版 `Aside/Index.vue:891–916,954–963` 与当前 AppShell、TitleBar 均在逻辑宽度小于 960 时强制折叠并禁止展开。回到宽窗仅恢复操作资格。展开 280、折叠 45，正常动画 300ms，原生保留减少动态效果设置。页签 `max-[960px]:pl-5` 在恰好 960 仍有 20 左距，现以 `windowSize().width <= 960` 表达。正文没有该补距。实际窗口宽 W、侧栏宽 S 时，正文左 S+14，宽 W−S−36，列宽 (W−S−66)/2，维护按钮左 S+34。以实际窗口宽判定，不按显示器物理像素判定。工作区较小时各轴 0.875 的窗口缩放沿用起点。
- `style/index.scss:1993–2016,2063–2071` 的普通标题 15/600、左右 10、上下 22 和行高 1.75，单行高约 70.25。独立面板圆角 8，开关与 Unix 按钮上下 30、左右 20、控件宿主高 32。新版 HelperTitle 以固定 70 和行高 26.25 表示，普通按钮高 32，开关轨道 40×20。中文页签用局部 `tracking-[0.2px]`，未给其他模块增加字距。全局主题和 codeFont 无新增写入。
- 从原版 `src/lang/{en,zh}/setup.json` 与新版 `src/lang/common.ts`、`FlyEnvHelper/lang.ts` 独立比对开关与提示、修复标题和按钮、Linux 范围、修复成功、授权方式标题、两种方式与说明、停用及说明、管理员、未选、停用失败和就绪共 20 个键，中英文 40 个值一致。文案一致不等于字体或悬浮气泡逐像素一致。

## 双向业务核查

### HLP01.forward 与 HLP01.reverse

- 旧 `Setup/FlyEnvHelper/index.vue`、`setup.ts` 的标题、按钮与 Linux 问号落在 `FlyEnvHelper/Index.tsx` 的 HelperSettings。Linux 才有顶端范围提示，图标 12×12，说明区 480。macOS 没有该问号。按钮有独立事件，行无第二个点击处理。检查、终端和图形安装阶段以 loading 禁用按钮。检查健康只报修复成功，缺安装文件只报失败，其余检查失败转到单例手工安装。Linux 主动维护直接开终端。非空闲状态不创建第二份任务。继续安装和收尾另见[终端后审](helper-terminal-presentation-post.md)。
- 当前设置挂载、滚动、缩放、切页或悬浮不会主动执行修复。应用层可能独立检查服务。原版 `Aside/Index.vue:832–867` 观察组控可用状态，首次符合条件且未运行才自动启动。新版 `StartupGroup/{Module,AutoStart}.ts` 的 prewarm 观察偏好、可见性和就绪状态。Windows 非交互启动，Unix 先查健康，失败 2 秒后重试，销毁会取消计时器。桥侧 `maintenance.rs::check_error` 将一般 helperUnavailable 还原为具体检查错误。健康轮询不应被当成手动修复或自动授权。
- 启动服务开关只提交 `autoStartService`。原版 setter 先改配置再保存，新版沿用现有 `saveSettings` 队列，`settings.patch` 回执后应用返回值，失败交给 fail。显示更新的精确时点可能不同。没有让设置页额外同步服务、写 Hosts 或直接触发图形安装。本轮真实健康场景关闭自动启动，不能证明自动启动打开时所有后台检查的次数。

### HLP05.forward 与 HLP05.reverse

- 原版 `Setup/WindowsElevationMethod/{index.vue,Controller.ts}` 与新版 `FlyEnvHelper/{Windows.tsx,WindowsController.ts}` 以相同版本 1 判断选择，旧默认值或版本不匹配时两项不选中。标题和两种方式都有上方说明，方法只有名称，额外说明在悬停或焦点提示。维护面板采用纵向内距 20、间隔 14，工具栏允许折行、间隔 12。状态段落在独立行，以可收缩文本、12 字号和 19.2 行高显示。中文状态及 Helper 项局部字距 0.3。没有将管理员说明替换成“已安装”，也没有叠加普通未选说明。

| 进程与已确认方式 | 显示 | 落地行为或禁止项 |
| --- | --- | --- |
| 普通、未选 | 两项均未高亮，未选说明 | 不因打开本页自动弹首次询问 |
| 普通、Helper | 高亮 Helper，显示修复 | 设置切换或主动修复先持久化，再等待真实就绪才报成功 |
| 普通、UAC | 高亮 UAC，显示停用及提示 | 切换时保存成功后停用旧实例，停用失败独立警告，UAC 不撤销 |
| 管理员、未选或 Helper | 仅管理员说明，Helper 按实际选项高亮 | 不显示修复，不在设置切换后再安装 |
| 管理员、UAC | 管理员说明与停用按钮共存 | 保留停用操作，不能由管理员身份推断已装 |
| 选择或维护未完成 | 单选组禁用，存在的维护按钮忙碌 | 同一目标复用，竞争目标拒绝，过期修订不覆盖当前选择 |

- `settings.windowsPrivilege`、`selectWindowsPrivilege`、`cancelWindowsPrivilege` 分别承担状态、选择及取消。等持久化快照再释放待处理业务。首次选择 Helper 时业务自己持有后续准备，设置控制器不会重复 repair。选择 UAC 的自动停用与维护按钮的单独重试分离。保存失败保留旧方式，选择框撤销不保存。Rust `crates/application/src/windows_privilege.rs` 再按已确认方式限制操作，停用限 UAC，修复限 Helper 且非管理员。未增加首次访问设置即提权的入口。数据目录恢复由应用初始化持有，可能另行询问。
- 原版 `Setup/AutoLanch` 与 `AppNodeFn.ts` 的 Windows 登录项在明确 true 后才更新偏好。当前左侧开关传入 `windowsPrivilege.login`，命中 `settings.windowsSetLoginItem`。原生先试普通操作，权限拒绝且未提权时才选择对应授权方式。缺选择时取本次 challenge，只在明确匹配的 choiceId 上继续，超时或不明结果不盲重发。明确 true 才提交 `autoLaunch`。隔离根禁止管理真实登录任务的保护仍在。右侧开关只交 `autoStartService`，`crates/application/src/settings.rs` 对两字段分别合并。开机登录、组服务启动与设置维护互不替代。真实 Windows 的任务和权限结果不在本轮证据内。
- 旧断言据删除前 `043533fa41973ca81e9bb3863a99314fb637bbe3` 的 `scripts/windows-{elevation-method,privilege-renderer,privilege-choice}-test.ts` 与 `linux-helper-ui-test.ts`。关注空右列、重复操作、撤销、过期修订、保存与停用失败、首次选择不重复修复、启动任务。采用 `2a0aa125` 拆分平台文件后的布局与当前文案，不把之前的并排托盘和修复、旧 Common 文件名作为验收要求。
- 历史受控 NSH `WindowsHelper-186.log` 20 项通过，`macro-WindowsHelper425.log` 可见重复、管理员、保存拒绝、自动及独立停用、就绪重试、登录拒绝和继续的单项成功行。后者本次未据以认定整套通过。这类用例走控制器和探针，545 与 547 另测实际组件和窗口。展示夹具的 save、repair、disable、登录及启动偏好是替身，没有触碰 Windows 登录任务、UAC 或系统服务。

## 真实 macOS 健康路径

`tests/ui/verify-helper.py` 首先用真实已登记 v51 的 `live_helper_check_only` 在临时根调用两次 helperCheck。该用例同时断言未生成 site-network.json。之后三个独立临时根的正式 `App.tsx` 从侧栏进入，确认自动启动服务关闭、无 Linux 问号、无安装框。对比顶部与滚动后画面，点击修复获得本地化成功提示，无终端。切到 UI，再回通用页、再次滚动，复核修复行位置、开关及无额外安装。1200 窗口另测连续缩放和主动展开。

- `healthy487.log` 点击能成功，但未约束父层。旧 1200 正式行 x=295、宽 882，800 为 60、717，1519 为 295、1201。`healthy510.log` 加父层断言后明确失败，实得 x=295、预期 294，滚动区 y=71、高 708。`healthy512.log` 初修后复绿。`healthy546.log` 真实预检 1 项和三档 App 共四次窗口步骤通过，含连续调整侧栏的一次独立步骤。
- 文件标识及修改时间的抽查对象为本机帮助程序、策略、客户端身份文件和系统 Hosts，三轮后均未触发失败断言，隔离数据根不生成站点网络设置。这是对象标识与时间戳及相关文件存在性的检查，不推断每一个后台进程都从未读写，也没有实测未安装、身份不符或用户拒绝。

| 逻辑窗口与语言主题 | 侧栏 | 滚动区 x、y、宽、高 | 滚到末端时启动行 y | 末行 y 与按钮 x、y | 末行面板 x、y、宽、高 |
| --- | --- | --- | --- | --- | --- |
| [800×640 中文暗色](../evidence/macos/helper/app/settings-800.png) | 45 | 59、78、719、542 | 56 | 458 和 79、558 | 59、528、344.5、92 |
| [1200×800 英文亮色](../evidence/macos/helper/app/settings-1200.png) | 280 | 294、78、884、702 | 216 | 618 和 314、718 | 294、688、427、92 |
| [1519×934 英文亮色](../evidence/macos/helper/app/settings-1519.png) | 280 | 294、78、1203、836 | 326 | 728 和 314、828 | 294、798、586.5、92 |

[窄窗顶部](../evidence/macos/helper/app/settings-top-800.png)和[修复成功](../evidence/macos/helper/app/healthy-800.png)对应同一窗口。滚动到底时窄窗的启动行上边超过视口 22，layout 的 clipped 为 true。截图中实际开关仍可见，属于前行随滚动裁切。三档的末行和修复按钮均未裁切。小窗与默认窗末行到正文底部，1519 宽时到 y=890，正文底部 914，内容不足一屏。此前 800 图侧栏提示遮按钮的情况已用移开指针后的基准复查。

| 同窗缩放顺序 | 侧栏 | 页签左沿 | 正文左沿、宽 | 修复按钮左沿 |
| --- | --- | --- | --- | --- |
| 961 | 280 | 294 | 294、645 | 314 |
| [960](../evidence/macos/helper/app/sidebar-960-280.png) | 280 | 314 | 294、644 | 314 |
| 959 | 45 | 79 | 59、878 | 79 |
| [拉宽至 1200](../evidence/macos/helper/app/sidebar-1200-45.png) | 45 | 59 | 59、1119 | 79 |
| 点击展开 | 280 | 294 | 294、884 | 314 |

五步中页签 y=20、高 38。959 触发折叠，拉宽不自动展开。本组正式脚本在宽窗点击的是展开。宽窗手动点击折叠本身、窄窗强行展开的负向按键未在这组操作中实测。Windows 1200 collapsed 另是静态模拟，不能算一次真实侧栏动作。

### 独立像素量测

正式与同状态隔离图均为 2 倍像素。按内嵌配置转 sRGB，画布空白取 (W−100,106) 和面板同行右侧。面板探针取左缘向右 250、顶沿向下 22，避开文字、开关、圆角。横纵截面按与面板或画布哪方 RGB 绝对差总和更小判边，避免把模糊边缘误当作收缩。原版浅色若只计完全相同的纯色区，两侧各会少约 1.5 逻辑像素。

- 三档原版、原生隔离图及正式图的 x 和面板宽度分别同表，面板高 92。原版隔离面板起点 y=310.5，原生隔离 y=310。正式图有相邻内容，按滚动后的 y 单独量。
- 亮色画布均 `#f4f8fd`。原版面板内部 `#e2eaf3`，原生隔离和正式均 `#e4ebf4`，与原版半透明及背景模糊的最终合成有差别。暗色画布均 `#1d2033`，面板均 `#32364a`。新版正文已不再整块覆盖白色或侧栏色。页签光影、默认字重、原生窗口控件和字体栅格仍可区分。

## 隔离窗口与 Windows 边界

### 同态夹具与断言

- 原版 `tests/parity/original-renderer/helper-renderer.mjs`、`helper-captures.cjs`、`vite.proof.mjs` 保留真实 Setup、Common、ElConfigProvider、Element Plus 和原版样式。用侧栏占位，保留 Windows AutoLanch、三端 AutoStartService 和最后一行。其他平台邻行、实际 IPC 与系统操作由过滤或替身隔离。`helper-context.json` 指定七种宽度和权限组合。未将旧版空行压缩后的截图当成原版完整通用页。
- 新版 `tests/ui/HelperCapture.tsx` 在 macOS NSH 实窗留出左右和上下祖先内距，以实际 SettingsLayout、BaseScroll、开关、维护行和弹窗复测。选择器显式设置语言、主题、权限和折叠状态。800 为中文暗色、640 高，959、960、961、1200 为英文亮色、800 高，1519 为英文亮色、934 高。默认字体，无完整侧栏或相邻模块，正文从顶部开始。正式 Mac 的滚动数据不能移用到这些短页面。
- `context516.log` 首次发现 959 普通用户未选说明宽 374 而原版为 384。522 是输出差值的调查，即使步骤成功仍见 800 管理员少 6、1200 管理员少 22。`context534.log`、`native-log535.log` 中 800 页签宽 356.5，原版 359.8671875，差值超过 2。复核已改为同行可收缩说明和局部字距，复测采用 545 与 547。正文说明的字距和页签的字距是两项独立修订。
- `verify-helper-dialogs.py` 与 `native-log547.log` 15 个窗口步骤、66 帧。逐项重算比较分支为 180 个框、720 个位置尺寸值。132 框容差 1，48 框容差 2。日志里实际输出且能不借助窗口再次配对的有 129 框，最大绝对差 2 出现在自动启动说明，通用设置帧直接列出的目标最大差 0.6484375。其他 51 框由执行中的布局断言覆盖，日志未逐框打印数值。不能据 129 框推断 180 框的精确平均或逐项误差。542 的 9 组消息步骤使用注入通知，仅作为滚动祖先调整后全窗消息未被裁掉的旁证。
- 再独立取 Windows 三档 login-enabled、enabled、settings 共 9 对图。沿 y=194 取两轨道各自起点加 10 与 30 的颜色，区分白色滑块位置和轨道。两端依次为左开右关、左关右开、两侧都关。激活色分别为 `#1573e6`、`#409eff`。暗色关闭轨道原版 `#4c4d4f`，原生 `#4c4d50`，相差一个蓝通道级。实际设置变更与系统回执另由原生桥和业务反例约束，不能由像素证明。

### 21 对授权状态

`verify-helper-windows-context.py`、531 与 545 的 7 个独立窗口，每个依次未选、选择 Helper、切到 UAC。按角色重新核对每帧的修复、停用、状态文字是否应该存在。以选项底色取样检查高亮，21 对均对应未选、Helper、UAC 顺序。打印的 171 个框均非 hidden、非 clipped。独立重算 684 个值最大绝对差 0.8671875，出现在页签。滚动区各值差 0，状态文字框最大差 0.8046875，停用按钮最大差 0.7734375。

| 宽度与角色 | 两个开关 x | 末行三态高度，按未选、Helper、UAC | UAC 停用按钮 x、y | 状态段落 |
| --- | --- | --- | --- | --- |
| 959 普通 | 79、533 | 200、147、147 | 224、332.5 | 未选 2 行 |
| 960 普通 | 314、651 | 200、147、191 | 314、379 | 未选 2 行 |
| 961 普通 | 314、651.5 | 200、147、191 | 314、379 | 未选 2 行 |
| 800 管理员 | 79、453.5 | 200、200、200 | 236.5、332.5 | 三态均 2 行 |
| 960 管理员 | 314、651 | 219、219、263 | 314、379 | 三态均 3 行 |
| 1200 管理员 | 314、771 | 200、200、200 | 459、332.5 | 三态均 2 行 |
| 1200 普通折叠 | 79、653.5 | 181、147、147 | 224、332.5 | 未选 1 行 |

- 960 展开时每列仅 307，工具栏宽 267。英文停用按钮在 960、961 换到下一排，960 管理员说明从 y=425 开始。比对[原版](../evidence/macos/helper/windows-context/original-helper-context-960-elevated-uac.png)与[原生](../evidence/macos/helper/windows-context/native-helper-context-960-elevated-uac.png)，同时可见 UAC 高亮、下一排停用、三行管理员说明及右侧留白。对照[800 管理员 Helper](../evidence/macos/helper/windows-context/native-helper-context-800-elevated-helper.png)无修复按钮，[宽窗折叠普通用户](../evidence/macos/helper/windows-context/native-helper-context-1200-collapsed-helper.png)保留修复。
- 独立按原版状态矩形和 19.2 行高划分文本带。2 倍图按色彩配置转 sRGB，取相对背景任一通道差大于 20 的像素范围，比较每行左右边界。复算 28 行，最大差 1 逻辑像素，包括 800 中文管理员说明。此方法只证明边界和行数，文案另据词典和脚本断言。不能将 Windows 的模拟权限标记当作真实管理员令牌。

## 未覆盖项与复核建议

1. 保留邻项、Unix 登录开关、滚动总长、阴影、字体栅格、面板与关闭轨道颜色差异。原版标题按内边距自然增高，Windows 维护按钮最小高 32 且允许长翻译折行。当前标题固定高 70、按钮固定高 32，已验的中英文默认字体无重叠。超宽用户字体、超长译文、动态系统主题、焦点悬浮、Tab 顺序和缩放后的换行仍应使用正式窗口复查。
2. 在隔离 Windows 的完整设置页验证普通与管理员用户、未确认旧值、拒绝保存、停用失败再试、登录项取消与重复点击。分别记录权限请求、计划任务、偏好结果和滚动后的可见按钮。Linux 验实际侧栏、范围提示、回到页面时的忙碌状态。跨平台专审与既有系统证据应保留各自构建时点。
3. 本轮 macOS 真实状态为已健康，不能外推到未安装、安装中断或撤销授权。再次验证时将启动观察器与手动点击分开计数，保留同一页面活动安装、离开与返回和安装失败路径。真实系统无写入的判定沿用当前可核对象，不能以模拟截图或无弹窗代替权限审计。
