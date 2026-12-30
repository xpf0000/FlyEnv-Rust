# 帮助程序受保护资源独立前审

## 范围与证据

原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。先独立查原版消费者、契约、历史与断言，再查 Rust 起点。未看主清单或实现 diff。仅源码前审，未运行应用、构建、测试或系统操作。主清单对账、截图、平台实测及后审待办。

两仓复现用 `git show SHA:路径`、`git grep -nE 模式 SHA -- 目录`、`git log SHA -- 路径`、`git log --all -S 关键字 -- src`。追踪 Helper.send、ByRoot、handleHost、updateAutoSSL、makeAutoSSL、readFileStrict、writeBufferBase64。原版默认省略 src/，页面省略 render/components/，业务模块省略 fork/module/。

`/tmp/flyhelper.start` 有 111 条任务前状态，含桥契约、Wire、Conf、Log、LanguageProjects、Hosts、Tomcat、多处 PHP、MySQL、Nodejs、Podman、测试及文档。只知路径已改，工作区差异不归本轮。以下 Rust 行号均指固定起点。

## 站点证书

### CA-01 正式窗口与操作顺序 · ADAPT

- `render/App.vue:9` → `Main.vue:1–15` 全高容器，侧栏、路由和 90% 工具抽屉。`Host/aside.vue` 按 showItem 显示，30px 图标、站点标题、/hosts 激活。`Host/Index.vue:1–101` 顶栏 gap-2.5，项目类型、许可控制的添加或锁、更多、打开 hosts、写入开关。普通和 Tomcat 列表分别有添加、编辑、删除与二维码。
- `Host/Edit.vue:1–36,182–245,370–371,705–789` 及 `Host/Tomcat/Edit.vue:1–30,129–167,287–289` 共用 500px 抽屉，禁遮罩关闭、销毁内容、无默认标题，头部返回与添加或编辑、右侧保存，忙时 loading 且禁用。内部滚动，普通页 p-3 包裹 p-5。共享 `render/style/index.scss:708–714,746–750` 的标题和开关行 15px、600 字重，标题上下 22px 左右 10px，开关两端对齐。SSL 关闭时隐藏自动开关和证书、端口。普通新建 useSSL 与 autoSSL 均 false。开启后间隔 12px 显示自动管理证书，关闭自动时显示证书、密钥选择且必填。Tomcat 有独立端口校验，无问号。中英文源在 `lang/{zh,en}/host.json:18–20,70–73`。
- `Host/SSLTips/index.vue` 仅普通表单，12px 问号、左距 5px，hover 顶部 480px，注意标题、保留换行的说明、mt-4 两枚 small 按钮。复制命令按 macOS、Windows、Linux 分别生成 security、certutil、分发行版安装文本，写剪贴板后提示成功。显示文件定位 BaseDir/CA/FlyEnv-Root-CA.crt。两者均不执行导入，原版不要求已有已注册证书。Linux 复制文本目标名缺 .crt，和实际 RPC 不同，记录缺陷，勿把剪贴板文本当作特权脚本。
- 保存先 checkItem，新建没选 PHP 先确认，取消不提交。running 置位、深拷贝、主机名 URL 归一，再 `render/util/Host.ts:13–82` 等数据目录就绪，调用 fork。code 1 展示错误并返回字符串，result !== false 即关窗，目录未就绪 false 留窗。成功触发重载，替换内存列表，更新当前列表，异步 writeHosts 并提示成功。卸载恢复浮动按钮。
- Rust `src/modules/Hosts/Page.tsx:20,560–581` 的 supportsCaddy 只含 macOS/Linux，Windows 隐藏自动管理。`SiteSslTips.tsx:10–110` 与 `Module.tsx:260–274` 仅 Mac 悬浮有两按钮，依赖 authority，命令不同。其他平台仅复制路径。固定和诊断是存量差异。`src/modules/Tomcat/Sites.tsx:224` 另有自动开关。需分别核实同字号、窗口、明暗、中英文、关闭与忙态、错误、遮罩和按键。

### CA-02 消费者、签发门槛及副作用 · ADAPT

