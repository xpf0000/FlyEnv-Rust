# FlyEnv 帮助程序独立后审 · Unix 安装与交互

审查人 `/root/post`。2026-12-28。用户要求“把原版的帮助程序相关功能, 迁移到新版, 功能/逻辑/UI需要一比一复刻, 不要遗漏.” **U1–U7 的已定位代码缺口已修复并复核，真实授权、系统写入、跨平台和完整外观仍未全部验收。** 以下复核 HLP01–03、HLP04 的 macOS 就绪回调、HLP05 的界面、启动设置和各端打包。业务调用者见[消费者后审](helper-consumers-post.md)，Windows 授权与服务端见[权限后审](helper-privilege-post.md)。保留首轮在改工作树的行号、失败和旧证据，当前处置见末尾复审。

## 固定基线与证据边界

- `../FlyEnv` 为干净的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。按[主前审](helper-pre.md)、[消费者前审](helper-consumers-pre.md)交叉读固定提交源码、`git log`、旧回归脚本及现行测试。下文原版源码路径相对其 `src/`，脚本相对仓库根。
- Rust 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。`/tmp/flyhelper.start` 的 109 修改和 2 个未跟踪路径，SHA-256 为 `db4b2c323675798b948d5882a7c14ae4aa5a5d73e365aef288d4963957c70c46`。核对两仓库 `git status --short --branch`、自起点 diff、未跟踪源码、契约、测试和证据。既有站点绑定与 v51、终端、公共消息组件、调试和发布校验是承接点。不能把整个脏工作区算作本轮实现。
- 只读查看提交与工作树、复查现成日志、实图与断言，未亲自运行应用、编译、提权或写系统。日志绝对路径用于分辨本轮本机试次，未入库的日志和图不能作为跨机器可复现证据。早期入库物见[截图目录](../evidence/macos/helper/)。测试覆盖与实机验收分计。

## HLP01 · 基础设置与手工修复

原版 `render/components/Setup/{Common/{macOS,Linux}.vue,FlyEnvHelper/{index.vue,setup.ts}}` 对应 `src/modules/Setup/Index.tsx` 和 `src/components/FlyEnvHelper/{Index.tsx,Controller.ts,lang.ts}`。保持标题、左列普通修复按钮、右列空白，Linux 增加问号。按平台排除 Windows。核对点击前无安装，检查、图形安装、终端忙态禁用，非 idle 的修复不重入。macOS 点修复成功仅提示，不触发补写或弹窗。其余错误入终端，缺二进制分支仅报错。原版 `shared/AppHelperCheck.ts:325–328` 在 Windows 才产生 `helper_binary_missing`，Unix 没有新增检查本地副本的前置条件。Linux 点击直接进入手工终端，即使服务已健康。

**U1 消息外观和时长。** 原版设置健康成功、缺二进制报错直接使用 ElMessage，安装的常规封装另见 `render/util/Element.ts`。前者默认 3000ms 且不带关闭按钮，后者可带关闭。首轮 `src/core/Notification.ts:21–26` 的 notify 用成功 4000ms、失败 12000ms，`src/components/UI/MessageLayer.tsx` 显示关闭按钮。早期实窗可见差异，此图已更新。应按每个入口匹配原消息选项并测试消失、手工关闭和常驻安装中互不误关，避免修改所有模块的默认值。

## HLP02 · 终端与系统安装

