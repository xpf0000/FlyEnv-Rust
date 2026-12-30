# 帮助程序在通用设置页中的位置与外观独立补充前审

2026-12-28，`/root/pre`。范围为 `setting.FlyEnvHelper` 的 HLP01、`setting.WindowsElevationMethod` 的 HLP05，以及这两项和启动开关同处设置页的上下文。沿用[原前审](helper-pre.md)中的起点、dirty 摘要和四个双向断言。原版清单先独立提取，于北京时间 18:08 发送主审，再核 Rust 正式路径与既有截图。此文冻结本次外层适配前的发现，未运行应用、构建、授权、登录项写入或系统服务。

## 原版正式入口与呈现顺序

基线为干净的相邻 `../FlyEnv` master 提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。以下渲染端路径相对 `src/render`。

1. `App.vue` 在根路由上方叠加固定透明 24px 拖动层。路由挂载 `components/Main.vue`。后者在 ElConfigProvider 中把 Aside 与路由页面并排放在占满视口、隐藏溢出的 `#container` 内。`components/Aside/Index.vue` 第 121 至 133、399 至 403 行的底部设置入口始终能导航至 `/setup`，路由见 `router/index.ts` 第 14 至 15 行。
2. `components/Setup/Index.vue` 第 2 至 32、49 至 76 行及 `store.ts` 第 35 至 36 行。默认 base，六个页签按通用、模块、UI、许可、关于、插件顺序排列。页签独立于正文滚动，只有 base 显示 Common。切换页签会卸载对应内容。`Common.vue` 第 2 至 17 行用一个 el-scrollbar 包住 `.setup-common`，从语言、主题开始滚到底部，按钮和启动开关没有各自固定底栏。
3. 以 `components/Setup/Common/{macOS,Linux,Windows}.vue` 为准。每行按以下顺序显示，省略上方设置会改变首次可见区域和滚动距离。

| 位置 | 左列 | 右列 |
| --- | --- | --- |
| 首行 | 语言 | 主题 |
| 接续 | 代理为独占行 | |
| 仅 macOS | Brew 源 | MacPorts 源 |
| 三端 | 强制启动 | AI 显示 |
| 三端 | 工具按钮 | 自动更新 |
| 启动行 | 开机启动 AutoLanch | 自动启动服务 AutoStartService |
| 倒数第二行 | 自动隐藏 AutoHide | 托盘弹窗样式 TrayStyle |
| 末行 | macOS、Linux 为 FlyEnvHelperFix，Windows 为 WindowsElevationMethod | 空列，仍占一半 |

### 开关与维护的边界

- `Setup/AutoLanch/index.vue` 和 `Setup/AutoStartService/index.vue` 均为标题、上方弹出的说明、12×12 问号与开关。二者缺省关闭。开机启动提交系统操作，明确返回 true 后才更新偏好并保存，失败显示返回的消息。macOS 进入通用页时会读系统登录状态并更新内存值。`src/main/core/AppNodeFn.ts` 第 342 至 426 行中 Windows 经 `tools/setAutoStartWin` 操作 FlyEnvStartup，Linux 操作本人自动启动目录中的 desktop 文件，macOS 使用 Electron 登录项。只有 Windows 开机启动在这条链上使用帮助程序。
- 自动启动服务开关只更新配置并保存。实际启动由 `Aside/Index.vue` 第 832 至 867 行对首次符合条件的组控状态作决定。Windows 用非交互的 `groupDo(false)`，Unix 先查健康，未通过则两秒后再查。不能因为页面出现、滚动、侧栏折叠或换主题而额外弹出授权或发起修复。独立启动观察器可能在同一时段工作，验证时需分清请求来源。
- `Setup/FlyEnvHelper/index.vue` 第 1 至 26 行。macOS 直接显示修复标题和按钮，Linux 多一个 12×12 问号，说明置顶且最大宽 480px。按钮点击不向上冒泡，检查、手动安装或图形安装期间显示加载且禁用。正常点击的分支见 HLP01。修复标题和按钮分别使用 `setup.flyenvHelper` 与 `setup.flyenvHelperBtn`。
- `Setup/WindowsElevationMethod/index.vue` 第 1 至 147 行。标题和两项均有 200ms 延时的顶端说明，方法版本不匹配时两项均不选中。普通用户选 Helper 才有修复，选 UAC 显示带提示的停用按钮。管理员状态说明优先于未选择说明。忙碌时禁止切换，维护按钮显示加载。这里展示配置和操作，不推断安装状态。首次权限选择框另由业务发起，不随通用页挂载出现。

### 底色、主题与尺寸

