# Windows 站点、Tomcat 与帮助程序独立后审

## 范围和结论

**OPEN。** 2026-12-28，`/root/consumers_post`。针对 [WTS 独立前审](helper-windows-service-pre.md) 的 187–192 补包，并复查审查中并入的 194 修正和后续两处页面回读。已见 Windows 正式注册、已安装版本发现、独立目录、受管前台启动、站点 XML、证书及系统 hosts 接线。原机服务启动、信任和文件授权未获验证。Mac 的实际 JVM、模拟证书库和 Windows 交叉检查各自只能证明部分行为。没有 Windows 同态截图或完整用户路径证据。

- 按 AGENTS.md 和 flyenv-migration，复查两仓 `git status --short --branch`、HEAD。原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 工作区干净。Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，结合 `/tmp/flyhelper.start` 区分既有改动，核对相对起点的 diff 和未跟踪文件。包含 `store/release.rs`、`certificates/windows_trust.rs`、`process/windows_service.rs`、`windows_private.rs`、`helper_tomcat.rs`、原生桥、UI 和脚本。只读源码和指定范围内的已有日志，未运行构建、GUI、服务、证书导入或系统文件操作。
- 以下原版路径中 `C` 为 `src/render/components`，`F` 为 `src/fork/module`。新版 `T` 为 `crates/modules/tomcat/src`，`H` 为 `crates/modules/hosts/src`，`P` 为 `crates/platform/src`，`A` 为 `crates/application/src`。日志短名指 `/tmp/flyhelper-<短名>.log`。既有 Rust 受保护行为保留并说明影响，未把原版历史缺陷、旧测试、其他模块实现或可执行文件存在作为新授权依据。

## WTS-01、02　发现、行操作和目录

1. **双向入口。** 原 `C/Tomcat/Index.vue:3–96` 五页为服务、版本管理、server.xml、web.xml、日志。`setup.ts` 按 bin 记所选 CATALINA_BASE，默认 server/tomcat/tomcat<主版本>。`src/app/Composition.ts:116–146,193` 接入 Tomcat 服务和站点分组，`src/modules/Tomcat/Module.tsx` 与 `T/lib.rs`、`A/composition.rs` 现均为 Windows 提供 installations、service、check、config、logs 和站点操作。`BasePath` 取 `documentTarget`，选择和打开走原生目录入口，保存绑定在后端，未增加任意路径授权。UI 无可选版本时显示通用未选择文案，编辑按钮仍可开目录但不绑定。原文案为 needSelectVersion，原 setter 缺 bin 也不保存。
2. **探测名、行键和实际程序。** 原 `F/Tomcat/index.ts:45–77,312–365` 与 `src/fork/util/Version.ts` 通过自定义目录、where 和 app 搜索 catalina.bat，调用同目录 version.bat，成功行改为 startup.bat。`T/discovery.rs` 用 `P/discovery/windows.rs` 的 PATH 快照、用户目录、当前和旧 FlyEnv app 根查 catalina.bat，按实路径收集，改行 bin 为 startup.bat，以系统 cmd 隐窗在安装 bin 下执行固定 `call .\version.bat`。合并输出，要求成功状态和 Server version 横幅，按数值排序。失败送 InstallationScan 的失败记录。原 versionFixed 规则和逐字错误显示不由数值排序本身证明。
3. **保护和范围。** 现在查 startup、catalina、setclasspath、version 四个批处理和 bootstrap、tomcat-juli、catalina 三个 JAR，校验 canonical 路径、指纹、缓存和扫描代次。复用前查安装仍然一致。缺任一文件、非数值版本后缀、运行环境不完整可能比原版早失败。启动时按 JRE_HOME、JAVA_HOME、可发现的 java.exe 取运行时，要求绝对路径、探测成功、至少 Java 8 和复验身份。version.bat 自行使用当前环境，不能证明所有行一定使用与实际启动相同的 JDK。
4. **版本管理仍缺。** 原 `C/Tomcat/Index.vue` 显示静态版本源，Windows `F/Tomcat` 处理 zip。新版五个 Tab 仍在，但 Windows manifest 不提供 versions 与 packageCatalog，`Module.tsx` 仅 Mac 传静态源。这里只确认已装发现及选择、控制接线。Windows 在线安装、删除、版本源界面不由本帮助程序包或发现测试关闭。
5. **目录副作用。** `T/base.rs`、`documents.rs:129–234` 按安装与主版本管理 `tomcat/profiles/tomcat<主版本>`，原生选定目录记 bases.json 及五个子目录的卷、索引。拒绝重解析、受管路径重叠或身份改变。读取文档目标即可初始化目录，故打开服务页也可能建私有 base。原 `_initDefaultDir` 仅在需要时复制现存十个 conf 文件，已有 server.xml 即返回。新版同一清单、无自动 .default，要求 server.xml、web.xml 可得，按私有模板限制监听，不覆盖已有文件。已有 base 另核 webapps、logs、work、temp 等目录。路径选择本身没有授予提升读写。

