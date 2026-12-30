# 帮助程序桌面入口与站点补包独立后审

**结论为 OPEN。** 2026-12-28 04:06–04:15 UTC 取证，审查人 `/root/consumers_post`。只对 205 的 Tomcat 重名顺序、210 的 Windows 站点二维码和 214–224 的 Linux 桌面及中断提示复核。Tomcat 旧反例已被修复。Debian GTK 现有真实窗口、PTY、安装与维护证据。Windows 下载仍缺原机结果，图形 Polkit 和本轮最新 Rust 平台测试不在已核结果内。以下各项均为工作区审查，不给未提交变更或库存目标登记 VERIFIED。

- 以 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 干净 master 为原版。Rust `main@a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，对照 `/tmp/flyhelper.start`、两仓 `git status --short --branch`、起点 diff 及未跟踪源码。起点已有原生 QR 组件、普通导出保护、受管端口和终端。普通站点二维码此前受 Mac 平台开关限制。设置页原有语言、主题等布局。`FlyEnvHelper/`、`helper_tomcat.rs`、`verify-helper-linux-desktop.py`、`WindowsSiteQr.test.tsx` 等新文件不能从已跟踪 diff 单独得出。
- 按 AGENTS 与 flyenv-migration 核 [首次前审](helper-pre.md)、[文件前审](helper-protected-io-pre.md)、[文件后审](helper-protected-io-post.md)、[站点前审](helper-windows-service-pre.md) 及 [199–202 补审](helper-windows-service-followup-post.md)。沿用前审的动作范围和既有保护。旧版路径 `C` 指 `src/render/components`，`F` 指 `src/fork/module`，`M` 指 `src/main/core`。新版 `H`、`T` 指 `crates/modules/{hosts,tomcat}/src`，`A`、`P` 指 `crates/{application,platform}/src`。日志短名均为 `/tmp/flyhelper-<短名>.log`。本次只读源码、日志与图证，不重新执行构建、GUI、安装、提权或网络请求。

## WTS-03 · 同类重名必须先于证书处理

**旧动作。** `C/Host/Tomcat/ListTable.vue` 快编查全表精确重名。同名只改大小写可通过前端。`F/Tomcat/index.ts:286` 交 `F/Host/index.ts:192–235`，先做 #700 的普通站点端口检查，新增或编辑 Tomcat 再 `validateTomcatSite`，最后 `updateAutoSSL`。`F/Tomcat/Site.ts:42,156–187` 对不同 ID 的 Tomcat 比较 trim 后小写主名，排在手工证书文件检查之前。不同端口、仅改备注、自动签发不能豁免同类重名。已有 Web 同名是另一道判断。

**真实去向。** `src/modules/Tomcat/{SiteRow,Sites}.tsx` 的快编仍可直送 edit。完整表单有 `SiteValidation.ts`。`A/composition/tomcat.rs:98–108` 把回调交给 `H/store/tomcat.rs::save_tomcat`。修订、动作、身份、许可、旧 port 合并及 #700 后，在同一登记锁内采集除当前行以外的 eligible Tomcat 主名。`T/site/controller.rs::Change::validate_edited_site` 调 `T/site/mod.rs::validate(Some(others))`，合法 ASCII 名称 trim 后忽略大小写。重复立即按旧错误文本拒绝，再无手工证书 stat、签发、缺对修复、部署或信任。删除不跑新增编辑预检。整组 prepare 仍有独立判重。legacyReview 隔离保持。旧版对坏 Context、域名、端口的多重错误先后与 Rust 入口反序列化及单站校验仍可能不同，此次只核重名与证书处理的相对顺序。

**反例与复验。** 两个普通 HTTP Tomcat 登记，无证书目录。经 `tomcat.ext.saveSite` 新增异 ID 或编辑第二行，把名称写为带首尾空格的 `REPAIR.test`，与首行 `repair.test` 冲突。自动和手工 SSL 各试一次，带 trustRepairs，自动分支另带 trustCertificate。`crates/application/tests/helper_tomcat.rs:131–174` 要求错误优先提示重名、证书目录未生成、站点 revision 和 server.xml 原字节不变。

- `tomcat204-red` 的 edit 确实因创建签名根失败。`tomcat205` 仓库应用测试 2 项通过，含上述四种输入及随后合法删除和签发路径。`hosts205` 是仓库 Hosts 23 项、Tomcat 7 项通过，含 #700 旧行冲突先于验证、签发、发布且不挡删除。`all214` 记录 helper-tomcat 等脚本退出码为 0。
- 这证明旧反例能够检测提前创建 CA，不能代替 Windows 实际双击、证书库和系统授权。该四例无缺对兄弟或已存在根，未直接计数私钥读取和信任请求。阻止后续修复的判断还依赖源码时序。

## IO06-A · Windows 普通站点与 Tomcat 二维码

|用户动作与原版依据|工作区实际行为、限制和处置|
|---|---|
|`C/Host/{ListTable.vue,Tomcat/ListTable.vue}` 链接显示完整 URL。SSL 开关及证书、私钥均有值才用 HTTPS。80、443 省本协议默认端口。普通站点优先运行中的 Nginx、Apache、Caddy、FrankenPHP，均未运行时按配置回退。Tomcat 仅用自己的端口|`src/app/Composition.ts` 为 Windows 注入 `createHostsModule` 与 `createTomcatSites`，`Hosts/Module.tsx` 在 php 和 tomcat 两个项目页分别进 `Page.tsx` 和 `Tomcat/Sites.tsx`。`SiteRows.tsx::siteActions` 对 Windows 仅给 load、save，不放开 Mac 的 revealSite。`H/{lib,module}.rs` 实际为 Windows 注册 `hosts.ext.siteQr`。Tomcat 由 `SiteRow.tsx::siteUrl` 与 `T/site/controller.rs` 独立接线。Tomcat 名称经 trim。普通页保留悬停与访问共享的 primary.enabled、legacyReview、低端口与绑定检查|
|`C/Host/Qrcode/Index.vue` 悬停 1000 ms，264 px 弹层，首展 240 px 预览，边距 1，15 px 下载图标。点击链接单独打开。点击下载按 URL 生成 300 px 图后打开另存，初始名为 URL 加 .png|`src/components/UI/UrlQr.tsx` 复用起点 HoverCard、Link 与独立下载按钮，宽度、延时、预览和图标尺寸对应。以 URL 为 key，已载入的图缓存，失败可重试。原生键盘下箭头、取消归焦、重复下载保护和读图失败提示属于既有组件行为。`H/links.rs::qr` 与 `T/site/qr.rs::render` 都按 240/300、边距 1 输出 PNG。库、色彩类型和 QR 掩模可能不同，不以头部尺寸证明扫码结果|
|预览和下载须指向用户看到的链接|普通站点按 id、revision、href、export 请求。`H/links.rs` 重读登记，验证非隔离行、主名和该协议的登记端口，拒绝无关地址、别名、错误默认端口写法和过期修订。只核可用登记端口，不重新认定哪个引擎正在运行。Tomcat 只按数值 ID 和修订重查，从登记重建业务 URL。传给 `TomcatPanel.saveSiteQr` 的 URL 只影响建议文件名。两者另存都在显示面板前重取导出图，面板打开后保持已生成字节，未新增保存后再向站点发请求的流程|
|`showSaveDialog` 原生选目标，取消或无目标不写，成功后 `shell.showItemInFolder`。`M/AppNodeFn.ts:544–566` 先普通写入，Windows 失败再进入 `tools.writeBufferBase64ByRoot`|`ext/flyenv-native/src/tomcat.rs` 的两个入口经过 `FlyEnv::request` 后共用 `save_registered_qr`。仅以最后一段建议名，Windows 对端口分隔符改下划线，如 `shop.test_8443.png`，QR 内仍保留冒号。NSH `pick_save_path` 决定最终目标，取消返回。`ext/.../lib.rs::export_qr` 校验数据头、解码、阻塞线程普通写入，明确成功才 `reveal_path`。定位失败不回滚、不重写。Windows 资源管理器定位下载文件与菜单中的 Mac 专属定位站点根是两个动作|

**保护冲突与例外。** 原版 `src/shared/WindowsHelperFallback.ts::validateWriteBufferArgs` 会核业务运行根、重定向和受限目标，能被动作受理不等于已获系统提权。旧转发失败还可能 resolve false 后调用定位。Rust 起点及当前 `A/lib.rs::export_media_snapshot` → `crates/core/src/files.rs::export_bytes` 拒应用数据根，保留普通文件、权限、临时文件同步和新建防覆盖要求。普通导出允许范围与原受控业务根没有通用交集，沿用文件前审的保护结论。**站点二维码没有接入任意路径的特权二进制写入。** 根内外拒绝都不重试提权，写失败不定位。图片压缩受管预览的授权仅属于选择该预览的那一次操作，不能借给站点二维码。此项仍有与老版的可见差异。

**边界与证据。**

- `siterows214`、`ui-siterows224` 各记录当时的 SiteRows 4 项通过。Windows 模式下 `SiteRowsProbe.tsx` 直接挂真实 SiteCells，固定 enabled=true、端口 8080、模拟图片和下载回调。按 `http://a.b.test:8080` 悬停，等待图片，移至下载按钮并点击，检查 load、save 都带 a 和修订 1，菜单没有 Mac 的站点定位。此后拆为 `tests/ui/WindowsSiteQr.test.tsx`，截至本次取证未核拆分后的运行结果。此用例不执行 Tomcat 页、原生选址、真实 PNG 写入或定位。
- 核 `H/links.rs::tests` 的尺寸和过期或无关请求、`crates/application/tests/{tomcat_sites.rs,wire/hosts.rs,wire/tomcat.rs}` 的图头、尺寸和过期输入，以及 `ext/.../tomcat.rs` 的建议名测试源。`hosts205` 筛选组没有运行此轮新增的 links 和原生建议名断言。`all214` 仅列架构脚本状态。没有 Windows 全链实跑或 QR 同态截图。
- 普通页 `Page.tsx:179–196` 在受管绑定尚未返回、端口无效、Apache 低端口受限时可禁主链接，`SiteRows.tsx:194–207` 因而不挂 QR。旧版两个表格在非编辑链接外直接包 QrcodePopper。该条件来自既有受管链接保护。真实 Windows 是否能进入这些引擎状态、旧行缺少主端口时运行端口是否等价，均未由 enabled=true 的夹具证明。普通站点 Linux 没有启用该动作，本节不据 Windows 推断 Linux 已迁。
- 下次从 Windows 正式站点页选同名异端口的普通站点，再到 Tomcat 项目页分别选默认和自定义 HTTPS 端口，扫预览及保存图。验证取消、覆盖确认、选择后重命名、切换登记、目录拒绝、只读文件、文件定位失败时原文件、导出内容、提示和写入次数。保持数据根与受控目标保护，不能以复制路径替代原生面板。