`main.ts` 第 4 至 11、37 至 41 行加载样式、语言及 ThemeInit。`util/Theme.ts` 明确选择时采用设置值，未设或 system 时取系统明暗并监听变化，更新 html 的 dark 或 light 类。`util/UI.ts` 将界面字体配置写到 CSS 变量，字体变化可能影响标题、问号与按钮排列。

| 表面 | 亮色 | 暗色 |
| --- | --- | --- |
| 主窗口与右侧空白 | `#f4f8fd` | `#1d2033` |
| 左侧栏 | `#f7faff` | `#282b3d` |
| 普通设置标题 | `#193252` | 白色 70% 不透明度 |
| 各项 `.main` 的独立背景 | `rgba(70,108,153,0.1)` | `#32364a` |
| 顶部页签底色 | `#f8fbff` | `#32364a` |

依据 `style/theme/light-tokens.scss` 第 1 至 32 行、`style/light.scss` 第 3 至 13、184 至 186、229 至 244 行和 `style/dark.scss` 第 1 至 20、387 至 389、418 至 430 行。暗色右侧透出容器背景，亮色右侧显式使用画布色。每个面板有 5px 背景模糊。整页通用设置没有再包一层带描边的卡片，项与项之间直接露出画布。只核对单个半透明色值会遗漏父层影响。

- `src/main/configs/page.ts` 和 `src/main/ui/PageOptions.ts` 规定正常窗口 1200×800，最小 800×600。工作区宽小于 1280 或高小于 800 时各轴分别乘 0.875。以实际内容区逻辑宽高验收，不能按屏幕物理分辨率决定折叠。
- `Aside/Index.vue` 第 891 至 916、954 至 963 行，`style/index.scss` 第 125 至 130、181 至 182、226 至 231、244 至 250、315 至 320、3043 至 3107 行。侧栏展开 280，折叠 45，变宽动画 300ms。宽小于 960 强制折叠并禁止展开，变宽只恢复操作资格，可保留折叠。页签所在行有 `max-[960px]:pl-5`，按锁定的 Tailwind 3.4.19 任意值媒体查询，宽度等于 960 时也有 20px 左距。正文不使用这个左距。
- 右区上 8、左右 14。页签上 12，高约 38。`.main-block` 占满剩余高度，裁切溢出，上下 20、右 8。正文可视区域约从 y=78 开始到距底 20 结束。`.setup-common` 高 100%、overflow auto。以单行页签为前提，记逻辑窗口宽为 W，当前侧栏宽为 S，正文 x=S+14、右距 22、宽 W−S−36，每列宽 (W−S−66)/2。窄窗始终两列，间距 30，顶端对齐，各列 flex 1 1 0、最小宽 0。切页、缩放、滚动后分别量实际视口及末行，不能把短夹具中末行的固定 y 套入完整页面。
- `style/index.scss` 第 1993 至 2016、2063 至 2071 行。标题上下内距 22、左右 10，字号 15、字重 600、继承行高 1.75，单行约 70.25。标题可随文本换行。面板圆角 8。`.main.reset-pass` 按行排列、靠左且垂直居中，上下 30、左右 20，加 32 高的开关宿主或按钮，单行面板高 92。Windows 使用 `.main.windows-elevation-settings` 纵向排列，内距 20，间距 14，工具栏 gap 12 允许换行，单选组可折行。按钮最小高 32，长翻译可断行，状态字号 12、行高 1.6。不能把其高度固定为 Unix 卡片高度。

## 历史和断言

- `9f51ddad` 引入 Windows 授权方式，`c3e32496` 抑制重复安装提示。`c3afd872` 变更页签和亮色变量，`4c251f6b` 可追到 960 侧栏判断。特别注意 `2a0aa125` 把 Common 拆为三个系统文件，将旧版 Unix 托盘在左、修复在右改为托盘和隐藏同排、修复独占末行左列。同次将 `.row-2` 从居中对齐改成顶部对齐，并为子列加入零最小宽度。应继承后者。
- 在 `885e2c2b` 删除脚本前的 `043533fa41973ca81e9bb3863a99314fb637bbe3`，`scripts/windows-elevation-method-test.ts` 第 40 至 44 行核半宽末行空右列。其对旧 Common.vue 文件名、早期文案和内部调用的断言已过时。固定版文案为“权限授权方式”及“Authorization Method”。`scripts/windows-privilege-renderer-test.ts` 第 124 至 165、190 至 203 行核重复点击、过期修订、停用失败仍保留 UAC、保存失败、修复、超时和两个模板编译。`scripts/windows-privilege-choice-test.ts` 第 217 至 222 行有 Windows 自启任务。`scripts/linux-helper-ui-test.ts` 第 128 至 158 行核重复打开和恢复。可用 `git -C ../FlyEnv show 043533fa4:scripts/windows-privilege-renderer-test.ts` 同法回查。此类断言不证明全窗几何或系统登录项结果。