- `Host/index.ts:72–154,156–249,251–318,359–392` 读取站点列表，校验许可与同名同端口等约束。常规虚拟主机排除 java、node、go、python、tomcat。添加先自动填重写、updateAutoSSL、写 Caddy→FrankenPHP→Nginx→Apache、目录权限，然后 park 和列表插入并保存。park 一级子目录生成新 ID、清空证书和 rewrite、前缀名称与别名、略过同名，子站并行 _addVhost 且不 chmod，全部成功才整体插入。任一子站拒绝时该层返回 0，父站仍可保存，已发生子站副作用未统一撤销。
- 编辑缺 Nginx、Apache 或 FrankenPHP 配置，或 useSSL 改变时，先删旧 VHost 和旧 CA/id 再添加。增量路径先 updateRootRule，再 updateAutoSSL、Apache→Nginx→Caddy→FrankenPHP。删除顺序 Nginx→Apache→Caddy→FrankenPHP→尽力删除 CA/id，再移除列表记录。没有删除系统信任或共享根的动作。`initAllConf:321–349` 补配置不签发。
- `Host/Host.ts:95–117` 仅在 useSSL 且 autoSSL，且自动值变化、`fork/Fn.ts:233` 主名加别名排序去重后变化、证书或密钥字段或文件缺失之一时签发。普通无变化编辑不查库。成功回填 cert/key，false 将 autoSSL 置 false。Tomcat 在 `Host/index.ts:229–236` 专门校验后更新自动证书，SSL 缺任一路径拒绝。`Tomcat/ServerXML.ts:276–288` 生成 XML 时还会按自身旧值复检。`Tomcat/index.ts:278–307` 快照→处理站点→重建容器配置，删除成功才按证书拥有者 ID 清理，失败恢复原列表与快照。
- 其他入口有 `main/core/MCPTools.ts:154–155,208–209,467–500,753–756` 新建默认开 SSL 与自动，可覆盖，增改删走 handleHost，完成后重载、写 hosts、通知。`Host/Task.ts:39,64,167–206` 示例站默认关，phpMyAdmin 仅已存在 CA 根文件才双开。`AI/Task/CreateSite/index.ts:14,98` 默认关闭。`MkCert/MkCertStore.ts:127–135` 跳过已有完整 SSL，保留原记录其他字段，传生成的证书对走编辑，仍取决于 autoSSL 和变更门槛。`Tools/SSLMake/Index.vue:191` 是独立文件输出，不自动信任。

### CA-03 公共签发与错误 · REUSE

`Host/SSL.ts:19–199` 的 fork 进程拥有单一 promise 队列，等待上一项成功或失败，失败释放尾部，防止 park 并发争用根与序列号。每次真正签发执行以下顺序。

1. Windows 按需展开随包 openssl.7z、复制 openssl.cnf，Unix 使用 openssl。仅根 crt 缺失时在 BaseDir/CA 生成 FlyEnv-Root-CA 的 key、csr、cnf、crt。缺 key 但有 crt 不能凭此推断应重建根。
2. 即使已有 crt，仍 `host.sslFindCertificate(CADir)`，stdout 含固定名即略过导入，缺失才等待 `host.sslAddTrustedCert(CADir, FlyEnv-Root-CA.crt)`。查询错误不能降级成缺失。导入失败保留已生成根，用户再试重新查库。
3. 信任步骤之后才在本次签发内删除旧 CA/id、重建并生成 CA-id.ext、key、csr、crt，名称与别名 SAN 加 127.0.0.1，共享 .srl，RSA 2048、SHA256、3650 天，逐次传 cwd。外层编辑重建可能先删除旧目录，不保证失败时旧文件总在。
4. 缺预期 crt 返回 false。异常写调试日志，Unix 和 Windows 类型化授权错误 reject，Windows 普通工具异常返回 false。区分拒绝、不确定回包和确实未找到。失败不得继续签当前叶，区分外层表单错误、Tomcat 必填、park 吞错及普通站点 false 分支。

### CA-04 系统边界 · ADAPT

