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
