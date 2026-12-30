# 帮助程序业务消费者与 Linux 适配独立后审

审查人 `/root/consumers_post`。北京时间 2026-12-28。对应[业务前审](helper-consumers-pre.md)的 HLP03、HLP04、HLP06 及 HLP05 的后台调用方。安装器、Windows 任务和提权控制器由其他独立后审另判。首轮基于 suite15 的问题保留在前，**当前处置见文末复核**。本记录不作跨平台一比一完成声明。

原版为 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。核了两仓库的 HEAD、状态、工作区 diff、新增未跟踪文件及[主前审](helper-pre.md)的冻结清单。起点清单 `/tmp/flyhelper.start` 的 SHA-256 为 `db4b2c323675798b948d5882a7c14ae4aa5a5d73e365aef288d4963957c70c46`。其中已有 Hosts、StartupGroup 页面、桥和文档等改动。以下按实际调用点归因，未把整个文件的改动算入本轮。

本审查在 macOS 只读核实源码、历史断言、截图、脚本和运行日志，自行执行 `node --experimental-transform-types tests/architecture/startup-groups.mjs`，四组断言通过。未独立启动应用、安装程序、修改系统、构建或重跑虚拟机。下文的 Linux 运行结果来自主实现者提供的离线 guest。临时日志用于还原这次运行，后续代码改动需要重新绑定构建与证据。

## HLP04、HLP03 · 系统 Hosts 与业务失败

| 原版入口及结果 | Rust 正式链与反查结论 |
| --- | --- |
| `src/render/App.vue:139`、`util/HostStartupSync.ts` 在数据目录就绪后读当前站点，主动同步一次。失败后应用继续启动。 | **缺口。** `crates/application/src/lib.rs` 的 `site_startup_required` 当时只覆盖 macOS。`src/app/Bootstrap.ts` 只初始化当前页面。Linux 已有站点、当前页为其他模块时可能一直缺块。`HostModule::with_writer` 构造即 refresh，首次访问恰为 `syncAfterHelper` 又可能重复调用。需从正式冷启动验证一次派发、启动可用性、内容和不变写入。 |
| `components/Host/Index.vue:70–102` 在 Linux、Windows 展示写 Hosts 和 IPv6。`HostsSettingsController.ts:45` 先执行系统动作，成功后持久化，后一步失败单独提示。 | **缺口。** `src/modules/Hosts/{Toolbar,Module}.tsx` 首轮仍仅 macOS 提供这两个开关和加载网络状态。Linux 已登记目录无设置时实际默认写入，用户无法从页面关掉，`mapped()` 也可能恒假。要单独核写入和 IPv6，不能顺带在 Linux 或 Windows 开分域 DNS。 |
| `util/Host.ts` 和站点保存、删除、排序后的同步独立结算。帮助程序明确未派发时可提供安装入口。 | **缺口。** `hosts/src/module.rs` 的 apply 忽略 refresh 错误，`Module.tsx` 的 reportDns 跳过 Linux。无登记时 `split_dns/linux.rs` 返回未处理，已登记但离线时也缺可靠的业务提示。需验证已保存的站点保留、一次提示、无重放。Tomcat 专页和 MCP 相应来源还缺本平台同路径实测。 |
| `store/helper.ts:103–132` 在安装成功或终端就绪后读取当前设置补写。单独的普通健康检查无此副作用。 | 新版经控制器进入 `syncAfterHelper` 与 Linux 签名读、按摘要同步或清理。补写失败独立结算。suite15 的 `hosts/src/writer/linux_test.rs` 直接调用 writer 和 after_helper，手写 `site-network.json`。它验证目录隔离、明确关闭与清理，不能覆盖上述冷启动、正式开关、安装期间设置变更或重复派发。 |
| 系统文件编辑、自动更新和退出清理有不同所有者。 | `writer/{unix,transport}.rs`、`system_hosts.rs`、`split_dns/linux.rs` 和 `helper-go/unix_site_hosts.go` 保留确认、90 秒一次性凭据、文件身份和摘要检查，签名操作限受管根、对端和实际系统文件。自动块排除待审记录，退出仅按本实例回执清理。suite15 覆盖同根、异根、旧凭据、重复提交、手动编辑与退出。继承原版完整块清理时继续保留外来块保护。普通注释中含标记文本也可能触发保守拒绝，须保留块外内容，勿放宽为任意写入。 |

