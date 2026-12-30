# 帮助程序业务调用方补充独立前审

审查人 `/root/pre`。本文补充[主前审](helper-pre.md)的 HLP04、HLP05 和 HLP06，沿用原有行为编号和冻结的工作区清单。原版路径以 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 为准，新版起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加主前审所列预存改动。文中的“缺入口”均相对于任务起点。后续新增的调用点、实测和最终差异由后审另核。

## 审查顺序与证据

按北京时间 2026-12-28 记录。两个补充范围都在相应业务接入改动前独立提取、反查并向主实现者回报。下文在 02:48 后汇编。此前通用安装、授权和协议适配已有在途改动，本文只对所列补充范围给出前审意见。

- 02:05 至 02:10 第一轮从 Windows 系统 Hosts 编辑、站点事件、安装和退出查到权限路由和固定系统动作，反查新版写保护。同时核 Linux 自动 SSL、FTP 和 PID 修复是否有调用方。
- 02:30 至 02:36 第二轮从 Linux Pure-FTPd、Numa、自动组控与 Windows 受控动作反查平台和注册条件，另查 macOS 已有 FTP 提示和安装就绪时序。
- 低端口五服务另在 01:43 至 01:49 从原版与 Rust 起点核查，期间已就并行的内部适配反馈限制。本次将相关边界附在第二轮，便于核对 Numa。

方法为按提交读取两仓库的正式入口、条件编译、模块注册、调用链、变更历史和测试断言。下列回归场景是待验证项。这两轮均未执行原版脚本、构建、NSH、安装、提权、服务启动或系统写入，不能作为跨平台通过证据。

## 第一轮 · 站点、授权和系统写入

### HLP04、HLP05、HLP06 · Windows 的不同触发来源

| 原版来源 | 可观察顺序与失败边界 |
| --- | --- |
| `src/render/components/Host/Hosts.vue:60–147`、`src/main/core/AppNodeFn.ts:700–766` | 系统路径来自 `WindowsHostsFile`。严格读取失败不能拿空内容覆盖。实际读取成功后 Ctrl/Cmd+S 提交全文，允许清空。保存失败保留草稿，写完才成功。手工全文替换无附带 DNS 刷新。 |
| `src/render/App.vue:139`、`src/render/util/HostStartupSync.ts` | 数据目录就绪后取当前站点再同步一次。失败不阻断其余启动流程，防止页面重挂多次同步。此处有前台调用，不能按“启动”一概套用退出权限。 |
| `src/render/util/Host.ts:14–47`、`src/render/components/Host/Tomcat/TomcatSiteSaveOperation.ts`、`src/main/core/MCPTools.ts:467` | 增删改成功后沿各自路径更新站点和服务，再异步同步 Hosts。同步失败不倒退已保存站点。Tomcat 与 MCP 需按真实调用另核，不能仅从普通站点表单推定覆盖。 |
| `src/render/components/Host/HostsSettingsController.ts:45` | 先等系统动作成功，再保存设置。偏好保存失败单独提示，不能再次写系统文件。 |
| `src/render/store/helper.ts:112–131`、`src/render/components/FlyEnvHelper/setup.ts:74` | 真正安装完成且就绪后重新取当前 write 与 ipv6，后者缺省 true。仅预检成功不补写。补写失败不否定安装，不重装或重放原业务。 |
| `src/main/Application.ts:1245–1350`、`src/main/core/ServerManager.ts:79–126` | 退出先关闭新请求入口并收束已接纳请求。清理直接读系统文件，与停服务并行，不依赖 host.json。没有变更则不写、不刷 DNS。失败记录后继续，结束后释放授权资源。 |

**合并规则。** 见 `src/fork/module/Host/index.ts:395–455,552–609`、`src/fork/Fn.ts:233` 和 `src/fork/module/Host/SystemHostsBlock.ts`。按站点收集主名和别名、排序并依登记顺序去重，排除空名、localhost、其子域、127.0.0.1 和 ::1。每项写 IPv4，按开关紧随 IPv6。开启时先尽力生成 `app.hosts.txt`，关闭时清理系统块并更新预览。完整托管块以 `#X-HOSTS-BEGIN#` 和 `#X-HOSTS-END#` 定界，保留块外内容。同一单块无变化不写，也不为写入提权。按 `src/shared/WindowsDnsRefresh.ts`，托管写入或清理真正变更后，用系统目录的 ipconfig.exe 和固定参数 /flushdns 普通启动，不经 shell，不等待完成或重试，刷新失败不影响已完成写入。

### HLP05 · 普通权限、UAC 与帮助程序