| 平台与原版文件 | 实际查询与写入 | 失败与边界 |
| --- | --- | --- |
| Unix `helper-go/{darwin.go:34,linux.go:85,unix_ca.go:16–155}` | 固定 dataRoot/server/CA 的绝对路径，允许解析到同一目录的别名。串行接收 1 个目录参数或再带固定 CN 的查询，返回 stdout 为固定名或空串，stderr 为空。导入只接收目录与固定 crt 名 | 打开固定文件，非阻塞、普通文件、≤256 KiB、单张公开 PEM、可解析 CA 且 CN 正确。用已验公开字节在私有目录制临时快照，工具只打开快照，用完删除。不读取用户私钥，不将目录所有者、只读权限或本地证书存在作为查询前置 |
| macOS `helper-go/darwin_ca.go:11–25` | 固定 /usr/bin/security 在 /Library/Keychains/System.keychain 查所有匹配项并解析真实 CN，查询 20s，44 视为无匹配。添加为 trustRoot | 其他错误向上传播。原版名称查询未判断该证书确为本地生成，也未逐个判断实际信任策略 |
| Linux `helper-go/linux_ca.go:11–72` | 按固定顺序查 ca-certificates.crt、ca-bundle.crt、tls-ca-bundle.pem、cert.pem 四份生成的系统包，各限 16 MiB。无文件略过，其他读取错误传播。优先 /usr/local/share/ca-certificates 与 /usr/sbin/update-ca-certificates，仅工具不存在换 /etc/pki/ca-trust/source/anchors 与 /usr/bin/update-ca-trust | 0644 临时文件写入→sync→关闭→重命名至固定文件→运行更新程序。更新失败报告已复制，不能把残留锚当成受信任状态，下一次可重试 |
| Windows `shared/WindowsHelperFallback.ts:893–911,1465–1471,2088–2097` | 普通 PowerShell 查 LocalMachine/Root 的 Subject 等于 CN=FlyEnv-Root-CA，返回 stdout/stderr，不要求本地文件。机器级导入用系统 certutil、独立完整路径、固定 root store，非零失败 | 校验根和 basename，等待后复核目录和文件。Go `module/host.go:16–72` 也核验文件。协议可选 CN，正式业务固定名。`main.go:1273–1303` 能调查询，但 Go `module/host.go:82–138` 未实现 Windows 查询，普通查询拒绝后选 Helper 可能报 unsupported |

Rust 起点有独立保护。`crates/modules/hosts/src/lib.rs:4,store.rs:1001–1025,1204–1233,certificates.rs:16–23,111–205` 仅 Unix 自动签发，非 Unix 明确报错。根目录是 hosts/certificates/authority，叶目录 certificates/sites。保留私钥权限、既有外部证书对、名称及发行者校验、按站点暂存、复用和受管所有权。Mac 对同一提交仅选一张受管叶标识根。

- `src/modules/Hosts/Module.tsx:167–191` 仅 macOS 正式手工保存显式给 trustCertificate。`crates/modules/hosts/src/module.rs:248–289` 先 save_from_editor，后 trust::ensure，失败记 certificateError 仍 apply。与原版签发前查询、失败短路的可观察顺序有差异。Linux 仅本地签发，Windows 开关、自动签发及统一权限路径缺口待处理。
- `store/tomcat.rs:114–131`、`src/modules/Hosts/MySQLSite.ts:42–51`、`crates/application/src/composition/mcp/sites/fields.rs:91,118` 分别有站点持久化、自动开关或映射，未见它们设置上述信任请求。MCP、Tomcat、已有根的 phpMyAdmin、park 必须各自验证。启动、导入、健康诊断和无变更浏览没有自动写信任库依据。
- `certificates/{registered.rs,macos.rs,trust.rs:8–104}`、`split_dns/certificate.rs:14–65`、`crates/platform/src/elevation/trust.rs`、`helper-go/darwin_site_ca.go:19` 保留已提交身份、代次、证书链、DER 指纹、真实信任、进程与能力绑定。隔离目录不默认安装。只在特定不可交互错误且确认同一导入时允许图形授权。丢回包复查，不重放。原版名称查询与 Rust 真实信任复验分测，禁止用同名命中削弱保护。

## Windows 文件和目录

### IO-01 路由与提示 · REUSE

