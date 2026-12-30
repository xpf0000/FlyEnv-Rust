# Windows Tomcat、站点与 PHP FastCGI 帮助程序独立前审

原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。已核两端 HEAD，原版干净，Rust main 领先 45。以 `/tmp/flyhelper.start` 的 111 行路径区分起点。先查固定原版，再核 Rust 起点与当前源码。未读主清单或其他后审。

记 `C=src/render/components`，`F=src/fork/module`，`S=src/shared`，单写 F 下模块名指其 `index.ts`。原版 `src/main/core/ServerManager.ts:26–28`、`src/main/utils/ServerPath.ts:105–130` 从实际运行根 D 得到 `B=D/server`、`A=D/app`、`PhpDir=B/php`。Windows 系统 hosts 由 main 从实际系统目录解析，不能假定 C 盘。

## WTS-01　正式入口与授权边界

|原版动作|在 Windows 可能发生的授权|普通权限及必须保留的边界|
|---|---|---|
|普通站点添加、编辑、快捷编辑、Park，Tomcat 站点添加、编辑、快捷编辑|满足签发条件后 `host/sslFindCertificate`，未找到才 `host/sslAddTrustedCert`。后续同步系统 hosts 可分别读写|文件生成、站点 JSON、生成的 XML 和 vhost 写入均为普通操作。手工证书、仅打开表单没有信任请求|
|Tomcat 启动、运行中重启、站点增删改后的整表重整|每条启用自动 SSL 且缺失证书对的 Tomcat 记录都可能触发查找及信任|重整只遍历 Tomcat。非 SSL 编辑、删除另一记录也可能修复其余站点，不能把入口缩为当前 SSL 按钮|
|普通站点删或重建、Tomcat 删|固定生成目录 `B/CA/<id>`，普通删除失败才进入 `tools/rm` 分流|两类删除的所有权与时点不同。重签时先清空同目录用普通 remove。没有移除系统信任、删除手工证书或删除整个 CA 的授权|
|Tomcat 启动前探测与登记 PID 前复查|共享 `B/pid` 普通探测和本地修复失败时调用 `tools/rm`。安全冲突见 WTS-11|站点保存本身、仅打开文件、停服、PHP FastCGI 启动均无此动作。Windows 不调用 Unix `repairManagedPidDirectory`|
|服务 XML、服务日志、站点日志、vhost 编辑器、手工 hosts|渲染层文本 IPC 首次权限错误才进入 `tools/readFileByRoot`、`tools/writeFileByRoot`|metadata、选择器、打开、watch 和正常读写无授权。无通用管理员编辑、二进制写或任意删除|
|自动 hosts、设置、启动、安装后、退出清理|固定系统 hosts 的读和有变化才写，授权按具体动作区分|预览普通写，DNS 刷新尽力普通启动。退出服务与退出 hosts 为独立操作|
|Tomcat 与 PHP FastCGI 启动、停止、切换、退出|就查进程、停止进程、执行服务程序本身，均无帮助程序请求|严格普通查询、已确认树、一次有序 taskkill。工具箱显式结束进程与端口查询另有动作，不能用于服务失败回退|

入口核对 `src/fork/BaseManager.ts:160–221,261–271,355–365`、`src/main/core/ServiceProcess.ts:431–562`。Windows 实际路由选 `Php.win`，不能由通用 PHP、Unix 或继承类同名方法反推。版本下载、JDK 安装、PHP 进程数、扩展管理及新增 MCP、AI 能力均无额外 Helper 授权依据。

## WTS-02　Tomcat 选择、路径和必要前置