## HLP06 · Linux 六个前台服务

原版 `src/fork/util/{ServiceStart,ListenPorts}.ts`、各模块和历史 `548e4c52`、`96a8f0bf`、`c1e56ebc` 决定分流。回读 `043533fa:scripts/linux-service-start-test.ts:134–174` 和 `linux-tomcat-numa-start-test.ts:110–190` 的断言。只对明确支持的服务检查内核阈值，0 到 65535 有效，缺失默认 1024。已知正端口低于阈值直接请求，否则先普通启动。普通早退才看本次新增 stderr，bind 或 listen 与两种权限错误在前后 300 字符内匹配时最多转一次。原版早退包括退出码 0。旧日志、端口占用、配置失败和派发后失联不得触发重发。

- `crates/platform/src/helper/low_port.rs` 和 `helper-go/{linux,linux_service,native_service_linux}.go` 复用签名动作，按原生参数与固定前台选项核服务、工作目录、路径和环境。`process.rs` 与降权后的监督者通过私有描述符处理输出、停止和真实退出，核对本地对端、进程组和客户端归属，普通 UID、GID 和附加组，绑定只授 NET_BIND_SERVICE。Linux guest 实测低端口 CapEff 0400，普通端口为 0。此适配服务于已有私有组、回执、日志过滤和停止语义，不可扩展成任意命令或按外部 PID 发信号。
- **回退差异。** 首轮 `low_port.rs` 在 `exit.success()` 时直接返回，漏掉退出 0 且 stderr 有本次权限错误。Apache 共享日志，Caddy 输出管道、Tomcat 捕获也会合并两路，单有 stdout 即可能误判。异步落盘未排空时又可能漏判。suite15 检查字符串、本次偏移和已知低端口直接派发，没有从普通启动到签名重试的正反全链证据。需以实际 stdout、stderr 分别构造正反例，含旧日志、地址占用、0 与非 0 早退、长边界、无错误和未知派发。
- **兼容性待验。** 新客户端依赖原生流交接以及新增的受控站点和证书参数。旧版 Linux v51 若只通过签名版本健康检查，未证明可用这些新能力。保留旧协议的服务端断言还不能证明新版客户端遇到旧安装时可恢复。应以旧版真实安装与升级复核，禁止为了探测兼容性重复发起已派发操作。

| 正式调用方 | 覆盖与边界 |
| --- | --- |
| Nginx | `nginx/src/service/listen_ports.rs` 用展开配置取监听项。仅启动遇到语法通过后的低端口权限失败才继续，显式检查保留失败语义。保留优雅退出。guest 验证 81、缺帮助程序失败且无 PID、18088 普通重启和停止。 |
| Apache | 读取受管配置的实际 listeners，保留已有回环与配置边界。guest 验证普通端口占用和 83 的 HTTP 响应。 |
| Caddy、FrankenPHP | 从受管生成计划分别取地址，固定 run 前台选项。guest 各验 84、85。Linux 开放原有低端口编辑与端口占用检查，`Host/Edit.vue:419` 的同名同协议端口冲突可追溯。旧稿未传 Caddy 端口时持久值 80 现在参与冲突，`hosts/src/lib.rs` 原同名用例改为先冲突再显式使用 10082。缺旧数据导入后页面编辑验证。 |
| Tomcat | 取配置偏移和监听项，保留既有 XML 约束、私有组和进程实际监听验证。guest 用重组的 Debian Tomcat 目录与 Java 21 验证 86。不能据此断言所有发行布局或 Tomcat 站点编辑入口已验。 |
| Numa | `application/{Cargo.toml,src/composition.rs}`、`src/modules/Numa/Module.tsx` 与 `numa/src/service/linux.rs` 已有 Linux 注册和启动。核对 server.bind_addr 单值、数组、IPv6，默认 53、API 5380、代理 80/443、DoT 853 与移动端显式启用才计 8765。Linux 使用其架构发布包。保留配置修订、数据目录、二进制、进程命令及归属检查。guest 的 0.25.4 在 UDP 53、10553 和 API 15380 运行。在线包目录、真实组控未验。 |

