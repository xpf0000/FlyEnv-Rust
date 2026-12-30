# 帮助程序迁移验证

macOS arm64，2026-12-28，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，新版以 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 及当时工作区为起点。以下为未提交工作区验证，没有把起点当成验证提交。见[范围与差异](../../modules/helper.md)、[前审](../../reviews/helper-pre.md)。

## HLP01 至 HLP03

从侧栏进入设置、滚动并点击最后一行的修复按钮。使用临时数据目录，已有健康 v51 保持原登记。只读复测命令为 `cargo test --locked --offline -p flyenv-application --test helper -- --include-ignored` 以及 `python3 -B tests/ui/verify-helper.py --screenshots-dir "$D/settings"`。两个测试通过。真实健康检查只获取版本和健康，非法自定义命令、数据目录和只恢复不存在会话的请求均未启动安装。

`nsh test tests/ui/Helper.test.tsx --target macos` 通过 16 项。隔离终端和授权，实际控制器、按钮、对话框、遮罩、通知、关闭及异步回调。健康与二进制丢失均只检查。重复点击、两个并发授权、取消、签名不符、超时、回退终端、验活失败、关闭丢回执和 Linux 手工模式符合分支。关闭失败保留原会话，第二次关闭不重复安装。独立补写错误不撤回成功通知。

## macOS 安装资源

按[独立前审](../../reviews/helper-macos-enrollment-pre.md)复核。原版 `node_modules/.bin/tsx scripts/macos-helper-installer-test.ts` 12 项通过。新版在 macOS arm64 用普通账户运行 `python3 -B tests/parity/verify-helper-macos-installer.py -v`，18 项通过。测试只在临时目录改写服务控制和发布指令。脚本及子进程用本机沙箱禁止网络、系统目录写入和管理员授权，另在普通账户构建并签署临时产物。

- 检查三个私有文件、ACL 和隔离标记、带空格和引号的路径、被锁定的无关资源、链接、协议、签名和中断。原应用关联改为实际宿主 ID。内层脚本保留原版，验证无旧服务、旧进程慢退出、查询或停止失败、策略和发布失败、注册失败保留退出码、已有目录和缺失目录。
- 分别用 `/bin/sh build-darwin.sh arm64 "$D/arm64"` 与 `/bin/sh build-darwin.sh amd64 "$D/amd64"` 在 helper-go 内构建。`xcrun vtool -show-build` 显示两个产物的 minos 均为 12.0，SDK 15.1。异构宿主、本机架构不匹配的帮助程序、标识错误的程序和被改动的程序被拒。归档副本清除 quarantine，权限 0755，源文件未变。真实 ad hoc 签名通过本地检查，在正式引导的宿主验签处被拒，没有进入发布。
- 用 NSH 调试宿主创建私有 ad hoc 应用副本，运行 `python3 -B scripts/test-archive-macos.py --app "$D/FlyEnv Native PoC.app" --worker target/debug/flyenv-plugin-worker`。解包后应用与嵌套代码验签、协议 51、文件权限、插件启动、许可证及无效输入时保留旧包均通过。未签发 Developer ID，也没有替换日用服务。
- 另在 [本地 Release 应用](helper-package.md)上通过正式归档脚本、解包验签与三次首窗启动。仅此构建使用 ThinLTO。归档采用 ad hoc 签名，没有向系统注册服务。

仍待专用签名环境覆盖两个处理器上的正式包、系统授权框的名称与图标、拒绝、首次安装、升级、真实 launchd、系统写入与重开。最低版本来自二进制头，未在 macOS 12 上启动。

## macOS 授权小程序

根据[提示身份与结果的前审](../../reviews/helper-macos-prompt-pre.md)核对固定版本及历史修复 02efa6f5。[提示实现和差异](../../modules/helper-macos-prompt.md)列出保留的保护。普通用户运行 `python3 -B tests/parity/verify-helper-macos-prompt.py -v`，7 项通过。测试在临时副本中先移除唯一的管理员操作，替换会写系统的引导命令，再使用系统编译器、签名工具和小程序进程。未调用真实提权。