- `F/Tomcat:45–77,312–365`、`src/fork/util/Version.ts:354–378,416–497`。静态安装判据 `A/tomcat-<version>/bin/catalina.bat`。本地搜索取 `setup.tomcat.dirs`、`where.exe catalina.bat` 命中目录及 A 下通用扫描，实路径去重。按队列 `call "<同目录>/version.bat"`，提取 `/(Server version: Apache Tomcat\/)(.*?)(\n)/g` 的第 2 组、trim，`versionFixed` 前两个分段拼数。行 bin 改为同目录 `startup.bat`，`enable = version !== null`，保留 error 并排序。探测名、实际行键和启动入口不能混用。已有版本足以复验，无需先请求版本源。
- `C/Tomcat/Index.vue:3–96` 依次为服务、版本管理、server.xml、web.xml、日志。服务行左侧显示 CATALINA_BASE，点击打开，编辑按钮选目录。无当前 bin 显示 `base.needSelectVersion`，赋值缺 bin 短路。`setup.ts:8–41` 缓存一次异步读取 `flyenv-tomcat-server-root`，按行 bin 保存，默认 `B/tomcat/tomcat<主版本>`。`aside.vue:50–69` 注册启动参数时等初始化并追加所选 base。选择目录不授予该目录或其子项通用管理员读写权限。
- `F/Tomcat:92–137` 显式 base 优先。目录及 `conf/server.xml` 已在即直接返回。否则按安装根 conf 依次普通复制存在的 catalina.policy、catalina.properties、context.xml、jaspic-providers.xml、jaspic-providers.xsd、tomcat-users.xml、tomcat-users.xsd、logging.properties、web.xml、server.xml。不存在的源跳过。无提权、无自动创建 .default。配置和日志页不以启动为访问条件。
- `C/Host/Index.vue:105,138–156,330–335` 站点页 Tomcat 分组，经添加或 `C/Host/Tomcat/ListTable.vue:262–307,327–388` 行编辑、二次确认删除、表格双击快编进入。行外点击时空白或与任一站点重名恢复原名，仅有变化才送 edit，随后清临时态。删除期间 deling 在 finally 复原。站点链接由写 hosts 且有运行的 Tomcat 控制。服务主页面的当前 bin 与站点编辑优先选用的运行 bin 可能不同。
- `C/Host/Tomcat/Edit.vue:1–175,230–329`、`site.ts:33–57`，宽 500px 抽屉，禁遮罩点击关闭，顶部返回及保存、保存期间禁用和 loading。名称、备注、appBase、Context 和改写、HTTP 端口、SSL 开关，无别名输入。开启显示自动 SSL 和 HTTPS 端口，手工模式选证书与私钥。新增默认两开关 false、80/443、空 contexts 和禁用改写。选 appBase 扫一级文件夹和 .war 合并映射，扫描失败保留表单。名称取 URL hostname，校验重名、端口、根、手工文件非空和 Context，未过不提交。保存返回 true 才关闭。

## WTS-03　站点保存、重整和真正的删除时点

1. `C/Host/Tomcat/TomcatSiteController.ts:20–117`、`TomcatSiteSaveOperation.ts:23–76`。忙时拒绝重复请求，先等 `ensureDataDirectoryReady`，依次取首个 run 的 Tomcat 和 currentVersion，没有版本则提示 `base.needSelectVersion`。等 TomcatSetup、快照 wasRunning，深复制版本、host、old，`app-fork:tomcat/saveSite(version, base, host, flag, old)`。进度 200 略过，最终 code 0 且 data.host 才成功。
2. `F/Tomcat:272–309`。先读全站点列表，初始化 base，快照 server.xml 与站点文件，再调用 `Host.handleHost`。`F/Host:72–98,156–237` 读取配置，有现成授权校验，未授权且列表已有三条则拒绝再新增。#700 对同名不同 id 的既有 php 或无类型记录核对 HTTP 同端口，以及双方启用 SSL 时 HTTPS 同端口。随后 Tomcat 增改先 `validateTomcatSite`，再 `updateAutoSSL(host, old)`，若 SSL 开而 cert 或 key 字段为空则拒绝。新增插入置顶区之后，编辑按旧 id，删除按当前 id。Tomcat 跳过普通 vhost 生成与删除，先保存整个列表。
3. `F/Tomcat/Site.ts:42–190`。appBase 必须是现有绝对目录。Context id 安全且唯一，路径合法且唯一，docBase 绝对路径指向目录或 .war，真实路径在 appBase 内只允许直接子项与自然部署路径相符。验证 Tomcat 名称及大小写归一后唯一，HTTP、HTTPS 均为 1–65535 整数，开启 SSL 时不可同端口，手工证书对必须存在。这些校验先于签发。
4. `F/Tomcat/ServerXML.ts:108–153,226–304`。增删改后的列表送 `reconcileTomcatBase`。独立启动时同函数重新读列表。顺序遍历 type=tomcat 中每条 useSSL 且 autoSSL 记录，`updateAutoSSL(host, host)`，仅证书对存在者参与有效 TLS 设置。读取 server.xml，旧 PhpWebStudy 标识迁为 FlyEnv，按端口归并 Connector，按名称排列的首个域名提供默认 TLS，保留各站名称。只重整受管项，碰到冲突的人工 Host、Context 或 SSL 配置应失败。`F/Tomcat/Site.ts:221–307` 旧记录重整不再强制路径和证书存在，保留自然部署，先处理独立描述符和 rewrite.config，再写 server.xml。以上均普通读写，失败不能因权限不足而扩大提权。该函数未再次保存 host 列表。
5. 仅 del 且重整成功后 `F/Tomcat/Site.ts:36–40` 取 old.autoSSL 对应 id，否则 host.autoSSL 的 id。id 非 undefined 才 `removeByRoot(B/CA/<id>)`，清理失败被忽略。此时还未返回渲染层。出现业务异常按顺序尝试 `saveHostList(before)`、恢复已取得的站点快照和 XML，回滚自身失败记日志，原错误向上。未撤销初始化、已经生成或导入的 CA。原版 before 初始为空，首读就抛错也经过回滚，不能据此绕过 Rust 的旧数据保护。
6. 持久化成功后更新 AppStore 和 HostStore，等待 `handleWriteHosts`。失败置 savedWithWarning，仍返回 true、提示警告且跳过重启。仅 wasRunning 才尝试按原 bin 找回并 restart，版本已消失视为完成。重启返回错误字符串为 warning，抛错走 failed 并返回 false。正常提示成功。finally 释放保存状态，不能重复提交已成功的站点或凭警告再签发。

