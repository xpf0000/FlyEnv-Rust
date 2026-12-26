# module.hosts 独立后审 · macOS arm64

**第二轮已复核修复及同状态截图，仍有开放项，未批准关闭。** 审查人 hosts-independent-post。按 [冻结前审](module.hosts-pre.md) 对照原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、Rust 起点 793c0b0c920765683e463c1531a9408cc0525482 及已有改动，检查工作区中的新增文件和实际 diff。下列结果限当次快照，后续变更按影响项复核。本轮没有再安装、重启或操作系统服务。

## 观察与证据边界

- helper-go/darwin.go、darwin_sites.go 与 contract/helper-contract.json 注册 v51 两个新方法。两者均按已认证策略比对数据根。平台端 crates/platform/src/helper.rs 使用原版 helper.sock、实际对端、签名和健康检查。自动路径在 Go 侧串行协调两路结果，按实际变化触发刷新。手工路径由 Rust 消费确认票据，Helper 对比设备、inode、期限及前后内容摘要。手工刷新仍经 Rust 回执后的第二次 host.dnsRefresh 请求，须单独验连接中断。
- 后审执行 `cd helper-go && go test -run '^TestSite' .` 通过。覆盖本地 UDP/TCP、预检归属、篡改和监听端口占用、手工 CAS、自动域名更新和单路失败。Go 层独立失败用例无法证明 Rust 后续能清理。
- 查阅 /tmp/fe-sites-v51/live.py、/tmp/fe-live.log 和 crates/application/tests/site_network.rs。脚本在管理员授权下临时替换原服务，调用真实 AppContext 路由。日志记录一例通过，系统解析可得到主名和别名的回环结果，开启两路后修改别名，核对旧名移除、新名和路由列表。手工 sync 成功并拒绝复用票据，删除最后站点后路由及对应 hosts 文本消失，状态停止。脚本报告 admin 0、restored matches True，比较的是 hosts、已有 resolver/test、策略和二进制四项摘要并检查任务注册。未独立证明全部 ACL、原进程健康、生产包内安装链或所有临时文件均已恢复。临时路径须归档脱敏后的证据才能用于关闭。
- 实机用例在 shutdown **之前** 已删站、关开关。没有验证带活动条目退出。手工动作是 sync，没有断言 changed 为真，不能证明全文替换、并发冲突或刷新调用次数。主域名未改，实际修改的是别名。UI 同状态截图和正式窗口实测另待复核。

## 第一轮发现与反例（处置见第二轮）

| 优先级 | 位置与反例 | 通过条件 |
|---|---|---|
| P0 | helper-go/unix_hosts.go 的 mergeManagedHosts 用子串识别标记。若两行注释分别含起止标记，中间有用户记录，自动 siteNetwork 可能误删记录。Rust system_hosts.rs 的 reconcile 已限定整行 | Go 与 Rust 成对测试注释内标记、BOM、CRLF、重复完整块、残缺及嵌套。非托管字节保持，歧义拒绝 |
| P1 | split_dns.rs 的 apply 在 result.check 成功后才设置 last，refresh 遇错清掉 last，shutdown 无 last 直接返回。DNS 冲突但已写 hosts、相反方向或应答丢失都可能漏收尾 | 分离去重缓存和未收尾资源，验证只清理本根已托管效果，失败后仍能恢复，外部编辑保留 |
| P1 | configure 在系统生效后偏好写入失败会直接返回错误，status 从旧文件读取。原版保留实际显示并警告 | 令偏好写失败，确认已生效开关不回退、不重放，退出仍回收 |
| P1 | 初审 Options 默认 write_hosts=false，仅 UI install 在无文件时覆盖为 true。application/src/lib.rs 又按偏好决定是否加载模块 | 外部明确绑定的已安装 v51 根首次启动、未打开站点页时也按原版 true 同步，显式 false 与不匹配根不写 |
| P1 | system_hosts.rs 的 entries 固定生成 IPv4 与 IPv6，自动路径按开关过滤且按全局排序 | IPv6 关闭后再走手工同步和预览不得重新引入 ::1，核对相同集合的稳定输出及无变化跳写 |
| P1 | store/tomcat.rs 的 save_tomcat 丢弃 dns.refresh 错误 | 运行中 Tomcat 保存成功但映射失败，应保留站点、显示警告，按原版 TomcatSiteSaveOperation 核实未继续重启 |
| P1 | install-helper.sh 校验暂存 Helper，前审原版还校验应用身份和协议。scripts/archive-macos.py 默认嵌入 ad hoc 产物，安装要求 Developer ID | 真实正式签名链与拒绝错误版本实测，明确开发路径授权；临时管理员脚本不能替代生产安装 |
| 待核 | SiteDns.tsx 为每次开关新增确认。更正原先对主链接的判断，原版未激活仍可点击 | 开关恢复直接操作；链接的 active 仅影响图标样式，保留受管绑定保护 |