## WTS-08、09、10　Windows 进程和启动条件

**原版。** `F/Base/index.ts:337–419,466–504` 在预停后和登记前检查共享 server/pid，探针失败可能普通修复再 `tools/rm`。前者仍失败会阻断，后者失败记日志并保留实际 PID。`F/Tomcat/index.ts:80–90,139–228` 改 setclasspath.bat 的 java.exe 为 javaw.exe，以所选 base 隐窗运行 startup.bat，3 秒后查命令行 base，未命中每 2 秒再查，至多 20 次。`src/shared/Process.ts`、`ServiceStop.ts`、`WindowsTaskkill.ts` 对 Windows 查创建身份、根和后代，再普通权限有序 taskkill，交互确认和退出命令完成是不同结果。服务启动或停止没有借工具箱提权的依据。

**现有替代路径。** `T/service.rs::plan/launch` 先验证安装和 base，拷配置到 temp/run-*，准备部署，保持所选目录的 logs 与 webapps 通过 `P/windows_link.rs` 联接到私有运行树。bin 下自建空 setenv.bat，独立 temp、work。监听检查与端口预留、日志可写检查先于停止已有实例。设置运行时 JAVA_HOME、JRE_HOME、CATALINA_HOME、私有 CATALINA_BASE 和 IPv4 偏好。系统 cmd 隐窗，工作目录为安装 bin，等 stdin 后 `call .\catalina.bat run`，不改安装脚本。原来按安装和用户 base 的 setenv 行为、实际 JVM 所见路径、临时目录和环境变量在此存在差异。

