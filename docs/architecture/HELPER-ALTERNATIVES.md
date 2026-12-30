# FlyEnv 三端提权调查与去除常驻 Helper 方案

2026-12-26 · 决策参考，未改变产品默认值、权限或运行代码。

**建议去掉日常使用对常驻特权进程的依赖，保留按动作授权的能力。** Windows 已有这条路径。macOS 和 Linux 可以先让普通站点、用户目录、证书签发和自有进程独立运行。真正影响能否彻底删除 Helper 的是 Unix Pure-FTPd 的系统托管、Linux 低端口服务，以及用户是否接受系统写入和退出清理时再次授权。

| 目标 | 可以做到什么 | 代价 |
|---|---|---|
| 无常驻 FlyEnv Helper，允许短时提权（建议） | 普通窗口始终以用户运行。系统写入交给操作系统授权后启动的单次执行器，完成即退出 | 仍有少量特权代码。启动、停止、清理有时会分别询问，系统托管的 FTP 服务仍会运行 |
| 不另装任何 FlyEnv 特权可执行文件 | 普通功能照常。可由管理员在系统工具中配置 hosts、信任、端口和服务，FlyEnv 检查结果 | 无法保留所有自动操作。将同一程序以管理员模式重启去执行子命令，实质上仍有特权执行器，还扩大装载范围 |
| 全程零提权 | 单层 `shop.localhost:8080`、`localhost:8080` 或回环 IP 加端口，用户可写文件、普通进程、本地签发 | 不保证任意域名、机器级信任和环境变量、受限端口、跨用户管理、原版 FTP。外部管理员预配置也有成本 |

## 1. 如何判断旧版真的用了什么