1. `AppNodeFn.ts` 严格读写仅对 EACCES 和 EPERM 转入受控处理。`src/fork/Fn.ts:290–319` 和 `src/main/utils/index.ts` 的自动与退出路径会在普通操作失败后进入工具封装。封装仍须走 `src/fork/Helper.ts:327–355` 和 `src/shared/WindowsPrivilegeOperation.ts:166–264` 的动作、路径和普通权限检查。普通文件成功不探测令牌，不启动 PowerShell。只有访问被拒且当前未提升才进入所选方式。其他错误保留原义。
2. `src/main/core/{IPCHandler,WindowsPrivilegeCoordinator,WindowsPrivilegeBridge}.ts`、`Application.ts:707`、`AppHelper.ts:460` 区分交互请求与后台。前台 `app-fork:host` 可共享首次选择，持久提交方式与 choiceVersion 后才放行。按所有者排队，等候中重查新选择，拒绝过期答复。已登记任务离线可按原路径恢复并等 10 秒。首次选择由业务准备，设置页手工修复另行负责，避免两次安装。设置切换 UAC 后即使停用当前 SID 的任务失败，仍保留新选择并单独告警。见 `src/render/components/Setup/WindowsElevationMethod/Controller.ts:125–155`。
3. 后台不突然弹首次选择或 UAC。退出清理有专门条件，可使用此前已确认的 UAC 或已确认且健康的帮助程序，不做新选择、恢复或安装。不得把退出清理例外推广至自动组控。任一方式执行结果未知时不得换方式重写。
4. 原版 Windows 文件动作为 `tools.readFileByRoot`、`tools.writeFileByRoot`。UAC 的 `src/shared/WindowsHelperFallback.ts:363,913,1945,2105` 和 Go 的 `src/helper-go/{main.go,module/tool.go,utils/whitelist.go}` 约束真实系统目录与路径链。授权等待之后重查重解析点及 junction。原因展示按 `src/shared/WindowsPrivilegeReason.ts:108` 仅提取目标路径。命令行、日志和弹窗不得携带正文。UAC 与按 SID、实例绑定的签名通道相互独立。

**新版去向与冲突。** 起点 `crates/application/src/composition.rs:229`、`src/modules/Hosts/{Toolbar,Module,SystemHosts}.tsx` 已有模块和系统 Hosts 入口。`crates/modules/hosts/src/{system_hosts.rs:257,writer.rs,split_dns.rs:107/294}` 缺 Windows 执行路径，`crates/application/src/lib.rs:80` 的启动同步仅在 macOS。核 `crates/modules/hosts/src/module.rs:149,303,329` 的构造、应用及退出，避免构造和启动各执行一次。Windows 可在现有受控编辑和同步接口内部接固定系统文件操作。不得公开任意工具、文件或脚本执行入口。原版通用写允许直接截断及临时复制，不能直接替代新版已有的确认与并发保护。

- 继承 `writer/unix.rs:104–253`、`system_hosts.rs`、`split_dns.rs` 的约束。预览、准备、确认或取消使用一次性 90 秒凭据，失败也消费。实际提交前复核文件身份、原始及结果摘要、站点修订和权限，拒绝链接、替身与多硬链接。Windows 使用对应文件身份及受控句柄，授权后仍校验。拒绝超 1 MiB、非法 UTF-8、NUL、破损标记，保持 BOM、换行和块外数据。待审旧记录不进自动写入。
- 原版会移除匹配的完整块。新版退出仅按当前拥有的回执清理，手工改块、外来块与其他数据根保留。安装补写不绕过既有确认或同根检查，不附带新分域 DNS 或证书信任。现有未具备的独立平台入口要单列待验。
- 反例应覆盖非 C 盘系统目录、空格和中文路径、无权限读取后保存、文件共享冲突、授权等待中替换父目录或切换站点、选择取消与迟到响应、签名键错配、管道提交后断连、同步无差异、退出时已有在途请求和未知所有权。分别断言授权次数、文件内容、设置结果、DNS 次数与任务回收。

**历史。** 原版 `6d56c61a` 跳过不变写入，`19ce1056` 增强幂等断言，`f84aed13` 涉及 Windows 权限分流和隔离。用 `git -C ../FlyEnv show f84aed13:scripts/hosts-idempotent-write-test.ts` 回读历史，同提交另查 `helper-install-hosts-retry-test.ts`、`startup-hosts-sync-test.ts`、`windows-privilege-routing-test.ts`、`windows-privilege-edge-test.ts`。已删除脚本需取删除前快照，不能把脚本存在等同实跑。

### HLP06 · Linux 证书与 PID