## HLP01–03 · Linux 桌面与终端中断

### 从正常窗口到系统动作

1. **HLP01 设置。** `C/Setup/Common/Linux.vue` 在自动隐藏和托盘样式后一行左列挂 `Setup/FlyEnvHelper/index.vue`，右列空，标题带 12 px 问号，顶部说明限宽 480 px。`setup.ts` 的 Linux 维护即使已健康也打开终端。新 `src/modules/Setup/Index.tsx` 基础页滚动区仅 Mac/Linux 放 `HelperSettings`，Windows 走另一项。`src/components/FlyEnvHelper/Index.tsx` 用双等宽列、30 间隔、标题和 30×20 内距面板，Linux 有说明。`Controller.ts::fix` 对 Linux 直接 manual，检查、安装、终端在途显示忙态。重复点击不启动第二个任务。原完整设置前序行并未整体复刻。GTK 图上方为现有语言、主题、自动启动服务、托盘和强调色，左侧空位、垂直位置及整页滚动距离与旧版不同。
2. **HLP03 业务入口。** 原 `src/render/store/helper.ts` 先判错误和弹框占用，用户确认后显示进行中通知，广播成功后独立补写 hosts。新 `src/app/Composition.ts::desktopStartup` 先跑 hosts 同步，`src/bridge/index.ts` 将交互请求明确的 helperUnavailable 交给 `App.tsx` 的应用级 `helper.need`。Windows 另有偏好条件。询问态只接受一次选择，取消不启动安装。批准走 `settings.helperRepair`，不会重新发起原业务命令。`Controller.ts` 合并在途 repair，最多等待 300 秒。关闭通知不取消任务。授权取消静默，状态超时仅给信息框，其余适用的 Unix 失败才转手工。终端安装成功走修复成功提示，不伪装图形授权成功。
3. **HLP03 图形路径。** 原 `M/AppHelper.ts` 先查健康，旧 `src/shared/Sudo.ts:280–322` 以标志区分已执行与取消。新 `P/helper/maintenance.rs` 的 repair 复用健康服务，否则 `P/helper/linux.rs` 先查固定 kdesudo，再查 pkexec。前者带说明、-d 和分隔符，后者关闭内置认证代理。只在 pkexec 无 SUDOPROMPT 标记且退出 126 才按取消处理。成功需已执行且退出 0，再验健康。保留固定程序、参数和桌面环境白名单，隔离命令的环境和 cwd 与原版不同。224 的批准客体明确断言两个程序都不在，因而只证实真实终端降级。本次不以此证明 Polkit 图形批准、拒绝、缺代理或 KDESudo。
4. **HLP02 手工窗口。** `C/FlyEnvHelper/{index.vue,setup.ts}` 按标题、Linux 范围、终端、右下确认的顺序，加载时无关闭按钮、禁 Esc、禁确认，遮罩不能关闭。`Index.tsx::Installation` 沿用 `host-edit.new-project.installing` 的最终外形，宽 max(600,75% 视口)，高 75%，顶距 15%。Linux 正文独立滚动、确认区固定。终端挂载触发 `owner.attach`。应用级会话持有 PTY、输出和关闭状态。不同视图不会再次发起 sudo，断开视图后仍可收取终态。重挂只回放最后 65536 个字符，原 XTerm 的长输出保留未证明完全等价。
5. **执行与验活。** 原 `M/IPCHandler.ts:916` 用已选 PTY 的 `execAndWait` 执行 sudo，保存退出码并 wait。新 `A/helper.rs` 只接受 cols、rows、resumeOnly，固定 settings/flyenv-helper 的所有者、`/usr/bin/sudo` 和安装参数。`P/helper/linux.rs` 找应用相邻的 helper/flyenv-helper，传用户、组、应用路径及当前根。安装脚本以固定参数执行，渲染端不提供命令，口令通过当前终端输入。`TerminalInstall` 与图形修复共用安装互斥，命令成功后才跑 verify 和 after_ready。Linux 健康要求 v52，只对不可达从 250 ms 倍增至 2 秒、边界 30 秒。`A/helper/data.rs` 的 Linux 就绪回调仅尽力创建应用根，旧服务目录树的差异沿用 [首次后审](helper-post.md)。
6. **终态与回收。** `src/components/Terminal/Session.ts` 等 finished 且有退出码再 drained，优先保留 postprocessError、会话错误，其次处理取消或非零码。已失去打开回执时只按固定所有者尝试 resumeOnly，关闭丢回执保留会话，下次可重试关闭。`Controller.ts` 失败先报错、再关闭和重置，保持对话框可关闭。成功保留终端内容，独立调用 sync 和成功消息。`onHelperInstalled` → `hosts.ext.syncAfterHelper` → `H/split_dns.rs` 和 `H/split_dns/linux.rs` 根据当前开关、IPv6 和登记根处理受管块。明确 helperUnavailable 转站点错误，避免重复弹安装。其他根未登记可返回 false 而不接管，前端不把 false 视作补写报错。补写失败不撤回安装成功。