- `P/process/windows_service.rs` 新建不可继承的私有 Job，对其设置关闭即终止。先启动只等待输入的 cmd，再 AssignProcessToJobObject，成功才经独立管道释放。分配失败杀回并等直接子进程，输入失败关闭 Job 回收。`GetExtendedTcpTable` 只接受 IPv4 回环的对应端口，`IsProcessInJob` 核实际归属。先取首个 HTTP 监听 PID，再验证同一 PID 拥有全部 HTTP、HTTPS 和启用的 shutdown 端口。43 秒内达不到条件报错并清理，已切换的旧计划可尝试恢复。启动中单次表查询错误转为未就绪继续等待，最终可能只有通用超时。PID、进程名称、外部响应单独不能认领实例。
- `crates/core/src/service.rs` 的 OwnedService 管启动、重启代次、停止和退出，`stop_owned_job` 只终止自有 Job。`T/lib.rs::shutdown` 同步停止，Runtime 在目录身份未变时先移除自身两个联接再清理运行树。没有从外部 PID 文件接管进程、未调用 taskkill、未提升执行服务，也未把共享目录 rm 移入新版。这里保留既有私有实例和回滚保护。旧进程接管、共享 PID 两次故障及其用户结果没有一比一复制，不能通过恢复全局递归删除来弥补。
- **可定位条件。** `T/server_xml.rs:70–128` 要求 shutdown 禁用或显式回环，HTTP 至少一个，Connector 仅固定端口和受支持的回环 HTTP 实现。Windows 允许 1–65535，不借 Linux 低端口授权。私有模板会改写活动端口属性。选已有原厂式 `<Server port="8005" shutdown="SHUTDOWN">` 且 Connector 无 address 的 base 可以绑定，但保存站点或启动时被拒。`P/windows_link.rs::record` 只接盘符路径，UNC 目标无法生成联接。非 NTFS、junction 权限不足、长路径和用户名含特殊字符均未见实机结果。以上是启动适配边界，不能从交叉编译推断可运行。
- **PHP 反例。** `F/Php.win/index.ts:90–119,135–223,255–283,310–565` 以 php-cgi 的安装为单位，spawner、专用 ini、worker 数、版本 PID 和 Nginx 片段均为普通操作。未调用共享 PID 探针，不可改为通用管理启动或升级终止。新版现有 CGI 选择和文件动作不证明完整 spawner、worker、残留清理已迁。该独立业务继续 OPEN。

## WTS-03　Tomcat 站点、XML、回滚及服务动作

1. **前端。** 原 `C/Host/Tomcat/{ListTable.vue,Edit.vue,TomcatSiteController.ts,TomcatSiteSaveOperation.ts}`。新 `src/modules/Tomcat/{Sites.tsx,SiteRow.tsx,SiteValidation.ts}` 可从站点分组进入，新增默认 SSL 与自动开关均关、端口 80/443、无别名。选根扫描一级文件夹与 WAR，Context 及 rewrite、手工证书、端口和名称分别校验。快编空白或跨组重名恢复旧值，只有值改变才送 edit，删除先确认，忙时不再提交。原整行双击和行外提交，现在以单元格双击、失焦或回车提交。原站点 URL 图标按写 hosts 和 Tomcat 运行状态标 active，现 SiteRow 未获得两项状态。二维码由注册 ID、修订计算，原生 `TomcatPanel.saveSiteQr` 现可从此行到达。不能推断普通 Web 行的 Windows 二维码也已启用。
2. **保存与版本。** `T/site/controller.rs::save_site` 在操作与文件锁下优先取实际运行 bin，否则首选 bin，检查安装身份、base、非删除记录。`A/composition/tomcat.rs` 共享统一 hosts 文档，`H/store/tomcat.rs` 核修订、ID、既有行类型及新增许可，删除取登记的原记录。新增置顶项后插入，编辑保留未知字段。原 `F/Host/index.ts:192–238` 在 Tomcat 校验前另查同名既有普通站点的同协议端口，现独立 save_tomcat 没有同一段跨类型端口比较，otherNames 只参与快编。应分开测试前端直接新增、编辑与快编，避免用全域名禁用替代原 #700 端口规则。
3. **验证与部署。** `T/site/mod.rs` 对当前记录要求有效主机名、绝对目录、合法且不重复的 Context、自然路径匹配、手工证书存在、两个端口有效且开启 TLS 时不同。旧记录重整放宽已有路径，单独隐式修复。`site/xml.rs` 转换 Windows 盘符和 UNC 的 verbatim 前缀、用正斜杠和 XML 转义，覆盖 appBase、docBase、日志及证书路径。按端口归并 HTTP 和有效 TLS，用主机有序表首项作默认，加逐域 SNI。原 `ServerXML.ts:120–148` 用 localeCompare，Rust 用规范化排序，特殊域名排序仍需同态样本。保留人工属性、人工 TLS 与阀，冲突的 Host、Context、Connector 或 RewriteValve 拒绝。识别 PhpWebStudy 与 FlyEnv 管理标记，未照搬原全文件字符串替换。
4. **提交和失败。** `site/files.rs` 按受管标记区分独立 Context、rewrite 与手工文件，冲突失败。`publication.rs` 记录基目录、父目录、实际文件身份及前后内容，Windows 用卷序号与索引。先准备隔离配置，再按变更发布，迟到冲突只反向恢复本次可确认的内容。新建不覆盖，保留原 CRLF，拒大于 1 MiB。失败丢弃本次暂存叶，不删除原根或用户证书。原 `F/Tomcat/index.ts:272–309` 先持久化列表再重整，失败回写前表与快照。Rust 在站点更新事务内先应用经校验的 XML，站点写入失败再反向恢复，回滚失败向上报告。启动时隐式修复会把新叶路径写回文档，原 `ServerXML.ts:272–290` 没有二次保存 host 列表，属持久化差异。
5. **后续动作。** 保存回包提供当时运行的 bin 与 generation。`Sites.tsx` 处理证书结果、更新当前列表、关闭编辑，再等待 `reportDns`。同步拒绝或站点警告保留新列表、跳过重启。未运行不启动，若需重启复查站点修订后传原 bin 和 generation，finally 清理 busy。原 `TomcatSiteSaveOperation` 重启返回字符串保留警告，抛错返回失败。当前错误经报错区反馈，提交已成功后表单已关闭，不能理解为站点回滚。原缺版本提示、成功与警告通知、整行删除 loading 的 Windows 同态证据均缺。