**Numa 时序待修。** 原版 `src/fork/module/Numa/{Ports,index}.ts` 探测失败返回空，实际启动决定错误，普通启动等待 500 ms 后按 10 次、每次 500 ms 核验。现有 Rust TOML 预检和身份校验有既有保护依据。首轮普通路径在底层等待后又至少等 500 ms，`numa/src/service.rs` 上限 10 秒，每次 70 ms。现有保护无法说明新平台额外等待的业务来源。需分别核早退、迟就绪、超时后的进程组回收。

## HLP03、HLP06 · Pure-FTPd、证书与其他动作

1. 原版 `src/fork/module/PureFtpd/{index,HelperInputs}.ts` 和 `src/helper-go/linux_ftp.go` 对应新版 `pure-ftpd/src/{helper,helper/wire,service,service/systemd,users/command,lib}.rs` 与 `PureFtpd/Module.tsx`。核非执行版本探测、普通文件及非阻塞读、单项 1 MiB、请求预留、仅用户库不存在可缺省。固定 start、空参 stop 和 refreshUsers，Linux 的 pure-pw、网卡与打开目录另有平台分支。登录和 chroot 继续由按 UID 固定的临时 systemd 单元拥有。读取 Id、Transient、Description、ActiveState、MainPID 与 ExecStart，比对版本、程序和专属配置，避免接管同名单元及按裸 PID 停止。只在已核实运行时刷新，停止态与原版差异沿用[既有 FTP 后审](ftp-post.md)。
2. 账户本地提交后，明确未派发的不可用错误可保留安装提示，业务失败、响应键错配和未知结果保留警告，禁止回滚账户或重放。suite15 实测服务、PID、编辑删除、2121 欢迎行和停止，未做密码实际登录、新旧凭据切换或同名单元实机冲突。Go 选择性运行列表未覆盖所有 FTP 专题。UI 仍需核一次提示、草稿和保存警告。
3. 原版 `src/fork/module/Host/SSL.ts:25,93,153` 查询已有根并信任固定 server/CA。新版站点页自动 SSL 保存携带 `trustCertificate`，`hosts/src/{module,store,certificates/registered,certificates/linux_trust}.rs` 与 `helper-go/{linux_site_ca,linux_ca,unix_site_ca}.go` 仅允许已登记的受管 authority、公钥证书及对应指纹，核证书链、域名和密钥。独立提交站点后再结算系统信任，保留已有数据保护。安装本身无信任副作用，提交结果未知时禁止再次导入。guest 验证普通保存不信任、显式自动 SSL 生效、openssl 验别名、重复保存锚点 inode 不变、外来同名锚点和更新失败可恢复。其他发行版信任库和 UI 失败交互未验。
4. 原版 `src/fork/module/Base/index.ts:348–379,466` 的共享 server/pid 在普通写探测、0755 和再测均失败后才修复。现有 Rust 模块各自拥有私有 PID 和回执，未发现同一前提。保留固定动作边界，无依据在每次启动全局改权。原版 `Tools/ProcessControl/Controller.ts`、`fork/module/Tool/process.ts`、`shared/Process.ts` 的 Linux 端口查询可到 `getPortPids`。目前仅见 Go 分派和探针，Rust Tools 没有对应正式入口。Tomcat 私有监听核验不能覆盖该工具，普通停止也不应自动升级权限。

## HLP06、HLP05 · 自动组控与可见界面

原版 `Setup/Common` 各平台和 `Setup/AutoStartService/index.vue` 缺省关闭，与登录自启分开。`Aside/Index.vue:497,832–869` 等版本完成、无服务扫描并匹配当前默认组。已运行即结束。Unix 静默检查，失败 2 秒后再查，Windows 直接非交互启动。新版 `Setup/{Index,AutoStartService}.tsx`、`application/src/settings.rs`、`Bootstrap.ts`、`AppShell.tsx` 与 `StartupGroup/{Module,AutoStart,Power}.ts` 接入设置、预热及一次性监听。可见非空默认组优先，否则走旧组。退出释放定时器，异步返回后复查运行状态，避免变成停止。手工组控未加此轮询。