1. 原版 `render/components/FlyEnvHelper/{index.vue,setup.ts}` 和 `main/core/{AppHelper,NodePTY}.ts`，历史 `043533fa:scripts/helper-terminal-pty-test.ts`、`96a8f0bf`。挂载就执行，执行中禁止 Esc、遮罩、关闭和确认。结束后允许手工关闭，失败先报错并停止销毁，成功保留输出。发出命令、进度、停止请求或退出零均不足以证明就绪。
2. 新版 `crates/application/src/helper.rs` 限定 settings.helperTerminal、固定会话和已选择的安装程序，拒绝自定义命令或根目录。Unix 走 sudo 可执行文件和参数，工作目录为 /。Rust 持有安装互斥与中转资源。`crates/terminal/src/{lib,session}.rs` 的保留会话、退出观察和 after_success 先等真实子进程退出，再对未取消且成功者验活，完成前不发布最终退出码。输入 Ctrl+C 标记取消。回收与验活不依赖页面持续读取。前端应用级控制器分离视图和会话，重挂输出取最后 65536 个 JS 字符单元，保留会话。手工成功调用补写，失败分开报告。
3. **U2 开关终端的回执遗漏。** 首轮 `Controller.ts:129–194` 和 `src/components/Terminal/Session.ts` 只发 attach(false)。打开在 Rust 已经成功但回执中断时，UI 无 id，下一次新建可持续遇到 helperBusy，未用已有 resumeOnly 找回。关闭在 `crates/terminal/src/lib.rs:335–342` 已删除会话但响应丢失时，后续 close/read 都返回 terminal.session_missing。opened 保持 true，release 永远回到 done，遮罩无法退出。首轮 `tests/ui/HelperProbe.tsx` 的关闭重试模拟的是删除前异常。应分别注入副作用后丢回执，断言复用原会话、不重跑安装、确认目标已释放后才退出。仍有活动会话时不能简单吞掉任意错误。
4. 原版 `main/core/AppHelper.ts:164–235,412–457` 与 `static/sh/{macOS,Linux}/flyenv-helper-init.sh` 对应 `crates/platform/src/{elevation.rs,install-helper.sh,helper/{linux.rs,linux-install.sh,maintenance.rs}}`。macOS 保留起点的调试摘要、发布版标识和团队签名、plist 版本、私有中转、清隔离、目录与 ACL 保护。先确认旧 launchd 作业与 PID 均退出，再切换策略和发布。Linux 固定系统目标、确认旧 unit 状态和 MainPID，发布受管策略、程序与 unit，再 daemon-reload、enable、start。原版 `shared/Sudo.ts:104–177` 的授权小程序、名称与图标在新版由 osascript 加管理员权限路径替代，系统授权窗口外观、取消、升级失败与原有服务保全缺同机证明。
5. `crates/platform/src/helper{.rs,/maintenance.rs,/maintenance_tests.rs}` 对照 `shared/AppHelperCheck.ts` 与 `fork/Helper.ts`。维护与手工互斥，图形预检健康不重装。安装后仅不可达按 250、500、1000、2000ms 封顶退避，限 30s，签名、策略、身份和协议错误不当作启动延迟。套接字限时、对端身份、32 字节密钥、签名与响应键复查。macOS v51 核 health、UID、PID、版本与策略版本，Linux v52 只核签名 version，原版 v50。协议扩展与既有保护须保留，打包和运行必须配对。业务限时 macOS 125s、其他 30s，只有明确拒签时才允许重签一次，发送后无结果不得盲重放。私有套接字夹具无法证明真实 launchd 的就绪时序。

## HLP03 · 安装确认、取消和错误