## 第一轮尚未签结的范围

- hosts.split-dns、hosts.unix-writer、hosts.system-file-preview 需要以上失败反例及绑定根隔离、冷启动、活动资源退出、Helper 重启、跨页和请求时序证据。另验同主域 .test 更新仅答案时的刷新、端口和 resolver 冲突，以及停用后的真实回收。现有 docs/v1/modules/module.hosts.md 仍描述应用内监听，须与最终方案同步。
- hosts.nginx-sites、hosts.apache-sites、hosts.caddy-family-http、hosts.caddy-family-https、hosts.automatic-site-certificate、hosts.macos-ca-trust-query 未从本次实机网络记录得到双向证明。旧证据须确认在当前共享入口和启动行为变化后仍适用。
- H01–H08 仍需逐项核实导入导出、模板、新项目、置顶排序、park、cron、配置日志、链接、二维码、取消及提交等正式入口。SiteRows.tsx 已见过滤分组、快改和链接，links.rs 校验二维码 URL 和登记版本，仅据源码不能关闭同状态界面断言。需确认原版 v50 客户端对 v51 的严格版本判断及 Pure-FTPd 共享传输回归。
- 未取得逐项绑定的最终提交、证据索引和双向后审摘要。未完成项维持开放，不能以本轮审查替代目标门禁。

## 第二轮增量复核

本轮只读对照实际代码、实测程序和失败及重测日志。复跑 `cd helper-go && go test -count=1 -run '^TestSite' .` 通过。未重复执行特权安装。

### 已修与实测边界

- **P0 已在新增 v51 路径修复。** helper-go/darwin_sites.go 中自动 siteNetwork 和手工 commitSiteHosts 均使用 mergeSiteHosts，按整行识别标记。原版旧 RPC 保留独立实现。TestSiteMarkersAreWholeLines 覆盖注释、BOM、CRLF、重复块和歧义标记，TestSiteCleanupKeepsIndependentEdits 核实托管内容被外部修改后不被覆盖。结论只适用于新调用链。
- **失败与重测。** /tmp/fe-live3 在既有 resolver/test 冲突、hosts 独立写入后，到 crates/application/tests/site_network.rs 的 shutdown 遭遇 hostsChanged，脚本恢复摘要一致。split_dns.rs 在发送前单列 cleanup 并与 last 去重状态分离。HostModule::shutdown 先 writer.drain 禁止新提交并等在途，再释放 Helper 托管状态，最后 writer.shutdown 处理仍匹配的手工快照。/tmp/fe-live4 同流程一例通过，包含 IPv4-only、带活动条目的退出、故障后清理，admin 0 和 restored matches True。证明该顺序下不再误报。未覆盖所有断连时点和反向单路故障的系统结果。
- **默认值与隔离。** 无偏好文件时仅匹配 v51 已安装策略根才默认写 hosts。实测先确认默认开启并保存站点，再切 DNS-only 并验证 hosts 已无该别名、系统解析得到主名及别名，切回两路后另一根发起配置被拒且其退出未清除原路由。别名变更、完整文本增加注释再恢复均核实实际字节，手工 sync 为无变化，重复使用票据被拒。最后改用已有外部 test，原 resolver 字节保持，系统 hosts 仍发布新名，退出后临时路由及测试名清除。
- **IPv6 一致性。** store.rs 的 hosts_entries 对启用配置或已绑定根按 registration_names 排序并读取 manual_ipv6。实测 IPv6 关闭后系统 hosts 与预览均不含该站点 IPv6 映射。尚未实测同时覆盖 IPv6 关闭、多个重复别名和手工提交的组合。
- **Tomcat。** save_tomcat 返回持久化版本和网络告警，经 composition/tomcat.rs 传回 UI。Tomcat/Sites.tsx 先保留已保存列表和告警，Hosts/Module.tsx 的 reportDns 读取状态，有 error 返回 false 并跳过在运行实例的重启。源代码已修，仍需故障期间实际核对 JVM 代次和告警。此处仅复核映射失败，不推断后续刷新警告等同映射失败。
- **许可证与开关。** Page.tsx 的 AddSite 在总数达到三条后查询权益，未激活转许可页，HostModule 经 composition.rs 注入实际权益判断，store.rs 新增时再验。verify-site-dns.py 有入口断言。SiteDns.tsx 切换直接提交，安装保留单独确认。未实测正式许可激活。
- **更正链接结论。** 原版 src/render/components/Host/ListTable.vue:38–47 的 openSite 点击处理始终注册，361–366 的 linkEnable 只设置图标 active。此前将其视为点击前置条件是误判。Page.tsx 的 active 与 enabled 分离，SiteRows.tsx 仅以 active 控制图标着色。空闲仍能点击符合原版；受管运行实例校验另核。