## WTS-04、05　Web 签发、可信源和回收

**原版基线。** `F/Host/{Host.ts:95–117,SSL.ts:19–137}` 对启用自动 SSL 的新增、开关变化、名称或别名集合变化、证书对缺失串行签发。Park 子项清空旧路径后各自检查。Windows 本地根缺失才生成，随后每次签发先查 LocalMachine Root 固定 Subject，未命中才导入公开 CRT，之后清理旧目录并签叶。查找失败不等于未命中。取消可留下本地根但没有本次成功叶，重试仍查。原 `F/Tomcat/ServerXML.ts:272–290` 在启动或整表重整时对每条启用自动 SSL 的 Tomcat 调用 `updateAutoSSL(host,host)`，只有有效对参与 TLS。

- **签发和复用。** `H/store.rs::issue_certificate`、`store/tomcat.rs::issue_tomcat`、`certificates.rs::leaf` 按受管 ID、配置类型、根身份、域名集合及证书与密钥判定。Windows 本地用 RustCrypto 生成 RSA 2048、SHA256、3650 天、127.0.0.1 和域名 SAN，独立随机序列、最小用途及私钥访问保护，不调用解包的 OpenSSL。原版另有 .srl、CSR 等中间文件。旧外部对可在满足条件时复用，不构成导入根的依据。Tomcat 只签规范化的单站 SNI 名，旧别名不用于受信身份。完整复用、手工和仅打开表单不触发导入。Park 虽逐项生成，Web 的 automatic_leaf 只取首个合格新叶，统一根只准备一次请求，未复现原逐项查询次数。
- **固定名与精确验证。** `H/certificates/windows_trust.rs::ensure` 将 FindByName、Import 与 VerifyImport 分开。`A/windows_privilege.rs::certificate_access` 查询先普通调用，只有权限拒绝且当前未提升才请求所选途径。`P/windows_helper/certificate.ps1` 首查只看 `CN=FlyEnv-Root-CA`，即使存在同名异证也不因此重复导入，不能由同名断言本机新链已可信。查询脚本不打开本地文件。导入与复验才带 64 位小写十六进制指纹。已提升直接执行，未提升的机器级写由 UAC 或 Helper 处理，读取错误不得降成未命中。
- **注册来源。** `H/store.rs::registered_for` 和 `certificates/registered.rs` 在签发授权票据和继续操作时复查共享修订、ID、类型、固定 leaf-* 目录、标记、SAN、根和叶的密钥匹配与链。Web 和 Tomcat 共享 Windows 负责对象，前端只能凭票完成或撤回。实际服务入口仍需默认数据根和有效已登记证书，隔离根不能改系统信任。这与底层单独按名查询不依赖本地 CRT 是两层条件。`src/modules/Hosts/SiteCertificates.ts::completeSiteTrust` 在页面失效或用户取消时撤票，确认丢失不重发注册。单个 pending 槽在新申请时替换，交错窗口及跨表并发需要实机检查。
- **执行端。** PowerShell 导入前查固定用户目录、路径链、公开 PEM 类型、指纹、CN、自签约束、有效期及用途。`helper-go/site_ca_windows.go` 从连接 PID 与预期 SID 取 LocalAppData，按句柄复验最终路径、单链接与有界证书字节，再以已验证 DER 导入。`health.ps1:76–85` 按名首查发旧单参数，带指纹的导入和复验走三个参数。旧 `helper-go/module/host.go` 的 Windows 固定名查找不受支持，普通查拒绝而已选 Helper 可在这里失败。不能把三参数查询或 UAC 的成功外推为旧查找可用。保留协议错误，不当作缺证书自动写。
- **结果与次序差异。** 只有明确派发前的选择请求可保留票据。尝试导入后还查指定指纹，未收回执但已可见可单独确认，不可见不重放。与原先信任再签叶不同，新版先签叶、提交站点和部署，再由交互端请求信任。取消或错误出现时叶、登记或 XML 可能已经存在，提示警告，独立 hosts 结果继续。完整对再次保存不会自动重查，原取消后重试能再查的条件不同。此为保护差异，未证明取消结果一比一。
- **回收边界。** 原 `F/Host/index.ts` 普通站点重建或删除清固定 CA/id，Tomcat 仅删除且重整成功后取旧 autoSSL ID。新版 `H/store.rs` 根据旧登记捕获变更前的证书，`H/module.rs::apply` 收到 Web 应用反馈后才 `release_applied_leaf`，applyError 时保留。Windows `A/composition.rs:272–298` 当前仅接 Nginx 的 apply_sites，没有原四引擎同时生成和应用的证据。`H/store/release.rs` 复核修订、引用、目录和受管证书，仅清 site.key、site.crt、certificate.json。`P/windows_private.rs::PendingRemoval` 在校验前留 ID 和摘要，逐一复验，先全部打开再按句柄标删除，拒绝更换、重解析和多链接。失败尽力结束，不承诺三文件同时回滚。无任意路径 rm、删除用户证书或移除系统信任。运行中的 Tomcat 由 Launch 持有 RetiredLeaf，旧 JVM 或可回退计划释放后才尝试回收，并重查当前文档。原删除返回前即尝试清理，时点不同。若缺权限，未见原受控 rm 的窄目标续作。