### 中断提示的反例

`M/NodePTY.ts:164,251` 给实际 `Terminal exited with code N`，`C/FlyEnvHelper/setup.ts` 将 IPC 消息包为 Error，再与本地化失败前缀拼接。此处不能按是否 Ctrl+C 推断固定的 130，也不能用图形授权取消的静默分支。`helper-red222` 显示残留 `{code}` 占位符及通用取消文案。`Controller.ts::terminalFailure` 和 `lang.ts::terminalExit` 修正后，`helper-green223` 同一反例通过。`tests/ui/HelperProbe.tsx` 注入英文 canceled=true/130、中文非取消/7，`Helper.test.tsx` 断言本地化前缀、Error 和英文 PTY 原始文本，调用轨迹仅 open、close、idle。`ui-helper224` 共 14 项通过，另覆健康被拒、维护跳过预检、补写独立失败、选择合并、关闭丢回执、终端滚动及页脚。`suites224` 所列前端步骤退出 0，日志有字体和平台令牌警告。这些都是受控界面结果。

### 224 的真实结果与图证

`tests/parity/verify-helper-linux-desktop.py` 在独立 Debian 13 ARM64 来宾中装入 FlyEnv 可执行文件、NSH bundle 和测试 Helper 二进制。普通用户 UID 1000 通过 Xvfb、D-Bus、GTK X11、1200×800、英文亮色操作正式应用。测试预配置语言、外观、导航，依据应用 PID 和焦点输入，在 sudo 对应 PTY 已关闭回显时才提供来宾临时凭据。以真实 systemd、进程身份、socket、policy 和可读 key 核结果。这里是隔离桌面，未证明安装包签名、升级旧安装、Wayland、实体显示器或其他发行版。审查者逐张看过 [Linux 图证目录](../evidence/linux/helper/) 的以下 16 帧，并与 `desk224` 的两个场景及脚本比对。