## WTS-04　普通站点及其间接服务调用

- `C/Host/Edit.vue`、`ListTable.vue:430–494,533 起` → `src/render/util/Host.ts:13–82` → `F/Host:95–155,238–318,351–393`。同样先过数据目录门禁。普通新增先自动填 rewrite、签发，再依次生成 Caddy、FrankenPHP、Nginx、Apache。Windows `setDirRole` 直接返回。Park 复制新增子项，清空 key、cert 和 rewrite，派新 id，前缀域名与别名，跳过同名。并行 `_addVhost(a,false)` 仍触发各自签发，不能因父站成功而跳过子站。
- 编辑缺 Nginx、Apache、FrankenPHP 任一旧 id 的配置，或 useSSL 改变，先 `_delVhost(old)` 再新建。仅缺 Caddy 不在这个判据中。增量编辑按根规则、自动证书、Apache、Nginx、Caddy、FrankenPHP 更新。普通删除同样调用 `_delVhost`，按 Nginx、Apache、Caddy、FrankenPHP 清理，存在固定 `B/CA/<id>` 就尝试 `removeByRoot`，失败忽略。这里没有 Tomcat 的 autoSSL 判据。手工输入的 cert/key 路径不作为删除参数。
- 普通保存回包先触发 `src/render/util/Service.ts:4–58` 再更新内存列表、调系统 hosts 并提示成功，未等系统写回。备份解析错误单独提示并显示文件。各服务有运行项且无操作中项时尝试重启 Apache、Nginx、Caddy、Tomcat 的当前版本。若均未触发，且为新增后全表仅一条，按已安装 Caddy、Nginx、Apache 优先级启动一个，并独立按 phpVersion 命中已装 php.num 时启动 PHP。无 FrankenPHP 自动启动、无额外下载。普通 vhost 编辑器保存也能通过 reloadWebServer 间接触发 Tomcat。
- `F/Host/Task.ts:35–68,167–209` 普通示例站关闭 SSL，phpMyAdmin 站仅检测到本地根 CRT 才同时启用自动 SSL，随后同走 handleHost 和 writeHosts。`C/Mysql/Manage/index.vue:240`、`C/AI/Fn/Host.ts:27`、`src/main/core/MCPTools.ts:420–471` 也有 hosts 消费。不能据这些调用额外安装数据库、开放后台任意证书导入或新增外网依赖。

## WTS-05　签发次序、查找和信任

`F/Host/Host.ts:95–128`、`SSL.ts:19–137,189–199`。useSSL 与 autoSSL 必须同时开启，且自动开关变化、去重排序后的域名或别名集合变化、证书或私钥字段空或文件缺失，任一成立才签发。普通新增传空旧值，Tomcat 重整传自身。仅存在旧根 CRT 并不证明信任，也不能每次打开表单、每次保存不变的完整证书对就询问权限。