## WTS-06　配置和日志的可信边界

| 原版用户动作 | 187–192 当前路径、影响与待验 |
| --- | --- |
| `C/Tomcat/Config.vue` 与 `C/Conf/setup.ts`。当前 bin 的两个 XML，默认文件存在才可点，点击读取。文本 IPC 权限拒绝进入受控普通重试，5 MiB 自定义载入，另存 apache-custom.conf | `Module.tsx::makeDocuments` → `T/documents.rs` 用 bin、版本和 base 身份生成文档标识，读写校验当前选中、修订、XML 与私有文件，沿普通 `files::read_config/save_private_config`。默认按 `.xml.default` 取，不自动生成。通用导入已有原生选择的保护读，另存传 apache.conf 只拼一次后缀。此处未注入 PHP 的 `compareWithImported` 与 `defaultAvailable`，原 Conf 载入作为比较基线和默认按钮按下才读取，均需分开验证。原存盘后等待约 800 ms 的运行态重启与失败重试也不能只看 `saveWithRestart` 作为通过 |
| `C/Tomcat/Logs.vue:28–45`。Windows 在页面创建时固定本地日期，对应 `catalina.yyyy-MM-dd.log` | `documents.rs::console_name` 和 `P/paths.rs::local_date` 用 GetLocalTime 生成同名日志，但每次解析目标重新求日期。跨午夜仍开着的页面可能切文件。`Launch::log` 另写 catalina.out 捕获进程输出，服务标签显示日期日志。前者的内容不能替代后者实际可读 |
| `C/Host/Tomcat/ListTable.vue:276–285`。75% 站点日志抽屉，旧参数 vhost/logs 下 `<name>-tomcat_access_log`，与 Valve 输出后缀不同 | `SiteRow.tsx` 以 site:id:name 读取，`documents.rs::log_target` 再核当前登记。新版按站点 ID 私有日志目录寻找日期合法且最新的 .log，缺日期时使用不带日期的 .log。与旧调用参数及轮转选择不同，不能归为服务日志 |
| `C/Host/{Vhost.vue,Logs.vue,Index.vue}`。普通 vhost 补齐、修改、日志、清空、站点备份与导入、rewrite 等 | 现有 `Hosts/Module.tsx` 和 SiteVhost、SiteLogs 等 UI 不能证明四个引擎在 Windows 均有后端。旧文件恢复及相邻文件备份入口仍有 Mac 条件。缺少在 Windows 固定受管范围内的普通拒绝、受控重试及终态证据。原生成配置、watch、stat、复制和选目录本为普通动作，不得整体改为特权文件桥 |