- `shared/WindowsPrivilegeOperation.ts:58–70,163–269` 现代动作 roots 由 main 的 BaseDir、AppDir 各取父目录去重。先校验动作、构造脚本与提示快照。一般文件读写删进入授权分流后仍先用普通 Node，成功不探测令牌或 Helper。写入递归创建父目录后重验路径。文件 UTF-8 读清开头 BOM，文本和原始二进制分别写，递归 force 删除。仅真实访问拒绝且当前未提升才询问或使用既定方式。ENOENT、验证失败、其他 I/O 错误无授权。机器级导入信任和数据根修复跳过普通失败模拟，已提权走已有令牌。取消、拒绝、共享锁、执行结果不明不自动换路或重放写操作。只读标记由动作名决定。
- `shared/WindowsHelperFallback.ts:280–378,442–599,658–673,780–817,913–940,1309–1315,1945–1948,2104–2119` 只接受完整盘符路径或完整 UNC，拒绝根、控制符、遍历、设备命名空间、设备名、流、尾点尾空格等歧义。大小写无关且目录边界匹配，拒绝系统敏感目录与链接链。空 roots 禁止退回按名字放行。系统目录按实际 Windows 路径获取，唯一精确例外是 System32/drivers/etc/hosts 的读写，禁止删除。等待 UAC 后重验 reparse point。文本脚本 UTF-8 无 BOM，Base64 允许空，其他须标准编码、无空白、长度和重新编码一致，删除仅在存在时执行，失败传播。
- `helper-go/utils/whitelist.go:482–536,644–653` 也核查 allowed roots、路径链和系统路径，写入拒绝 Helper 安装区及其父级。`module/tool.go:169–217,543–566,654–662` 文本、解码字节写及文本读先直接后临时文件中转，完成或失败都清理。Go rm 校验后即使 RemoveAll 报错也只打印警告并返回 true，和普通、UAC 结果不同。记录原缺陷，保留现有 Rust 数据保护及实际删除结果校验。
- `shared/WindowsPrivilegeReason.ts:46–75,105–115,166–174`、`render/util/GlobalIPCOn.ts:73–99`、`Setup/WindowsElevationMethod/Choice.vue:1–118` 与 `lang/{zh,en}/setup.json:120–145`。目标只显示路径、证书完整路径或查询名称，不给文件内容、证书内容和脚本。显示载荷只收已知类型，32 条、每条 4096 字符上限，保留省略计数。旧无详情请求显示操作名。顶部 10vh，宽 min(640px, 窗口宽减 32px)，标题和底部固定，正文滚动换行。原因详情→UAC 卡→Helper 卡→设置提示，底部取消、使用 Helper、使用 UAC。无额外勾选、无自动超时、遮罩不关闭。关闭、ESC 或主进程结束只结算一次，取消不再次弹安装提示。

### IO-02 普通、严格与二进制 · ADAPT

| 入口 | 触发和结果 |
| --- | --- |
| `main/core/AppNodeFn.ts:700–763`、`render/util/NodeFn.ts:26–35,280–308` | fs.readFile、readFileStrict、writeFile 先普通 I/O。仅 Windows EACCES、EPERM 才进上述路由。旧读错误返回空串，严格读收到非字符串抛错，失败结构含 code 1、msg、errorCode。写仅 true 确认，包括兼容 false 在内的未确认回包均拒绝。Unix 系统 hosts 专门读，文本写走 assertGenericUnixFileWrite 并拒绝通用覆盖 |
| `fork/Fn.ts:283–340`、`main/utils/index.ts:109–140` | fork Windows 先防遍历，再普通读写删，异常才调 tools.readFileByRoot、writeFileByRoot、rm，路由内部再次校验与普通尝试。主进程 readFileFixed 与写包装也先普通，读最终抹为通用失败。Unix 同名 ByRoot 函数普通执行，系统 hosts 专门读，通用文本写拒绝 hosts，无通用 root 删除 |
| `main/core/AppNodeFn.ts:538–566` | fs.remove 仅普通递归强制删除，回包 !err，无 rm 提权。fs.writeBufferBase64 先普通解码写，Windows 任意外层失败才调 tools.writeBufferBase64ByRoot，最终返回 true/false。Unix 失败回错误对象。通用 createIPCCall 回包后一律 resolve，即使 false 也可能继续显示目标文件。这个缺陷不可被测成已落盘 |

### IO-03 页面、宿主及保护 · ADAPT

- `Conf/setup.ts:166–180,208–221,284–331` 打开、默认、自选读取，保存禁用或无变化短路，成功后更新内容、清 dirty、登记时间、触发重启及提示。另存取消不写。`Log/setup.ts:51–128` 首读后监听，刷新、定位、清空依赖文件存在。读异常或 Windows 清空失败还有旧 app-fork:tools 同名调用，但旧读一般返回空串，Windows 注册的 Tool.win 没有 Tool/index.ts:104–130 的两个方法，不能据此重放一次授权。`LanguageProjects/Project.ts:395–432` Windows 已有 .flyenv 严格读，保留其他行、替换当前 ID，验证所选版本目录，取消或写失败中止后续注册。MacPortsSrc/Controller.ts:80 严格读仅属其平台。
- `Host/Qrcode/Index.vue:49` 由 `Host/ListTable.vue:219`、`Host/Tomcat/ListTable.vue:139`、`HttpServe/List.vue:58` 共用。另有 `Tools/Base64FileConverter/index.vue:29`、`ImageCompress/setup.ts:269`、`QRCodeGenerator/index.vue:37`、`WifiQRCodeGenerator/index.vue:45`。共五处源码、七条页面链。保存对话框取消或缺路径即返回，移除数据 URL 头，等 IPC 回包后定位文件，catch 显示错误。图片单张预览和批处理需分开计数。
- Rust `ext/flyenv-native/src/{lib.rs:103,623,644,tomcat.rs:32–53}` 对应 Base64、HTTP 服务、普通及 Wi-Fi 二维码、站点与 Tomcat。`crates/application/src/lib.rs:601` → `crates/core/src/files.rs:254–292` 屏蔽受管根导出，要求常规目标、保留权限、同目录暂存与覆盖保护。`src/modules/Tools/ImageCompress/Controller.ts:220` → `crates/modules/tools/src/{lib.rs:354,image_compress/mod.rs:262}` 另有预览身份和目标保护。选择器给出的路径不等于有权提升。普通可写路径正常写，拒绝后白名单外不授权。Rust 受管导出禁区与原版授权根可能无交集，逐入口记录实际差异，不扩大白名单。
- `src/components/Conf/index.tsx:69–72,164–169,301–362`、`Log/index.tsx:26–28,142` 用模块 provider，存量有清空确认。`crates/core/src/files.rs:24,301–397,647,707` 保留根、修订、类型、游标及清空保护。起点 crates 和 src 未见 Windows 四种文件授权路由。按原模块资源接入，不新增任意特权桥。