### 视觉复核

最终采用 /tmp/fe-host-ui-final 与 /tmp/fe-host-ui-final-original 的 apache-host-sites.png、apache-host-edit.png 及对应 original- 前缀图。均为 2400×1600 像素、英文浅色。列表均为 second.test:62870、renamed.test:62871，编辑态底层 first.test:62871，表单 renamed.test 与 alias.test。原生版已有搜索、站点、PHP 版本、备注、操作四列和相同顺序，右侧编辑抽屉宽度相近。仍见以下差异，未判定视觉全通过。

1. 原版工具栏为项目、添加及更多、打开 hosts 和启用开关。原生分域入口独立，另显刷新和应用，添加在右侧。原生列表展开根路径及逐协议端口按钮，操作直接展示，原版每行使用更多菜单，行高明显不同。
2. 原版编辑首屏有子目录解析开关、PHP 选择和端口简繁切换，原生同屏为显式字段标签、选择目录按钮和多个协议端口，需逐项核实下方可达性及实际事件。原版对照图左侧留空，无法证明生产侧栏一致。
3. /tmp/fe-host-ui-evidence 的 dns.png、dns-qr.png 仅作新增入口和二维码弹层观察。截图显示 Helper unavailable，不代表 v51 成功态。窄窗、中文、暗色、键盘和故障态仍需相应证据。

### 仍开放

在本次复核快照中，偏好写入失败后显示状态和生产应用签名及协议约束仍待增量复审。其余未覆盖入口、证据归档、九项双向证明与目标门禁保持第一轮所述边界。没有对尚未看到的修复签署通过。

### 补审刚更新的两项修复

- split_dns.rs 的 State::persist 在持久化失败时保留 unsaved 选项及警告，status、refresh 与手工 IPv6 预览读取实际生效值。先前按默认 PATH 调用 cargo 误用 rustc 1.86.0，依赖版本不兼容，未开始测试。改用仓库工具链后执行 `RUSTC="$(rustup which rustc)" cargo +1.100.1 test --locked -p flyenv-hosts --lib failed_preferences_keep_effective_options_without_republishing`，一项通过。断言覆盖写失败、保留和重试落盘，未对真实 RPC 调用次数或原生提示做计数。
- crates/platform/src/install-helper.sh 已补应用路径和资源防链接、应用签名及团队、Info.plist 协议 51，再校验暂存 Helper。scripts/archive-macos.py 补入对应协议字段。`/bin/sh -n crates/platform/src/install-helper.sh` 通过。生产校验缺项已在源码层修复，正式 Developer ID 包及错误身份拒绝仍无实机证据。临时测试安装和本地 ad hoc 归档都不构成正式签名安装验收。

前一节的两个待复审项目至此完成增量源码核对，其余证据边界不变。

## 第三轮开发授权边界与空站点增量

**只做非特权检查。** 未执行安装脚本、未发送管理员授权、未更换已运行服务。