**具体开放问题。** `T/documents.rs::ConfigProvider/LogProvider` 和 `Module.tsx`、`SiteRow.tsx` 仍无原生 XML、默认 XML、服务与站点日志首次普通权限拒绝后的 Windows 专用续作。原 `src/main/core/AppNodeFn.ts:700–790` 与 `src/shared/WindowsPrivilegeOperation.ts` 仅允许可信范围内再校验、普通重试后仍拒绝才提权。自选外部 base 无此依据。既有 revision、根目录、实际文件及日志游标保护不能因补接授权而弱化。

**清空身份。** `crates/core/src/files.rs:486–545,677–689` 对 Windows 普通日志回传的 file_id 用创建时间，单链接检查仅在 Unix。`clear_module_log` 确认后按此标识截断。现有检查无法可靠排除同创建时间的替代文件或原文件的其他硬链接。`append_service_output` 虽已对 Windows 复验 `windows_private::file_identity`，这条断言未覆盖读取和清空。应在 Windows 对服务日志和站点日志分别构造换代、硬链接和未确认清空，要求保留非目标字节。

## WTS-07　系统 hosts 独立结果

- 原 `F/Host/index.ts:395–457,552–600` 与 `C/Host/Hosts.vue` 把自动同步、手工改整份、预览和 DNS 刷新分开。新版 `src/app/Composition.ts` 在启动后提交同步，Helper 安装后经 `syncAfterHelper` 独立同步。`src/modules/Hosts/Module.tsx::reportDns` 在 Windows 调 `syncSiteHosts`，普通 Web 登记尝试重启后异步报告，Tomcat 保存等待结果后才决定重启。不能把设置落盘失败、站点写入和 hosts 授权作为一次可重放操作。
- `H/split_dns/hosts.rs` 开关变化校验修订、先写系统文件再存选项。`H/writer/windows.rs::sync_with` 启用时先尝试写预览，再构造全表条目，关闭时先尝试删除托管块再留预览。包含 Tomcat，保留去重、IPv6 和回环排除。`hosts_path` 来自系统目录，不固定盘符。`windows/file.rs` 普通打开失败只对权限拒绝转授权，普通提交复验原快照、写、截断、同步和尽力恢复。特权提交绑定原 ID 与内容摘要。手工编辑有预览与一次性确认，带时限，Replace 不走 DNS 刷新。自动实际变化才尽力刷新，不回滚成功写入。
- **差异。** `Writer::status` 依赖可授权的默认根和绝对系统路径。不可用时 sync_with 返回 Ok(false)，上层以未抛错作为同步通过，隔离根下不能据“已重启”证明 hosts 写成。`publish` 没有本次 receipt 且目标为空时跳过，已有块不符合当前或目标凭据时拒绝。`shutdown` 先关闭并撤回 pending，再通过同一发布路径清理。相对原版退出时无需 host.json 即清全部完整块，新版仍有当前所有权保护，其他进程遗留块可能保留。closing 禁止新选择，已选途径的失败不能自动重放。
- 源码有 `H/writer/windows/tests.rs` 的普通读写、预览撤票、编辑换代、拒绝和未知结果用例。本批指定日志未提供 Windows 真实系统 hosts 的字节、权限动作、退出和刷新结果，不能把这些断言的存在列作原机通过。