- 自动 SSL 有入口。`src/modules/Hosts/Page.tsx:20,564` 和 `crates/modules/hosts/src/store.rs:1009,1213` 可进入本地签发，`Module.tsx:177` 与 `certificates/{trust,registered}.rs` 的系统信任在起点限 macOS。原版 `src/fork/module/Host/SSL.ts:25,93,153` 的 `host.sslFindCertificate`、`host.sslAddTrustedCert` 和 `src/helper-go/unix_ca.go:23` 使用固定的 server/CA。新版实际为 hosts/certificates/authority。只能按已有签发或信任动作适配受管根、已登记公钥证书和指纹验证，不能上传私钥、任选目录或因安装完成即信任。对照 `linux_test.go:32`、`unix_ca_test.go`、`unix_business_test.go`，核同名异证、错误数据根和重复信任。
- PID 修复在新版起点没有对应共享目录调用方。原版 `src/fork/module/Base/index.ts:348–379,466` 启动前先普通写探测，尝试 0755 后再测，仍失败才调用无参 `tools.repairManagedPidDirectory`，完成后再测。`src/helper-go/linux.go` 仅允许受管 server/pid 并拒绝链接。新版按模块私有化 PID 与进程所有权。保留固定动作边界，禁止泛化到任意目录或每次启动递归改权。

## 第二轮 · 服务消费者与平台激活

### HLP06 · Linux 低端口与 Numa

原版 `src/fork/util/ServiceStart.ts:582–627` 仅对 Linux 明确支持的服务检查 `/proc/sys/net/ipv4/ip_unprivileged_port_start`，有效范围 0 至 65535，不可用回退 1024。只有正端口低于阈值才直接请求 `service.launchLowPort`。其余先普通启动，失败后仅看本次新增的 stderr，bind 或 listen 与 permission denied 或 operation not permitted 相距至多 300 字符才转一次帮助程序。不能拿旧日志、地址占用或配置错误触发。历史 `548e4c52`、`96a8f0bf`、`c1e56ebc` 及 `043533fa:scripts/linux-service-start-test.ts:134–174` 为对应线索。

起点 Linux 已正式注册 Nginx、Apache、Caddy、FrankenPHP 和 Tomcat。现有服务模块持有配置、日志、私有进程组和停止动作。允许在原签名动作内部适配各模块固定可执行文件、参数和工作目录。保留普通 UID、GID、附加组、仅 NET_BIND_SERVICE 及禁止获得额外权限。保留 `OwnedProcess`、`OwnedService` 的成员校验、退出回收与输出脱敏，避免泄露参数、环境、日志正文和继承无关描述符。核 Nginx 优雅退出、Tomcat 精确监听验证、私有组残留、早退、失联及 PID 复用。不得公开任意命令或裸 PID 停止接口，不确定是否已启动时不得再派发。

原版 `src/fork/module/Numa/{Ports,index}.ts` 的 server.bind_addr 支持单值、数组和 IPv6，缺省 53，API 5380。代理默认启用 80 与 443，DoT 默认启用 853，移动端仅显式启用才计入，默认 8765。探测失败返回空列表，交真实启动处理配置错误。启动参数仅配置路径，等待 500 ms，Linux 再按 10 次、每次 500 ms 核真实进程。对照 `8e757254` 与 `043533fa:scripts/linux-tomcat-numa-start-test.ts:122–187`。

**平台缺口。** `crates/application/Cargo.toml:63,84,87`、`composition.rs:905,910,936,941`、`crates/modules/{numa,pure-ftpd}/src/lib.rs` 和 `src/modules/{Numa,PureFtpd}/Module.tsx` 在起点同时限制两模块为 macOS。原版 `src/render/components/{Numa,FTP}/{Module.ts,aside.vue}` 有 Linux 入口和组控。仅保留 Go 动作或 MCP 名单不能覆盖业务。应从可复用的已安装版本、选中项、真实启动停止和组控接入。Numa 保留 `service.rs:34,68,117` 的配置修订、目录与私有组验证，适配 `crates/platform/src/process.rs` 的进程参数读取。不能把 `releases.rs:25` 的 macOS 包发给 Linux。独立下载目录、平台包发现等模块工作另核。

### HLP03、HLP06 · Pure-FTPd 和安装就绪