- 原版 `main/core/AppHelper.ts:482–517`、`render/util/GlobalIPCOn.ts:88`、`render/store/helper.ts` 对照 `src/bridge/index.ts`、`App.tsx` 和 `Controller.ts`。按 helperUnavailable 触发一次确认，排除缺二进制。原业务保留失败，确认不重播业务。取消不安装。图形运行中单一任务、常驻消息可独立关闭，结束时按消息身份收回。300s 结果超时转信息框，用户取消静默，macOS 签名、协议、ACL 和既有文件替换保护转信息框，其他 Unix 失败转手工终端。诊断先处理已知端点再限 1024。模拟立即错误不能证明等待真实 300s 后的迟到回执和在途互斥。
- **U3 Linux 图形提权分支。** 原版 `shared/Sudo.ts:280–322`、历史 `1a276797` 与 `043533fa:scripts/linux-helper-install-flow-test.ts:420–443`。kdesudo 使用说明、-d 和参数分隔，pkexec 使用 --disable-internal-agent。只有 pkexec 未进入命令、无 SUDOPROMPT 标志且退出 126 才是取消。已经进入命令后退出 126 应转失败，零退出却无启动标志也不能确认执行。首轮 `crates/platform/src/helper/linux.rs:109–136` 无此区分，两工具一概 126 取消、0 成功，且参数和桌面会话环境与原版不同。需保留固定命令和环境保护，分别验证两工具、拒绝、命令失败、无标志、等待超时及实际桌面授权。
- **U4 Unix 数据目录就绪。** 原版 `main/core/AppHelper.ts:452,515` 在手工成功及图形就绪（含健康复用）后进入 `main/Application.ts:689–703`，尽力重做 ServerManager.initServerDir 和 `main/utils/ServerPath.ts:67–99` 的路径设置，成功可发 APP-Data-Directory-Ready 给 `render/App.vue:242`。新版首轮只明确看到站点补写。需对照 `ext/flyenv-native/src/lib.rs` 的 AppContext 建立和延迟加载入口，说明相同失败条件下能否继续启动，或补上缺失的就绪通知。不能由此自行引入旧目录写入。回调失败不能推翻已验活的安装。

## HLP04 · macOS 安装后的托管 hosts

原版 `render/store/helper.ts:118–132`、`render/util/Host.ts:32–46`、`fork/module/Host/UnixHosts.ts` 与历史 `043533fa:scripts/helper-install-hosts-retry-test.ts` 指向当时的 write 和 ipv6（缺省 true），只变更或清理托管块，实际变更后尽力刷新 DNS 缓存，补写失败单独提示。手工预检直接成功无此动作。

新版 `src/app/Composition.ts` → `src/modules/Hosts/Module.tsx` → `crates/modules/hosts/src/module.rs` 互斥处理，避免同一错误反复触发安装。首轮 `split_dns.rs:555–579` 检查绑定根、PID、站点协议和当前选项，异根跳过。原有摘要、冲突与回执保护有保留依据。

**U5 补写范围越过 hosts。** 首轮 after_helper 清空 state.last，再调用整套 apply，令 host.siteNetwork 进入 `helper-go/darwin_sites.go:47–54` 的 resolve。即使 enabled=false，也可能处理 resolver 和监听器，早于托管块写入。且 `HostModule::with_writer` 首次建立时会刷新，若启动时 `site_startup_required` 不成立，安装后第一次加载还需排除先刷新再强制重复注册。要求证明仅处理托管块，不激活或撤销 DNS 服务、接管 resolver、变更 CA、重新绑定或碰触异根。补齐启用与关闭、冷启动与已加载、空登记、不变内容、清理、并发编辑、失败和退出用例。不得让旧服务将不识别的新字段默认为完整网络更新。`/tmp/flyhelper-host17.log` 的 97 通过、3 忽略不等价于实机安装后系统差分。

## HLP05 · 选择、设置和双语交互

- 原版 `render/components/Setup/WindowsElevationMethod/{index.vue,Choice.vue,Controller.ts}`、`shared/WindowsPrivilegeReason.ts` 对照 `src/components/FlyEnvHelper/{Windows.tsx,WindowsController.ts,Reason.ts}`。首选、管理员、已选 UAC 与帮助程序、停用与修复状态对应，提示延迟 200ms。首选弹窗宽取 640 与视口减 32 的小值，高 80vh，仅正文滚动，取消、使用帮助程序、使用 UAC 的次序保留。首个操作和目标按 32 项、4096 字符限制、控制符清理与敏感键掩码。检查原版 en、zh 下 setup、menu、host、base 词典与 lang.ts，每种语言 65 项一致。文案相同不保证实窗换行、颜色或键盘逻辑等价。
- **U6 提交失败。** 原版 `Choice.vue:47–51` 和 `render/util/AsyncComponent.ts:18–21` 在选中时先关闭，再由 `Controller.ts:83–103` 处理持久化，失败取消同一 ID 并释放等待。首轮新版保存失败仍留在弹窗，须再取消，旧 `WindowsHelper.test.tsx` 还断言留窗。审查期间已经看到 `WindowsController.select` 补上隐藏、异常释放和按 ID 取消。待复验失败、超时、迟到、持久化后才放行业务及旧 ID 不能取消新请求。