### IO-04 系统 hosts、DNS 和退出 · ADAPT

- `Host/Hosts.vue:1–37,75–159` 75% 抽屉，返回和标题、编辑器、打开及保存按钮组，悬浮 600ms 提示，Ctrl/Cmd+S 与保存同路。首次或重读失败销毁旧编辑器并提示，禁止保存空内容或错误文本，卸载后忽略迟到响应。Windows 直接严格读和文本写，确认成功后提示。Unix 使用原始快照摘要，提交期间禁用，成功后重读并保护提交后的新编辑。
- `Host/index.ts:395–456,552–606` 读取站点列表及按需迁移 ID 配置，收集去重域名及别名，排除 localhost、.localhost、127.0.0.1、::1，生成 IPv4 和按选项生成 IPv6，尽力更新 app.hosts.txt 预览。开启且系统文件缺失则失败。Windows `Host/SystemHostsBlock.ts` 只协调完整的 #X-HOSTS-BEGIN# 至 #X-HOSTS-END# 块，单个块完全相同或清理时没有块则不写。其余移除全部完整块，保留块外内容，按需加换行和新块。关闭写入仍先清托管块再更新预览。Windows 实际改变才普通权限启动 DNS 刷新，启动失败不否定文件结果，不另拉授权。手动 Windows 编辑不经过这个自动同步步骤。
- `Host/UnixHosts.ts:7–87` 编辑、同步、清空共用有序尾队列。readHosts → 全文 replaceHostsContent 携带原摘要，或读最新快照后分别 syncManagedEntries 和 clearManagedEntries。关闭后禁止新编辑和新增条目，等在途收尾，仍允许清理。只有 Mac 实际变化才 best-effort 调 host.dnsRefresh。通用文本写 /etc/hosts 或 Mac /private/etc/hosts 报 HOSTS_EDIT_REQUIRED。`helper-go/unix_hosts.go:32–173,unix_policy.go:19` 单链接普通文件、无符号链接链、1 MiB、互斥和锁、摘要及文件身份复验、无变化不写、拒绝 NUL、保留元数据、临时文件提交。标记冲突、换行、硬链接要单验。
- 退出 `main/core/ServerManager.ts:76–120` 缺有效系统路径直接跳过。Unix 等待编辑后清理，Windows 用 main 记录的 WindowsHostsFile 读并删除全部完整块，未变不写、写后尽力刷新，可与服务停止并行。`DNS/index.ts:81–112` 另有每超过 60 秒尝试读 hosts 的消费者，忽略异常，回环地址映射到本地 IP，Windows 同一系统目录来源。
- `Host/Tomcat/TomcatSiteController.ts:28–69,TomcatSiteSaveOperation.ts:25–74` 阻止重复提交，目录和版本满足后 persist→更新 UI 列表→等 writeHosts→原运行中才重启。写 hosts 失败保留站点并警告且不重启，重启返回错误字符串也为已保存附警告。此处不能套普通站点的异步顺序。
- Rust `crates/modules/hosts/src/{system_hosts.rs:146–267,writer.rs:67–88,writer/unix.rs:94–268}` 已有 Unix 预览、准备、确认、取消、提交及关闭边界，其余平台不可用。`src/modules/Hosts/{SystemHosts,SiteDns}.tsx` 与上述普通编辑和自动同步分开核对。原版未在每次写后新增确认，保留 Rust 现有保护并标明额外步骤的来源。

### IO-05 目录恢复、PID 与删除 · ADAPT