- **旧组就绪不等价。** 首轮 `Power.disabled()` 仅判断参与模块是否全部禁用。`core/Module/LazyService.ts:55` 未初始化时 disabled 为 false，实际初始化在健康检查后。无安装、仍在扫描或早已运行时可能提前开始无期限轮询。现有纯函数断言手工传入 ready，未验证正式冷启动。补测无版本、只有部分模块加载、首屏不在组页、等待中改状态及退出。
- **非交互传递未证实。** Windows 在组控层收到 false，`OwnedServiceControls.groupControl` 与 `StartupTargets.serviceTargets.run` 的实现没有继续消费这一参数。需沿实际受限操作验证无首次选择、无 UAC、无重放。不能仅凭上层参数推定前台弹窗已经排除。
- 目视核了 `docs/v1/evidence/macos/helper/{original,native}/linux-800-enabled.png`。同为中文暗色，两列设置、开关和问号图标相对位置接近，NSH 字重和图标明暗可辨差别。`tests/ui/HelperCapture.tsx` 使用局部状态和简化周边，`app/settings-800.png` 不能证明真实点击后的持久化和启动。缺真实 Linux、Windows 页面同状态交互、系统 Hosts 两开关、安装提示、FTP 保存警告和自动组控重启复拍。

## 首轮运行依据与复测

- 逐行核 `tests/parity/verify-helper-linux.py`、`crates/application/tests/helper.rs`、`helper/linux_web.rs` 与下列日志。vfkit 离线 Debian 13 ARM64，内核 6.12.117，systemd，桌面操作 UID 1000。脚本使用预构建产物。平台层模拟前台进程测试与真实应用桥调用分开计。真实业务路径包括五个 Web 引擎、Numa、Pure-FTPd、站点证书与安装流程。
- `/tmp/flyhelper-suite14.log` SHA-256 `4d032e3bb40ecb671361e335d048c33e49c7dee9f7c774f501537011dcb6f35c`。应用 8/9，Caddy 私有就绪请求无响应，guest 失败。原日志未直接输出缺少 curl。主实现者说明补入 curl 后复测，符合 Caddy 就绪依赖。
- `/tmp/flyhelper-suite15.log` SHA-256 `0f8f8b67d18891d0bdd7ff730b19cb97558aa340ca4db23d5a983187b24922e4`。选定的 Go、Rust、systemd 和站点测试成功，最后应用 9/9，3 项过滤，`GUEST_DONE status=0`。这些证据不涵盖阈值为零的真实系统、普通失败后重试全链、派发中断与 PID 复用、旧安装升级、图形桌面或其他 OS。

首轮 `docs/v1/modules/helper.md` 仍写 Numa 和自动组控无入口，`docs/v1/migration/helper.json` 也尚未反映上述实际覆盖。收口时需重新核对正式代码、运行证据、两份记录和差异处置，保留未证实项。

## HLP04 首轮反馈后的静态复核

北京时间 03:24 复读了在途修正。以下结论更新上文 HLP04 表中前三项，suite15 早于这些改动。

- `App.tsx` 挂载时 Linux 调用 `synchronizeHostsAtStartup`，Windows 等授权状态初始化后调用。`Composition.ts` 经 `Hosts/Module.tsx` 发 `syncSiteHosts`。Linux 和 Windows 的构造及 apply 路径不再自行 refresh，避免首次调用双发。原先的“必须先打开站点页”已从静态路径消除。
- `Toolbar.tsx` 在两平台显示写入和按需出现的 IPv6 开关。分域 DNS 按钮仍限 macOS。`SiteNetwork.ts` 经受控写入，`split_dns/hosts.rs` 以站点和偏好构造修订，拒绝过期或启用分域 DNS 的请求。系统动作成功后才持久化，偏好失败保留内存态和告警。新增的拒绝、陈旧修订和提交顺序测试在本次旁审未运行。
- 普通站点登记后调用 `reportDns`，Linux 无安装时 `sync_linux` 返回 `helperUnavailable`，桥可触发提示。`syncAfterHelper` 将该错误转回站点错误，避免递归安装。仍需核安装途中变更、纯页面重挂、无站点、旧回执及外来块、自动 SSL 与同步同次失败时的提示次数和实际系统结果。
- 仍见次序差异。原版 `Host/index.ts:575–588` 关闭系统写入时先清理，成功才更新 `app.hosts.txt`。此时新版 `split_dns/linux.rs` 与 `writer/windows.rs` 先写预览再清理，清理失败可能留下提前更新的预览。原版 `util/Host.ts` 在登记成功后异步同步。新版表单等待 `reportDns`，须核 Windows 选择等待期间是否推迟已成功的站点保存反馈。