- 原名称、后台模式、原图标 SHA-256 相符。实际运行后按字节核对引导参数、安装脚本和作业定义，含空格、中文、单引号、换行和命令替换字符的路径原样传递。改图标、脚本或指定错误的签名条件会被拒。独立用正式要求校验本地临时签名的生产配置小程序，系统返回 3，未执行小程序。
- 系统取消码 −128 不进入安装，也不返回成功。真实子进程以 19 退出时保留签名、版本和权限诊断，脚本文本里的标记不参与分类。独立后审指出的五种无效调用曾与取消同形，先确认反例失败，修正后均给出错误，未调用引导命令。
- Rust 原来会按种类排序，导致第二条签名错误盖掉第一条错误。现按原版先匹配第一个格式正确的标记，再核对七种错误码。试验覆盖多条诊断、未知码、大小写、无效标记及伪造取消，保留全部原文供界面按原版截取。归档测试在最终包中复核提示小程序、权限、图标和嵌套签名。

## HLP04 与 HLP06

`cargo test --offline --locked -p flyenv-hosts --lib` 通过 118 项，3 项忽略。私有数据和套接字验证预览、确认、冲突、回执、响应丢失和退出。未向真实系统发布。Go 的 TestHelperSiteEditorUsesEnrolledRootAndExactPreview 使用临时 hosts 文件，根、期限、设备、inode、原摘要、结果摘要和操作错误均拒绝。正确同步保留注释中的标记，旧确认不能重放。

`cargo test --locked --offline -p flyenv-platform --lib -- helper:: elevation:: command::` 通过 22 项。私有套接字走实际密钥读取、内核对端检查、签名和回包解析。版本、PID、UID、策略、密钥和请求编号反例被拒。缺少 policyUID 时健康检查失败，31 字节密钥在发包前被拒。探测阶段断线与无效回包分类不同。生产资源预检逐层覆盖缺失目标和指向目录的链接。在私有套接字上注入与内核不符的进程号，健康请求没有发包，也没有重试。业务断线、坏包、错误请求编号均未重放。只有派发前明确拒签允许换密钥重签一次。模拟时间验证 250、500、1000、2000 毫秒至 30 秒，就绪或非连接错误即停。

## HLP05

`nsh test tests/ui/WindowsHelper.test.tsx --target macos` 通过 20 项。使用 Windows 平台状态夹具，覆盖首次选择、取消、管理员、修复、切换到 UAC 后停用失败、过期修订、合并重复操作、长目标滚动和敏感键掩码。Windows 真机授权、计划任务和受控资源仍须验证。PowerShell 测试只使用模板、虚拟参数和替身，未发起真实授权。

## 同状态界面和操作