- `main/utils/{ServerPath.ts:20–95,ServerDirectory.ts:17–102}` 启动逐项 mkdirp，仅 Windows EACCES/EPERM 触发一次根恢复。同根共用 Promise 并 finally 清除，仅 true 重试目录，仍拒绝则失败。非权限异常原循环跳过。`main/Application.ts:97–99,168–173,744–782`、`main/core/IPCHandler.ts:565–570` 窗口就绪后合并交互重试，成功置 DataDirectoryReady。`render/App.vue:242,render/util/GlobalIPCOn.ts:80,render/core/DataDirectoryStartup.ts` 合并重试、唤醒等待者，区分缺二进制与恢复失败。消费者含 Host/Edit:560、Edit/rewrite:34,73、TomcatSiteController:37、render/util/Host:54、LanguageProjects/Project:296,354、render/core/Module/Module:214。
- `shared/WindowsHelperFallback.ts:497–517` 的 ensureFlyEnvDataDirectory 只允许精确已配置数据根，禁止包含或位于 Helper 安装区、敏感路径及跳转链，使用原用户 SID。Go `module/flyenv_data_directory_test.go:9` 断言参数编码及该用户对子目录和文件继承 FullControl。禁止泛化赋权。
- `Base/index.ts:337–394,413–418,482–484` 启动先停旧服务，探测 BaseDir/pid 可创建、写探针、清理，再启动。存应用 PID 前也探测，另有 `ClickHouse/index.ts:278`。失败清探针、现有目录普通 chmod 0755 后再探测。再失败 Unix 只调零参数 tools.repairManagedPidDirectory，`helper-go/darwin.go:40,linux.go:72` 对固定 server/pid 无链接打开、chown 策略用户组和 chmod 0755，Windows 则调 tools.rm，之后均再探测，最终失败中断。Windows 整目录删除可能影响其他 PID 文件，保留 Rust 现有数据保护，禁止据此泛化删除服务记录。
- `fork/Fn.ts:357–403` 文件存在才 readFileByRoot，错误直接 false，缺文件或允许重试的空文件按默认 20 次、500ms 等待。调用在 LanguageProject/index.ts:169,221,276、ModuleCustomer/index.ts:100,147、fork/util/ServiceStart.ts:270,402,441 与 ServiceStart.win.ts:238,338,377。`Base/index.ts:668–706` 另有普通读 PID 和错误日志方法。`ServiceStart.ts:310–337` Unix 自定义服务仅尽力清两份旧日志，Windows 选用 .win 实现。
- `Apache/Host.ts:245,Caddy/Host.ts:223,FrankenPHP/Host.ts:192,Nginx/Host.ts:288` 逐一尝试删除存在的站点配置、日志、旧名及 Nginx rewrite，单项失败忽略。`Host/index.ts:314,Tomcat/index.ts:292` 清站点证书目录亦尽力。`Caddy/index.ts:89,92` 初始化另清名称与新路径不同的旧配置、日志，直接 await。`Tool.win/alias.ts:12` 清别名忽略错误，`Tool.win/path.ts:433,471` 仅既识别的旧 junction 删除成功后才继续重建。普通删除可处理 junction，进入特权分支受 reparse 保护，不能放开后者。`Tool/path.ts:222,251,Tool/shellProfiles.ts:14–16,Tool/index.ts:84,108,122,fork/util/PythonShim.ts:49` 对应 Unix 包装及普通资源操作，非通用特权入口。
- Rust `crates/platform/src/helper.rs` 是 UnixStream 签名端点，起点 crates、src 未检到同名数据目录及 PID 修复调用，Go 实现不能证明已接通。

### PHP-01 正式 PHP 入口与停用分支 · ADAPT

`fork/BaseManager.ts:261–271,355–365` 分别选择 Php.win 或 Php、Tool.win 或 Tool，另见 `Version/index.ts:89` 与 `Tool.win/path.ts:563`。