1. 同一 fork 的 sslQueue 串行，前一个拒绝后下一条仍执行。缺 `A/openssl/bin/openssl.exe` 解包内置 `Static/zip/openssl.7z`，缺 openssl.cnf 从 tmpl 普通复制。若本地 `B/CA/FlyEnv-Root-CA.crt` 不存在，先在 CA 目录生成 RSA 2048 根密钥、CSR、CA 约束文件与 SHA256 3650 天自签根 CRT。根文件仍缺返回 false。
2. 每次进入签发，**先** `Helper.send('host','sslFindCertificate',B/CA)`。`S/WindowsHelperFallback.ts:2088–2098` 当前权限脚本仅在 LocalMachine Root 以固定 Subject `CN=FlyEnv-Root-CA` 查询，调用者检查 stdout 是否包含固定名称。无本地文件读取、比较指纹、证书有效期判断。查找报错不能当未命中直接导入。
3. 仅未命中时 `sslAddTrustedCert(B/CA,'FlyEnv-Root-CA.crt')`。`S/WindowsHelperFallback.ts:893–911,1463–1471,1712–1714` 验目录、仅 .crt basename，系统绝对路径 certutil 执行 `-addstore root`，非零失败。签名 Helper 另见 `src/helper-go/module/host.go`。机器级写不先制造普通拒绝。取消时可能已经留下本地根，用户下一次重试仍须重新查询。无导入叶证书、私钥或用户提供 CA 的 UI。
4. 随后才用普通 remove 删除已存在的同 id 目录，再创建 `B/CA/<id>/CA-<id>.{ext,key,csr,crt}`。按域名和别名写 DNS SAN 及 127.0.0.1，显式 cwd、共用根 .srl、SHA256 3650 天。返回有效路径后写回 host.ssl。Windows 类型化 AppHelperError 原样拒绝，普通工具失败或 CRT 漏产出返回 false，调用方只把 autoSSL 置 false，不主动清旧路径。Tomcat 另有 WTS-03 的非空校验，不要一律把 false 当作信任完成。

原版实现缺陷需留证。`src/helper-go/contract/helper-contract.json:480–497` 将查找列为 Windows 可用，`main.go:1273–1303` 分派到 `module/host.go:82–138`，该函数只实现 macOS/Linux，Windows 最终返回 unsupported。日常查询先走普通脚本，只有访问拒绝且选 Go 才可能暴露此差异。Go 导入 `module/host.go:56–70` 有 Windows 分支，检查证书文件链、以系统 certutil 和独立参数执行。不能把声明、普通查询或 Go 导入成功当成 Go 查询的运行证据。

## WTS-06　受保护文件、普通路径与编辑界面

- `src/fork/Fn.ts:282–339` 的 Windows readFileByRoot、writeFileByRoot、removeByRoot 初筛路径后先普通操作，抛错才 Helper.send。`src/fork/Helper.ts:330 起` → `S/WindowsPrivilegeOperation.ts:51–68,165–269` 使用 main 的 BaseDir/AppDir 各自父目录做 roots。构造、普通重试前和执行阶段核路径，写入创建父目录后再核。普通操作成功不进入授权。仅访问拒绝且未提升，或明确机器级写，才按已选或首次选择走签名 RPC 或单独 UAC。已提升直接做。只读查询与修改须区分，未确认的写入不能自动重放。
- `S/WindowsHelperFallback.ts:280–379,519–600,2104 起`、`src/helper-go/utils/whitelist.go`。限制在可信范围，拒绝空根、路径穿越、设备、控制符、ADS、歧义尾点或空格、系统敏感目录和 reparse 链。受保护读写唯一相关的系统文件例外是解析后的精确 hosts，不能 rm。真实外部 base 或用户选择目录能普通读写不代表能提权。证书授权等待后复核目录和实际 CRT，日志、交互原因不送入文件正文或私钥。
- `src/render/util/NodeFn.ts:26–35,241–255,286–305` → `src/main/core/AppNodeFn.ts:700–790`。渲染 fs 文本读写普通失败仅 EACCES/EPERM 进入分流，旧读协议最终失败给空串，strict 明确拒绝，保存必须收到 true。exists、stat、文件选择、watch、打开目录均普通权限。生成配置、复制、监听不能一概改为管理员操作。
- `C/Tomcat/Config.vue:1–49`、`C/Conf/setup.ts:99–180,201–221,274–337`。按选中版本读取 `<base>/conf/{server,web}.xml`，找不到配置禁用，默认按钮先看同名 .default 是否存在，点击才读取覆盖编辑内容。加载自选文件先 stat，超过 5 MiB 拒绝，另存默认名 `apache-custom.conf`、扩展 conf。相同内容跳过保存，写入成功才清修改状态、提示成功。已运行且非忙时约 800 ms 后 restart，rejection 路径至多一次重试，另处理重启间又有保存。保存后重启也可引发 WTS-03 的整表检查。MCP 枚举的其他配置文件不自动变成服务编辑标签。
- `C/Tomcat/Logs.vue:28–45` 的 Windows 服务日志按页面创建时本地日期 `<base>/logs/catalina.yyyy-MM-dd.log`，非 Windows 用 catalina.out。`C/Host/Tomcat/ListTable.vue:276–285`、`Logs.vue:1–42` 行日志是 75% 抽屉、站名标题，传 `B/vhost/logs/<name>-tomcat_access_log`。`F/Tomcat/ServerXML.ts:53–60` 写 AccessLogValve 另有 .log 后缀。原版 UI 入参没有后缀，不能据生成器猜测同一路径或把站点日志改成服务日志。
- `C/Host/ListTable.vue:145–172,235–262,430–440,527–531` 普通站点按模块显示配置。`Vhost.vue:67–123` 使用 `B/vhost/<flag>/<id>.conf`，缺文件先 `F/Host:321–349 initAllConf` 普通补齐缺项，再经 fs 读，保存成功后 reloadWebServer。`C/Host/Logs.vue:49–91` 同一 vhost/logs 下用 id 加 .log、.error.log、-access_log、-error_log、.caddy.log 或 .frankenphp.log。`C/Log/setup.ts:23–127,154–167` 检查存在，读取，watch 变化重读，卸载关闭。清空写空串。失败退向 app-fork:tools 同名 ByRoot 方法不能当第二次授权，Windows 的 Tool.win 无该对等实现。
- `C/Host/Index.vue:211–314` 导出写 JSON、导入读 JSON 与写入 B/host.json，`store.ts:59` 保存排序、`Edit/nginxRewrite.vue:116–142,203–218` 加载 rewrite 文本同属渲染 fs。文件复制与选择本身没有管理员能力。普通 PHP 菜单、ini、默认文件、禁用函数、错误日志的逐步边界另见 [PHP 前审](helper-php-pre.md)。