|场景及截图名|看见的用户结果|独立检查到的系统证据|
|---|---|---|
|first、cancelled、settings、scope-tip|启动警告有取消、确认和关闭。取消回到原页面。侧栏进入设置，滚动到左下修复卡，悬停问号可见完整英文范围。后台版本页有离线错误，未消失|脚本在进入和取消后各查无 sudo、socket、policy 和安装文件。不能据截图声称版本网络请求成功|
|terminal、locked、[interrupted](../evidence/linux/helper/interrupted.png)、retry|点 Fix 后出现口令提示。按 Esc 并点忙态确认仍在等待。按 Ctrl+C 后实际显示 `Helper program installation failed.: Error: Terminal exited with code 1`，终端已清，关闭和确认可用。点确认返回设置|再次检测无安装、sudo 已退出。真实退出 1 与夹具 130、7 分别记录，截图已无占位符。没有直接记录所有 term 管道调用次数|
|installed、maintenance、repaired、finished|再点 Fix 输入后显示安装输出、绿色修复成功和可用关闭。点确认，再点 Fix，健康服务仍进入维护口令。成功后右上关闭，回到设置|`desk224` 记录主 PID 从 0 到 482，再从 482 到 610。第二次等待时旧 PID 未变。服务为 root、活跃且已启用，最后仍活跃，第一客体退出 0|
|request、fallback、approved、back|全新来宾的启动询问点 OK，进入同样的手工终端。成功后按确认回原业务页面，保留独立离线错误|第二客体缺少两种图形前端。主 PID 0 到 418，安装产物存在，退出 0。证明图形不可用时的降级，未完成真实图形认证|