## WTS-11　审查中修正及残余差异

**运行 B、选择 A。** 192 在 `T/service.rs` 仍用偏好校验 `RestartSaved`，故持久化 B 的配置可以成功，接着会因 A 不是 B 阻断重启。原 `TomcatSiteController` 按快照重启 B。194 将同一运行代次的保存后重启从偏好约束中剥离，保留 OwnedService 的运行 bin 和 generation 检查。双安装实测已覆盖 B 重启、保留 A 和拒绝旧代次。仍缺 Windows 进程树和双击事件实证。

**非当前站点签发。** 192 仅对当前自动 SSL 保存请求信任。B 缺 key 时，删除 A、编辑无 SSL 的 A 或直接启动可为 B 补签，但没有可用的 B 信任请求。194 工作区现有以下修正。

1. `H/store/tomcat.rs` 向上交付第一个真正补签的登记 ID。真实 `Sites.tsx` 提交包括删除在内均带 `trustRepairs`，当次自动 SSL 另带 `trustCertificate`。`T/site/controller.rs` 只在提交后、离开两个锁，再凭修订优先取本次获授权新签的当前站点，否则取获授权的实际补签项。复用和未请求的旧客户端不因此获授权。
2. `deploy_tomcat` 写回后的修订和 ID 放进相应 Launch 的 Repair。监听就绪后首次绑定运行代次，`trustDeployment` 核 Running、实际代次和 active 计划，取走一次后离锁送同一登记核验。`src/modules/Tomcat/Deployment.ts` 包装 control、startVersion 和 restartSaved，显式前台成功并且页面有效才认领。后续信任拒绝或提示安装不会重发启动。`Module.tsx` 将交互标志传至组冷启动，切换版本亦传递。站点保存及普通 Web 联动重启都绑定此入口。
3. 背景静默、停止、失败恢复或离页不会由此发起 UI 授权。该限制在调用端，服务端检查的是代次与登记。原版遍历时即可请求，现为运行成功后才可领取，已签发却未领取的完整对后续不会因复用重试。Windows 同一根多站点只取一项。原版逐项、时点和取消影响仍有差异。旧协议兼容和已有保护不能作为一比一签收理由。

**跨模块修订。** Web 保存 A → 重启在跑的 B → 为 Tomcat 缺对项补签写回第二个共享 revision。初版页面仍存第一版，下一次编辑会冲突。最新 `Hosts/Module.tsx::workflow` 在重启的 finally 回读，`SiteCertificates.ts::afterTomcatRestart` 同一修订保留原结果，修订变化但 Web 行未变且无新错误时保留原 applyError、staged，外部修改则用新表。`Tomcat/Sites.tsx` 也在重启后回读。两处以页面仍有效且本地仍是本次修订为更新条件，回读失败单独提示，未自动重存。已查工作区修正及 `tests/architecture/helper-tomcat.mjs` 在同版本、补签、外改三种结果上的断言，未见完整交互复验。应补 JVM 失败前已写回、Web 应用失败、快速连续保存及切页。