## WTS-07　系统 hosts 的独立结果

- `src/main/core/ConfigManager.ts:218–222` 默认 write=true，`src/render/util/Host.ts:32–46` 取 ipv6 缺省 true，`C/Host/Index.vue:78–105` 写开关开启才显示 IPv6。`HostsSettingsController.ts:25–74` 防重入、锁住选项，系统确认成功才改开关及保存设置。取消或写失败保留旧值，设置落盘单独失败保留已生效开关并警告。启动 `src/render/App.vue:139` 初始化站点后同步，安装后 `src/render/store/helper.ts:112–122` 异步同步，失败单独提示。
- `F/Host:395–457,552–600` 先取全表，已有 host.json 时尽力迁移旧名称 vhost，启用则合并去重域名和别名，过滤空白、localhost、.localhost、127.0.0.1 和 ::1。生成 127.0.0.1 及选配 ::1 映射，尽力普通写 `B/app.hosts.txt`，缺系统文件拒绝。读固定系统 hosts，以 `#X-HOSTS-BEGIN#` 和 `#X-HOSTS-END#` 协调托管块，保留块外，仅变化时写。关闭则先读并移除托管块，再留预览。仅成功产生变化才普通尝试启动 DNS 刷新，不等刷新退出，失败不回滚。
- `C/Host/Hosts.vue:51–157` 手工编辑只取 main 的 WindowsHostsFile，strict 成功后才创建编辑器，失败清旧实例并提示含路径错误。按钮及 Ctrl/Cmd+S 提交整份文本，未就绪不写，成功或失败分别通知。无自动块重整和 DNS 刷新。
- `src/main/Application.ts:1291–1339`、`core/ServerManager.ts:53–125`、`utils/index.ts:113–139`。先停止接单并等已受理站点与服务操作收尾。退出清理不依赖 host.json，和停服并行，普通读取失败走授权读，清除全部完整托管块，不变或无完整对不写。写回失败走固定授权写，已选 UAC 可以交互，closing 禁止新选择。取消、拒绝或未知结果记录并继续退出，不自动重放。成功变更才尽力启动 ipconfig 刷新。并行组结束后才回收 worker 及环境资源。

## WTS-08　Tomcat 启动与 PID 目录权限