- [窗口消息](helper/messages/) 有 27 对截图及 3 张原生末行截图。每个窗口分别验证安装中、检查健康、缺少程序、安装和修复成功、终端中断、Hosts 补写失败、Windows 停用失败及多行诊断。对照端挂载原版 Element Plus 和真实消息函数。原生端逐句核原文，验证关闭按钮的有无，并核对外框、正文区域、图标及关闭按钮的 102 个矩形、408 个值。最大差 1.0078125 个逻辑像素。另验鼠标滚到末行及点击关闭。示例为 [原版错误](helper/messages/original-helper-message-1200-long.png)、[原生错误](helper/messages/native-helper-message-1200-long.png) 和 [末行](helper/messages/native-helper-message-1200-end.png)。原生夹具与正式应用共用设置页签和可滚动区域。两端均隔离了安装和无关设置项。
- 设置与授权共 66 对截图。[原版](helper/original/) 与 [原生](helper/native/) 同名，包括 [macOS 原确认](helper/original/macos-1200-confirm.png)、[原生确认](helper/native/macos-1200-confirm.png)、[Windows 原选择](helper/original/windows-1200-choice.png) 和 [原生选择](helper/native/windows-1200-choice.png)。[真实设置页](helper/app/) 在三个尺寸打开正式应用，验证点击健康修复不显示安装终端。原版使用真实 Vue 组件，原生对照隔离系统动作，在正式设置页签和滚动区中挂载目标行，并在同一窗口验证全窗弹层。按脚本实际比较分支统计，含启动项在内共 180 个控件、720 个位置和尺寸值。132 个框容差 1 个逻辑像素，48 个框容差 2 个逻辑像素。首次提权选择框新增原因、说明、两张卡片和底部提示的比较。三档底部提示最大偏差 0.578125 个逻辑像素。对照端按 Element Plus 加载遮罩合成底色。归一化显示器 ICC 到 sRGB 后，安装中浅色和深色分别为 #adcef7 和 #1d3e60，完成后为 #1573e6 和 #409eff，两端一致。原版和新版夹具均只保留目标行及其相邻启动项。正式应用的其他设置项仍有存量差异。
- [端口弹窗](helper/port/) 共 66 对原生和 Vue 截图。Mac、Linux、Windows 三种平台分支在三档宽度分别验证。249 个控件的 996 个坐标和尺寸值最大差 1.125。再次运行时加入在失焦发起新查询时不能批准旧选中的回归。另用真实 App.tsx 在临时根查询、取消、选择、终止、刷新和重启，只停止测试工具创建的回环监听子进程。
- [Windows 系统环境](helper/windows-env/) 15 对截图。空闲、新增、编辑、待保存和删除确认三档共 108 个控件的 432 个值通过。额外三张 overflow 记录超过单元格宽度的路径浮层。保护条目、首尾禁用、选择文件夹、非法输入、撤销、删除、交换顺序、复制及刷新均通过。无真实系统写入。
- 共用的三种窗口为 1200×800 英文浅色、800×640 中文深色、1519×934 英文浅色。NSH 与 Electron 的字体栅格、阴影和滚动条有差异。工具箱对照的原生侧保留已迁移工具，原版驱动只挂载目标，外围搜索栏、焦点与目录列表不作为目标控件像素等同的证据。部分浮层超出工具父容器的布局范围，实窗截图可见。没有将 macOS 上模拟的平台状态当成相应系统原生窗口验收。

复测先准备已安装依赖的同提交相邻 Vue 仓库。使用独立的输出路径，按顺序运行。

```sh
D="$(mktemp -d)"
python3 -B tests/parity/verify-original-renderer.py --views helper --screenshots-dir "$D/renderer"
python3 -B tests/ui/verify-helper-dialogs.py --screenshots-dir "$D/native" --renderer-log "$D/renderer/helper-renderer.log"
python3 -B tests/ui/verify-helper-windows-context.py --screenshots-dir "$D/widths" --renderer-log "$D/renderer/helper-renderer.log"
python3 -B tests/ui/verify-helper-messages.py --screenshots-dir "$D/messages" --renderer-log "$D/renderer/helper-renderer.log"
python3 -B tests/ui/verify-helper.py --screenshots-dir "$D/app"
python3 -B tests/parity/verify-original-renderer.py --views port-kill --screenshots-dir "$D/vue-port"
python3 -B tests/ui/verify-port-dialogs.py --screenshots-dir "$D/port" --renderer-log "$D/vue-port/port-kill-renderer.log"
python3 -B tests/ui/verify-port-kill.py --screenshots-dir "$D/port-app"
python3 -B tests/parity/verify-original-renderer.py --views windows-env --screenshots-dir "$D/vue-env"
python3 -B tests/ui/verify-windows-env.py --screenshots-dir "$D/env" --renderer-log "$D/vue-env/windows-env-renderer.log"
nsh test tests/ui/InstalledAlias.test.tsx --target macos
node --experimental-transform-types tests/architecture/command-environment.mjs
node --experimental-transform-types tests/architecture/windows-env.mjs
```

别名组件 8 项通过。模拟 HKLM 读取失败时保留本地别名、上一版环境，立即允许再读。与 [Windows 待验清单](../windows/helper.md) 和 [Linux 来宾实测](../linux/helper.md) 分开记录。

### 手动安装的终端内容区