## 第二轮复核

北京时间 04:19 起再核两仓库提交、工作区、原版调用方和新测试。此轮只读源码、用例和主实现者提供的日志。未自行重跑命令行测试、虚拟机或 GUI。下述“实测”适用于被测产物，后续修改单独注明。工具箱 Port Kill 页面仍在开发，本轮只查固定端口查询及专用停止链。

### HLP06 低端口、服务身份与端口查询

1. **早退 0、stdout 混入和读取时机已修。** `low_port.rs` 的 ordinary 为这次子进程独立观察 stderr，在合并日志前向原有目标转发。进程启动窗口内任意早退都等到 EOF 的判定结果，最多多等 1 秒避免后代持有描述符。保留 1280 字节跨块区，以 UTF-16 长度核 300 字符。suite34 的 `only_this_attempts_stderr_can_request_helper` 用真实普通子进程覆盖退出 0 与 1、stdout 独有报错、无关 stderr、旧日志、地址占用、相反语序、跨块 300 与 301。断言到 ordinary 的返回分流。后续签名启动用独立探针验证，尚未在同一条真实服务命令上强造普通失败后只转发一次的场景。
2. **版本误判已在协议层区分。** `helper-go/version_native.go`、`platform/src/helper/{maintenance,maintenance_tests}.rs` 将 Linux 受控扩展定为 v52。服务、端口、受控站点和证书在派发前检查实际版本并固定对端。Linux 旧 v51 签名回复在模拟套接字被拒绝，业务未发出时可请求维护。Pure-FTPd 原有固定动作接受 Linux v50、v51、v52，macOS 维持 v50、v51 范围。未演练从原版遗留安装和真实旧策略原地升级。
3. **Numa 轮询已修。** 对照原版 `Numa/index.ts:127–150`，Linux 在普通路径已有的 500 ms 或帮助程序返回后立即核真实成员，失败按十轮、每轮 500 ms。macOS 沿用既有时序。suite34 的 Numa 10 个测试包含默认和显式端口、配置、版本、日志与早退。真实 0.25.4 的 API、UDP 和停止成功。未强造恰在每轮边界出现的迟到进程。
4. **六个正式应用调用方有运行证据。** suite34 中 Nginx 81 与 18088、Apache 83、Caddy 84、FrankenPHP 85、Tomcat 86 都完成 HTTP 探测，Numa 53 与 10553 有 DNS 端口和 API 响应。低端口 CapEff 为 0400，普通端口为 0。另有系统安装前的普通路径和缺失帮助程序失败、四个模拟程序与真实 Nginx 的受管组、日志和退出探针。未把模拟程序计作真实引擎。系统阈值 0、派发后失联、进程号复用、非 Debian 安装布局仍缺同等级证据。
5. **端口查询已接业务后端。** 原版 `shared/Process.ts:328`、`fork/module/Tool/process.ts` 对应 `tools.ext.getPortPids` → `tools/src/port/unix.rs` → 签名 `tools.getPortPids`，再由普通账户取进程快照。按完整 PID 建树，过滤早于父进程创建的旧子进程并去重。suite34 的 `port_includes` 针对上述八个端口断言预期 PID 在返回树中。它允许所查 PID 为端口所有者的后代。Go `TestLinuxPortOwnershipQuery` 另测归属和非法参数。
6. 原版 `ProcessControl/Controller.ts:93` 区分普通停止和用户明确选用的 sudo。Rust `port.rs` 将选择限制在本次查询快照，普通停止使用当前身份，sudo 独立走受控 PTY。suite34 在临时监听进程树中仅选择测试子进程，未确认被拒、确认后恢复同会话、关闭后不得恢复、子进程收到信号 9。未把授权转给常驻帮助程序。历史查询、搜索页面操作、AI 入口和 PID 复用下的实际停进程不在这条证据内。共享 PID 目录的适用条件维持首轮结论。