- `F/Base:108–110,337–419,466–504`。Windows 基类检查 version，bin 存在性检查仅在非 Windows。先尝试 _linkVersion，后经 stopServerWithDiagnostics 清理，成功才探测共享 PID 目录。按 mkdirp、写 `B/pid/.flyenv-write-test-<type>-<process.pid>-<毫秒>.tmp`、尽力删探针验证。失败时尽力清理，目录存在尝试 chmod 0755 再验证。仍失败 Windows 调 `Helper.send('tools','rm',B/pid)`，由通用分流先尝试普通删除。之后重新建目录并探测，不能只看授权回执。仍不通报 `PID directory is not writable` 并停止启动。原版目录级删除有误删别的服务登记风险，见 WTS-11。
- `F/Tomcat:80–90,139–228`。普通读取同目录 setclasspath.bat，将指定 _RUNJAVA 行中的 java.exe 换为 javaw.exe 并写入，初始化所选 base，按 WTS-03 重整，建立 logs、temp、work、webapps。`src/fork/util/ServiceStart.win.ts:159–238` 普通清旧服务 PID，工作目录 B/tomcat，设置 CATALINA_BASE，隐藏 cmd /d /s /c 运行 startup.bat。checkPidFile=false 在 waitPidFile 之前返回。即便发出中间成功，也不能当成最终进程登记。
- 等 3 秒，按 `-Dcatalina.base="<base>"` 普通 ProcessListSearch 取末项，未命中每 2 秒重试至第 20 次，仍空启动失败。`S/Process.win.ts:148–194` 搜索失败可转空。命中后普通写 `B/tomcat/tomcat.pid`，返回 APP-Service-Start-PID。该文件写入没有 Helper 回退，异步异常按 `S/ForkPromise.ts:17–38` 向外拒绝，需留意子进程可能已在。
- 基类合并本次预停 PID。实际启动 PID 非空才 `saveAppPid`，再次验证共享目录，尽力删旧 `B/pid/tomcat.pid`，写 trim 后 PID，尽力 chmod。等收尾完才发终态。此时失败仅日志，仍返回实际 PID 给 main 登记，避免退出时旧 PID 回写。此处与 **启动前** 同一探测的失败结果不同。

## WTS-09　PHP FastCGI 为普通服务反例

`F/Php.win:90–119,135–223,468–565` 覆写 startService。Windows 行的入口是 php-cgi.exe，php.exe 是 CLI。显式检查 bin、version → PHP 自己的 _stopServer → _startServer → _resetEnablePhpConf。没有调用基类的共享目录检查或 saveAppPid。`B/pid/php.pid` 在停服时是历史候选。初始化声明的 `B/php/php.pid` 也并非实际按版本启动文件。

- 缺 `B/php/php-cgi-spawner.exe` 时尝试解包随附 php_cgi_spawner.7z，解包失败暂忽略。getIniPath 普通初始化，安装目录缺 spawner 才复制。删旧运行 ini，复制本安装的 php.ini 到 `php.phpwebstudy.90<num>.ini`，读取 `B/php/fastcgi-workers.json` 内此安装目录的 worker 数。spawner 参数依次为单个 `php-cgi.exe -c php.phpwebstudy.90<num>.ini`、`90<num>`、worker 数字符串。以上全部普通操作。
- `src/fork/util/ServiceStart.ts:464–627` 普通清旧版本 PID，准备启动日志、环境和句柄，安装目录下隐藏 detached spawn，早退失败，默认 2 秒后取实际 PID，普通写 `B/php/php<num>.pid`。写失败报日志并仍返回 PID。低端口 Helper 入口受 Linux 条件限制。随后若有模板，取主次版本拼接替换 ##VERSION##，普通写 `B/nginx/conf/enable-php.conf`。最后一步失败仍可能已有进程，不能启动第二份或用管理员修复。
- `C/PHPFPM/Index.vue:11`、`FastCgiWorkersAction.vue:2–65`、`FastCgiWorkers.vue:66–121`、`F/Php.win/FastCgiWorkers.ts`。Windows 项显示计数，挂载和打开前读取，默认 4，1–64 整数，按规范化安装路径隔离，串行持久化。已运行才确认重启，拒绝重启不撤销已存值。无 Helper 调用，也不能因这个菜单而扩大本次迁移到完整 FastCGI 模块。

## WTS-10　服务停止、进程筛选与退出