## 同状态实图与工作流证据

- `tests/parity/original-renderer/helper-*` 使用原 Vue、SCSS、Element 控件，平台条件、IPC、终端数据由夹具代替。侧栏为空间占位，基础页裁去无关设置，Windows method 由夹具注入。新版 `tests/ui/HelperCapture.tsx` 固定面板偏移，顶部不含原夹具的页签，使用真实 NSH Terminal 和模拟通道。两端均在 macOS 复拍，不是 Windows 或 Linux 的原生桌面截图。
- 查看 `/tmp/flyhelper-orig9` 与 `/tmp/flyhelper-native13` 实图样本，包括 800 中文暗色 macOS 修复和确认、Linux 终端忙态、Windows 停用提示，1200 英文亮色 Windows 首选和 Linux 范围提示。标题、按钮和对话框轮廓接近，样本中未见文字裁掉。中文粗细、换行、禁用按钮明度、滚动条和终端光标有差异。Windows 英文选择下段约差 3–6 逻辑像素，暗色停用悬停的原版蓝色字和背景未复现，提示箭头与圆角有差异。**U7** 需定向复验悬停、提示及关闭热区。
- `tests/ui/verify-helper-dialogs.py` 比较选定控件坐标和大小，多数容差 1px，部分提示和消息按钮 2px，未校验整图像素、所有文本或键盘可达性。原版 60 张。首轮 `/tmp/flyhelper-compare13.log` 完成 13 批共 52 张，800×640 中文暗色、1200×800 英文亮色已覆盖，1519×934 英文亮色的 Windows 末三态和 Linux 五态未完。该次热重载连接中断，不把缺图或早期 42 对算作本轮通过。
- `tests/ui/verify-helper.py` 和 `/tmp/flyhelper-real8.log` 实窗三尺寸均经侧栏进入设置、滚动、点修复，使用本机健康 v51。检查 helper、密钥、策略、/etc/hosts 的文件身份或时间未变及没有新建 site-network.json。实窗按钮 x/y/宽/高分别为 800 的 80/420/60.5/32、1200 的 315/572/51/32、1519 的 315/671/51/32。1200 隔离夹具为 314/340/51/32，父页面内容和滚动位置不同。只能证明实际入口和已健康分支。六张实窗图没有覆盖真实缺失安装、系统授权、失败重装与跨页回收。
- `/tmp/flyhelper-nsh7.log` 7 项与 `/tmp/flyhelper-wnsh7.log` 8 项是前端夹具。实际 Linux 证据为 `tests/parity/verify-helper-linux.py`、`crates/application/tests/helper.rs:48–157` 和 `/tmp/flyhelper-suite18.log`。隔离 Debian ARM64 systemd 客户机经真实安装器、启用服务、普通账户 sudo PTY 先中断再成功，校验密码不回显、resumeOnly、重复忙态、健康和复用，末尾停止服务，GUEST_DONE status=0。full16 的夹具顺序冲突及 full17 的占用错误不能记作通过，后续 suite18 分离用例含 linux_guest_hosts_startup_and_switches。未见 Linux 桌面图形授权实跑。

## 首轮分发与结论

`scripts/archive-linux.py` 与 `scripts/package_helper.py` 按架构准备 helper。`scripts/test-package-helper.py` 和 `/tmp/flyhelper-pack.log` 两项通过，覆盖 x64、arm64 的 Linux tar/ELF 和 Windows PE、主备一致、许可证。Linux 用替身 runner 和测试告知文件，Windows 只验准备目录。macOS `scripts/archive-macos.py` 现有本地临时签名产物不能证明通过需团队签名的发布安装校验。没有验证完整发行包在三端的真实安装、升级和权限交互。应保留发布签名约束。