1. 原版 AppHelper.ts 的开发安装由管理员显式授权。本次 elevation.rs 只有启用 debug_assertions 且编译时提供 FLYENV_DEV_SITE_HELPER_SHA256 才选择开发资源。未提供固定摘要时走正式包路径；摘要不合法或文件不同直接报错。桥参数没有可执行路径、脚本、校验模式或预期摘要。源自固定仓库相对路径的 canonicalize 会解析链接，实际信任依据是内嵌摘要及暂存后再次验明内容，不能把路径本身当作签名。编译者仍负责信任构建输入。
2. UI 的安装确认说明绑定当前数据目录、首次默认开启系统 hosts 同步和 macOS 管理员授权。install-helper.sh 在受保护的 root 暂存目录复制资源，开发模式再比对暂存文件 SHA-256 和 codesign 标识，通过后才执行内嵌安装器。生产分支仍要求应用和 Helper 两者的 Developer ID、团队和标识匹配，以及应用协议 51；校验失败没有开发回退。该设计吻合当前授权边界。Rust 接受大写十六进制，而 shell 与 shasum 小写结果直接比较，手写大写摘要将导致授权后拒绝，验收使用工具默认小写输出。
3. 本轮执行 `/bin/sh -n crates/platform/src/install-helper.sh` 及 `/usr/bin/codesign --verify --strict -R '=identifier "flyenv-helper"' helper-go/dist/flyenv-helper` 均通过。以该文件的 shasum -a 256 第一列作为编译期环境变量，Rust 1.100.1 执行 `cargo +1.100.1 test --locked -p flyenv-platform --lib development_installation_rejects_changed_bytes_and_empty_pins`，一例通过。验证选中开发源和前置拒绝空摘要、不同内容。授权之后替换资源的拦截仅做源码核对，未实际提权。正式签名安装仍未实测。
4. SiteDns.tsx 的 dnsPending 优先报告已有错误。关闭或没有目标后缀时，仅在残留监听或已安装规则时提示待处理。tests/ui/SiteDnsProbe.tsx 已补最后站点删除和残留监听两个反例，源码复核符合预期。本轮没有重跑 UI。

## 站点新增和编辑抽屉独立后审 · 2026-12-27

审查人 hosts-independent-post。本轮对照原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、Rust 39ecc117903cb0735c26b38adcad8bf8d6a96a9a 及前审登记的起始加载态。审查范围限 PHP 站点新增编辑及其直接调用，未重置前述网络工作包。只读查看工作区、截图和测试记录，本轮未主动安装或启停服务。

### 实窗同状态比对

比对 /tmp/site-align/s2 的 host-add、apache-host-edit、apache-host-ports、apache-host-rewrite 与 original/original-apache-host-{add,edit,ports,rewrite}。两边为 1200×800 逻辑窗口、英文浅色、2400×1600 像素。原版从隔离 renderer 装入 Host/Edit.vue，复用 rows.json 中的真实站点数据。以截图 x=1433 像素纵向检查背景色分界，避开圆角和文字，以下 y 值已折算为逻辑像素。

| 状态 | 原版及原生观测 |
|---|---|
| 新增 | 均为右侧 500 宽、顶栏至 55，首组实色区 68–504，PHP 区 572.5–642.5，端口区从 711 开始。域名、别名多行框、备注、目录图标、子站开关同序。默认域名随机值不同，原版固定 fixture，原生加载 PHP 8.7，原版无版本显示占位，不能据此认定选中值同态 |
| 编辑 | renamed.test、alias.test、同一根目录、PHP 占位和 Nginx 64085 对应，高级展开。备注在原生截图获焦显示绿色底线，原版未获焦。主块、PHP、端口三处色带边界与新增相同 |
| 高级及 TLS | HTTP Apache 64088、HTTPS Nginx 64087 和 Apache 64089 一致。SSL 组起点原版 266.5、原生 264.5，滚动定位不同。原版 FrankenPHP SSL 为 443，原生 0；rows.json 缺 frankenphp_ssl，原版合并表单默认值，Rust 沿用 Caddy SSL 值 0。不得为匹配占位图擅自激活端口 |
| 重写及代理 | 重写组均为 326.5–616.5，代理组均为 685–747。标题、打开分段按钮、模板选择、目录按钮、加号和居中空态对应。s2 中原生重写区填色较深，之后源码已改透明，待新图复测。原版 adapter 的 EditorCreate 和模板加载为替身，该图不证明 Monaco 内容或编辑生效 |