**补写证据边界。** 224 在最后只断言 `app.hosts.txt` 存在。`sync_linux` 在启动同步检查登记之前即可写预览，所以不能单凭文件存在证明安装后再次发布。`crates/application/tests/helper/linux_web.rs` 另有开关关闭后调用 syncAfterHelper 并比较系统文件的断言。下次在隔离来宾的用户目录标记原预览，确认后另查重建、站点和受管块内容、同步失败时一次独立错误及不重装。

**同状态比对。** `tests/parity/original-renderer` 与 `tests/ui/HelperCapture.tsx` 在 Mac 上分别用原 Vue/Element 和原生控件模拟 Linux 条件。实际抽看 [原版夹具](../evidence/macos/helper/original/) 与 [新版夹具](../evidence/macos/helper/native/) 的 `linux-800-scope-tip`、`linux-1200-loading`、`linux-1519-finished` 配对图。依次是 800×640 中文暗色提示、1200×800 英文亮色忙态、1519×934 英文亮色完成。提示三行、说明换行、忙态右下按钮位置及结束关闭图标对应。1200 宽的 GTK 弹窗和 Mac 配对图均约 900×600、顶距 120。原夹具可见设置页签及纵向滚动条，新夹具未包含同一外框，原生终端有块状光标，标题和按钮字重、忙态色、遮罩、阴影及关闭图标位置仍有细差。`verify-helper-dialogs.py` 比选定控件坐标与尺寸，不覆盖全图、键盘、真实 GTK 中断时的旧 Vue 文案。不能把 16 帧 Linux 操作图当成 16 对原版同态图。

### 尚需跟踪

- 图形安装还需在隔离桌面分别验关闭、批准、拒绝、执行后返回 126 和超时失联。检查取消不转手工、明确失败按原规则处理、未知结果不重复启动。224 以后的图形试验和最新 Rust 平台测试留待单独复核。
- Windows 站点二维码的两个实际保存入口、拆分后独立用例、旧站点边界与资源管理器定位仍待验。Linux 原版同环境完整设置页、权限警告及成功失败通知缺同态实图。前述保护差异、平台结果和独立未迁业务不能并入本轮通过项。

## 追加后审 · 261 时点的独立证据