首轮 U1–U7 已交由实现方核实。修订后按实际增量、反例、最终截图和系统证据复审。当前不能据此关闭 setting.FlyEnvHelper、setting.WindowsElevationMethod 或 surface.helper。

## 初审期间的增量复核

- U6 的失败后留窗问题在前端夹具中已纠正。`/tmp/flyhelper-wnsh18.log` 的 8 项通过。新版 `tests/ui/WindowsHelper.test.tsx` 先注入 save-fail，断言消息出现、弹窗已关闭、save-uac cancel-one null idle，再重新发起选择，确认一次 disable 和一次 recover。失败不会先放行业务。另有旧修订、拒绝后合并、未决写不重放的夹具。`/tmp/flyhelper-wr18.log` 的 4 个协调器用例含保存失败后保留后端等待者，必须由调用方继续发对应取消。360s 真实等待、迟到回执及 Windows 原生交互仍未验。
- 额外核对自动启动行。原版 `Setup/AutoStartService/index.vue` 与新版 `src/modules/Setup/AutoStartService.tsx` 均为右列标题、问号和开关，缺省关闭。`src/lang/common.ts` 中英标题和说明对应原版 setup.json。夹具坐标覆盖该行和开关。原页面左列还有登录自启，其后另有自动隐藏和托盘行，新版左列为空，托盘等既有控件位于其他容器。前审“保留原有其他设置”的适配不能证明基础页整体相同。此处仅核相邻 UI，服务行为见消费者后审。

## 复审 · 修订与反例

再次核实两仓库 HEAD、原版干净状态、Rust 相对起点的实际 diff 及新增文件。独立对读[登录项补充前审](helper-integrations-pre.md)与正式调用链。复审范围未含在改的 Port Kill。日志名以下省略本机前缀 `/tmp/flyhelper-`。本轮检查已有运行记录，没有启动编译或桌面操作。

### HLP01–03 的修复