导航实色原版 #F4F8FD、原生 #F2F7FD，组底原版 #ECF0F5、原生 #EBEFF4。可确认主要尺寸和排列一致，不能称像素完全一致。中文、深色、窄窗、键盘和输入法、保存中、文件选择取消、错误状态、自动证书帮助与动态代理行尚无对应双端图。s2 拍摄后补了自动证书提示和错误红线，不能用旧图证明新状态。

### 行为与保护

- 主入口保留原加载态、忙态和脏草稿保护。页面以 Sheet 包裹固定标题和独立滚动区，遮罩事件不触发关闭。首次新增无 PHP 仍先确认，保存使用原 revision。原版选择器按 num 去重并标绿色运行项，现按具体 bin 保留选择，多个相同主次版本的显示及运行色待核。SSL 复制和信任查询仍走原有受限操作，帮助呈现需区别于原版 480 宽浮层。
- 查出简单端口联动后已存独立 FrankenPHP 值可能回写旧值。随后 primary 对实际联动且有独立值的字段设置提交标志，缺值仍保留继承。probe6 在显式 18080 上改 URL 和主端口，断言提交值 18084，另验手改 Apache 19001 未被后续主端口修改覆盖。未单独验证 HTTPS 同例。新增原生未启用的引擎不因统一输入而自动开启。
- 更正前审关于重写打开按钮的判断。原版 Edit/nginxRewrite.vue 的显隐取计算所得非空路径，存在性仅供读取和监视。Rust links.rs 路径限固定目录和名，拒绝路径越界、链接和缺失文件，编辑器限列出的应用。原有 store.rs 的模板白名单和旧自定义片段保护仍在；目前受限模板加只读显示不能当作原版可编辑代码、监视外部变化或自定义分组已验证。
- park 勾选前确认，默认省略时旧请求仍按 false。实际新增了子站持久化及打开模板的桥操作，须说明范围已超出纯布局。子站测试覆盖独立 ID、别名前缀、同名不替换、忽略文件和符号链接、超过既有限额时整批不改。原版 doPark 不对目录类型作相同限制，现有过滤和配额保护不应为样式而撤除。手工 SSL 父站启用 Nginx 或 Apache HTTPS 时，子站清空证书再校验会拒绝整次保存。不得未经授权复用父证书。仅改变 park 开关时脏态、该失败输入和取消后的重新打开仍待实测。

### 证据、失败和复测

/tmp/site-align 的 wire5 匹配 82 DTO/枚举与 619 个模块方法，含拒绝协议漂移；arch5 通过，clippy5 完成。audit5 为 warn，0 错误、5 警告，包含 store.rs 行数和布尔参数。test5 的 another_lease_owner_retains_the_lock_after_sites_drops 因 inUse 失败，test6 同项通过，41 项全过。未确认首次失败根因。probe3、probe6 各一项通过。s2/native.log 记录真实 HTTP 64085/64086、证书验证 TLS 64087、Apache 64088/64089、稳定 ID、编辑删除和退出，old.log 记录共享站点、别名与 Apache 端口一致。type5 为空不能单独证明退出码，后续 type6 报 Page.tsx 的 Apache 错误分支缺少 key，已交主代理修正。未签署全部同态验收。


### s2 之后的源码增量确认

复核 Page.tsx、Module.tsx 和 lang.ts。Apache 校验现按 apachePort、apacheHttpsPort 两键取值并标记对应错误，type6 的未定义 key 已修，type7 没有诊断输出。根目录、手工证书、密钥和其他引擎端口已接入错误样式。SSL 标题接入中英文词典，中文为“SSL证书”，开关行仍为 SSL。自动证书提示图标已加入，重写区改为透明背景。park 通过 p.change 写草稿并沿用 dirty 确认；确认取消不设置 park。FrankenPHP 联动回写已按前述复核。本次独立截图判断截至 s2，s3 由主代理单独记录，不能将改后截图结论倒填为本轮已验。