### HLP03、HLP04 账户、系统文件与证书

- **Pure-FTPd 登录证据已补。** `crates/application/tests/helper.rs` 从普通账户发现已装服务，读取和保存配置，第一次建用户后启动，核 systemd 状态与 PID，再对 2121 的每次连接独立发送 USER、PASS。suite33 和 suite34 均得到初始密码 230，修改后旧密码 530、新密码 230，删除后新密码 530，停止后不能再连。Rust 专题 18 项通过，另单跑了私有文件真实账号往返。覆盖错误单元字段、错误签名响应、配置替换、未知启动、停止失败保留所有者、本地保存后仅明确缺少帮助程序才提示。仍缺同名外来单元实机冲突和 UI 一次性提示验证。
- **启动与偏好链有正式桥验证。** `helper/linux_web.rs::linux_guest_hosts_startup_and_switches` 创建已有站点后重开 AppContext，读状态不写系统，拒绝夹带路径的同步参数，显式调用 App 挂载所用的 `syncSiteHosts`，检查默认双栈、别名与 localhost 排除。通过 `configureSiteDns` 关闭 IPv6，拒绝旧修订，关写入后文件恢复原样，`syncAfterHelper` 尊重关闭态。再次打开保留两个偏好，开启后恢复双栈，退出清理。suite34 将该例独立运行成功。桌面挂载、授权等待中刷新和两个实际开关的点击仍需 UI 证明。
- **清理和登记次序已修。** Linux `sync_linux` 与 Windows `sync_with` 在写入开启时先刷新预览，关闭时清理成功后才刷新预览。无回执不删除不明归属块。`Hosts/Module.tsx` 在登记提交后异步调用 `reportDns`，不再以等待授权延迟普通站点保存的终态。静态核实偏好在系统动作之后提交，保存失败保留内存有效值。上述 guest 验证关闭成功与过期修订，未直接强造清理失败并比较预览内容，Windows 未实跑。
- **安装后补写与信任分开。** `split_dns.rs::after_helper` 的 macOS 路径已改为 `writer.after_install`，复核数据根、文件身份、摘要与本实例回执。mac19 的单个本地模拟端点用例验证写入、变化后刷新 DNS、按当前 IPv6 偏好发布、保留已有编辑凭据及偏好，未触发分域 DNS 配置。Linux guest 另过 `installed_linux_helper_site_sync_editor_and_shutdown` 与自动 SSL 证书、外来锚点及链验证。派发未知时仍不得自动重放导入。suite34 的安装排他测试覆盖服务就绪回调期间互斥和失败释放，不能由此推定独立的站点补写已在安装锁内完成。

### HLP06、HLP05 自动组控

**修正前审理解。** 本轮起初把 `serviceFetching` 按名称理解为版本重扫。回读原版 `core/ASide.ts:58–79` 后确认，常规服务用已安装任一版本的 running 判断禁用，用当前版本的 running 表示服务动作在途，用 run 表示已运行。原版 `App.vue:143–175` 以 `versionInitiated` 记录首次初始化，后续未见重置。没有依据因任意后台版本重扫阻断自动组控。该修正取代上文“无服务扫描”的笼统描述。