- `PHP/List.vue:175–193,289–312` 与 `PHP/VersionActions.vue:1–21` 对应版本菜单的 php.ini、禁用函数、错误日志和扩展。FPM 配置和日志仅非 Windows。`PHP/Config.vue:1–105,323–376` 是 75% 抽屉，显示版本和路径，复用 Conf 及公共设置，按 typeFlag 和 phpBin 或 path 缓存，默认文件后缀 .default。initCACertPEM 仅复制未有的 CA/cacert.pem，和信任 FlyEnv 根无关。
- `PHP/DisableFunction.vue:1–42,430–513` 头部 php.ini 和保存，搜索、新增及复选表。调用 disableFunctionGet 后缓存实际 ini 路径和选中项。保存无路径直接返回，普通旧读、修改 PHP 段 disable_functions 逗号列表、等待 fs.writeFile、成功或错误提示。Windows 可通过这一共享写路径遇到权限请求。旧读失败当空串再重写有数据风险，不能删除 Rust 已有修订保护。`PHP/ErrorLog.vue:51–55` 查日志路径后同 Log。MacPorts 扩展和 FpmConfig 内的若干 fs 调用受平台限制。
- `Php.win/index.ts:122–237,654–695,891–905` 直接使用 version.path/php.ini，缺失按 development、production 模板顺序初始化 ini 和 .default，无模板报 phpiniNotFound。扩展和禁用函数查询普通读写，不单独调 iniFileFixed。`Php/index.ts:89–145,195,225,258,267,448` Unix 在 `PhpDir/php-<bin 摘要前 16 位>/php.ini` 建本地副本，有则复用，无则从探测到的普通文件或模板复制并返回，启动带 -c。其后 :144–145 的 iniFileFixed 与 chmod、:195 的写分支实际无法按正式分派到达。另有扩展读取、写入、移除在 Unix 仍用普通权限。
- Rust `src/modules/PHP/{Module.tsx:254–256,DisabledFunctions.tsx,VersionDrawer.tsx}` → `crates/modules/php/src/{lib.rs:300–301,disabled.rs:84–105,document.rs:180–265,345–443}` 已有按版本配置、保存时修订与上次选择校验、日志保护。

### RPC-01 反向核对 · REUSE

`helper-go/contract/helper-contract.json` 共 39 项。11 项 legacy-disabled 为 tools.processList、chmod、ln_s、runScript、removeLoginItemMac，mariadb.macportsDirFixed、mysql.macportsDirFixed、redis.logFileFixed、php.iniFileFixed、mailpit.binFixed、rabbitmq.initPlugin。Go 仍有旧 case，Unix 固定分派拒绝。`fork/util/ServiceStart.ts:161–163,213` Unix root 早退，Windows 正式服务用 .win。健康版本、FTP、低端口、PATH、登录启动、PowerShell、进程工具另审。未见生产直接调用 tools.kill、processListWin、getSystemPath。Windows `shared/Process.ts:330` 有 getPortPids 分支，但 `Tool.win/process.ts:3,48` 从 Process.win 查询。Linux `shared/Process.ts:339` 用 Helper。host.dnsRefresh 生产仅 Mac 写后调用。兼容或历史分支不能单独授权新增入口。

## 历史与反例

原仓 `885e2c2b` 删除部分测试，按前一提交 `043533fa41973ca81e9bb3863a99314fb637bbe3` 的 scripts 取证。下表脚本名省略 -test.ts。历史断言为回归输入，不代表已执行。

| 变更与证据 | 迁移验收反例 |
| --- | --- |
| `26f18f30` 修 #700 并发，`f84aed13` Windows 取消传递，`96a8f0bf` 的 installApprovedCA 指纹路径被 `02efa6f5` 固定名查询取代。历史 macos-certificate-trust:84–123、windows-privilege-choice:261–272,397–408 | 首次缺根→拒绝导入→保留根且无叶→重试不重生根→已找到不再导入。查询错误零导入，损坏本地文件不影响 Windows 名称查询。并发两站及前项失败验证队列、唯一序列号和 cwd。独立检验 Rust 同名异证、授权中换证、丢回包、隔离根 |
| `361e0a02` Tomcat 证书清理。历史 tomcat-site-save、tomcat-server-xml。固定原版 `helper-go/{unix_ca_test.go:11,31,unix_business_test.go:19,linux_test.go:32}` | Tomcat 保存失败与保存后写 hosts 失败分验，手工证书不能被删除。错误目录、额外参数、私钥、多 PEM、非 CA 和超限文件拒绝，等价目录别名可用。Linux 锚已复制但更新失败必须能重试 |
| `f84aed13` 严格读取与失败回传。历史 windows-privilege-routing:93–169、windows-helper-send:240,358,396。固定 `scripts/windows-helper-path-args-test.ts:25` | 普通成功不探测权限。ENOENT 不弹窗。EACCES、EPERM 各测管理员、UAC、Helper、取消、共享锁和未知结果。路径穿越、越界、等待中替换链接、非法 Base64、空文件、BOM 及大文件核实真实字节。取消不得注册项目或重启，原文件和旁路文件不变 |
| `6d56c61a` hosts 幂等。历史 hosts-idempotent-write、unix-generic-hosts-write、windows-privilege-timing:139–173。固定 `helper-go/{unix_hosts_test.go,unix_business_test.go:173–230,268–309}` | 未变零写零刷新，重复块、缺末行、CRLF、外部改写、退出与在途保存并发。Windows 手动编辑、自动同步、退出分别观察，DNS 失败不重写 |
| `42dce943,f84aed13` 目录恢复，`548e4c52,96a8f0bf` Linux 后扩至 Unix 的 PHP 本地副本。历史 server-path-helper-install、site-data-directory、linux-helper-migration:330–342。固定 `helper-go/{darwin_test.go:19,linux_test.go:23,utils/whitelist_test.go:195,219,292}` | 同根并发、再次拒绝、非权限错误、跨 SID、受保护安装目录、PHP 版本切换和旧 ID 冲突。拒绝旧通用特权操作，不借已有 Go 分支恢复旧菜单 |