基线为 [FlyEnv c39c72df](https://github.com/xpf0000/FlyEnv/tree/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src)，原版工作树干净，协议 v50。Rust 从 `793c0b0c920765683e463c1531a9408cc0525482` 及当时已有的未提交改动调查，含 Hosts UI、包管理和终端。本次只做源码、文档和非特权探针调查。下文旧版相对路径以该提交的 `src/` 为根。

从 [契约](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/helper-go/contract/helper-contract.json) 追到调用处、[TS 路由](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/Helper.ts#L319)、[Go 分派](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/helper-go/main.go#L838) 和最终系统动作。39 项中有 2 项健康检查、11 项历史禁用、3 项现无业务调用，余下 **23 个不同的活跃业务方法**。按平台重复计算，macOS 11 个、Linux 12 个、Windows 13 个。Windows 数字包含普通权限即可成功的路由，不能用来估算弹窗次数。

| 平台 | 安装、连接和授权发生在哪里 |
|---|---|
| macOS | `main/core/AppHelper.ts` 与仓库根 `static/sh/macOS/flyenv-helper-init.sh` 安装系统 launchd job。业务经认证 Unix socket 到 [darwin.go](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/helper-go/darwin.go) 固定分派。安装授权和之后每次调用是两件事 |
| Linux | `static/sh/Linux/flyenv-helper-init.sh` 安装、启用并启动系统级 `flyenv-helper.service`。从 [linux.go](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/helper-go/linux.go) 分派。Unix 两端都应以平台入口判断，不能把 main.go 余下的通用 switch 套到 Unix |
| Windows | `main/Application.ts` 在数据目录初始化前注册权限提供者。[WindowsPrivilegeOperation.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/shared/WindowsPrivilegeOperation.ts#L184) 校验后，机器级四种写入直接判断当前令牌，其余先普通执行。确有权限拒绝才按用户选择走独立 UAC 或计划任务启动的 Helper。已提升时可直接执行。选定方式失败不暗换另一种 |
| 三端维护 | `shared/AppHelperCheck.ts` 独立请求 `helper.version`、`helper.health`，安装、更新、恢复、停用属于维护成本。检查健康不会顺便信任 CA。去掉常驻端后仅保留实际所需执行器的身份与版本检查 |

### macOS 和 Linux

表内“走 Helper”指原版执行路径。只读查询能否改成用户态，取决于读取对象和所需可见范围。

| 用户动作与源码 | macOS | Linux | 新版处理建议 |
|---|---|---|---|
| 打开系统 Hosts、预览、DNS 模块读取。 `main/core/AppNodeFn.ts:683–714`、`fork/Fn.ts:312` | `host.readHosts` 取文本和摘要 | 同左 | 普通用户只读固定路径，保留大小、身份、编码检查。无权读取时显示不可读 |
| 手工保存全文。 `render/components/Host/Hosts.vue` → `fork/module/Host/UnixHosts.ts:29` | `host.replaceHostsContent` | 同左 | 预览后一次授权，提交时比对原快照。与自动块同步分开 |
| 站点写入、撤销同步、最后一条删除、退出清理。 `fork/module/Host/index.ts:395,552`、`main/core/ServerManager.ts:79` | `host.readHosts` 后按条目是否为空选 `host.syncManagedEntries` 或 `host.clearManagedEntries` | 同左 | 普通权限算差异，无变化跳过写授权。有变化仅更新完整标记块。退出仍须处理历史块 |
| 上述写入实际改变后。 `UnixHosts.ts:12` | `host.dnsRefresh` 执行 dscacheutil 刷新并向 mDNSResponder 发 HUP | 分派支持 resolvectl flush-caches，当前调用端只在 Mac 执行 | Mac 可在同一次授权完成，刷新失败单独告警。Linux 不新增刷新 |
| 站点自动 SSL。 `fork/module/Host/SSL.ts:23,93,153`、`helper-go/{unix,darwin,linux}_ca.go` | `host.sslFindCertificate` 查 System.keychain，缺失时 `host.sslAddTrustedCert` 导入固定 FlyEnv-Root-CA | 同两个方法，检查系统证书并按发行版更新 CA 目录和信任库 | 本地签发和可读查询使用普通权限。机器级信任单次授权，只传已核验的公开证书快照。取消后保留本地文件，下次重新查信任 |
| 服务 PID 目录不可写。 `fork/module/Base/index.ts:374` | `tools.repairManagedPidDirectory` | 同左 | 原版只修数据根下 server/pid 的 UID、GID、0755，再测可写。新目录由用户创建，遗留目录单次定点修复，禁止递归扩大权限 |
| Pure-FTPd 启停、运行中更新用户。 `fork/module/PureFtpd/index.ts:61,72,151` | `ftp.start`、`ftp.stop`、`ftp.refreshUsers`，系统 launchd job | 同三项，systemd 临时 unit 管整组进程 | 用户态读取配置和账户快照，系统侧校验、生成受保护数据库、托管和停止。详见第 4 节 |
| 查询端口占用、按端口结束前定位进程。 `shared/Process.ts:329`、`fork/module/Tool/process.ts` | 普通 lsof | `tools.getPortPids` 可查普通用户不可见的 fd，包括带 capability 的同 UID 进程 | 用户态优先。要完整归属且普通查询受限时单次只读授权。不可见不能报端口空闲。Unix 发信号仍是当前用户 |
| Web 服务低端口。 [ServiceStart.ts:582–631](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/util/ServiceStart.ts#L582) | 无该 RPC，按实际 bind 结果处理 | `service.launchLowPort` 限 Nginx、Apache、Caddy、FrankenPHP、Tomcat、Numa | 保留现有端口语义。按次给目标用户进程绑定能力，或让用户选择高端口。不要把所有服务以 root 运行 |

### Windows

[WindowsHelperFallback.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/shared/WindowsHelperFallback.ts) 也负责构造当前路由使用的受限动作。直接删掉整个文件会丢失校验逻辑。下表前四项属于明确机器级写入。

| 动作和入口 | 原版方法与实际效果 | 去掉常驻端后 |
|---|---|---|
| 切版本、写系统 PATH，`fork/util/PATH.win.ts:286` | `tools.setSystemPath` 含配套变量和可选原 PATH 比较 | 保留机器写 UAC、冲突检查，成功后失效缓存并通知。用户 PATH 会改变范围与优先级 |
| 别名，`fork/module/Tool.win/alias.ts:71` | `tools.setSystemEnv` 写机器级 FLYENV_ALIAS | 同上。仅当前终端注入环境可作为独立选项 |
| 自动 SSL，`fork/module/Host/SSL.ts` | `host.sslAddTrustedCert` 写 LocalMachine Root | UAC 导入公开根。CurrentUser 只覆盖相应用户，需另行选择 |
| 启动时数据目录访问失败，`main/utils/ServerPath.ts:37` | `tools.ensureFlyEnvDataDirectory` 建立或恢复原用户对目标目录的 ACL | 正常用户目录无需恢复。旧目录按原 SID 定点授权，避免用凭据提示中另一管理员的目录 |
| 系统 hosts 编辑、同步、退出清理、DNS 读取、PHP 配置、文件编辑及二进制保存，`fork/Fn.ts:290–335`、`main/core/AppNodeFn.ts:551,725,757`、`main/utils/index.ts` | `tools.readFileByRoot`、`tools.writeFileByRoot`、`tools.writeBufferBase64ByRoot`。Windows hosts 走文件路径，无 Unix 专属 RPC | 保留普通读写和访问拒绝分流。受保护文件按资源校验后 UAC。hosts 收敛到专用动作。DNS 刷新由普通 ipconfig /flushdns 尽力启动，无新增 UAC |
| 删除旧配置、扩展、PATH 链接及 PID 目录恢复，`fork/Fn.ts:335`、`Base/index.ts:384` | `tools.rm`，含普通删除失败后的路径 | 优先用户态，按业务限定删除目标并复查 junction。Windows 有删除重建分支，不能照搬 Unix chown |
| Shell 初始化，`Tool.win/init.ts:195` | `tools.installFlyEnvPowerShellIntegration` 写脚本和发现的各 PowerShell profile，Git Bash 独立处理 | 用户可写则直接完成，按目标保留部分结果，受限才 UAC |
| 登录自启，`main/core/AppNodeFn.ts:383` | `tools.setAutoStartWin` 创建或删除用户计划任务，RunLevel 0 | 先普通令牌，权限不足再 UAC。与 Helper 的提权任务分开迁移 |
| 查端口及工具箱结束占用者，`shared/Process.ts:330`、`Tool.win/process.ts:81` | `tools.getPortPids`、`tools.killPorts`。只结束被确认的监听者 | 普通查询和停止优先。授权前后核对端口、PID 和创建时间。常规服务停止已用普通 taskkill，失败直接返回 |

### 容易多算和漏算的入口

- 契约检查器未识别 `UnixHosts.ts:63–65` 三元表达式中的同步和清理，也不统计独立健康请求。反向核对后，Windows 的 `tools.processListWin`、`tools.getSystemPath`、`tools.kill` 有接口，未找到当前业务直接调用。不要将所有进程查看、终止和 PATH 读取算作提权。
- 11 个 `legacy-disabled` 为 `tools.{processList,chmod,ln_s,runScript,removeLoginItemMac}`、`mariadb.macportsDirFixed`、`mysql.macportsDirFixed`、`redis.logFileFixed`、`php.iniFileFixed`、`mailpit.binFixed`、`rabbitmq.initPlugin`。仍有两处残留调用。Windows PHP 复制 ini 失败尝试 iniFileFixed 和 chmod 并吞错，现代权限动作不支持它们。ServiceStart.ts:213 留有 root 脚本分支，Unix 分派不接受。应验证实际 ini 可用性，避免恢复通用 root 脚本或 777。
- 原版 `ModuleCustomer/index.ts:122`、`LanguageProject/index.ts:198` 和 `fork/util/MacTerminal.ts` 的用户指定 sudo，以及 Rust [MacPorts 终端操作](../../crates/core/src/package_manager/catalog/port-change.sh)，在 Helper 之外。删除 Helper 对这些提示没有作用。

## 2. 不写 hosts，站点能否自动指向本地

**可以，先试 `http://shop.localhost:8080`。** 让 Web 服务监听回环端口，注册 `shop.localhost` 和 `api.localhost` 两个虚拟主机，按 HTTP Host 分发到不同站点。HTTPS 还需 SNI、匹配域名的 SAN 和客户端信任。使用已有 Nginx、Apache、Caddy 或 FrankenPHP 的虚拟主机能力即可。同一地址和端口只交给一个前端监听，多个独立服务可选不同端口。域名解析不会自动提供 80/443、HTTPS 或代理。

这是已有产品行为的延伸。[原版 #700 分支](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Host/index.ts#L395) 和 [Rust 条目生成](../../crates/modules/hosts/src/system_hosts.rs#L36) 都跳过 localhost、其子域、127.0.0.1 和 ::1。旧版即便新列表为空也可能先读再清历史块。若直接跳过整个同步过程，会遗留上次的映射。建议先读、算差异，确认无变化才跳过授权。不要自动改名已有站点或删掉别名。

| 选择 | 是否改系统 | 适用边界 |
|---|---|---|
| `localhost:8080`、`127.0.0.1:8081`、`[::1]:8082` | 否 | 离线最直接。不同端口是不同源，Cookie 不按端口隔离。IPv6 优先时检查是否也监听 ::1 |
| `shop.localhost`、`api-shop.localhost` | 支持该解析的客户端无需改 | [RFC 6761 §6.3](https://www.rfc-editor.org/rfc/rfc6761.html#section-6.3) 覆盖所有层级，解析库使用 SHOULD。浏览器、OS、语言运行时、VPN 和代理路径应分别验证。建议优先单层 |
| `shop.test`、自定义域名、已有 OAuth 回调域名 | 需要现成解析、hosts 或本地 DNS | [.test 保留作测试](https://www.rfc-editor.org/rfc/rfc6761.html#section-6.2)，无自动回环保证。[.local 用于 mDNS](https://www.rfc-editor.org/rfc/rfc6762.html#section-3)。hosts 只支持枚举名称，不能写通配记录 |
| 自有公网域名的泛解析指向 127.0.0.1，或类似 ddev.site 的服务 | 正常解析时无需改 | 可支持多层域名。离线、DNS 重绑定保护、企业网络和第三方可用性会影响结果，项目名可能进入外部 DNS。未经决策不加外部依赖 |
| 本地 DNS 处理专用后缀 | 通常需一次设置系统解析，另需运行 DNS 服务 | 可支持大量站点、Park 和通配。macOS 可按后缀配置 resolver。Linux 取决于 resolved 等实际后端，Windows 需匹配系统 DNS 策略。避免接管全部 DNS |
| 只给某个客户端指定地址 | 否 | 如 `curl --noproxy '*' --resolve shop.test:8080:127.0.0.1 http://shop.test:8080/`。适合测试并保留 Host，不会让其他客户端也能解析 |

[现有 Rust DNS 模块](../v1/modules/dns.md) 绑定 UDP 53，站点规则使用首选本机 IPv4，具有局域网用途。启动它不会自动变更操作系统解析顺序。手机、容器、虚拟机访问 localhost 指向各自的回环；跨设备测试需可达的主机地址、明确的监听范围和防火墙策略。不要为解决本机访问自动对局域网开放服务。

### 本机复验

在当前 Darwin arm64 环境，用 Python 的系统解析接口查询，另开仅监听 127.0.0.1 的临时 HTTP 服务，返回收到的 Host。只对全部地址均为回环的名称直接发请求。没有改 hosts、DNS、证书或系统权限。

| 名称 | getaddrinfo 实际结果 | HTTP 结果 |
|---|---|---|
| localhost | 127.0.0.1、::1 | 只查解析 |
| shop.localhost | 127.0.0.1 | 普通 Python HTTP 客户端收到 `shop.localhost:55547` |
| api.shop.localhost | 198.18.0.10 | 未直连。curl 指定回环后正确收到原 Host 和端口 |
| shop.flyenv.localhost | 198.18.0.11 | 同上 |

这组结果只证明当前网络环境存在层级差异。未定位代理或解析器成因，也不能外推给所有 macOS 或浏览器。强制地址成功只验证 HTTP 路由。实际部署遇到非回环答案时，先提示解析异常，不向该地址发送项目请求。可在三端切换离线、VPN、系统代理后重复以下只读探针。

```python
import socket
for host in ("localhost", "shop.localhost", "api.shop.localhost", "shop.flyenv.localhost"):
    try:
        print(host, sorted({row[4][0] for row in socket.getaddrinfo(host, 8080)}))
    except OSError as error:
        print(host, error)
```

## 3. 开源工具怎样划分权限

| 项目和一手资料 | 实际做法 | FlyEnv 可借鉴之处 |
|---|---|---|
| [Vercel Labs Portless](https://github.com/vercel-labs/portless#readme) | 用命名的 .localhost 地址和本地代理。当前 README 默认 HTTPS 443，首次安装本地 CA 在 macOS/Linux 可能询问 sudo | 免 hosts 与免信任授权分开。复用已有 Web 服务器，先验证高端口 HTTP |
| [DDEV 网络文档](https://github.com/ddev/ddev/blob/main/docs/content/users/usage/networking.md) · [维护者说明](https://ddev.com/blog/ddev-name-resolution-wildcards/) | ddev.site 泛解析配合按主机名路由。解析受阻或自定义域名需要时，用专用 ddev-hostname 经授权改 hosts | 限定系统写入范围。公网解析不能作为离线保证，也不应默认借用对方的域名 |
| [Laravel Valet 的 DnsMasq.php](https://github.com/laravel/valet/blob/main/cli/Valet/DnsMasq.php#L95-L126) | 为 TLD 写 IPv4/IPv6 规则，并在 macOS /etc/resolver 下配置后缀解析 | 多项目共用一次配置，代价是系统文件、常驻 DNS 和停用清理。适合另选的高级模式 |
| [mkcert](https://github.com/FiloSottile/mkcert#readme) | 本地 CA、签发及安装信任分开管理，区分系统、Firefox 和运行时信任，分发公开证书即可 | 不向特权侧传 CA 私钥。仅某工具需要 HTTPS 时可使用该工具的 CA 文件选项 |
| [PowerToys Hosts](https://learn.microsoft.com/en-us/windows/powertoys/hosts-file-editor) · [仓库配置](https://github.com/microsoft/PowerToys/blob/main/doc/dsc/modules/Hosts.md) | 可用只读方式打开，管理员模式可编辑，提供备份机制 | 保留无权时的可读体验。FlyEnv 可进一步把特权限制在提交动作，备份策略另作决策 |

### 3.1 EnvKit、FlockPHP、Yerd 专项对照

**三个项目都保留了特权操作。** 差别在于何时授权、授权的结果保存在哪里，以及后续新增一个站点还要不要改系统。重点看一台新机器完成配置后，再添加第二个 `api.test` 站点的成本。

| 项目 | 第二个站点如何解析 | 哪些东西需要长期存在 | FlyEnv 最值得借鉴的部分 |
|---|---|---|---|
| EnvKit | 由受限程序更新 hosts 托管块。无法从公开材料确定每次弹窗次数 | 用户态后台进程、hosts 条目和信任配置。特权进程驻留时间未证实 | 将系统写入限制到具体资源，适合继续支持自定义域名 |
| Flock（FlockPHP） | macOS/Linux 用已设置的后缀 DNS。Windows 还有 hosts 服务同步已登记名称 | 用户态守护进程、后缀解析配置。Windows 通常另装 LocalSystem 服务，Linux 注册系统 unit | 一次配置专用后缀。Linux 低端口权限定向授予一个服务 |
| Yerd | macOS/Linux 由内置 DNS 回答后缀内新名称。未配置解析时单靠高端口无法解析 .test | 用户态 yerdd、解析配置。选择标准端口时可能有 launchd 转发任务或文件能力 | 把解析、信任、标准端口拆开，按需修复，单次特权程序执行后退出 |

#### EnvKit 1.0 · 保留 hosts，缩小写入范围

[官方安全说明](https://envkit.net/security) 和 [发行仓库 8144225d](https://github.com/Env-Kit/envkit-releases/blob/8144225d3f634b1d038aa3c46061ae379e22ecf9/README.md#L392) 是本轮依据。项目免费但应用源码未公开，不能把以下声明当作执行端代码审计结果。

- 普通账户运行主程序。独立 envkit-helper 通过 Windows UAC、macOS 管理员提示或 Linux pkexec 获权。Linux polkit 规则指向固定安装路径。Windows 安装阶段还处理旧版提升进程遗留的服务和数据目录权限。
- 只写或清自己的 hosts 块，每站点一条 IPv4 映射，Mac 还写 ::1。只接受限定后缀，拒绝公共后缀等目标。Windows 首次改动有备份。FlyEnv 现有全文编辑和自定义域名能力更宽，直接照搬会拒绝一部分已有输入。
- 安装本地 CA，按精确指纹撤销。Linux 为 Web 服务生成 root 所有、带 CAP_NET_BIND_SERVICE 的副本。适配到多版本 FlyEnv 时还需管理副本与原包版本、更新和卸载的一致性。
- [macOS 卸载脚本](https://github.com/Env-Kit/envkit-releases/blob/8144225d3f634b1d038aa3c46061ae379e22ecf9/install.sh#L253-L255) 仍提示先在应用里清除 Helper、/etc/resolver/test 和 hosts。安全说明描述逐站写 hosts，脚本不足以证明当前版本默认使用通配 DNS。应把系统清理安排在删除执行器之前。

#### FlockPHP · 三端用了三种不同的系统集成

核对 [flock-php/flock c01360d5](https://github.com/flock-php/flock/tree/c01360d500d664e0e476ef734f767b1d2a6913d8)。[产品介绍](https://flockphp.com/docs/introduction) 强调内置 DNS。Windows 源码还包含一条实际维护 hosts 的路径。

- **macOS** 用用户 LaunchAgent 运行 daemon。安装检查 `/etc/resolver/<后缀>`，内容不匹配才提升执行 privileged-setup，转到回环 DNS，默认端口 53535。CA 在当前用户登录钥匙串中信任，仍有系统授权交互。HTTP/HTTPS 默认 80/443，任一低于 1024 时取消显式 127.0.0.1 绑定。此做法改变监听范围，不能作为 FlyEnv 保持仅本机可访问的等价方案。见 [安装和信任](https://github.com/flock-php/flock/blob/c01360d500d664e0e476ef734f767b1d2a6913d8/internal/cli/install_darwin.go#L258-L304)、[端口默认值](https://github.com/flock-php/flock/blob/c01360d500d664e0e476ef734f767b1d2a6913d8/internal/config/config.go#L251) 和 [监听选择](https://github.com/flock-php/flock/blob/c01360d500d664e0e476ef734f767b1d2a6913d8/internal/daemon/daemon.go#L1027-L1032)。
- **Linux** 配置 [systemd-resolved 专用路由域](https://github.com/flock-php/flock/blob/c01360d500d664e0e476ef734f767b1d2a6913d8/internal/dns/resolved.go#L15-L27)，写系统信任库。系统级 flock@.service 以指定用户运行，用 AmbientCapabilities 授予低端口绑定权。polkit 放行当前用户自己实例的 start、stop、restart。日常操作减少提示，但依赖 systemd 和 resolved。见 [服务模板和授权规则](https://github.com/flock-php/flock/blob/c01360d500d664e0e476ef734f767b1d2a6913d8/internal/cli/install_linux.go#L186-L302)。
- **Windows** 安装时写 NRPT 名称解析策略，把后缀送往 127.0.0.1:53，导入机器根证书。另装 FlockHosts 服务，用户 daemon 写 hosts.txt，LocalSystem 侧仅接受安装时指定后缀并固定映射到 127.0.0.1。正常流程也会同步清单。系统策略阻止 Helper 时还能依赖 DNS 规则，组策略或端口冲突另需诊断。见 [安装](https://github.com/flock-php/flock/blob/c01360d500d664e0e476ef734f767b1d2a6913d8/internal/cli/install_windows.go#L34-L47)、[服务边界](https://github.com/flock-php/flock/blob/c01360d500d664e0e476ef734f767b1d2a6913d8/internal/hosts/hosts.go#L1-L10) 和 [同步逻辑](https://github.com/flock-php/flock/blob/c01360d500d664e0e476ef734f767b1d2a6913d8/internal/daemon/daemon.go#L1367-L1386)。因此不能据此承诺 Windows 的所有客户端只靠 NRPT 就够用。

#### Yerd · 用户态守护进程与一次性提权分开

核对 [forjedio/yerd 666ee842](https://github.com/forjedio/yerd/tree/666ee842c1698e8865b4ce68c0260befba0d5cf9)。本轮适用 macOS 和 Linux，Windows 尚在计划中。其 [权限指南](https://github.com/forjedio/yerd/blob/666ee842c1698e8865b4ce68c0260befba0d5cf9/docs/guide/elevation.md) 将 trust、resolver、ports 设为可分别执行的动作。GUI 用 [pkexec 或 macOS 系统提示启动 CLI](https://github.com/forjedio/yerd/blob/666ee842c1698e8865b4ce68c0260befba0d5cf9/apps/yerd-gui/src-tauri/src/elevate.rs#L1-L15)，CLI 再组织 [单次 yerd-helper](https://github.com/forjedio/yerd/blob/666ee842c1698e8865b4ce68c0260befba0d5cf9/bin/yerd-helper/README.md) 操作。评估权限范围时还要包含提升后的 CLI。

- **DNS** 默认回环 1053。先查监听健康，再改系统解析，避免将整个后缀导向失效端口。macOS 写专属 resolver。Linux [识别 resolved 或 NetworkManager + dnsmasq](https://github.com/forjedio/yerd/blob/666ee842c1698e8865b4ce68c0260befba0d5cf9/bin/yerd-helper/src/ops/resolver.rs#L45-L112)，不支持的环境明确返回错误。
- **端口** 默认 80/443，无法非特权绑定时有 [8080/8443 回退配置](https://github.com/forjedio/yerd/blob/666ee842c1698e8865b4ce68c0260befba0d5cf9/docs/reference/configuration.md#L135-L146)。macOS 可安装 [launchd 套接字转发任务](https://github.com/forjedio/yerd/blob/666ee842c1698e8865b4ce68c0260befba0d5cf9/crates/yerd-platform/src/pure/launchd_ports.rs#L1-L15)，由系统占住回环低端口，来连接时以原用户启动 yerd-forward，转到高端口。Linux [给 yerdd 设置文件能力](https://github.com/forjedio/yerd/blob/666ee842c1698e8865b4ce68c0260befba0d5cf9/bin/yerd-helper/src/ops/setcap.rs#L12-L21)，更换二进制要验证授权是否保留。
- **信任** CLI 提供系统信任操作。macOS GUI 有专门的 [用户信任实现](https://github.com/forjedio/yerd/blob/666ee842c1698e8865b4ce68c0260befba0d5cf9/apps/yerd-gui/src-tauri/src/mac_trust.rs#L1-L15)，在有桌面会话的进程中复核实际证书字节、写登录钥匙串并调用 Security.framework，保留系统确认。FlyEnv 若采用这条路径，应区分当前用户和全机信任。

### 3.2 对 FlyEnv 方案的调整建议

**优先验证 Yerd 的分项授权方式，保留现有站点模型。** 对仅需本机访问的用户，单层 .localhost 加可用端口仍然最省配置。对大量 .test 或 Park 站点，优先验证 Flock/Yerd 的后缀 DNS 方案。再为原有任意别名、指定 IP 和全文编辑保留按次授权写 hosts。三者可共存，用户原有选择不应被静默改写。

验证后缀 DNS 时，用独立的回环高端口试验，避免改动现有面向局域网的 DNS 模块。先直接查询临时解析器，再经系统 API、浏览器和 CLI 验证，最后新增第二个站点并检查 hosts 和系统解析配置均无变化。验证退出、异常退出、重启、卸载及其他工具已占用 .test 时的恢复。已有 resolver 或 NRPT 规则不能直接覆盖。Windows 需额外验证 53 端口和受管策略。

三个项目的低端口方案都依赖各自的服务拓扑。FlyEnv 允许多版本、多服务器独立运行，建议先保留按实例授权作为 Linux 基线，另测 Flock 的受限 unit。若考虑 Yerd 式转发，需验证原始客户端地址、端口冲突及后台生命周期。三者均未提供可直接替换 FlyEnv Pure-FTPd、跨用户端口查询或历史 PID 目录修复的等价证据。

本节依据上述固定提交、公开说明及安装脚本静态核对。未安装或执行第三方产品，未测试其系统配置、实际弹窗次数或卸载结果。

## 4. Rust 侧如何落地

### 4.1 把按次授权放在平台边界

建议各业务模块继续决定操作对象、是否有差异和成功条件。Rust 宿主只协调授权、执行、取消及结果核对。TSX 传已登记对象和确认票，禁止传任意管理员命令、路径或环境。不要让插件、终端、完整 GUI 或下载的软件包继承管理员权限。

| 平台 | 优先验证的方案 | 约束 |
|---|---|---|
| Windows | 复用旧版权限选择与验证语义，用 [ShellExecuteEx 的 runas](https://learn.microsoft.com/en-us/windows/win32/shell/launch) 启动签名的一次性执行器，认证管道返回结果 | 请求绑定原用户 SID、单次随机标识和目标快照。拒绝、凭据切换、文件占用分别处理。用户级信任与 [LocalMachine](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/local-machine-and-current-user-certificate-stores) 分开 |
| Linux | GUI 优先验证 [polkit / pkexec](https://distributions.freedesktop.org/software/polkit/docs/master/pkexec.1.html) 加系统安装、root 持有的固定程序。无认证代理时可提供可见终端 sudo 路径 | 只执行明确动作，不能把用户可替换的 AppImage 内脚本当系统程序。缺 polkit、systemd 或发行版 CA 工具只影响对应能力。不要由 GUI 收集密码 |
| macOS | 首先验证可见终端 sudo 调用签名、受保护、固定参数的单次工具。需要图形提示时可评估 [AppleScript 管理员授权](https://developer.apple.com/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_cmds.html) 仅启动固定工具 | 不拼接用户内容。需实测分发签名、公证、交互和取消。Apple 已弃用 [AuthorizationExecuteWithPrivileges](https://developer.apple.com/documentation/security/authorizationexecutewithprivileges)，高频系统操作可评估 [SMAppService](https://developer.apple.com/documentation/servicemanagement/smappservice) 按需启动，仍属安装 Helper，不满足严格删除目标 |

一次操作的顺序建议为普通权限预览 → 确认具体变更 → 操作系统授权 → 特权端重新核对对象 → 一次提交 → 回读实际结果。执行器仅接受与本次请求绑定的有界数据，使用可信安装路径和固定系统工具，清理继承环境及文件描述符。系统授权只证明允许提升，仍须验证调用来源、数据根、操作和目标。拒绝或取消时不切换授权方式。提交后失联先查询结果，不能盲目重放。

### 4.2 四个会影响兼容性的细节

**Hosts 和退出。** [当前写入器](../../crates/modules/hosts/src/writer/transport.rs) 连接专用 hosts-v1.sock，[确认协议](../v1/modules/unix-hosts-writer.md) 绑定同一会话和 90 秒单次票。正式签名适配端仍待交付，旧版 socket 存在不代表 Rust 已获授权。改成按次执行时，需设计等效的会话绑定，例如普通态预览绑定文件身份和内容，用户确认后在已认证的单次会话内重新准备、对照并提交。若授权发生在准备之前，应评估取消预览也会弹窗的问题。保留原始摘要、设备和 inode、站点快照、结果摘要、符号链接和 ACL 防护，锁内复核并原子发布。冲突重新预览。

退出先收口在途写入，再检查完整托管块。原版 Windows 主动退出可请求已选 UAC，取消会记录失败并继续退出，见 `main/Application.ts:1314–1331`。如果用户要求静默退出且必须清理受保护文件，单次授权过期后无法同时保证两者。可选按次询问，或保留极窄的系统托管能力。改成下次启动处理会延长残留时间，需明确批准，不能把清理失败记为成功。

**HTTPS。** [Rust 证书模块](../../crates/modules/hosts/src/certificates.rs) 已有签发与 macOS 信任检查，[验收记录](../v1/modules/site-certificates.md) 区分真实信任和文件存在。优先沿用这条边界。安装前展示公开根指纹和作用域，完成后按同一证书及目标客户端验证。支持仅对指定客户端加载公开 CA，例如 curl 的 --cacert。系统级导入和卸载需明确授权，撤销时只操作确认归属的证书。同名不等于同一根。不要以关闭 TLS 校验代替信任。

**Linux 低端口。** 沿用原版 [linux_service.go](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/helper-go/linux_service.go#L65-L73)。依据[当前网络命名空间阈值](https://docs.kernel.org/networking/ip-sysctl.html#ip-variables)判断已知端口，读取失败原版按 1024。未知配置仅在本轮新增日志确认 bind/listen 权限失败时才走特权路径。端口占用、配置错误不要申请权限。短时启动器按原 UID/GID 和受限参数给服务 CAP_NET_BIND_SERVICE，验证执行器退出后服务仍能工作、PID 归属和停止链完整。不要全局调低阈值或给每个下载版本永久 setcap。可另选高端口或单一前置代理，但代理本身仍要绑定低端口。[systemd socket 激活](https://www.freedesktop.org/software/systemd/man/latest/systemd.socket) 要求服务支持接收监听描述符，不能通用替换这六种启动方式。

**Pure-FTPd。** [Rust 客户端](../../crates/modules/pure-ftpd/src/helper/wire.rs) 和 [FTP 记录](../v1/modules/ftp.md) 当前依赖已授权的 macOS v50 端点。旧版 [Linux FTP](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/helper-go/linux_ftp.go#L163) 明确设置 `PartOf=flyenv-helper.service`。删除 Helper 前要重定服务生命周期，不能只改 RPC。建议验证按次授权创建或停止固定 launchd job / systemd unit，运行时刷新数据库单独授权。保留受信二进制、配置白名单、受保护的用户库、按用户隔离、实例身份、整组退出及失败回滚。账户文件已提交而刷新失败时保留本地结果并报告尚未生效。换成高端口不能解决账户切换、隔离和服务所有权。若要求完全无系统服务，应继续保留现方案待决定，或单独评估不同 FTP 后端的兼容性。

## 5. 建议顺序和验收

1. **先打通无授权的正常路径。** 干净安装且没有旧 Helper 时，站点列表、普通端口起停、Hosts 预览、本地签发可独立验证。用两个站点返回不同内容，分别验证 HTTP Host、HTTPS SNI、IPv4/IPv6、浏览器和命令行。检查无历史块时零系统写入、零授权。现有自定义域名、端口和开关保持原值。
2. **先用 Windows UAC 和 Unix hosts 验证按次模型。** 覆盖拒绝、取消、并发外部修改、同内容换文件、断连、权限失效、切换用户、退出清理、刷新失败。确认无变化不写、块外数据与权限不丢、成功写入不重放。再逐项接入 CA、目录恢复、Windows 环境及端口工具。检查 PATH 并发修改、PID 复用和同名不同根。
3. **单独验证 Linux 低端口和 Unix FTP。** Linux 覆盖阈值两侧、端口占用、不可见 fd、六种服务、执行器退出后重启及停止。两端 FTP 验证启动、运行中改账户、崩溃、更新、重启、停止和卸载，确认无遗留特权进程和错误归属。
4. **最后处理旧安装。** 盘点旧 launchd、systemd、Windows 计划任务、在管 FTP、托管块和 CA。验证新版可独立工作再考虑停用。保留仍由旧 FlyEnv 使用的资源，不能静默复用旧密钥、移除共享服务或删除已信任根。回退时避免新旧双方同时写 hosts 或管理同一服务。

需要产品决定的三点是是否接受短时特权程序、是否允许退出时再次授权、是否保留原版系统级 FTP。建议先选“允许短时执行、保留既有清理与 FTP 语义”，等三端实测后再决定能否移除最后的常驻组件。改默认域名、自动改端口、引入公网 DNS、降低信任范围或新增常驻代理均未纳入现有迁移要求。

### 调查复现与未验范围

在当前仓库旁的原版工作树执行下列检查。契约检查实跑通过，输出 39 项及 13 项未识别调用警告，已按第 1 节复核。历史参考 `26f18f30` 的 localhost 过滤、`96a8f0bf` 的 macOS 授权收敛及 `335beab3` 的进程相关变动。后续回归可从原版 `src/helper-go/{unix_hosts,unix_ca,linux_rpc,darwin_ftp,linux_ftp}_test.go` 和 `scripts/windows-helper-confirmation-test.ts` 开始。

```sh
cd ../FlyEnv
git rev-parse HEAD
node_modules/.bin/tsx scripts/helper-contract-check.ts
rg -n 'Helper\.send|syncManagedEntries|clearManagedEntries|lowPortService:' src/{main,fork,shared,render}
rg -n 'dispatchDarwin|dispatchLinux|CAP_NET_BIND_SERVICE|PartOf=' src/helper-go
```

本次未安装、删除或启动 Helper，未执行真实提权、系统写入、CA 导入、FTP、低端口或 Windows/Linux 实机测试。未运行 Rust 产品回归。第三方项目链接反映调研时上游做法，不构成新增依赖或已验证的跨平台承诺。