本轮将原版空终端替身换回 c39c72df 的 XTerm 及 FitAddon，保留安装 IPC、键盘写入和剪贴板的隔离。新版走真实 NSH Terminal 和隔离的异步通道。两端使用同一段提示及脚本结果，分别抓取安装中和结束后两帧。原版控制台记录输入转发、选中后复制、退出后不再写入，以及主题、光标、单元格和实际行列数。新版在第一次 resize 回传时读 PTY 尺寸。

| 窗口 | macOS 原版与新版 | Linux 分支原版与新版 |
| --- | --- | --- |
| 800 × 640 深色 | 63 × 18 | 61 × 18 |
| 1200 × 800 浅色 | 98 × 24 | 97 × 24 |
| 1519 × 934 浅色 | 127 × 30 | 125 × 30 |

首轮 macOS 小窗使用系统等宽默认字体时只有 61 列，底部对齐使提示首行低约 8 个逻辑像素。指定原版字体顺序和整行高度后，六组网格相同。旧空白截图在第一行就未通过文字颜色检查。新版和原版 12 对内容区共 21 行，包括窄窗自动换行，文字边缘最大差 2.5 个逻辑像素。按原版主题将屏幕色彩配置转换至 sRGB 并比较文字和空白区域，验证了两组前景、背景色。字体栅格、滚动条和闪烁相位仍有差异。图中没有向真实终端输入密码。Linux 的实际 sudo 检查另见[独立系统](../linux/helper.md#桌面授权与安装后补写)。

`nsh test tests/ui/Helper.test.tsx --target macos` 的 16 项包括运行中和成功后卸载对话框。`node --experimental-transform-types --test tests/architecture/helper-messages.mjs` 的 35 项覆盖调换视图、丢失关闭确认、隐藏结束、输入拒绝、输出流与验活失败、进度回放、忙碌保护和授权超时。独立的字重实验中，Menlo 的默认、常规和轻字重在原生终端的笔画粗细相同，和原版仍有栅格差异。

[终端专项后审](../../reviews/helper-terminal-presentation-post.md)补验了 ANSI 复位。在两段共享回放间先设置红色，再分别发送 0m 和 39m，屏幕应保持原有默认字色。旧实现预置一次 ANSI 色，深色结果行实测会变为 #e3e4e9。改为控件默认文字色后，0m 和 39m 均恢复原版颜色，测试按行内文字的主色验证。另测公共终端的会话隔离、MkCert 取消及回执丢失、PHP 项目安装、MacPorts 扩展终端，共 7 项通过。

原版另存[三张首行选区](helper/selection/)。Electron 的 `sendInputEvent` 在 Linux 分支首行向右拖动 60 像素，三档均得到 `[sudo] `，末尾保留空格。选取前后，终端上缘在 800、1200、1519 三档依次稳定在 232.5、256.5、255.59375，外层滚动量均为零。复制用内存回执核对，写入次数没有增加。[真实 GTK 结果](../linux/helper.md#桌面授权与安装后补写)另列。

新版另存[两种平台分支的 12 张选区](helper/selection/)。AppKit 驱动从提示文字正中起拖，安装中向右 60，结束后向左 60。三档窗口的终端框和提示文字均未移动。Linux 分支向右选中提示行内第 118 至 177 像素，反向为第 51 至 118 像素。macOS 提示较短，选区分别止于右端和左端。测试只检查位置与高亮，不读取或写入宿主剪贴板。Linux 首行从左端起拖的精确文本由独立系统复验。

NSH 0.8.1 的两种桌面实现用 30% 的色彩不透明度绘制选区。直接传目标色时，实测浅色为 `#e3f1ff`，深色为 `#3a3d4a`。按终端底色反算色值后，浅色实测 `#bbd1ff`，原版 `#a0cfff`。深色实测 `#67696a`，原版 `#606266`。浅色红色通道受原生控件混色下限影响。明暗输出均按显示配置转为 sRGB。

在三档窗口的两套原版终端中，分别选中完整结果和从提示开头到结果末尾的内容。12 次均保留真实换行、Linux 提示的末尾空格，未把显示折行写入选文。对 Linux 成功结果末尾的 `pair.` 与其中的 `pa` 各再用 Ctrl+C 和 Ctrl+Shift+C，十二次内容和递增的复制计数都吻合。1200 宽度的原图取样完成后，另把 XTerm 调至 GTK 的 96 列，验证下一行 `isWrapped` 和只选 `pa` 时的复制结果。无窗口命令 `nsh test tests/ui/HelperSelection.test.tsx` 用独立剪贴板验证两个平台分支，macOS 另测 Cmd+C。真实 GTK 的短选区另见 [Linux 对照](../linux/helper.md#桌面授权与安装后补写)。

原版两个分支三档均先选中提示的四个字符。安装结果到达后，六次选区及复制结果均保留。另用 `python3 -B tests/ui/verify-helper-appkit-copy.py` 在 AppKit 800×640 测了 15 次实际写入。每次先在独立粘贴板写入哨兵。两种提示的反向拖选在完成前后各复制一次，macOS 为 `Passw`，Linux 为 ` passwor`。结果跨软折行、提示与结果间的硬换行两种选区，均逐字核对 Ctrl+C 和 Ctrl+Shift+C，macOS 另验 Cmd+C。Linux 密码提示尾空格保留。另验 63 列窗口从结果行中部只选到下一行首格。原版为 `rify the new version and policy `，末尾有一个空格。修正前多出一个换行，修正后内容和尾空格均正确。

这项检查使用临时 NSH 0.8.1 测试宿主和专用的命名 NSPasteboard。脚本在临时依赖副本把 13 处通用粘贴板访问指向同一个随机名称，校验宿主标记后才发送按键。主工程、已安装 NSH 和系统通用粘贴板保持原状。需要本机已缓存的 crates.io 源码、macOS SDK 和 Xcode 命令行工具。临时宿主加载正式安装组件，替身只提供安装和 PTY 输出。测试驱动向后台窗口发送按键，没有操作其他应用的焦点或验证真实口令。

按上节命令生成两组窗口后，使用 ImageMagick 复测内容区。网格和外框由 `verify-helper-dialogs.py` 先检查。

```sh
python3 -B tests/parity/verify-helper-terminal.py --original "$D/renderer" --native "$D/native"
python3 -B tests/ui/verify-helper-selection.py --renderer-log "$D/renderer/helper-renderer.log" --screenshots-dir "$D/selection"
```

## 设置页和折叠侧栏

2026-12-28 对照 [HLP01、HLP05 的独立前审](../../reviews/helper-settings-context-pre.md)及[后审](../../reviews/helper-settings-context-post.md)。原版 `c39c72df` 的 `Setup/Index.vue` 与 `Common.vue` 以同一组数据和语言挂载。新版起点 `a8715b64` 加工作区。旧隔离截图从指定纵坐标开始，未发现正式页面额外的白卡片、1 像素边框与上边距偏差。现在两套 NSH 窗口直接使用 `src/modules/Setup/Layout.tsx` 的页签与基本设置滚动区。原版日志另取 `[role=tablist]` 和 `.main-block > .el-scrollbar` 的实际边界。

- [正式应用](helper/app/) 的三档窗口都从侧栏进入设置。检查顶部、滚到修复按钮、点击已健康的 v51、切到 UI 页签再返回。没有出现安装终端，自动启动服务开关仍关闭。每次复核 Helper 程序、策略、客户端密钥和系统 Hosts 的文件标识及修改时间，并确认临时数据根没有生成站点网络设置。只读条件为本机已登记且身份检查成功。
- 在同一个 1200 像素宽窗口依次缩到 [961](helper/app/sidebar-961-280.png)、[960](helper/app/sidebar-960-280.png)、[959](helper/app/sidebar-959-45.png)，[拉宽后仍折叠](helper/app/sidebar-1200-45.png)，[手动展开](helper/app/sidebar-1200-280.png)。960 像素保留 280 像素侧栏，页签左缘为 314。959 像素时侧栏 45，页签左缘为 79。800、1200、1519 三档的滚动区均从 y=78 开始，宽度分别为 719、884、1203，底边距 20。修复按钮相对于滚动区向右 20。
- 颜色按截图内嵌 ICC 转到 sRGB。正式页、独立页、原版三者的背景均为浅色 `#f4f8fd` 或深色 `#1d2033`。原版设定的半透明浅色面板在原版合成为 `#e2eaf3`，两种原生窗口为 `#e4ebf4`。深色面板都为 `#32364a`。保留透明度，记录浅色合成和字体栅格差异。
- [Windows 授权状态](helper/windows-context/) 共 21 对。普通用户在 959、960、961 像素和主动折叠后的 1200 像素，管理员在 800、960、1200 像素，依次检查未选、Helper、UAC。管理员选择 Helper 时不显示修复按钮，切到 UAC 时保留停用。960 像素时停用按钮换到下一行，见[原版](helper/windows-context/original-helper-context-960-elevated-uac.png)与[原生](helper/windows-context/native-helper-context-960-elevated-uac.png)。
- 共核对 171 个控件、684 个位置与尺寸值，最大差 0.8671875。说明段落原本按最长一行收窄，出现 6 到 22 像素差异。改用可收缩的同行文本后核对矩形，再用 ImageMagick 比对每行的左右文字边界。中文暗色曾多容纳一个汉字，第二行右边缘相差 16 像素。调整中文间距后 28 行最大差 1 像素。此组为 macOS 上的 Windows 状态夹具，没有修改系统权限。

## 手工编辑系统 Hosts

原版固定提交的 Hosts.vue、UnixHosts.ts 和 Monaco 走真实渲染，使用隔离的文件内容和 IPC 回执。新版运行同一产品抽屉及确认流程，替换写入端。原版[就绪](helper/manual-hosts/original-manual-hosts-1200-ready.png)、[读取失败](helper/manual-hosts/original-manual-hosts-800-read.png)、[写入失败](helper/manual-hosts/original-manual-hosts-1519-write.png)、[写后读取失败](helper/manual-hosts/original-manual-hosts-1200-reload.png)分别对应新版[就绪](helper/manual-hosts/native-manual-hosts-1200-ready.png)、[读取失败](helper/manual-hosts/native-manual-hosts-800-read.png)、[写入失败](helper/manual-hosts/native-manual-hosts-1519-write.png)、[写后读取失败](helper/manual-hosts/native-manual-hosts-1200-reload.png)。[12 对完整截图](helper/manual-hosts/)覆盖前述三档尺寸。

两边的读、定位、替换和重读顺序以及成功、失败的通知文本逐项相同。标题、编辑区、工具栏与两个图标按钮共 60 个框、240 个值，最大绝对差 0.25 逻辑像素。原版同时加载 AppUI 和 EditorConfigMake，直接断言有正文的六幅图中 Monaco 实际文字为 Menlo。默认字族还受 CSS 子元素规则影响，详见 [F2](original/settings-ui.md)。比对范围及额外的预览控件见[适配差异](../../modules/helper-manual-hosts.md#尚有差异)。

```sh
D="$(mktemp -d)"
python3 -B tests/parity/verify-original-renderer.py --views manual-hosts --screenshots-dir "$D/original"
python3 -B tests/ui/verify-helper-manual-hosts.py --screenshots-dir "$D/native" --renderer-log "$D/original/manual-hosts-renderer.log"
nsh test tests/ui/SystemHosts.test.tsx
nsh test tests/ui/SystemHosts.test.tsx --target macos
nsh test tests/ui/LinuxSystemHosts.test.tsx
nsh test tests/ui/WindowsSystemHosts.test.tsx
python3 -B tests/ui/verify-system-hosts.py
cargo test --locked --offline -p flyenv-application --test system_hosts_preview -- --include-ignored
```

macOS 已安装的 v51 服务未改登记。新数据根从正式站点页只读打开、切换站点条目和预览，改坏再恢复自己的清单并重开。系统文件的设备、inode、修改时间和摘要保持一致。真实应用读路径的两项 Rust 测试通过。另在测试窗口复现用户保存时继续输入、撤回到原文、外部写入及重读失败，核实保留草稿、禁写和旧摘要。Windows 的模拟窗口单独以无界面模式运行，macOS 宿主不切换系统。

## 站点、Tomcat 与语言模块复测

- [Tomcat 抽屉](helper/tomcat/) 对照同一站点、关闭 SSL、自动 SSL、手工 SSL。英文浅色、中文深色共 6 对，36 个控件的 144 个位置和尺寸值，最大绝对差 0.5625 点。使用原版站点渲染器的 Tomcat 类型和原生外壳。命令为 `python3 -B tests/ui/verify-helper-tomcat.py --renderer-log "$R/apache-hosts-renderer.log" --screenshots-dir "$D/tomcat"`。另见[系统信任帮助](helper/ssl/)。
- Java 21、Tomcat 10.1.63、独立配置根。执行 `cargo test --locked --offline -p flyenv-application --test tomcat_sites -- --include-ignored` 时提供 JAVA_HOME、FLYENV_TEST_TOMCAT 和临时 FLYENV_POC_HOME。两项通过，包含删除受管密钥再启动、真实 TLS 请求和手工证书保护。运行 `python3 -B tests/ui/verify-tomcat-sites.py --distribution "$FLYENV_TEST_TOMCAT" --screenshots-dir "$D/tomcat-native" --drawer` 回到实窗检查。未导入系统钥匙串。
- `python3 -B tests/ui/verify-php-fpm.py --fpm "$FPM83" "$FPM84" --screenshots-dir "$D/php"` 使用两个独立的 8.3.32 和 8.4.23 可执行文件。通过 FastCGI 实测同机同时启动、按版本改 ini 与重启、选中项和另一版本不变、扩展和禁用函数回到对应编辑器、访问三种日志、退出回收。长文件名的成功提示遮挡关闭按钮时，测试等待成功提示消失，不关闭错误提示。
- `nsh test tests/ui/WindowsHelper.test.tsx` 在无窗口环境通过 20 项，额外覆盖登录、系统 PATH、CA、Shell 及受限文件请求。另运行 `nsh test tests/ui/WindowsCommand.test.tsx`，使用 Windows 平台分支和受控业务端，7 项覆盖别名、Node、Flutter 和 PHP。文件观察测试比较正常读取、取消、文件变化和手工刷新。未调用真实 Windows 权限服务。

## 站点修复和同名端口

- 以一次性目录、JDK 21 和独立 Tomcat 10.1.63 发行版复测。将 JAVA_HOME 指向 JDK，将 FLYENV_TEST_TOMCAT 指向测试安装根，FLYENV_POC_HOME 指向另一个空目录。依次运行 `cargo test --locked --offline -p flyenv-application --test helper_tomcat -- --include-ignored --nocapture` 和相同命令的 `--test tomcat_sites`，各 2 项通过。覆盖协议拒绝、两套独立安装、选中版本与运行版本不同、实际 HTTP、补签、过期领取、旧叶释放、共享 HTTP 与 SNI、手工证书未改和导出冲突。自定义根不会改动宿主信任。
- 在仓库根执行 `node tests/parity/verify-helper-tomcat-ports.mjs ../FlyEnv`，从固定提交取 Host/index.ts 的原始判断，在同一份 crates/modules/hosts/src/store/tomcat/ports.json 上做 90 次比较。Rust 在 `cargo test --locked --offline -p flyenv-hosts --lib -- certificates:: store::tomcat::` 复用样本，并核对保存、编辑、删除和签发边界，23 项通过。另执行 `node --experimental-transform-types tests/architecture/helper-tomcat.mjs`，表单、前台意图、站点修订和文件授权 4 组通过。
- `cargo test --locked --offline -p flyenv-php --lib -- windows::` 通过 18 项，包括文件轮换、普通执行、确认后恢复和调用者切换。验证使用本地临时文件和受控授权对象。授权窗口、签名服务和 NTFS 仍看 [Windows 待验项](../windows/helper.md#已装-tomcat-和文件恢复)。`nsh check` 通过。
- 增加重复名称反例后，修正前在正式 saveSite 路径出现 `duplicate edit must not create a signing root`。随后在当前站点修订下将 Tomcat 的同名校验前移。再次执行 helper_tomcat，两项通过。新增和编辑各测自动与手工证书，同名不同大小写及两端空格在签发与手工证书检查前被拒，站点修订、server.xml 和不存在的证书目录保持原状。另跑 Hosts 23 项、Tomcat 7 项通过。
- 运行 `python3 -B tests/ui/verify-helper-tomcat-documents.py --distribution "$FLYENV_TEST_TOMCAT" --screenshots-dir "$D/xml"`。独立复制一套发行版到含空格和中文的目录，在真实 App 内从默认副本载入与原文不同的 server.xml 和 web.xml。先点保存再按快捷键，两个原文件的编号、时间、字节均不变。编辑后用快捷键写入，核实新文本保留载入内容。切换页签后再保存不写盘，另一配置和默认副本不变。未在此用例中申请管理员权限。

## 站点备份与导出菜单

使用 JDK 21、Tomcat 10.1.63 和单独数据目录。将 `FLYENV_TEST_TOMCAT` 指向解开的发行版，`D` 指向临时目录。

```sh
JAVA_HOME=$(/usr/libexec/java_home -v 21) python3 -B tests/ui/verify-legacy-site-import.py \
  --original ../FlyEnv --distribution "$FLYENV_TEST_TOMCAT" --screenshots-dir "$D/legacy"
```

- 原版写入器生成有数字和字符串 ID 的两条站点。实际 AppKit 打开框选择后可[预览](helper/site-backup/legacy-site-import-preview.png)，取消未建立注册表。再次进入并[确认](helper/site-backup/legacy-site-import-confirmed.png)，在 [800×640 重开](helper/site-backup/legacy-site-import-reopened-800.png)仍有两条记录。备份原件不变。
- 实际保存框写入 hosts-custom.json 和 restore.test.nginx.conf，旁件来自登记 ID 51。对照原登记和旁件的字节，取消打开或保存无新增结果，已保存的文件未变。
- 在 Tomcat 页连续观察导出按钮。[空表禁用](helper/site-backup/tomcat-export-empty.png)，[新增首项后启用](helper/site-backup/tomcat-export-first.png)，[删除最后一项后禁用](helper/site-backup/tomcat-export-removed.png)，[导入两条 Web 站点后启用](helper/site-backup/tomcat-export-imported.png)。未切页、未手动刷新就[保存第三条](helper/site-backup/tomcat-after-import.png)，对照注册表确认前两条均保留。
- 本次验证覆盖共用工具栏和站点提供方。Windows 的原生选择、数据保护及权限结果另见[Windows 记录](../windows/helper.md#站点备份与系统写入)。

## 双向检查对应的未提交工作区

断言仅覆盖列出的观察。来源和状态见 [Unix 与确认](../../migration/helper/lifecycle.json)、[Windows](../../migration/helper/windows.json)、[受控业务](../../migration/helper/consumers.json)。系统测试与前端替身按上文及各平台记录区分。当前无对应的验证提交，尚未签收。

- `HLP01.forward` macOS 健康检查返回成功，三个窗口宽度都可以从设置末行进入。
- `HLP01.reverse` 健康及二进制缺失都未开终端、未安装或补写。
- `HLP02.forward` 隔离会话一次启动、验活、补写和关闭。Linux 真实 sudo 安装及重装成功。
- `HLP02.reverse` 健康失败未补写，丢失打开回执只恢复会话，未重复执行。
- `HLP03.forward` 两个并发业务失败只确认一次，普通图形失败进入一台手工终端。
- `HLP03.reverse` 取消、超时或签名不符没有发起后续终端，也没有重放旧业务。
- `HLP04.forward` 安装成功触发一次同步，补写失败没有撤销安装成功。
- `HLP04.reverse` 单独健康检查没有写入，过期修订和回执丢失都未重放系统写入。
- `HLP05.forward` 控制器中首次选择、切换和停用均经过原用户与动作代次。
- `HLP05.reverse` 取消不保存，停用失败不回滚 UAC，回执未知不自动换方式。
- `HLP06.forward` 私有套接字验证签名和应答，Linux 来宾实际验证了低端口、端口查询、FTP、站点及系统信任。
- `HLP06.reverse` 拒绝不符的版本、用户、进程、策略和请求编号。未将已派发但结果未知的请求视为可重试。