1. `src/main/core/ForkManager.ts:102`、`S/Process.ts:37–48,105–150,267–292`、`ProcessSnapshot.ts:28 起`。停止首表严格普通查询，复用 650 ms 快照，启动和登记使旧表失效。查询错误不当作无进程。Windows 根需要可读 PID、命令、创建身份及实际程序，已确认父的有效后代按树纳入，不逐 worker 再授权。
2. `F/Base:198–286,512–537,565–584` Tomcat 取运行登记、共享文件、模块文件和 `org.apache.catalina.startup.Bootstrap` 名称候选，判断 root 命令包含版本 bin 或路径，Windows 规范斜杠和大小写。旧 PID、同名、EXE 相同、不可读根或无父的历史子树不足以确认。过滤该候选不阻断其他有效根。
3. `F/Php.win:255–283,310–466` 实际 EXE 必须是本安装的 spawner 且命令具有本版本专用 ini 的边界标记，再取完整后代。未覆盖孤立根允许精确的该安装 php-cgi.exe 或 spawner 加同一标记。登记值和两个 PID 文件只提供清理候选，不能据此杀进程。交互停止确认后仍有精确残留，最多用新表补停一次，仍残留或查询失败直接失败，保留文件。
4. `S/ServiceStop.ts:37–80,191–237`、`WindowsTaskkill.ts:10–83`。每轮当前令牌一次系统绝对路径 taskkill.exe，`/F` 加有序重复 `/PID <n>`，父在前，无 /T。命令过长、启动失败、超时不拆分或重新授权。明确非零才独立检查是否全部已自然退出。普通交互停止用新表等待确认，默认上限 10 秒。退出上下文且未强制确认时只标记成功命令对应 PID，不声称全树退出、不扫新 worker。清理只对候选内、最终缺席或有该命令完成证据、再次读取仍一致的固定 PID 文件 unlink。空文件、其他版本接管、未确认和失败目标保留。`F/Php.win:413–415` 注释仍提 Helper/UAC，实际执行走上述普通路径。

## WTS-11　Rust 起点、当前反查和决策

起点已有 contracts/bridge.json、PHP discovery 和扩展、Hosts/{Module,Page}.tsx、Tomcat/Sites.tsx、StartupGroup/Page.tsx、verify-tomcat-upgrade.py 等路径修改，无法由此判定具体行。未见 Tomcat Rust 或 hosts 证书实现列入起点。当前情况以本次前审读取时为准。

|项|固定 Rust 与现存保护|当前正式入口、差异及处理|
|---|---|---|
|WTS-02/03/08|`crates/modules/tomcat/src/lib.rs:2` 限 Unix，`base.rs` 原生选择、目录身份和登记，`documents.rs:13–36` 受管文件及大小限制，`service.rs` 前台进程和恢复，`site/controller.rs:85–135` 版本冲突、回滚和延后释放|ADAPT，`crates/application/src/composition.rs:3–4,781–800` 和 `crates/modules/hosts/src/store.rs:5–6` 仍限 Unix。`src/app/Composition.ts:140` 仅 macOS/Linux 提供 createTomcatSites，`src/modules/Hosts/Module.tsx:394` 按 !!sites 展示。`src/modules/Tomcat/{Module,Sites}.tsx` 已有服务、配置、日志和表单结构，不证明 Windows 有宿主。最小链需已装扫描与选择、所选 base、站点事务、启动和运行中重整、失败和文件入口。不能靠假运行状态或测试专用 RPC 达成|
|WTS-03/05|`crates/modules/hosts/src/store/tomcat.rs:85–151` 按 revision 暂存本地叶，`certificates.rs` 和旧 trust.rs 的平台分支不能等同 Windows|REUSE 受管证书和站点所有权。现 `store/tomcat.rs:88–230` 有 repair_tomcat_pairs、deploy_tomcat、save_tomcat，trust_tomcat 限 macOS/Linux。Windows 仍缺通过上述正式入口重整和授权。`src/modules/Hosts/Module.tsx:205` 普通站点触发重载 Tomcat 仅 macOS|
|WTS-04/05|旧 `certificates.rs:19–109,154–182,305 起` 有私有目录、密钥、根身份、受管凭据和标识核验。旧 macOS 的信任流程不能推定为原版 Windows 的产品授权|ADAPT，当前 `src/modules/Hosts/Module.tsx:186–193` 显式请求 saveSite 后 completeSiteTrust。`hosts/src/module.rs:286–326` 先提交才 prepare。`certificates/windows_trust.rs:56–147` 以新叶、revision、id、指纹和单次票据约束，查找、导入、复查。仅派发前选择允许恢复，不重复导入。和原版先查信任再签叶并提交有时序、取消及已写数据差异，必须测失败状态|
|WTS-05 安全差异|按名查询只反映名称存在。原版没有授予替换根或任意导入|`crates/platform/src/windows_helper/certificate.ps1` 当前查询同时要求 CN 与指纹，和原版固定名断言不同。同名异证需单列复验。保留导入前来源、路径链、证书、公钥与指纹复核，不能用任意目录或同名外部证书代替。`crates/application/src/windows_privilege.rs:254–258,340–401` 仅默认根可申请，隔离根不可改系统信任，原版可信 roots 的覆盖范围更宽|
|WTS-03/04 删除|旧 `hosts/src/store/tomcat.rs:155–211` 待替换启动成功、revision 未变且无引用，只释放该 id 未变更的受管 leaf 代的 site.key、site.crt、certificate.json，保留其他文件及根|ADAPT，严守旧保护。当前 `hosts/src/store.rs:1154–1185` Windows 普通站点移除仅删记录，未见相应受保护叶回收。Tomcat 延后释放与原版时点冲突。拒绝任意 id、外部证书路径或整个 CA 目录|
|WTS-06/07|Unix 目录身份、私有文件、陈旧编辑和日志游标、系统文件并发保护应保留|REUSE 当前 `hosts/src/writer/windows.rs` 的 prepare、commit、cancel、sync_with、shutdown 和 `windows_privilege.rs:403 起` 的默认根限制。独立核对 WTS-07，不能因此声称 Tomcat XML、两种日志、Windows vhost 都已接入。原版可输入路径不能扩大为任意特权文件桥|
|WTS-08/10|Rust 仅受管实例可控，私有部署与目录回执保护先于共享目录级删除|ADAPT，未见 Windows Tomcat 正式入口。原版 `rm(B/pid)` 可能删除其他模块登记，须保留隔离，证明实际 PID 目录所属和失败行为。不能暴露全局递归删除。不得借工具箱 kill、端口扫描、RunAs 启动服务来补缺|
|WTS-09|旧 `crates/modules/php/src/lib.rs:2` 仅 Unix，`fastcgi.rs:1–16` 是私有池 Unix socket ping|当前 `src/modules/PHP/Module.tsx:73 起` 和 `crates/modules/php/src/windows.rs` 提供 CGI 行、命令与文档。REUSE 已有受保护文本动作。完整 Windows spawner 及 worker 业务无新增 Helper 动作，不据此申请服务权限或宣称已完成 PHP 模块迁移|