Rust 起点对照 `crates/application/tests/{host_sites.rs:1192–1437,tomcat_sites.rs:53,396}`、`crates/modules/hosts/src/certificates/{registered/tests.rs:99–213,trust.rs:112–235}`、`helper-go/darwin_site_ca_test.go:67–123`。后审须从正式窗口、服务和非交互入口分别记录调用次数、顺序、用户侧终态、原文件与无关资源前后状态。仅在隔离环境验证受保护操作，未验平台保持 OPEN。

## renderer 文件调用索引

原版 renderer 逐行检索得到 62 个文件、107 处调用，普通读 R 共 56，严格读 S 共 3，文本写 W 共 43，二进制 B 共 5。行号附在文件后。含平台受限组件和共享组件，命中不代表 Windows 可达或一定申请授权。

```text
AI/Chat/Ollama/index.vue 355R
Antigravity/SkillView.vue 181R,229W
AppLog/store.ts 27W,32W,37R
CliProxyAPI/Config.vue 31R
CliProxyAPI/Index.vue 68R
Conf/setup.ts 174W,219W,289R,307R,331R
Consul/Index.vue 118R
CopilotCli/SkillView.vue 176R,235W
DNS/service.vue 98R
Hermes/SkillView.vue 194R,243W
Host/CreateProject/PhpProjectCreateController.ts 139W
Host/Edit/nginxRewrite.vue 142R,203R,218R
Host/Hosts.vue 88S,139W
Host/Index.vue 230W,273R,293W
Host/Qrcode/Index.vue 49B
Host/Vhost.vue 72W,81R,89R
Host/store.ts 59W
LanguageProjects/Project.ts 162R,165W,379W,393W,401S,427W,440W,451W,458R,479W
Log/setup.ts 67R,108W
MailPit/Index.vue 76R
MeiliSearch/Index.vue 114R
Minio/Index.vue 120R
MongoDB/Config.vue 42R
Mysql/Group/Config.vue 74W
Mysql/mysql.ts 80R,106W
N8N/Index.vue 75R
Nodejs/projects/dependencies/index.vue 107R,175R,189W
Nodejs/projects/package.vue 46R
Numa/Config.vue 28R
Numa/Index.vue 63R
PHP/DisableFunction.vue 482R,487W
PHP/Extension/Macports/setup.ts 101R,106W
PHP/FpmConfig.vue 76W
Podman/compose-build/Form/Apache.ts 90W
Podman/compose-build/Form/Caddy.ts 79W
Podman/compose-build/Form/Nginx.ts 103W
Podman/compose/composeBuild.vue 323W
Podman/container/containerCreate.vue 351W
RabbitMQ/Logs.vue 56R
Rnacos/Config.vue 28R
Rnacos/Index.vue 70R
RoadRunner/ProjectEdit.vue 375R,482W,486R,492W
Rustfs/Index.vue 121R
Setup/MacPortsSrc/Controller.ts 48W,80S
Setup/MacPortsSrc/index.vue 145R
Setup/Module/module/moduleAdd.vue 289R
Temporal/Index.vue 125R
TemporalCli/Index.vue 71R
Tools/Base64FileConverter/index.vue 29B
Tools/CodePlayground/index.vue 432R
Tools/ImageCompress/setup.ts 269B
Tools/Json/Index.vue 313R,329W
Tools/MarkdownPreview/index.vue 229R
Tools/PhpObfuscator/Config.vue 88R,111W,137R
Tools/QRCodeGenerator/index.vue 37B
Tools/SSLMake/Index.vue 191W
Tools/SystenEnv/edit.vue 95R
Tools/WifiQRCodeGenerator/index.vue 45B
Tools/store.ts 15R,27W
VersionManager/port/setup.ts 184R,186W,199R,204W
ZincSearch/Index.vue 89R
src/render/core/Module/ModuleMacportsItem.ts 112R,114W,127R,132W
```