- **U1 预检已改。** `Controller.fix` 使用 briefMessage，`Notification.ts` 只对非 pending 的窗口消息计时 3000ms，`MessageLayer.tsx` 跳过 plain 的关闭按钮。`nsht19.log` 11 项通过，含预检 3 秒后消失、无关闭按钮、健康及缺二进制不打开终端、不补写。[800 健康图](../evidence/macos/helper/app/healthy-800.png)与两个英文实窗均已无关闭图标。复审又发现成功提示仍走通用 notify 的 4 秒设置。最新工作树的图形安装、终端安装和 Windows 设置中的 helperReady（原版 `WindowsElevationMethod/Controller.ts:153`）已经改成带关闭按钮的 messageSuccess。`nsht34.log` 的 13 项通过，含预检不可手动关闭、图形成功带关闭按钮并在 3800ms 内消失的反例。定时器源值为 3000ms，测试只约束消失上限，未单独测量每条通知的精确持续时间。
- **U2 两个遗失回执的缺口已修。** `Controller.attach` 对无结构桥错误和 helperBusy 做一次 resumeOnly，保留原尺寸。Rust `helper_terminal` 在固定 settings.helperTerminal 所有者上查找已有会话，resumeOnly 未命中直接报错，不走 prepare 和 launch。明确拒绝的 terminal 错误不重开。关闭失败后只有 `crates/application/src/terminal.rs` 返回的 code=terminal、message=terminal.session_missing 这一组合才由该调用者的 alreadyClosed 释放。普通关闭错误仍可重试。`nsht19.log` 和 `nsht34.log` 的 open-lost、rejected、close-retry、close-gone 覆盖首次打开后仅恢复、不重发被拒动作、删除前后两类关闭错误。模拟桥错误没有切断实机窗口连接。应用重启和跨进程恢复未证实。
- **U3 Linux 退出码已分流。** `crates/platform/src/helper/linux.rs` 的 Frontend 依次选择 kdesudo、pkexec，补全原说明和启动参数，仅透传明确列出的桌面变量及系统 PATH。以独立参数传固定安装器，先打印 SUDOPROMPT 换行再 exec。只有前置 pkexec 126 且无标志才静默。进入程序后 126、kdesudo 126、无标志零退出均报错。原无 agent 消息单列。`full20.log` 的 only_polkit_before_the_marker_can_report_a_dismissed_dialog 实跑 bash 标志和退出码，前端本身使用替身。该轮 Debian ARM64 客户机另跑真实 sudo PTY 取消、安装、验活、互斥、复用、停止，GUEST_DONE status=0。它没有交互式桌面 agent，不能证明图形授权窗口已弹或用户实际拒绝。后来的 full31 编译阶段空间不足。full32 通过图形分流和真实 PTY 的安装、验活、复用断言后，同用例新增的另一操作失败，GUEST_DONE status=101，不能把整套记作通过。复测 suite33 和 suite34 的标志分类和 linux_guest_interactive_install_and_verified_repair 均通过。suite34 最后一组 9 通过、4 被过滤，结束时服务已停，GUEST_DONE status=0。
- **HLP03 复审新增诊断回归。** 复审开始时 detail 被改为 4096，原版 `render/store/helper.ts:173–175` 仅许 1024。4096 是 Windows 首选目标长度。报告后看到实现恢复 1024，并在 `HelperProbe.tsx` 新增已知端点、1024 个 x 和尾标的反例，按替换后的长度、端点与尾标三项判定。`nsht34.log` 实跑 permission prompts 用例，要求 diagnostic 得到 ask install trim idle、无终端，端点或尾标泄漏、长度不等于 1024 都会失败。
- **U4 macOS 正常目录已接。** 图形健康复用或安装后经 `crates/application/src/helper.rs` 的 helper_check，手工经 after_success 验活成功后，均调用 `helper/data.rs::after_ready`。只读预检不调用。按原 `main/utils/{ServerPath,NginxConf}.ts` 核对 12 个基础目录、Apache 配置目录、Nginx 缺失才建的主配置、默认副本和附属文件。已有内容受路径检查和不覆盖策略保护。`dir24.log` 两项通过，覆盖普通文件冲突不阻其余目录、链接不外写、二次调用保留自改配置、隔离根不获共享树。此处沿用 `ServerPaths::for_profile`，只有正常 macOS 桌面根可准备共享目录。Linux 及显式隔离根仅确保应用数据根，未复建原版整棵 server 树。Unix 的 `Composition.ts` 和 `Bootstrap.ts` 本来允许直接初始化，旧 APP-Data-Directory-Ready 的解除等待作用仅 Windows 有对应门控。未验证系统登录账户在权限失败后实际恢复的完整启动链，不能将目录夹具视为所有端目录等价。原 `AppHelper.startInstallation` 等待 afterHelperReady 才释放互斥。复审发现应用曾在放锁后才调用 data::after_ready，可能允许另一站点入口重入，现已修订。`maintenance::repair` 的健康复用、图形验活和 `TerminalInstall::verify` 均在 `Lease::ready(self, result, after_ready)` 内先确认成功，再执行回调，退出作用域才释放锁。`suite34.log` 的 lease_is_exclusive_through_ready_and_released_after_failure 覆盖回调内再次申请返回 helperBusy、验活失败不调用回调及失败后可再次申请。

### HLP04 的单独补写

**U5 首轮误触发完整网络更新的路径已移除。** `HostModule::with_writer` 现只构造对象。`crates/application/src/{lib,composition}.rs` 限启动时已经存在登记或已启用的站点选项才执行 synchronize_at_startup。首次延迟加载不因补写先触发初始化注册。`syncAfterHelper` 在 mutation 锁内调用 `split_dns.rs::after_helper`，关闭态拒绝、先核 v51 与 revision 2、根摘要及 PID，异根返回 false。取未保存或已存选项后释放 DNS 状态锁，按 write 开关分序更新预览与文件。这里没有 host.siteNetwork、resolve、重新绑定、证书或服务操作。