- 特例逐个反查。PHPFPM 检查任一版本 running，LanguageProjects 检查服务项目的 state.running，CloudflareTunnel 检查各项 running，FTPSRV、DNS 使用各自 store.fetching，MCP 用 starting 且独立模式不参与。自定义服务看 s.running。部分 CLI 有自己的 Setup.loading，仍须先经过原版组控资格过滤。不能给所有模块强加同一来源。
- 首轮“未加载就轮询”的主要路径已有修正。`StartupGroup/Power.ts::automaticState` 等默认组快照或预热可见旧组，按模块合并在途初始化，失败者不单独成为可启动依据。未启用时不发起这次预热。auto23 的六组断言覆盖懒模块冷启动、空集、局部和全部失败、已运行、就绪变化、关闭、普通与指定版本的非交互参数。其 refreshing 场景手工提供布尔值，未验证每个模块如何生成该值。
- 04:22 核到的待改项包括 `Nginx/Module.tsx`、`Apache/Module.tsx` 和 `OwnedServiceControls.ts` 当时接入的 list.fetching 源于 `ModuleInstalledItem.ts::scan`，其他参与服务还有未提供动作状态的入口。应保留首次就绪等待并改核服务动作在途。反例为可用 A 和正执行动作 B 并存时等待，A 与纯后台重扫 B 并存时不新增阻断。
- Windows 的 false 已经沿 `AutoStart → Power → GroupModel / LazyService → OwnedServiceControls / StartupTargets → InstalledController → ModuleClient → request` 到达公共桥的安装提示分支。auto23 对真实 TS 控制器注入失败的模拟原生请求，确认 false 不弹，true 才触发，调用无重放。项目组控的 `LanguageProjects/Module.tsx` 在非交互路径不进入 sudo 终端。原生普通控制仍用既有请求结构，交互参数控制 TS 层提示。不能据此证明真实 Windows UAC 和首次选择均已实跑。
- **真实包装另有漏传。** `Nginx/Store.ts` 覆盖 serviceAction 的 `Nginx/Lifecycle.ts::wrap` 首次复核仅转发前三个参数，非交互启动可能回落为 true。`ServiceManager/Installations.ts` 的 `switchVersion(bin)` 在已运行而目标为不同版本时也遗漏 interactive，MongoDB 使用 client.startVersion，可沿此分支触发。auto23 未套这两层。已反馈实现者并要求按实际包装和版本切换分支复验。Redis 直接控制已转发。MCP、FTPSRV、PHP-FPM 和 Qdrant 的专属包装按现有平台声明均非 Windows 服务入口。

### 第二轮日志定位

以下为本次读取的本机临时文件及 SHA-256。日志不是入库后的复现依赖。虚拟机脚本为 `tests/parity/verify-helper-linux.py`，自动组控检查为 `tests/architecture/startup-groups.mjs`。

| 日志 | SHA-256 | 证据范围 |
| --- | --- | --- |
| `/tmp/flyhelper-full20.log` | `7851e1093cda6993d5ea7704f40f4b4267eb858a605f4c9290e92836bce722c7` | 较早 guest 回归，应用末组 9/9，退出 0。无后续八端口查询证据。 |
| `/tmp/flyhelper-suite33.log` | `899913100a829640de0d0a46eadd4c10d85af2562100dbeb07ed0ea10670c6e5` | 正式站点桥、六服务八端口查询、FTP 凭据和受控 sudo，退出 0。 |
| `/tmp/flyhelper-suite34.log` | `3a3a6adc11061f3cf12d2c3edcd15cbef4c7cc47004e79bddeb65b09cf3662c4` | 锁生命周期修正后复跑，日志 233 行新锁测试通过，305 行站点桥通过，324–358 行查询和真实业务，末组 9/9，368 行退出 0。 |
| `/tmp/flyhelper-auto23.log` | `bfded82d8464a295700f61d2b89745c982de2dbd108d9a849413c9fe3df3057d` | 六组 TS 断言，含模拟原生故障。 |
| `/tmp/flyhelper-mac19.log` | `4bcd31e37e0874ce504fcd18b75a9c8c72cf43a742b1c6a2dcffb3429eb36b48` | macOS 单个 writer 用例通过，另 100 项过滤。 |
| `/tmp/flyhelper-regression34.log` | `dff321d933258c17e634a106d672c004f3add2fddcff77fdf2a60a5df370f719` | Nginx 生命周期包装反例失败。 |
| `/tmp/flyhelper-auto35.log` | `d551739b35e18d6aac51b262a0d3a01382e3cdd6a9d9dedc4845a9b9f666ebf4` | 加回 Nginx 包装与动作状态反例后六组通过。 |

`/tmp/flyhelper-group-regression.mjs` 在公共控制器上加回真实 NginxLifecycle.wrap。非交互时预期提示为空，旧组和具体版本路径实际各收到一次 helperUnavailable，断言在第 413 行失败。该例定向证明 TS 桥提示漏传，未发起真实 UAC。

### 自动组控修正后再核

北京时间 04:26 复核。以下替代上文 04:22 的待改状态。