**仍为 OPEN。** 2026-12-28 04:57–05:03 UTC 复看，证据截至 `desk261` 的第六个来宾成功退出。上文 224 结论保留为当时状态。此次更新图形授权、安装后同步、低端口、终止选中进程和二维码的证据，不将后续修改、未跟踪源码或缺平台项目标为 VERIFIED。沿用页首两仓固定提交和 `/tmp/flyhelper.start`。只读工作区、原版、现成日志与 PNG，未执行来宾、构建、安装或系统操作。

为避免将不同批次拼成一次验收，记录审查时 SHA-256 前 16 位。`tests/parity/verify-helper-linux-desktop.py` 为 `dea573d71aad6a19`，共用的 `verify-helper-linux.py` 为 `9c58f40fd6e7a631`，`desk261` 为 `d7e70d3f010134bc`，`suite246` 为 `e101959ff550030d`。`ui-gtk248` 记 Linux 应用 dev 构建完成，有警告。日志没有把二进制哈希、源码和每张 PNG 串成可验证的构建记录。不能从本次结果反推任一后续版本。

### HLP01–03 · 六次桌面操作

`desktop` 放入 `/opt/FlyEnv/FlyEnv`、前端 bundle 和资产，将 `test-helper` 放在正式相邻位置。`run_guest` 每次生成独立临时 initrd，vfkit 仅列 RNG 与串口设备，240 秒超时。不挂宿主目录、持久盘或网络设备。来宾先查隔离标记、主机名和 PPID，systemd 启动，应用以 UID 1000 运行。Debian 13 arm64，Xvfb X11，1200×800，英文亮色，已略过引导。图形组补齐解包后所需的权限、polkitd 用户、sudo 组、PAM/logind 会话与真实认证代理。操作由 xdotool 作用于可见窗口，没有改写应用的安装返回值。未验发行包安装、完整桌面、多用户或 Wayland。

`desk261` 六次均有 `GUEST_DONE status=0` 和对应的 `Verified … in a fresh guest`。外层对每组核对帧名顺序、服务切换次数和前后 PID、无安装抽查次数、active 标记与预期映射。打印限末 30 行，首组开头部分只能结合验证逻辑和实图判断。逐组检查 [29 张图](../evidence/linux/helper/) 与控制台结果。

|来宾与帧数|用户动作、窗口与实测边界|
|---|---|
|settings，12|启动询问取消后从设置底部 Fix 进入 PTY。口令期 Esc 和右下确认均未解除等待。Ctrl+C 后错误和关闭可用，sudo 已退出，未发现安装产物。重试成功 `0 → 489`，再 Fix 时旧 PID 在等口令时仍在，成功变为 `623`。关闭后服务仍 active。|
|approval，4|启动询问确认，显式断言两个图形入口均不存在。降级手工终端，`0 → 424`，确认回到原页面。|
|policy-allow，3|批准后可见 MATE 认证框，输入后回到应用，`0 → 483`，图形安装成功通知，图上无手工终端。|
|policy-write-error，3|另一个来宾，启动提示出现后破坏登记 JSON，MATE 许可后 `0 → 483`。`policy-unsynced.png` 可同时看到安装成功与同步错误。系统 hosts 哈希未变，登记仍读回 `{`，预览未重建，采样时没有 sudo 或 pkexec，服务仍 active。|
|policy-cancel，3|MATE 对独立探针 Esc 返回 126。应用的真实认证窗按 Esc 后静默回原页面，未见手工降级、目标域名、重建预览或安装。|
|policy-denied，4|lxpolkit 对独立探针 Esc 返回 127。应用同样按 Esc 后出现手工终端，实际再输口令安装，`0 → 520`。没有使用错误密码。|

**取消语义。** 对照原 `src/shared/Sudo.ts:280–322`、`src/render/store/helper.ts` 与新 `P/helper/linux.rs`、`FlyEnvHelper/Controller.ts`。仅 pkexec 在执行标志前的 126 按取消，127 走失败回退。两个退出码来自应用启动前另跑 `pkexec --disable-internal-agent /usr/bin/true` 并 wait。正式动作查窗口归属、认证进程消失、后续提示与实际系统结果，未直接采集应用那次命令的退出码。`suite246` 的 `only_polkit_before_the_marker_can_report_a_dismissed_dialog` 补分类单测。执行后 126、存在 pkexec 但无代理、KDESudo、真实超时失联及迟到回执仍缺端到端结果。