`writer/unix.rs::after_install` 仅生成 Sync 或 Clear，保留手工确认。无清理凭据且开关关时不动文件，已存在的块须匹配前次回执、当前持有块或预期内容。应用前重读设备号、inode、摘要、登记和时限，回执与预期变化不符归未知。实际变更才尝试 DNS 缓存刷新，失败不重放文件写入。`mac19.log` 单项通过，对应 `writer/unix/tests.rs` 的真实固定操作序列为 sync、dnsRefresh、sync、clear、dnsRefresh。启用 DNS、关闭 IPv6 的夹具不变更设置文件，首次写入只含 IPv4，重复内容不刷新，手改块拒绝清除，旧手工确认仍可取消，清除及关闭后还原原文。用例直接调用 writer 和受控对端，没有走真实系统 Helper 的探测、异根路径、真实 /etc/hosts、resolver 或信任库。仍需正常根、异根、已有站点、首次加载与关闭的系统前后差分。

### HLP05、登录项和自动启组

- **U6 首选保存失败路径有后续复测。** `wui27.log` 和 `wui34.log` 各 10 项通过，保留保存失败关窗和按原 ID 取消、取消与 Esc、一次修复、管理员、迟到修订、拒绝和未决不重放的前端夹具。`wr26.log` 共 5 项通过，含授权等待、同代次同方向和拒绝后才发登录票据。未验证 Windows 真实 360s 超时、任务计划程序或 UAC。
- 原版 `Setup/Common/Windows.vue` 第三行左列 AutoLanch、右列 AutoStartService，新版 `src/modules/Setup/{Index,AutoStartService}.tsx` 同位置关系，两者缺省各自关闭。对应 `src/lang/common.ts` 的 autoLaunch、autoLaunchTips、autoStartService、autoStartServiceTips 逐项核对原版 en、zh setup.json 一致。Windows 无初始化任务查询。`WindowsController.login` 先调用 settings.windowsSetLoginItem，普通成功不走选择。仅获拒且确实需要选择才展示原因，恢复时含原 ID，操作确认严格 true 才调用 saveSettings。测试含 false、未知、普通成功、拒绝后取消、选 Helper 恢复且不重复本地尝试。未实测系统成功但保存失败、实际用户重新登录后启动、停用失败与持久化。隔离根明确禁止 Windows 任务写入。
- 自动启组独立走 settings.patch。`auto23.log` 与 `auto35.log` 各六组脚本断言包括冷启动、未勾选、Unix 静默重探、Windows 非交互、已运行、待扫描、部分失败与销毁。邻接开关在三尺寸截图脚本中分别点击并检查 checked 的 false → true → false。截图页状态是局部 signal，真实登录持久化与服务启动另有调用链和夹具。macOS、Linux 的非 Helper 登录项不在本次 Windows 增量范围内，左列仍留空。父页其他控件仍按原有 Rust 布局。

### U7 复拍与实窗

逐组查看 [原版](../evidence/macos/helper/original/)、[新版](../evidence/macos/helper/native/) 和 [实窗](../evidence/macos/helper/app/) 实图。独立比对 PNG 尺寸、状态名和 `orig27/helper-renderer.log`、`compare34-{confirm,macos,linux,choice,windows}.log`。与 `orig27`、`native34`、`app34` 对应的 66、66、6 张 PNG 分别逐文件核对，仓库证据和本次原始文件字节完全一致。每宽度 6 个 macOS、5 个 Linux、11 个 Windows 状态，共 66 对。三组逻辑尺寸分别为 800×640 中文暗色、1200×800 和 1519×934 英文亮色，文件均为 2 倍分辨率。15 批各有 1 个步骤测试通过，52 张中断记录不再是当前覆盖数。脚本在传入 renderer-log 时才执行坐标比较。另从双方原始日志独立重算 99 个已打印的控件框（x、y、宽、高）。1px 容差组最大偏差为 0.875px，见 1519 首选取消按钮。2px 容差组最大偏差为 2px，见 800 停用提示。覆盖开关、面板行、UAC、修复、提示、终端、弹窗正文和部分按钮，不覆盖每个字形、所有热区或整图。