- `Nginx/Lifecycle.ts` 在直接、排队和非启动路径传递第 4 参数。auto35 将先前失败的包装反例纳入 `startup-groups.mjs`，有无包装、手工与自动、旧组和指定版本交叉检查。每次只有一次请求，非交互无安装提示，交互仍可提示。与 regression34 对照，漏传回归已闭合。
- `ServiceManager/Installations.ts` 现执行 `options.switchVersion(bin, interactive)`。MongoDB 的直接绑定和常规内置服务的显式转发已静态核对。auto35 从停止状态启动，没有穿越已运行不同版本的 switchVersion。`mongodb-startup.mjs` 本身替换了控制器，只观察前三个参数。这一分支需另做真实 provider 的非交互反例。
- `Power.ts`、`LazyService.ts` 保留初次加载。Nginx、Redis、普通安装表与 `OwnedServiceControls` 改用 serviceBusy，PHP-FPM 检查 runs.groupBusy，语言项目再含 anyDispatch，MCP 使用 starting，FTPSRV 和 CloudflareTunnel 使用各自动作 busy。auto35 明确断言只有重扫不阻断，进入服务动作才阻断。
- 另查 `Composition.ts` 和 `plugins/Registry.tsx`，启用的 macOS Kafka、Frpc/Frps 和 NtpServer 可进入旧组。初次复核其 service 仍未提供 fetching。反馈后 04:28 再读，三处均已映射 list.serviceBusy。OpenSearch 与 llama-cpp 经 OwnedServiceControls 继承修正。这部分只作静态验证。
- `/tmp/flyhelper-scheduling36.log` 在 `scheduling.mjs:332` 的旧全量偏好断言失败。对照 Rust 起点 `src/store/Preferences.ts` 已经只提交 `settings.patch` 的变化字段。该次执行尚未抵达安装表，无法补证运行版本切换。`/tmp/flyhelper-nsh36.log` 还记录了 `tests/ui/Helper.test.tsx:137,139` 可空布局对象的类型诊断，不能记为全量类型检查成功。

**第二轮结论。** Linux ARM64 Debian 13 离线业务证据限于上文用例。macOS 本地 UI 记录 `flyhelper-gui34.log` 与 `flyhelper-compare34-linux.log` 的 enabled 状态由 `HelperCapture.tsx` 本地信号触发，`verify-helper.py` 的真实 App 路径只检查默认关闭并执行健康检查。两者仍缺真实应用开启、持久化及下次启动的串联证据。原生 Linux 与 Windows 界面未验，Linux 文档索引仍需按最终结果更新。

## 第三轮 · 启动顺序与版本切换

北京时间 04:44 复核当前 diff 及主实现者的新增日志。本轮仍只读取证。

- 原版 `App.vue:130–163` 等数据目录可用，先初始化模块，等待一次 Hosts 尝试，捕获失败后继续版本初始化。新版 `App.tsx → AppShell.tsx → Bootstrap.ts` 在首次可用时调用 `Composition.desktopStartup.opened`。Windows 经 `desktopVisibility.read` 先核目录，权限恢复失败保留恢复入口。Linux 和 Windows 把 `StartupSync.ready` 注入自动组控。首次 `hosts.syncSiteHosts` 成功或报告失败后才释放自动组控，重复 opened 共用同一 Promise。macOS 保留 Rust 所有者，不重复发布。这个顺序只约束自动组控，已选页面与手工操作不必等待系统写入。
- `/tmp/flyhelper-auto46.log` 的七组断言通过。新例覆盖等待中、成功、拒绝、重复调用与 macOS 跳过。它独立测试同步控制器，桌面组装顺序由源码反查，未在真实 Windows 授权窗口上复演。
- `/tmp/flyhelper-scheduling37.log` 已按真实 `settings.patch` 的局部请求和完整返回值修正旧夹具。登录项和自动组控可分别提交。真实 `serviceInstallationTable` 夹具以运行中 /old 切换到 /new，分别核 false 和 true 传到 switchVersion 且选中项正确。至此关闭 scheduling36 和版本切换反例缺口。
- `/tmp/flyhelper-nsh37.log` 与 `/tmp/flyhelper-nsh46.log` 均记录 native 检查与构建成功，先前布局对象可空诊断未再出现。日志没有原生 Linux 或 Windows 桌面启动证据。上轮平台、持久化真实交互与其他未覆盖项继续保留。工具箱端口的单独后审见[关联入口记录](helper-integrations-post.md)。