## WTS-12　证据范围和再验

历史核对原版 `cc3b95f8` 共享 PID、`26f18f30` 串行 SSL、`211b6ca5` 人工 Context、`361e0a02` 全表补证、`7c23438a` 快照、`f84aed13` 选择和终止。对照 `885e2c2b` 删除前 `043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/` 中 tomcat-site-controller、tomcat-site-save 及 windows-privilege-choice 的旧断言，保留忙时拒绝、停着不启动、同步失败保留列表、冲突回滚和查询与本地目录解耦的语义。查阅历史没有重跑旧版。

| 指定日志 | 实际支持的结论 |
|---|---|
| `ps187` | 内存证书库通过固定名、精确 DER、错误、坏 PEM、导入一次与复查。另见 PowerShell 编译回环、管道签名与丢回执、40 个组合用例及三个 Go 缓存结果。没有操作 Windows 机器根存储或真实弹窗 |
| `cargo187`、`cargo190` | 仓库路径下筛选的 application 21、hosts 16、platform 7，再有 hosts 19。均有限定过滤 |
| `cargo191`、`tc191`、`tc192` | 临时副本，hosts 21 含 Web 成功才释放、外改保留、应用失败、链接与证书替换。Tomcat 两次各 14，含 XML、CRLF、发布回滚等。Mac 跑通的可移植逻辑不能代替 Windows 文件系统 |
| `cross187/190`、`cross191`、`cross192`、`cross192b/192c`、`cross192-tests`、`ct192test`、`cross193` | 187、190 和 193 有当前仓库的 dev 完成记录。191、192 系列是临时副本，192 首次 E0425 找不到 append_service_output，之后相关重查完成。有警告，未运行 Windows 测试程序 |
| `arch192`、`arch192runtime`、`arch192self`、`wire191`、`wire194`、`nsh192`、`nsh194` | 生产边界、运行时及负例通过。协议从 84 DTO 或枚举、648 个模块方法到 84 和 649，拒绝漂移。原生扩展检查和构建完成。不能证明最新 TSX 的完整操作或页面同态 |
| `tomcat192`、`tomcat192mac` | 当前仓库 Mac 实际 JVM，helper_tomcat 1 项、tomcat_sites 2 项。覆盖叶复用、陈旧提交保留 XML、删除时补签、启动重整后本地 HTTP、停止回收、安装脚本未改，以及真实 HTTP 与 SNI、手工对保留、导出碰撞。应用使用独立目录，保存请求未附 UI 授权标记 |
| `tc194`、`ca194`、`cross194`、`x194-test` | 临时副本 Tomcat 15 项含就绪前、其他代次及重复领取拒绝，hosts 21 项。跨平台代码及测试类型检查完成 |
| `tomcat194` | 当前仓库 Mac 的 `crates/application/tests/helper_tomcat.rs` 单项通过，4.66 秒。两套安装、实际 HTTP、B 保存重启、错误代次与偏好 A。Windows 条件编译中的私有根拒绝信任和重复领取空回包未在本次运行。多份日志明确 Development Helper unavailable，不能推断开发机已安装 Helper |

**仍需 Windows 同态复验。** 按原版和新版同语言、主题、尺寸，从已装行、目录、站点抽屉及快编开始。取干净安装和已有 base，含空格和非 ASCII 路径。核实实际 Java 命令、Job、端口、HTTP 与 SNI、本代停止、外部同端口及失败恢复。覆盖同名异证、查询拒绝、导入取消和丢回执、多条缺对与停服前后回收，记录前后系统根、登记、XML、文件与 PID。分别走 XML、默认、两种日志、Web vhost、系统 hosts 和退出时未决写，核对提示、变化与拒绝后的原内容。以现有证据不能关闭 WTS-06、Windows 实机和视觉验收，亦不能据此宣布 PHP、下载和全引擎迁移完成。