- compare29/30 曾有悬停底色、选中后气泡残留和完成消息取图时机差异。新版 HelperButton 单独使用 helper-button-hover、helper-button-edge 及悬停蓝色文本。compare34 三宽度的 Windows helper、uac 已移开鼠标并确认无气泡，Unix finished 均等成功消息消失再取图。逐组看图确认选中与完成状态已对应。英文选择说明部分换行、中文粗细、禁用按钮明度、面板颜色和原生阴影仍有可见差异。夹具顶部页签只在原版可见，原版选中态由 method 注入，新版实际点击。不能据此宣称基础页像素完全一致。
- 三个 Linux loading 的 helper-pty 回报 clipped=true。800 时终端起点 y=232.5、高 349.5，包含在可滚动正文，底部确认按钮 y=528。原版该处也有可见滚动条和上方说明。NSH 静态图未显示常驻滚动条，只有新版终端有光标。`nsht34.log` 在 800×640 滚动 helper-install-body 后要求 PTY 的 y 减小、底边进入正文底边 1px 内、确认按钮 y 不变，随后实际确认并回到 open sync close idle。已证实可到终端底端。该通道只回传一行 FlyEnv，没有直接验证真实长输出的末行文字和键盘焦点。其他 63 个状态的本批已记录框未报 hidden 或 clipped。
- 复测 `real34.log` 对应 6 张正式 App 图，健康探针与三个尺寸均通过。入口位于真实侧栏，自动启动开关默认 false。与早期实窗相同的按钮坐标，成功时不弹安装。脚本仅比较 helper、策略、密钥和 hosts 的 inode 与 mtime_ns，确认隔离根未新增 site-network.json。不能证明未检查的系统路径或未实际点击的失败分支。

### 分发增量

`package28.log` 3 项通过。现有 `scripts/archive-windows.py` 从 stock ZIP 找单一 FlyEnv.exe，核 PE 架构和冲突路径，在程序旁打包 Helper 主备与许可证。Windows AMD64、ARM64 的测试含错架构、拒绝已打包资产、重新开包和逐字节比较。Linux x64、ARM64 验证 ELF 和可执行位。两端测试均以 Helper 二进制替代真正桌面程序并替换整套告知文件收集，只能证明归档添加、路径、架构与特定资产。macOS 的本地临时签名与发布安装校验限制仍在。三端完整发行包、实际升级和跨账户授权未验。

## 末轮结论 · 第 34、35 轮证据

- `wire34.log` 的序列化、私有 hosts 对端样本和反例通过，匹配 84 个 DTO 或枚举、641 个模块方法。明确拒绝超出 JS 安全整数范围的 TerminalOpened.id，以及带 postprocessError 同时多出未声明字段的 TerminalBatch。该计数属于本轮检查快照，不推定后续无关契约不再改变。自动启组另核 `tests/architecture/startup-groups.mjs` 的正在执行和已运行反例，以及 Nginx 生命周期到 native bridge 的 Windows 非交互参数。auto35 六组均通过。
- U1、U2、U3、U4 与 U6 已见相应修订和反例。U5 按 mac19 的受控文件及真实调用链核实，末轮确认仍只走专用 writer。U7 拍摄时序、悬停、几何和滚动缺口已修。代码和夹具范围内本轮未发现新的阻断。警告、图形授权程序、终端长输出、其他操作系统桌面显示和启动恢复仍须按各节限定解释。
- 实际验证达到 macOS 健康修复入口、隔离 UI 操作和 Linux 虚拟机真实 sudo 与服务控制。尚不能覆盖真实 macOS 拒绝授权与修复安装后的系统差分、Linux 桌面图形授权、Windows 原账户登录项与首次授权，以及完整发行包。保留平台待验与已列外观差异，不据此签署三个库存目标的全量通过。