### 安装后双文件检查和失败边界

**上轮反例的处置。** `verify-helper-linux-desktop.py:218–268` 的 `stage_hosts` 在出现询问或等待重试、维护时才改来宾数据。先确认系统文件不含目标，移走启动生成的 `app.hosts.txt`，再写入主名和独立别名的 Tomcat 登记。`verify` 要求新 MainPID 非零，进程属 root，服务 active、enabled，有 socket、policy 和可读 client key。随后最多约七秒等两个文件分别满足 `awk` 条件。`/etc/hosts` 与重建的 `app.hosts.txt` 中，第一列为 `127.0.0.1`、第二列为本次主名或 `alt.` 别名的记录分别恰好一条。

- 五次成功为 settings 的 `retry.invalid` 与 `maintenance.invalid`、approval 的 `approval.invalid`，以及两个独立来宾中图形成功和失败降级各一次 `policy.invalid`。这排除了沿用启动预览文件的假阳性，与上文 `onHelperInstalled → syncAfterHelper` 方向一致。登记由探针直接准备，未测站点表单。没有逐次统计回调次数，也没有要求第二次维护清除前一个域名、核对整个受管块、全部非受管行或 IPv6。
- 第六次实际安装成功后失败的是登记解析，尚未到系统文件写入。可证安装完成与后同步错误分开呈现。不能推为 ACL 拒写、发布中途失败或任意重试的恢复证据。取消侧 `absent` 查 sudo、pkexec、socket、policy 和 binary 的缺席，未穷举临时文件、服务单元及密钥，也无法排除观察间隔内的瞬态动作。
- `suite246` 另跑 `crates/application/tests/helper/linux_web.rs::linux_guest_hosts_startup_and_switches`。实际断言只读启动不发布、拒绝自选 path、显式同步主名与 IPv6 别名、localhost 过滤、关闭 IPv6、拒绝旧 revision、关闭写入后恢复基线，关闭时调用 `syncAfterHelper` 仍不写。重建应用保留关闭值，重新开启回到先前发布内容，shutdown 后恢复基线。此组是业务路由测试，不能移作 GTK 关闭清理或安装后写入失败的断言。

### 取证与进程回收边界

- `RamDisk.boot` 每台来宾生成一次性口令，哈希经 stdin 生成。来宾内 `/guest-ephemeral` 为 0444，Xvfb 禁 TCP 但关闭访问控制，仅适用于这个无网络和共享目录的一次性环境，不能推广到共享桌面。图形输入前核对代理可见窗口、焦点和所属 PID，截取空框后再核对。手工输入前查应用焦点、sudo 的 pts 和 `-echo`。使用管道把输入交给 xdotool，无明文参数，输入期间无主动截图。查 sudo 取全来宾首个符合条件的终端，未核对其父子关系或保证输入全程焦点不变。
- 实查 29 个 PNG 有 21 种不同文件内容，均 1200×800，仅 IHDR、IDAT、IEND 块。重复画面含启动询问、MATE 空框、取消后主页与终端成功。逐图未见明文口令或私钥，代理画面有测试用户名、命令摘要及路径。两份日志未发现完整独立的 40 位十六进制口令或长行裸帧。串口原始缓冲含压缩全屏图，脚本验 XWD 形状和长度后去元数据，不遮挡像素。过滤仅覆盖规范帧与整行长编码，且写图在最后一组断言之前，异常日志和失败残图仍需单独复看。这里没有对应 29 张同环境旧版 Vue 图。
- `kill -0` 只探活。实际结束应用、代理及 Xvfb 用来宾中启动所得 PID，退出陷阱关机，宿主超时针对本次 vfkit 子进程。只对探针 wait 取码，未逐一等待桌面子进程退出。成功前查 active 不能证明应用优雅退出，关机销毁也不能替代安装卸载或日用系统无残留断言。

### 低端口、端口工具与终止后的复查

**来源与分流。** 旧 `F/{Nginx,Numa,Apache,Caddy,Frankenphp,Tomcat}/index.ts` 明确传 Linux 低端口标志，`src/fork/util/ServiceStart.ts:582–628` 对已知低端口直接送 Helper，普通路径失败只查新增输出中的绑定权限错误。新 `P/helper/low_port.rs::start` 仍区分内核阈值、普通启动和权限失败后一次签名启动，保留受管进程、限定引擎与信号。`suite246` 是另一台无桌面的 Debian 来宾，主应用组 9 项通过，另有分组、过滤和单独选跑的 ignored 测试。下列结果来自应用入口及真实服务，和平台层 `/fixture/*` 包装器检查分列。

