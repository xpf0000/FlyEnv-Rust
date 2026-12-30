# FlyEnv 帮助程序

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d。原版干净，新版已有未提交包管理、终端、桥、通知、文档及其他页面工作。保留这些改动。原版对照命令见 tests/parity/verify-original-renderer.py --views helper。原版与新版设置页外围其余设置项已有差异，本次只改帮助程序。启动自动组控已接入原偏好。单独点击的手工组控沿用原有入口。

## 所有者与终态

六项行为按[设置、手动安装、业务确认和站点补写](../migration/helper/lifecycle.json)、[Windows 权限](../migration/helper/windows.json)和[受控业务](../migration/helper/consumers.json)分卷。各项使用起点处的独立前审 ID。下文记录平台差异，[双向检查](../evidence/macos/helper.md#双向检查对应的未提交工作区)只覆盖已实际观察的范围。 三端执行结果、未验项和检查命令见[复核表](../evidence/helper-checks.md)。

- HLP01 设置末行。macOS 只查已装服务，健康不接管其他根、不安装、不补写；Linux 直接进入维护。终端显示期间禁止重入。原版 Setup/Common、Setup/FlyEnvHelper。
- HLP02 手工安装。全窗控制器持有显示与输入，Rust 固定程序、参数、当前 UID、根、签名和会话，退出回收。终端独占到退出且验活。失败停止并释放，成功保留终端至关闭。原版 AppHelper.installInTerminal、96a8f0bf 及删除前 043533fa 的 helper-terminal-pty-test.ts。 [终端显示和输入](helper-terminal.md)单列真实 XTerm、回放和命令回显差异。
- HLP03 业务确认。业务已失败时不重放。确认前不安装。自动安装由应用单飞，先检查，失败才授权；进度可单独关，结果超时 300 秒。取消静默，受保护错误仅诊断，其余 Unix 回退手工终端。复查只重试未连接，最长 30 秒。原版 Helper.ts、store/helper.ts、739b3b9b、6fe1e4df、f84aed13。
- HLP04 安装后由站点所有者按现有偏好与回执同步。失败另报，不撤销安装。不让补写请求再次授权。保留 v51 的 UID、根、托管块与签名保护。既有站点自动 SSL 与 DNS 明确安装路径保留。
- HLP05 Windows 设置与首次选择由应用持有，以原用户 SID、选择版本及 revision 标识，选择、安装、停用各有终态。选 UAC 后停用失败不回滚。原版 WindowsElevationMethod、WindowsPrivilegeCoordinator。
- HLP06 受控业务沿用 helper-go 固定分派，平台差异见 docs/architecture/HELPER-ALTERNATIVES.md 的原版清单。原版 v50，迁移起点为已带站点扩展的 v51。macOS 仍用 v51，Linux 和 Windows 使用 [v52](../../../helper-go/README.md#原生协议和跨平台验证)，避免将缺少新增受控操作的旧实例误判为已就绪。保留既有兼容、未知副作用不得重放和已关闭的历史通用提权入口。

### HLP02 macOS 归档和安装

见[安装前审](../reviews/helper-macos-enrollment-pre.md)与[验证和复测](../evidence/macos/helper.md#macos-安装资源)。对应原版 `AppHelper.ts`、`src/helper-go/build.sh`、`build/afterPack.ts` 和 `configs/electron-builder.ts`。调试入口与归档共用 Darwin 12.0 部署目标，按 Apple Silicon 和 Intel 构建，开启原生 ACL 与扩展属性支持。归档只操作副本，检查实际架构、标识和签名。安装脚本和 plist 由程序内嵌，与宿主一起封签。

服务仍叫 `com.flyenv.helper`。按照 [Apple 的宿主关联机制](https://developer.apple.com/documentation/servicemanagement/updating-helper-executables-from-earlier-versions-of-macos) 和本机 `launchd.plist(5)`，原版关联其应用标识，迁移后关联 `nsh.json` 的 `com.flyenv.native.poc`。保持现有 v51 和团队约束。正式版验证应用、协议和私有副本，不回退到开发版。调试版明示本地签名，复核编译期摘要。两条路径只向私有目录复制程序、脚本和作业定义，清理继承权限与隔离标记，退出或中断回收。查询和退旧失败不得写策略，旧服务消失且旧 PID 退出才可换策略。安装和注册失败保留真实状态。

### HLP03 授权仍在等待时

macOS [图形授权](helper-macos-prompt.md)使用原版提示名称和图标，构建时封装固定命令。保留 [P1 至 P3](../reviews/helper-macos-prompt-pre.md) 的取消及真实结果分流。提示小程序和常驻服务分别验签。调试签名不满足正式发行条件。

按[独立复核](../reviews/helper-linux-followup-post.md)重查原版。计时从用户确认后开始。原版 `render/store/helper.ts` 到 300 秒移除当前 IPC 监听。Unix 的 `shared/Sudo.ts` 此时仍在等待操作系统答复。`AppHelper.ts` 以安装任务决定是否广播业务询问，图形请求可共用同一次任务。前台计时结束后仍有以下约束。

- 用户只关闭进度条不会解除等待。超时后关闭警告也不取消操作系统的授权。原授权未结束时，业务重试也不会再次提醒。Linux 手工 Hosts 仍通过读取失败触发询问，已移除本轮曾引入的独立安装按钮和成功后的抢先重读。原授权结束后，新的失败才能再次触发确认。图形请求可以共用一次授权的控制器测试不代表用户另有操作入口。
- `GlobalIPCOn.ts` 仍可收到成功或失败的全窗通知。没有前台等待者时，成功不再触发站点补写。取消静默，普通 Unix 授权失败按原版继续显示失败消息并打开手工安装。macOS 签名、版本和 ACL 失败只发消息和诊断。仍有等待者时只由该次前台结果决定是否补写。
- 图形进程保留应用关停令牌、私有进程组、宿主断开监护、受限环境及输出限制。关停时停止等待，禁止因中断转入手工安装。已确认授权后的健康检查另有 30 秒上限。Rust 起点已有的 macOS 站点显式登记仍用独立的 120 秒上限。其他命令的期限未改。

Linux 的 [13 轮独立会话](../evidence/linux/helper.md#等待系统授权与退出)及[补审](../reviews/helper-linux-authorization-post.md)单列 300 秒后允许、取消、再次读取、拒绝和托盘退出。

### 手工系统 Hosts

从站点顶栏进入。[MH01 至 MH10](helper-manual-hosts.md) 记录 Unix 固定签名读取、Windows 受控读写、保存后重读、并发编辑和失败提示。该操作和安装后的登记块同步由不同的调用者发起，任何一种成功都不能替另一种发成功通知。

## HLP06 的 Linux 前台服务

原版 `src/fork/util/ServiceStart.ts` 的 582 至 627 行与 `src/helper-go/linux_service.go` 决定已知低端口、内核阈值、仅本次新增 bind/listen 权限错误的分流。端口占用、无关日志和已经派发的未知结果不重试。起点已注册 Nginx、Apache、Caddy、FrankenPHP、Tomcat。本次补入 Numa 受管启动、Pure-FTPd 专用方法及各自的正式入口。

独立前审 /root/pre 补核了五个正式入口。旧客户端经签名 `service.launchLowPort` 取回裸 PID。直接替换本仓库的受管子进程会丢失独立进程组、诊断过滤、PID 回执、宿主异常退出及真实退出状态。原生调用沿用同一方法、用户名、固定前台参数、受管配置路径和唯一的低端口绑定能力。签名验证后使用本地文件描述符传递已有输出和独立会话，在降权后的进程组内监督唯一子进程。RPC 仍按一次请求结束，服务存活期由进程所有者持有。终态是子进程实际退出或通道丢失。客户端退出时清理自有进程组。原有非原生请求、非特权启动、服务就绪断言和日志保护保留。不增加桥方法或按任意 PID 发信号的权限。

## 依赖帮助程序的正式入口补充

按 [独立前审](../reviews/helper-integrations-pre.md) 的顺序核过工具箱端口查询和 Windows 登录项。Rust 起点只有库存占位。两者已有独立的目标计划，后审按真实入口重新判定。任务所有者和回收条件如下。

- Windows 设置页的开机启动开关由用户的登录项操作持有。窗口发出启用或停用，Rust 固定当前程序和原用户，先普通操作。仅访问被拒后选择授权。选择代次、方向和操作匹配，恢复一次。系统明确成功才保存偏好。任务计划程序的原始失败和结果未知均传回。窗口消失时释放等待者，已派发的授权由进程侧等待确定回执或超时。帮助程序的 SYSTEM 任务和用户登录任务分别管理。
- 工具箱 Port Kill 的控制器持有输入、结果、在途查询、等待确认和停止。相同查询在途合并，改值后只收最新结果，清空使旧结果失效。仅 Linux 从签名只读动作查端口，查全进程及建树在普通用户侧完成。已确认的选中或全部 PID 固定到查询结果。普通停止与 Unix 用户勾选的独立 sudo 终端分开。取消、命令失败、退出码 0 和回收失败分别结算。停止完成后刷新当前输入，刷新失败不能推翻停止。窗口退出回收工具所有的终端和控制器。不会给常驻帮助程序追加通用停止动作。
- 工具箱的关键词搜索、AI 启动错误修复和服务自身停止是独立产品入口。原版这些入口对权限和错误的要求有区别。普通服务启动和停止不能继承工具箱的操作权限。Windows 环境及 Shell 集成也只能由各自的真实业务入口触发，检查和安装不能顺带改写。

### Windows 系统环境写入的归属与顺序

按 [前审第四节](../reviews/helper-integrations-pre.md) 和原版 `Tool.win/path.ts`、`util/PATH.win.ts`、`WindowsPrivilegeOperation.ts` 继续核对。手工编辑由工具箱持有，系统 PATH 的当前列表、原值及草稿成组保存，工具箱卸载时停止向离开的页面回写。普通读取先取未展开值，读取失败走系统 reg.exe，两个入口失败均不得提权、写入或把空表当作实际数据。单个目录无法解析仅标记该行。编辑时保留路径原文，以受限环境变量展开替代把输入拼成 shell 命令，保留新版不执行任意命令的边界。

用户点击保存才进入机器级写入。已提升令牌直接执行，其余复用登录用户的首次选择和已保存偏好。UAC 和 Helper 均比较用户开始编辑时的原值，不能重新取一份绕过冲突。业务拒绝、撤销或无法确认均保留草稿，冲突刷新并提示复核。明确提交后立即失效环境快照，独立通知不重放写入。UI 刷新和通知失败不能翻转已提交结果。配套变量与安装行、别名、Shell 及 CA 入口单独核实，手工编辑不带这些副作用。隔离测试配置不授权机器写入。

### Windows 安装行和别名

- 操作归当前安装行所有。按原版 `ServiceManager/EXT/store.ts`、`Tool.win/path.ts`、`Tool.win/alias.ts`、`util/PATH.win.ts` 逐步对照。共用一次在途读取，读取失败不覆盖旧表，同一行只允许一次修改。已经保存的操作遇到列表刷新失败时仍然成功，保留其他行及原有环境，应用刚保存的选择并提示警告。
- Rust 使用已注册模块最近扫描的安装行和命令指纹。按原顺序先准备目录联接或批处理文件，再进入机器写入。等待首次选择只保存不可由前端修改的操作计划。选择取消、代次变化、失效或完成时回收。接受后重新核对选择、扫描、文件、目录联接和 PATH 的原值。已执行的准备步骤不会因授权重做。原版普通处理保留在普通用户进程，包含 Composer 配套命令与 Erlang 长路径的尽力写入。机器变量只开放已核对的 JAVA_HOME、GRADLE_HOME、ERLANG_HOME 和固定目录 FLYENV_ALIAS。
- 确定写入 FLYENV_ALIAS 就清理环境快照，然后将 %FLYENV_ALIAS% 提到开头。即使第二步失败也通知第一次提交。自动生成的列表只有明确的 `system_path_changed` 可依最新原文重算一次。别名不能覆盖由用户改写的批处理文件。隔离配置、非受管根、无法核对的程序及不安全的文件名沿用本仓库保护。拒绝时可能已创建普通文件或联接，原版同样不回滚，不能将其当作机器写入成功。
- 手工工具的“实际路径”沿用原版复制 echo 文本。值列已有目录打开，普通文件和不可解析值复制。此处保留禁止从可编辑路径启动任意可执行文件的边界。原始机器值和派生环境分开缓存。已提交的写入使在途旧缓存失效，终端和后续读取共享新快照。

### 证书、Shell 与受保护文件

[独立前审](../reviews/helper-resources-pre.md) 已按固定原版逐项核对。站点所有者负责证书生成和信任回执，签发、保存、系统信任分别结算。仅用户明确触发的信任流程可提交受管公开根证书，沿用现有 DER 绑定和私钥边界。语言项目托管自己的 Shell 初始化，安装帮助程序和启动应用都不应自行写入用户配置。普通文件操作只有对应正式业务请求和既有保护范围内的访问拒绝才会考虑授权，不恢复由桥请求指定系统命令、任意文件或任意权限的入口。

#### Windows 站点信任

- `saveSite` 的受管叶新签发后才生成一次性信任票据。普通重存、外部叶、手工证书、旧协议及独立数据目录不会主动修改系统信任。票据只包含随机索引，Rust 保存站点、修订和根指纹。询问方式前释放登记锁，恢复时重新核对原登记、两对证书和私钥，以及根签名。拒绝、过期、失败或完成都会消费票据。查询结果不确定时不导入，导入结果不确定时只复读。
- 原版按名称查找，再由 certutil 导入指定路径。普通查询和 UAC 仅比较机器根库内完整 Subject 与固定的 `CN=FlyEnv-Root-CA`，忽略大小写。同名异证沿用原版的跳过行为，不代表当前站点证书链一定可用。原版 `SSL.ts` 只向签名帮助程序传目录，旧 Go 的 Windows 查询实际返回不支持，普通读取被拒后若选择该方式也保留错误。导入和事后复核才用三个参数校验证书身份。沿用本仓库系统保护，Windows 只从当前用户固定业务根取公钥证书，按 DER 指纹核对后从内存导入，保留先保存站点、再请求信任的顺序。信任失败不会删除已写入的站点或私钥。可从自动管理证书的提示定位文件或复制命令。macOS 的钥匙串状态检查保持独立。

#### Windows 项目环境安装的归属和失败边界

- 对照 `Project.ts`、`Tool.win/init.ts`、`ShellInitController.ts` 和 `WindowsPrivilegeOperation.ts`。项目所有者负责自己的 .flyenv 行、项目登记和目录授权。应用共用的 Shell 安装由宿主按默认数据根和原用户 Documents 限制，只有安装运行脚本和两个固定 PowerShell 配置文件可在普通访问拒绝后选择 UAC 或帮助程序。Git Bash 与执行策略仅在原用户下处理，失败给警告。读取列表和删除只同步目录。
- 新增先准备用户配置和目录，安装成功才发布项目。编辑先提交项目，随后失败仅报告环境未更新。仅撤销本次尚未提交的目录，不删除用户文件或覆盖其他项目授权。等待选择时释放原有锁并收回未提交的目录，原用户环境文件和已完成的普通步骤保留。凭一次性票据、项目修订与文件复核恢复剩余步骤。取消、过期或结果不明都不能重复提交。隔离根不修改真实用户的配置或策略。

#### Windows 项目入口与受管文件

- 对照 [项目入口独立前审](../reviews/helper-project-routes-pre.md) 与 [初审反例](../reviews/helper-project-routes-post.md)。原版 16 个项目入口按既有项目所有者注册。RoadRunner 与 Swoole CLI 只改端口或备注也更新环境，其他语言保留各自的触发条件。安装列表按原版逐段数字前缀排序，展示、缓存和身份校验仍使用原始版本。RoadRunner 在 Windows 读取单独的 PHP 列表，不能复用只供 Unix 站点的过滤条件。
- Flutter 的创建命令由专用抽屉发起。Windows 先报告 SDK 创建成功，勾选加入项目时经专用操作登记非服务行，再同步环境。取消提权或环境失败保留登记。登记冲突后只能重试登记。目录信任、并发修订、项目数量和运行时身份仍由后端校验。普通添加和编辑的顺序不变。
- 对照 [受控资源前审](../reviews/helper-resources-pre.md) 的 IO-01 至 IO-05、PHP-01。原版默认授权根是 BaseDir 和 AppDir 各自的上级。原生正式版只信任当前用户的固定数据根。项目文件现有的 `permit_user_file` 禁止落入应用根，另存和媒体导出由 `files::export_bytes` 禁止写进应用根。两类操作的合法集合与帮助程序授权根没有交集。保留保护，不能把用户选中的任意外部文件或项目目录加入提权范围。受管 Shell 安装和系统 hosts 有各自专用入口。
- Windows PHP 文件由 PHP 安装行持有，用户打开和保存须复核原安装身份。初始化、模板选择、CA 文件、禁用函数初始读取和错误日志路径解析使用普通权限。只有已确认的配置、默认文件读取、禁用函数修改和日志文件操作因访问拒绝失败时，才按实际调用及所选方法进入受限动作。确认前不作特权写入。配置仍校验文件身份及修订，日志清空核对读取时的身份。失败、关闭、选择过期或写入结果不明时终止请求，不重复可能已执行的写入。退出仅回收当前请求，不清除既有文件。

#### Windows PHP 权限分流

- 依据 [PHP 前审](../reviews/helper-php-pre.md) 和 [独立后审](../reviews/helper-php-post.md)。PHP 与 PHP-FPM 表都将按钮绑定到点击的 CGI 安装。禁用函数首次读取及错误日志路径解析只走普通权限。禁用函数的共享候选可独立修改，ini 不可用时保留列表、禁用该文件的保存。
- 编辑器取回主文件后检查默认文件是否存在，点击才读。加载默认或自定义文本只替换编辑器比较基线，后台仍校验原文件身份、原始字节摘要及编码。另存采用原版文件名。保存禁用函数先重读现有主文件，校验原集合后合并，不能因为缺文件而重建模板。
- 跟随日志时当前抽屉绑定最初解析到的日志。定时检查只比对普通文件状态。首次打开、手工刷新、观察到变化才读内容。被拒、取消、回执丢失均不触发相同事件的后台提权重放。定位只返回经过模块校验的路径。原版清空没有二次确认，新版保留已有清空确认和文件身份保护。
- 普通文件 API 及被允许的第二次普通操作均明确拒绝后才请求所选方式。已提交的写入后读回失败不再走分流。只接受对应安装的 php.ini、只读 php.ini.default 和 var/log 里的单个 .log，日志仅允许读或置空。单文件与消息传输边界见 [Windows 记录](../evidence/windows/helper.md)。

- [PHP 补审](../reviews/helper-php-followup-post.md) 发现同根多程序、首次选择与重复值差异。选择后只运行 Rust 暂存的后续动作，重新核对点击的 CGI 程序、安装和版本。确认后不重复普通读写。取消、换用另一轮授权、模块已关闭或回执丢失均不能再次派发。保留禁用数组顺序，取消重复项一次只移除首项。已确认清空后，未知文件状态不触发后台再次读正文。
- 原版 Conf/setup.ts 分离文件筛选和名称。PHP 和项目环境均建议 `apache-custom.conf`，分别过滤 ini 与 ps1。项目环境沿用默认 INI 编辑器，导入后未编辑时保存无动作，后续编辑仍按原文件修订检查。已注册的 `.flyenv` 及项目目录没有因此增加通用特权写入。

## 平台差异与复测入口

[设置页前审](../reviews/helper-settings-context-pre.md) 和[正式窗口对照](../evidence/macos/helper.md#设置页和折叠侧栏)覆盖 HLP01、HLP05。保留原版设置页的外层边距和背景，滚动区域只由基本设置页使用。授权说明按可用空间换行。仅在窗口小于 960 时自动折叠侧栏，页签的左侧补白则包含 960。

- [macOS 安装后审](../reviews/helper-macos-enrollment-post.md) 核对签名、安装、旧进程退出和回滚边界。[站点备份与 Windows 授权](helper-host-backup.md) 说明 JSON 选择、导入、旁件和登记后补写的来源及保护差异。

- [Unix 安装及交互](../reviews/helper-post.md)、[业务消费方](../reviews/helper-consumers-post.md)、[端口与启动组](../reviews/helper-integrations-post.md) 覆盖手工终端、确认、取消、自动修复、补写、低端口、用户服务和启动顺序。在 macOS 上仅验证了日用 v51 的健康读取。首次系统安装、真实拒绝、替换与系统回滚仍需获准的隔离机。
- [权限和登录](../reviews/helper-privilege-post.md)、[系统操作](../reviews/helper-windows-actions-post.md)、[版本命令](../reviews/helper-windows-commands-post.md)、[安装来源](../reviews/helper-command-sources-post.md)、[Shell](../reviews/helper-shell-post.md) 和 [项目入口](../reviews/helper-project-routes-post.md) 逐项记录 Windows 调用链和反例。普通目录、非受管程序、未登记的程序退出与通用命令不因此获得管理员权限。
- [受控资源](../reviews/helper-resources-post.md)、[复核](../reviews/helper-resources-followup-post.md)、[Tomcat](../reviews/helper-tomcat-post.md) 与 [文件前审](../reviews/helper-protected-io-pre.md) 记录站点、自动证书、文件对话框和已有保护。Tomcat 保存自动证书时保留站点提交，单独报告系统信任错误。启动时修复缺失的受管叶文件。只有用户触发的成功启动且实际签发过证书时才申请系统信任。macOS 对 Tomcat 低端口的现有保护保留。Windows 已注册已装 Tomcat 的服务和站点。NTFS、JVM、UAC 和系统信任没有实机等价证据。PHP FastCGI 管理与对应重启尚无完整实现。
- 新版私有 PID、项目目录授权和受管数据根保护继续生效。旧版 pid 目录修复、通用 root 进程操作、任意路径文件覆盖和未确认的跨用户操作不移植为新的权限入口。受控迁移未关闭前不提升库存或 Gate 状态。

## 原生选择文件的归属与终态

[选择器前审](../reviews/helper-protected-io-pre.md) 的 IO05 和 IO06、原版 Json/Index.vue 的 openFile、ImageCompress/setup.ts 的预览下载决定此次范围。原生文件对话框和 Rust 保存实际目标。配置与结构化文本导入受 5 MiB、已选普通文件及读取期间身份不变的保护。图片权限只属于本次预览导出，不授予批处理、改写原图、Podman 或普通另存。仍保留工具数据子目录和通用导出的整根排除。

首次选择期间由应用保留待执行的操作。撤回、取消、提交另一项选择或消费后收回。文件身份已变时拒绝提交。文件凭据没有独立倒计时。如果调用者已确认却未续作，未消费的动作保留到下次选择提交或窗口所属应用退出。恢复只接收不透明的操作标识，不能重新选择其他目标。来源文件和图片内容不会作为提示或日志字段。只有普通文件操作失败且固定根、普通文件、目标及对应预览仍满足条件时才可进入受控动作。未确认的写入不回放。配置选择取消保留当前草稿，导出未确认成功不打开输出目录。

[独立后审](../reviews/helper-protected-io-post.md) 的 IO05-D 至 IO06-G 补充了以下回归。

- 配置和 JSON 的普通首读正常返回。仅当首读因权限被拒且在默认受管根内，才记录卷、文件索引、修改时间和长度，重新普通读取。无论普通重试还是授权读，文件轮换都不能替换当前草稿。二次读取及授权恢复中的明确安装失败复用全局提醒，回执不明不重发。
- 二进制新建与覆盖分别校验目录和文件身份。第二次普通尝试前只在原批准目录链下补齐缺失目录。用户选方式或等待系统授权期间将父目录换成同名普通目录时拒绝发布。两种提升方式用排他文件句柄写临时文件，按句柄改名且禁止替换。失败只标记当前句柄清理。构造参考 [FILE_RENAME_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info) 与 [SetFileInformationByHandle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle)。
- 只在预览代次、格式和选择路径一致时允许受控重试。更换预览、读预览失败及已领取均使原选择失效。只有实际写入或已存在且内容相同才算成功，新建必须收到 changed。常规写入保留应用既有保护。

### 站点二维码的 Windows 保存路径

原版 Host/ListTable.vue、Host/Qrcode/Index.vue 对悬浮网址生成 240 像素预览，点击下载时以同一网址生成 300 像素 PNG，随后打开保存对话框。AppNodeFn.ts 的 fs_writeBufferBase64 在 Windows 普通写入失败后请求 tools.writeBufferBase64ByRoot。原版帮助程序的许可范围和新版通用媒体导出的整根排除不相交，故保留既有根保护，不开放任意路径提权。

普通站点和 Tomcat 的二维码均按已登记站点、修订和当前网址生成。Windows 只开放普通站点已有对应实现的二维码操作，打开站点目录的 Finder 项继续限 macOS。依照 [Windows 文件命名规则](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file)，Windows 保存建议名把端口前的冒号改为下划线。二维码中的网址及端口原样保留。取消保存不写文件，只有成功导出才让系统显示文件。

## Windows Tomcat 的站点与系统授权

[服务与站点前审](../reviews/helper-windows-service-pre.md) 覆盖原版 Host、Tomcat、Base、Process 及 PHP FastCGI。纳入与帮助程序有直接关系的已装版本、站点选取、重整、签发、系统信任及清理。Tomcat 所有者串行处理运行中的版本、配置发布和重启。失败先回滚已触碰的配置，保留原版允许的已完成独立步骤。候选 JVM 不得误停其他实例，退出回收其工作目录。Windows 停服及 PHP FastCGI 没有调用提权服务的依据。不能扩展为任意进程提权或递归删除共享 PID 目录。

站点文档持有修订、自动证书所有权和正在写入的叶。删除只在成功提交、修订仍相符、证书不再被引用且身份未变时尽力回收专属文件。引用中、外部、无法辨认及手改的文件保留。运行中 Tomcat 的旧叶还受替换成功与回滚保护。系统授权由站点所有者在登记后核实，窗口只保留一次性索引。拒绝或未知结果不得重放业务变更。没有用户触发的操作不新增系统授权弹窗。

### 保存、重启和信任的次序

[原版与 Rust 调用链](../reviews/helper-windows-service-post.md) 和 [补审](../reviews/helper-windows-service-followup-post.md) 中的 WTS-03、04、05 以原版 Host/index.ts、Host/SSL.ts、Tomcat/ServerXML.ts 及 Host/Tomcat/TomcatSiteSaveOperation.ts 为准。

- 保留 #700 的同名判定。只与已登记的有效普通 Web 行比较 nginx、apache、caddy、frankenphp 四列。最后一列为 null 或不存在时用 caddy，双方均开 SSL 才比较相应的 SSL 列。旧 Tomcat 行带有的 Web 字段编辑时合并回来，Tomcat 自己的 80 或 443 不能替代四列。保留原版对缺列、显式 null 和不同类型的区别。冲突在签发前返回。删除不被这段校验阻断。
- 显式保存自动 SSL 时可申请信任。保存、删除同时重整的其他站点如实际补签，也由窗口的 trustRepairs 意图允许申请。共用同一根，只领取一项。站点 ID、当前登记、证书、修订和配置归属均须匹配。取消或失败保留已经成功的保存。影响另一类站点时更新列表修订，保留未解决的独立 Web 应用错误。
- 启动期间补签由启动实例持有，直至就绪才允许使用 trustDeployment 领取。用户主动启动或重启后用实际运行的 generation 消费一次。失败、旧实例、停止、后台自动启动、旧协议均不主动要求系统操作。重启已保存实例沿用当前运行的版本，用户切换首选不改变这次目标。原本的普通站点 reloadTomcat 仍看实际运行状态。
- Web 叶证书仅在配置成功应用后按登记和引用复核。按文件、链、标签和密钥确认受管归属，Windows 额外核对句柄和链接数，仅删除原目标。Tomcat 旧叶需等使用它的实例释放。手工文件、共享文件、已改写内容、回滚候选和受管根不删。

### Windows 服务和文件

安装行通过 catalina.bat 定位发行版、在 bin 目录执行 version.bat，按应用的 Java 路径选择 java.exe。本次只接入已装版本、站点、配置和日志。普通权限启动私有 CATALINA_BASE，保留回环约束，Windows 接受低端口。通过 [Job 归属](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-assignprocesstojobobject) 确认后才放行前台 catalina.bat run。以 [TCP 监听表](https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getextendedtcptable) 和 [IsProcessInJob](https://learn.microsoft.com/en-us/windows/win32/api/jobapi/nf-jobapi-isprocessinjob) 验证就绪。退出终止自己的进程树，使用 [作业限制](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information) 避免宿主退出留下独立子进程。清理运行目录前先解除自己创建的目录联接。

与原版仍有差异。未改写第三方 setclasspath.bat，未清理共享 PID 目录，也不接管旧版进程。旧 base 如仍启用 8005 且未显式限定回环，或 Connector 未限定地址，现有检查可能拒绝部署。联接目前按本地盘符处理。UNC、其他卷类型和旧目录升级仍需实际验证。

- 默认应用根内限定 tomcat/profiles/tomcat主版本/conf 下的 server.xml 和 web.xml，带 .default 的文件只读。控制台按打开页面时的本地日期读取，站点日志按实际登记选最新文件，同时保留无日期文件。受限日志只许清空。自定义 base、目录显示、状态轮询和普通启动不继承编辑器授权。
- 普通权限重试仍拒绝才进入首次选择。恢复前核原安装、所选版本、配置归属、站点、角色、文件卷和编号，写入再核原字节摘要。普通轮询也检查文件编号以识别等长、同时间的日志轮换。PHP 和 Tomcat 分别决定可操作的文件，Windows 文件身份检查共用。载入默认或导入后，沿用 Conf/setup.ts 的当前文本作为比较基准，未修改直接保存不写入、不重启。继续编辑仍须匹配磁盘原修订。
- 普通进程在 RunAs 之前绑定当前桌面账户的 LocalApplicationData 和 SID。提升端通过 [GetNamedPipeServerProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getnamedpipeserverprocessid) 核对同一服务端 PID。其他管理员凭据不能把目标切换到该管理员目录。Helper 从已认证的桌面进程取得对应的用户路径。未取消单链接、拒绝重解析、受管根、实际回执等保护。
- 原有 1 MiB 请求上限也约束 Helper 的签名消息。Base64 和请求头占空间，约 768 KiB 的 XML 可能在这一路径被拒绝。UAC 和普通保存不经过同一签名消息。正在追加的 JVM 日志可能有共享冲突。未知结果不以另一授权方式自动重放。复测见 [Windows 记录](../evidence/windows/helper.md#已装-tomcat-和文件恢复)。