## WTS-12　历史、原断言及复验

历史用 `git -C ../FlyEnv log -S '<符号>' --all -- <路径>` 和 `git -C ../FlyEnv show <提交> -- <路径>` 对照。`cc3b95f8` 引入 ensureAppPidDirWritable，`26f18f30` 的 #700 串行 SSL，`211b6ca5` 保留人工 Context，`361e0a02` 重整及 updateAutoSSL，`7c23438a` 共享首表，`f84aed13` 取消后重查、Windows 归属与普通 taskkill。旧用例在 `885e2c2b` 删除，按 `git -C ../FlyEnv show 043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/<名称>-test.ts` 阅读。固定原版仍有 renderer-operation-boundaries-test.ts 的控制器检查。

- WTS-02/03，tomcat-renderer-setup、tomcat-site-drawer、site-data-directory、tomcat-site-controller:37–87。选中 A、运行 B、双击保存，验证只持久化一次且 B 重启，未运行不启动。hosts 拒绝应保留列表警告并跳过重启。tomcat-site:160–176、tomcat-site-save:56–126、tomcat-server-xml 覆盖手工证书、旧 id 优先、人工文件冲突回滚。
- WTS-04/05，windows-privilege-choice:263–272,397–409。坏本地根或目录缺失不改变固定名查询。另测同名异证、查找拒绝、导入取消再试、并发 Park、删除 A 时 B 缺 key、启动重整多条。核授权次数、根与叶文件、列表、XML 和其他站点均符合对应阶段。
- WTS-06/07，改日期验证日志，测试首次拒读、另存取消、默认文件缺失、链接替换、非法父目录、系统 hosts 无变化及退出有未完成写入。记录文件前后摘要及提示，禁止失败后写空。
- WTS-08–10，php-fastcgi-workers:18–87 限 PHPFPM 行及常规启动，windows-service-stop-timing:108–126 区分探测和实际停止。补测启动前与登记前两次 PID 故障、同号异安装、旧 PPID、权限拒绝和退出只得命令证据。禁止误杀、提权和丢失已启动实例。Rust 既有 `crates/modules/tomcat/tests/foreground.rs` 和 `crates/application/tests/tomcat_sites.rs` 只作受保护行为参照。

本次只读源码、历史和断言，未运行构建、GUI、系统动作或测试。Windows 实机与同语言、尺寸、主题截图，授权拒绝、回滚和真实进程结果均待验。关键差异开放，未判定 COMPLETE。