## Rust 起点、正式路径与证据

Rust main 初始 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。本轮开始时 `/tmp/flyhelper.start` 共 111 行，未列 `App.tsx`、`src/app/AppShell.tsx`、`src/modules/Setup/Index.tsx` 或 `src/theme/{index.ts,tokens.json}`。首查工作区 `App.tsx`、`src/modules/Setup/Index.tsx`、`AutoStartService.tsx` 的 SHA-256 前 16 位为 `e5ce0c70677df353`、`09526dbd7878bfcf`、`2d7c0b9198d8cd5a`。后续变化按本次补审冻结的状态分别判断。

- 起点已有 `App.tsx` 的窗口和缩放、`src/app/AppShell.tsx` 的折叠规则、`layout/Aside.tsx` 的两档宽度、`layout/Main.tsx` 的左右 14/22 与上下 20 内距、`Router.tsx` 和 `src/modules/Setup/Module.ts` 的 base 默认值。`Setup/Index.tsx` 已提供六个页签和窄窗左距。起点 Appearance 使用 `src/components/UI/styles.ts` 的 panel，含 1px 描边、圆角与 bg-card。正文有标志、纵排语言和主题、托盘下拉框、主题色及 macOS 旧版导入操作。起点没有本次帮助程序末行或启动行。
- 首查正式路径在 `setup-base-scroll` 中把 `AutoStartService` 加到主题之后，三端右列均有自动启动服务。`StartupGroup/{Module,AutoStart}.ts` 解释其业务消费者。左列 Windows 接 `windowsPrivilege.login`，其余为空。`WindowsController.ts` 第 130 行起先尝试登录项操作，成功再提交偏好。设置末尾按平台放 `FlyEnvHelper/Index.tsx` 的 HelperSettings 或 `FlyEnvHelper/Windows.tsx` 的 WindowsSettings。这两个组件保留空右列，启动与维护间保留托盘、主题色及已有导入入口。
- 原版开机启动三端有 UI，Unix 走独立系统接口。首查工作区只接入 Windows 开机启动和三端自动启动服务对帮助程序的依赖。Unix 开机启动是邻项缺口。不能用空列当成原版行为，也不能为了截图加一个不工作的开关。代理、软件源、强启、AI、工具、更新、自动隐藏不由帮助程序设置消费。它们及托盘控件形式、已有色板和旧版导入入口的不同都会影响可见行与滚动距离。保留现有可用入口，不以补齐整个通用页为本次前提。
- `src/theme/index.ts` 根据系统或应用主题设置颜色，`tokens.json` 的背景、侧栏和 helper-panel 可表达原版层级。首查正文仍复用起点 panel，覆盖正式窗口的画布，使亮色正文变白、暗色变为侧栏色。受描边影响左边缘向内 1，双列总宽少 2。顶部距页签 12 加边 1，滚动区约从 y=71 开始。建议在 base 局部取消该描边、圆角及卡片底色，沿用画布并增加 8 的页签下方留白，不改公共 panel 或其他页签。18:12 只读复查见并行工作区已出现 `mt-2 … bg-background` 的局部实现，方向与此处相符。该修订尚未由本前审运行验收。

### 隔离图的适用范围

[macOS 既有记录](../evidence/macos/helper.md) 的 [原版](../evidence/macos/helper/original/) 与 [原生](../evidence/macos/helper/native/) 同名图，首查时间戳 17:53。`tests/parity/original-renderer/helper-renderer.mjs` 保留原版 Setup、ElConfigProvider 和样式，侧栏按宽度占位。`vite.proof.mjs` 第 60 至 67 行过滤多项相邻控件，AutoLanch 只放行 Windows。`tests/ui/HelperCapture.tsx` 第 76 至 94 行直接给出画布和上 78、左 294 或 59、右 22 的内距。两边均压缩非目标行，故截图上的空左列与两行直接相邻不能证明原版正式入口如此。

`tests/ui/verify-helper-dialogs.py` 读入原版几何，测启动行、开关、末行、部分按钮和提示。三种宽度均可核对控件相对位置、显示状态。对照 [Windows 原版 UAC 图](../evidence/macos/helper/original/windows-800-uac.png) 和 [原生图](../evidence/macos/helper/native/windows-800-uac.png)，两开关同排、第二行左半有方式和停用按钮，右半留空。隔离中没有真实应用侧栏、完整邻项、真实 Windows 桌面或系统登录操作。