- `crates/application/tests/helper.rs` 实测 Nginx 81 到 18088，均返回预期页面，旧端口及停止后 TCP 不通。Numa 的 DNS 53 与 10553 见 UDP 绑定，15380 管理 API 返回 HTTP，停止后两者消失。两种服务 UID 均为 1000，低端口 CapEff 为 0400，普通为 0。未从 UDP 绑定推断域名应答。
- `helper/linux_web.rs` 经配置保存、启动、状态及停止，用 Apache 83、Caddy 84、FrankenPHP 85、Tomcat 86 查 HTTP 200 与站点内容、UID 1000、CapEff 0400、停止后 TCP 不通。没有这四项切换普通端口的同一套实证。八个端口均经 `tools.getPortPids` 签名查询，树中含预期服务 PID，未断言只返回该 PID。另见 Pure-FTPd 受管单元与账号循环、Tomcat save、sibling、launch 分别重置信任后的 SNI 通过。它们与 GTK 安装没有共用来宾。
- 原 `C/Tools/PortKill/Index.vue` 在确认前冻结选择和 sudo，`C/Tools/ProcessControl/Controller.ts` 仅严格成功后通知并刷新最新查询。新 `src/modules/Tools/PortKill/{Index.tsx,Controller.ts}` 同样冻结，`crates/modules/tools/src/port.rs::targets` 要求已确认、非空、当前快照和成员 PID 并去重。Linux Helper 负责只读查询，提权发送信号另走固定 sudo PTY。来宾 sudoers 许可安装用 bash，kill 条目仅许可 `-9 --` 后一个数字 PID，未做多 PID 授权试验。确认后仍用快照中的数字 PID，未按创建时间和端口重新核实执行时身份。保留此风险记录，不能把快照校验表述为消除 PID 复用。
- `helper.rs:174–230` 的端口 38023 由测试父进程监听，查到其 `/bin/sleep` 子进程。直接提交该子 PID，未确认被拒，确认后 resumeOnly 复用同一会话。断言无输入回显、退出 0、非取消、关闭后不能恢复、子进程死于信号 9。未在终止后重新查端口或验证第二个无关子进程存活。树表若只有一个子节点，勾齐子项还会选中父项，所以此请求也不能充当实际树表点击证据。`arch250` 的 `tests/architecture/port-kill.mjs` 独立覆盖刷新最新请求和刷新失败不抹去终止成功，使用替代查询。后续若验证 UI，可用有两个子进程的隔离监听者，仅勾一个，确认后查目标消失、父和另一子仍在、界面更新。

### IO06-A · 232 拆分后复验与结论

`windows228` 为四段 dev 检查完成，未执行 Windows 原生进程。`suites232` 各子项退出 0。`ui-sitewin232` 单列 `WindowsSiteQr.test.tsx` 1 项通过，`ui-siterows232` 另 3 项，`ui-helper232` 14 项。`SiteRowsProbe.tsx` 设置 Windows 平台和替代回调，检查 `http://a.b.test:8080`、站点 a、revision 1 与 Finder 入口未开放。此项补足 224 的拆分后复跑。

`qrrust232` 的 `H/links.rs` 5 项包含旧身份、无关目标拒绝，以及 macOS Swift Vision 对预览、导出双图读取完整 `http://shop.test:8082`。`qrname232` 的 `ext/flyenv-native/src/tomcat.rs` 单测覆盖带端口 Windows `shop.test_8443.png`、Mac 冒号和默认端口。`rs232` 七组有过滤，末组另有一项 ignored。`arch250` 的 helper-messages、helper-tomcat、startup-groups 等脚本通过，仅证明脚本覆盖的控制器和契约断言。

对照上文旧 `C/Host/Qrcode/Index.vue` 和 `M/AppNodeFn.ts`，仍缺普通站点与 Tomcat 两个真实 Windows 入口分别预览、选路径、取消或覆盖、受保护位置处理、保存后解码及文件定位的联测。Mac 解码、文件名单测和模拟平台点击不得合并宣称 Windows 下载闭合。旧数据、既有保护差异和同态 UI 待验仍按上文跟踪。