1. 原版 `src/fork/module/PureFtpd/{index,HelperInputs}.ts` 读二进制的 Software 标记探版本，不执行服务。按固定普通文件非阻塞读配置和用户库，每个最多 1 MiB，并受请求 JSON 预留 8192 字节限制。仅用户库 ENOENT 可按缺省处理。`ftp.start` 传 bin、config、users，`ftp.stop` 无参数，用户增删本地提交后 `ftp.refreshUsers` 传 users。另一个进程内 FTP 服务不使用这条链。
2. `src/helper-go/linux_ftp.go:23,58,80,107,128,180` 为每 UID 固定 `flyenv-pure-ftpd-<UID>.service` 和描述，限制可执行文件、保护配置和数据库。登录与 chroot 需要专属系统服务，不能套用普通低端口模型。systemd-run 使用 control-group、SIGINT、NoNewPrivileges，2 秒后确认 ActiveState 和 MainPID。Linux 还要核单元归属、ExecStart 与真实版本，普通账户可能读不到 root 进程的 exe。未知或冲突单元不得接管或按裸 PID 停止。
3. 新版保留 `crates/modules/pure-ftpd/src/service.rs:72,90,124,153` 的版本、二进制、PID 和任务所有权保护。结果未知保留停止中的跟踪。按[既有 FTP 后审](ftp-post.md)，仅本模块已核实运行时才刷新，停止态不派发，此处与原版提交后刷新有差异。Linux 还需审文件打开标志、`users/command.rs` 的 Mach-O 检查、网卡枚举和打开路径。不能仅去掉平台标记。
4. macOS 在起点有正式调用。核 `pure-ftpd/src/lib.rs:148–161`、`src/modules/PureFtpd/Module.tsx:87` 与在途公共 `src/bridge/index.ts`，若刷新错误统一映射为 ftpRefresh，明确未派发且帮助程序不可用的事件可能丢失安装提示。应同时保留本地保存成功及刷新警告，不回滚、不重放。反过来，`pure-ftpd/src/helper/wire.rs:65` 不能把畸形响应、请求键错配或业务失败一律变成不可用提示。见原版 `src/shared/AppHelperCheck.ts:291–310,387–393`、`src/fork/Helper.ts:278–296`。
5. 健康检查每次 3 秒，Linux 原版仅核签名版本，macOS 还验证健康、策略、UID、PID。新版保留对端校验及 macOS FTP v50、v51 兼容。业务等待 macOS 125 秒、Linux 30 秒。原版 `src/main/core/AppHelper.ts:51,414,446,513` 在真实终端结束后查就绪，仅不可达按 250 ms 至 2 秒间隔等待，最多 30 秒。`Application.ts:689` 的 Unix 数据目录重初始化尽力执行，Windows 不嵌套取得授权，随后再走对应补写。不能把启动安装进程当作就绪。

历史 `e771c376` 涉及版本探测缓存，`02efa6f5` 涉及 Unix FTP 输入。核 `043533fa:scripts/unix-ftp-input-test.ts:14–31` 以及固定提交 `src/helper-go/{linux_ftp_test.go:21/52/249,darwin_ftp_test.go:12/119,unix_compatibility_test.go:81/137,unix_business_test.go:237/253,linux_test.go:233/415}`。反例包括 FIFO、链接、越限输入、错误单元、账户提交后断连、同名外部服务、重复安装提示与迟到响应。

### HLP06 · 自动组控和 Windows 其他动作

原版 `src/render/components/Setup/AutoStartService/index.vue` 缺省关闭。`Aside/Index.vue:832–869`、`Aside/groupService.ts`、`StartupGroup/class/StartupGroupRunner.ts` 优先可见且非空的默认启动组，否则沿旧组控。未启用、禁用或当前组状态尚未就绪则等待，已运行则标记处理完毕。仅首次需要启动时执行。Unix 先发 `APP:FlyEnv-Helper-Check`，未成功静默 2 秒后再查，成功再组控。Windows 直接 `groupDo(false)`，不许后台首次选择、弹 UAC。手工与托盘不应额外套用该等待。核 `fc51bfce` 的托盘状态，以及 `043533fa:scripts/startup-group-test.ts:1179–1199`、`windows-privilege-edge-test.ts:186`。

新版 `src/app/AppShell.tsx:40` 起点只有预热，`src/modules/StartupGroup/{Power,Model}.ts` 和 `src/core/Module/{OwnedServiceControls,StartupTargets,ModuleInstalledItem}.ts` 有手工控制与目标解析，缺 autoStartService 正式监听和贯穿业务的非交互标志。可复用设置持久化、组状态和启动动作，须在退出时回收重试，避免等待期间已运行却被切换为停止。系统登录自启动 setAutoStartWin 为另一项设置。

Windows 可对照既有数据目录权限拒绝和 Hosts 读写接入。原版 `src/shared/Process.ts:277–289` 普通用户停止只尝试一次 taskkill，不能因失败改走 UAC 或帮助程序。专用进程工具另有检查。起点 `src/modules/Tools/Module.tsx:45` 与 `crates/modules/tools/src/system_env.rs:15,58` 的相应能力限 macOS。Windows 机器级 PATH 和环境、PowerShell 集成、登录自启、进程端口工具及自动证书信任未找到等价的正式业务入口。保留固定动作的适用范围，不能为凑齐通用通道而创建任意命令或跨模块的提权接口。

## 结论

前审允许在上述固定动作和原有保护内补接正式调用方。安装、首次选择、系统文件和服务启动分别结算，已完成的独立步骤保留。原版有入口而新版起点缺失的项目须逐一核对后续交付或差异记录，不能以平台过滤、未移植整个模块、仅有 Go 实现或通过单测认定完成。后审需用真实 diff、正式入口、同状态界面及分平台运行证据再判定。