### 正式窗口的可复验差异

[正式截图](../evidence/macos/helper/app/) 首查时间戳 17:55。`tests/ui/verify-helper.py` 第 22 至 51 行从真实 App.tsx 点击 nav-settings，再把 setup-base-scroll 向下滚动 3000，验证修复成功且未开终端。该测试还检查系统对象标识和本轮数据根。点击结果与滚动后可用性有证据，但当时仅打印末行布局，未断言父层颜色与视口。以下对照取自本次调整前的 2 倍图，单位为逻辑点。

| 窗口与侧栏 | 两端隔离面板 x、宽 | 正式面板 x、宽 | 正式面板上下边 | 首查正式图 SHA-256 前 16 位 |
| --- | --- | --- | --- | --- |
| [800×640 中文暗色](../evidence/macos/helper/app/settings-800.png)，折叠 | 59，344.5 | 60，343.5 | 527 至 619 | `c2c35aa544a4b478` |
| [1200×800 英文亮色](../evidence/macos/helper/app/settings-1200.png)，展开 | 294，427 | 295，426 | 687 至 779 | `8a77d21a0bb6eefe` |
| [1519×934 英文亮色](../evidence/macos/helper/app/settings-1519.png)，展开 | 294，586.5 | 295，585.5 | 791 至 883 | `e7a10189492716d9` |

按半开区间记录。原图和原生隔离图在 y=325 取横截面，正式图依次取 y=544、704、808，避开文字和圆角。以 x=S+14+273 的竖线找末行纯色区域。隔离末行面板原版约从 y=310.5 开始，原生约从 310 开始，两边高 92。完整内容高度不同，应比较对齐规则和触底关系。较大的 1519 窗口中首查正文尚未填满，不能强制末行贴底。

同一 NSH 端在 (W−100,106) 的空白处，亮色隔离图与正式图分别取到 `#f2f7fd`、`#ffffff`。在上述横截面的面板内部取到 `#e0e8f2`、`#ebeff4`。暗色隔离图和正式图的空白分别取到 `#1b1d2d`、`#242635`。使用 ImageMagick 只读图像像素，不还原为 CSS 常量。宿主和截图色彩转换会影响绝对 RGB，关键是同宿主画布与滚动区空白应一致。首查 800 正式图还可见侧栏“设置”提示部分遮住修复按钮左缘，应在移开鼠标、浮层消失后另拍无遮挡基准。若同名图已更新，按上表摘要区分先后版本。

## 待后审的双向核验

1. HLP01.forward 与 HLP05.forward 先测正式入口的顶部与页尾，再做相同业务状态的隔离对照。按 [UI 基准](../UI-BASELINE.md#后置核验记录要求) 固定构建、语言、主题、字体、缩放、侧栏和滚动位置。检查滚动前后页签不动、邻行不空出虚假高度、末行面板和修复或维护按钮完整可见。量 `setup-base-scroll`、`auto-start-row`、`helper-settings` 或 `helper-windows-settings` 的真实布局并抽样空白与父层。三档沿用现有截图，另测 959、960、961 和宽窗手工折叠。960 可展开时每列仅 307、Windows 工具栏内宽约 267，反而比 800 折叠更窄。特别核英文停用、管理员或未选方式提示、长标题换行与滚动末端。
2. HLP01.reverse 覆盖禁用、重复点击、检查健康及安装中回到页面。打开、滚动、悬停、切主题和换页无额外提权。macOS 无 Linux 范围提示，Linux 说明可读且不被视口裁掉。自动启动消费者原有健康轮询与用户手动点击分别计数。
3. HLP05.reverse 覆盖未选、已选、管理员、忙碌、取消与保存失败。切换授权方式和登录开关各自只响应本次提交，检查右列开关不会替用户操作左列登录项。首次业务确认与设置维护分别核验，拒绝后原有状态保留，Windows 回退至 UAC 后停用失败不能撤回已保存的方式。
4. 复拍参考 [既有命令](../evidence/macos/helper.md) 的 `tests/parity/verify-original-renderer.py --views helper`、`tests/ui/verify-helper-dialogs.py` 及 `tests/ui/verify-helper.py`。最后一项要求已有健康的服务，单独标明系统条件。跨平台模拟截图、macOS 正式应用、Linux 与 Windows 设备结果分列。未复验前，对调整后的正式界面保持开放。

本次前审仅补充上述呈现和范围判断。没有将邻项、平台模拟或旧图作为全设置页一比一完成的依据。
