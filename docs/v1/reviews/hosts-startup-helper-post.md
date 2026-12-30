# macOS 站点启动同步与帮助程序确认的独立后审

2026-12-28，审查人 `/root/hosts_startup_post`。范围为 `module.hosts` 下的 `hosts.startup-helper`。对照[启动前审](hosts-startup-helper-pre.md)、[本轮处置](../modules/hosts-startup-editor-dns.md)和[既有手工编辑后审](helper-manual-hosts-post.md)。本篇只核对启动、全局安装确认、安装成功后补写及与手工读的交接。菜单、定位解析文件、帮助程序打包及其他平台不在本篇结论内。

## 起点与方法

两仓均查了分支、状态与 HEAD。原版为干净的 `../FlyEnv` master，固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust main 为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，起点清单 `/private/tmp/flyenv-site-helper.U0CccEMh/dirty.json` 有 1297 项。按前审逐一重算 `start/` 内 56 个相关文件的 SHA-256，均与冻结值相符。比对 `current.txt`、起点文件与实时代码，未备份的已跟踪文件查起点提交，另读新增文件。下文日志和未归档截图均相对此临时目录。审查人读取原版及历史断言、实现、脚本、日志和截图，未运行产品、构建、授权、服务或系统文件变更。运行结果来自实现方已执行的验证。

## 从固定原版到正式窗口

1. **触发与顺序。** 原版 `src/render/App.vue:130–205,242–259` 在引导及数据目录放行后只初始化一次。`HostStartupSync.ts` 先等载入，再等写入，失败记录后继续。没有可见服务也会走到这里。`Host/Index.vue:361–365` 重入只按需读列表。查 `072bd1b2` 及 `42dce943` 的迁移差异，旧 `043533fa:scripts/startup-hosts-sync-test.ts` 的顺序及拒绝断言仍适用。原脚本固定检查 `main.ts` 挂载前调用，和后来的 `App.vue` 调用位置冲突。`legacy-old.log` 通过，`legacy.log` 在第 72 行的入口位置断言失败，不能把它计为当前原版测试全绿。
2. **已有登记与偏好。** 原版 `ConfigManager.ts` 默认允许写入，`render/util/Host.ts` 每次读取 write 和 ipv6，缺省 IPv6 为开。`fork/module/Host/index.ts:395–456,552–605` 再取完整登记，开启时先尽力更新私有映射，系统文件缺失则拒绝。关闭和空登记均可能请求清理。Rust 保留起点 `AppContext::open_with_license → composition::register → HostModule::synchronize_at_startup` 的 macOS 冷启动时机，实际网络动作可早于主窗引导完成。站点控制器在 `split_dns.rs` 持锁，以 `registration_rows` 和 `registration_names` 从未过滤的项目列表取主名和别名，跳过待复核项，折叠大小写并去重。只有存在具体域名且写入开启或无已存偏好，才考虑新安装请求。私有映射失败本身不取消系统步骤，启动不写偏好。
3. **同根与文件保护。** 现有同根 v51 和 `siteNetworkRevision == 2` 约束保留。只含 IP、回环名、通配名或待复核行时，不新增安装请求。显式关闭、纯 DNS 与未绑定空表亦如此。它与原版空条目仍可尝试清理有差异。依据是项目保留既有安全和数据保护的要求及前审限定，不能从用户的有站点场景推导出接管未知块或更换其他登记根的许可。已授权的合并发布仍由 `helper-go/darwin_sites.go` 分开报告 resolver、托管块和缓存刷新，复核归属和摘要。只读提示不等于系统文件已经写入。
4. **一次确认。** 起点丢弃同步错误，且 macOS 未接入 `createStartupSync`。现主窗 `App.tsx → AppShell → Bootstrap → Composition.desktopStartup` 在可见性就绪后取冷启动结果。`StartupSync.ts` 合并同轮请求，失败也放行启动组。桥的 `nativeFailure` 只在交互式 `helperUnavailable` 时通知 `App.tsx`，未等待用户同意才放行。原版 `fork/Helper.ts:459–536,614–684` 分清派发前不通与派发后结果未知。前者可安装，后者不能重发。阶段检查、并发请求与迟到应答沿用 `FlyEnvHelper/Controller.ts`，确认框沿用 `Index.tsx::Question` 的关闭、取消、确认，未增加自动安装。
5. **安装和手工读分别结算。** 原版 `render/store/helper.ts`、`FlyEnvHelper/setup.ts` 及已删除的 `043533fa:scripts/helper-install-hosts-retry-test.ts` 要求成功才另发一次托管写入。新版图形和终端的成功路径经 `onHelperInstalled → syncAfterHelper → after_helper → Writer::after_install`，重新核对当前根、当前偏好、有效登记与收据，不占用手工确认票。失败单独报告，`helperUnavailable` 转成 `siteNetwork` 防递归。成功不会自动重读抽屉、重放全文或借此重新配置 resolver。退出仍由 `HostModule::shutdown` 排空提交，先清自动块再核手工责任。
6. **用户指定的提示差异。** 固定原版 `Host/Hosts.vue::getConfig` 读失败确有 `hostsReadFailed`。本轮用户明确要求去掉与安装确认重叠的文件失败提示，优先于前审旧的手动读提示预期。当前 macOS `SystemHosts.readFailed` 只对带结构化 `helperUnavailable` 的错误收起红字，仍锁定保存，保留路径和需要保留的草稿。普通文件错误仍独立提示。手工刷新是新操作，先前取消不封锁后续确认。

## 证据与反例

- `hosts.startup-helper.forward`。起点 `repro.log` 在有站点、写入开启时记录 `startup prompt 0` 和 `private mappings True`，手工打开才出现一次确认，另有重复错误。新 `tests/ui/verify-site-startup-helper.py` 用正式 `App.tsx`、隔离根及实际不可用的帮助程序，在首次点击站点前检查确认。`startup-3.log` 的开启、缺省偏好且仅 Tomcat 别名有效、站点入口隐藏三组均通过。显式开启一组检查一个询问，取消后继续进入系统 Hosts，重新手动读和显式刷新各自可获一次新询问。未加载时保存禁用，按 Cmd+S 无新确认。
- `hosts.startup-helper.reverse`。同批写入关闭、空数组、仅跳过项的样本无确认或安装面板。六组退出后系统 Hosts 和 `resolver/test` 的 inode、mtime、模式、摘要保持，登记内容及偏好文件身份保持。脚本预设已完成引导及 `hosts/initialized`，空数组没有覆盖从未建立站点目录的空根。显式开启与缺省两组也检查了私有映射内容。上述只能证明取消和未授权期间没有观察到系统变更。
- 直接看过 `before.png`、`window/enabled-startup.png`、`window/enabled-read.png`。均为浅色英文 1200×800、2×。起点手工读时确认框上方同时有红色路径错误。现启动与手工读各有一个相同文案的 Warning、关闭、Cancel、OK，手工抽屉底部保留固定路径。背景样本分别为一站和三站，未据此断言相同站点数据下的新旧逐像素一致。原版同状态实跑及中文暗色的正式启动窗口未见本批证据。
- `check-startup.log` 检查启动屏障等待、失败后放行与同轮合并。旧的 `createStartupSync(false)` 例只覆盖传入 false 的行为。正式 macOS 参数由源码和实窗另核。`check-helper-msg.log` 的 35 项含并发安装、超时后迟到结果和失败不递归。`probe-one.log` 未能从确认回到抽屉，`probe-two.log` 的观测串被当作正则表达式，修订后 `probe-three.log` 通过。该用例用真实控制器、窗口及编辑器，以替身提供安装、读写和补写，核一次安装、一次补写、手工刷新才读及提交后读失败不重放。没有经由真正的系统授权。
- `wire-retest.log` 匹配 84 个 DTO 或枚举、651 个模块方法。空登记启动后的回执不发布后来新增的登记，离线补写失败确认为 `siteNetwork`，成功型样本采用静态值。`preview.log` 两项通过，其中含真实系统只读比较、坏登记和私有映射保护。`hosts-unit.log` 的 120 项通过、3 项忽略，包含私有端点 `after_install_publishes_only_owned_hosts_without_consuming_an_editor_or_resolver_action`，核 IPv4、重复同步无第二次刷新、保留手工票、拒绝外部修改和清理。此前[同根 v51 实测](../evidence/macos/hosts-v51/README.md)可供理解已有协议，不能代替本轮入口和新错误分支复测。

## 首轮发现与待验

1. 初版仅在 `business_health` 缓存错误。复核 `crates/platform/src/helper.rs::send` 后确认，健康检查通过后，进程更换、连接在发送前中断或对方明确拒签也可产生 `helperUnavailable`。反馈后已见 `remember_unavailable` 同时接收有效启动写入的检查结果和派发错误。未知回执、拒绝、策略及独立网络失败不会触发安装。首轮 Rust 结果早于此修订，待复测。
2. 初版每次主窗就绪都请求站点模块。未绑定且没有站点的空根会经 `routes::invoke → registry.get → Sites::open` 新建受管目录、锁及初始化标记。前述空数组用例无法区分。已反馈，待核最终入口及空根证据。
3. 原版 `Host/index.ts:431–438` 检查目标是否存在后才向帮助程序请求同步。初版未区分目标缺失且帮助程序同时离线。已反馈，待核缺失路径的处理及隔离反例。
4. 实窗仅走到取消。保留真实 macOS 受控环境中同根成功发布、批准安装和补写期间更改登记及开关、独立写入失败、其他根拒绝、启动与手工读两种交错次序、切页重入及退出清理等未验项。不得使用本机用户文件制造缺失或故障。适合在单独隔离的可恢复环境核对确认与安装次数、受控文件正文和非托管区域、偏好、收据、缓存刷新及退出后状态。

首轮结论为 OPEN。下列复核保留原发现并更新处置。

## 2026-12-29 第二轮复核（北京时间）

**结论为 APPROVED，限 `hosts.startup-helper` 的 macOS 启动尝试与安装确认。** [用户反馈](../approvals/module.hosts.startup-helper.json)要求有站点时尝试同步，明确不可用时进入原安装流程。复核范围包含失败放行、取消、去重及安装后的回调归属。此次决定不授予改动个人系统的权限，不替其他 Hosts 或 Helper 工作包签结。

沿用首轮起点。再次逐文件校验前审 56 项、起点清单和[本次 34 项源码与测试摘要](../evidence/macos/hosts-startup-editor-dns/sources.sha256)，均吻合。新改动中的 `routes.rs` 和 `system_hosts_preview.rs` 按起点提交比对。已核对[增量清单](../migration/hosts-startup-editor-dns.json)的来源、范围、实现、运行记录、双向摘录和[证据正文](../evidence/macos/hosts-startup-editor-dns/README.md)。认可的 `USER_APPROVED / MODIFY` 仅限用户指定的启动修复，原有同根限制与收据保护继续适用。

### 首轮三项发现均已解决

| 问题 | 最终入口与反例 |
| --- | --- |
| 健康检查通过后失联 | `split_dns.rs::apply` 在请求需要安装确认的启动分支取已核实的 PID。健康检查和该 PID 对应的 `dispatch` 失败均经 `remember_unavailable`，仅保留结构化 `helperUnavailable`。`hosts-core.log` 中的启动用例对缺少密钥、连接中断、身份变化、拒签逐一核原始原因，第一次取出失败，第二次无新请求。未知回执、拒绝、普通网络错误及策略失败均不进入安装，关闭后拒绝再取。此处核对了真实调用位置和受控错误注入，未杀停系统服务制造断连。 |
| 未使用站点的空根被初始化 | `routes::invoke` 先经组合层 `dormant_receipt`，仅匹配 macOS 已注册而未加载的 `hosts.ext.syncSiteHosts`。同一 `HostModule::startup_receipt` 解析空参数。无实例时无需获取目录锁，有实例时在 mutation 锁内取结果。`preview-core.log` 3 项通过，包括空参数有效、夹带 path 被拒、调用前后无目录和映射。`startup-latest.log` 第七组明确删除样本初始化标记和目录，隐藏站点后冷启动，无询问。退出后仍无站点目录、映射及网络偏好。 |
| 目标缺失时误邀安装 | `startup_hosts` 现检查固定 `system_hosts::system_path()` 是否为文件。用例先以临时普通文件验证 Tomcat 有效别名能触发，再删除同一文件复测，结果为否且没有重建。这个条件控制启动询问，既有后台 DNS 恢复仍按原有绑定执行。没有对真实系统 Hosts 做删除试验。 |

### 最终双向核对

- **`hosts.startup-helper.forward`**。核对过[上一份公证包](../evidence/macos/hosts-startup-editor-dns/previous-startup.png)、[新 ZIP](../evidence/macos/hosts-startup-editor-dns/delivered-startup.png)、[新 TAR.XZ](../evidence/macos/hosts-startup-editor-dns/tar-startup.png)与[正式开发入口](../evidence/macos/hosts-startup-editor-dns/enabled-startup.png)，归档图和原图逐字节相同。相同三站样本、1200×800、英文浅色。上一份没有询问，新版各有一个 Warning，包含 FlyEnv Helper、关闭、Cancel、OK，未见重复红条。`launch-delivered-ui.log`、`launch-tar-ui.log` 及窗口识别脚本核对了解包后的真实进程、映射文件、系统及偏好未变。`stapled.log` 记录包验证通过。发行包确认框仅核对展示，按钮操作来自 `App.tsx` 实窗。
- **`hosts.startup-helper.reverse`**。`startup-latest.log` 七组通过。显式开启、缺省仅 Tomcat 别名、站点隐藏三组均需取消一次，取消后无第二个询问或安装面板。关闭写入、空数组、无有效名、未初始化空根四组均未触发。已有登记时检查私有映射和登记、偏好保护，所有组检查真实 Hosts、已有 resolver 及不存在的测试规则未变。显式组另核[手动打开](../evidence/macos/hosts-startup-editor-dns/enabled-read.png)只见一个确认，取消后保存禁用，明确刷新才重试。首轮后曾因 Finder 报告已删除的选择项中断，末轮确认实际选中目标，未将中断结果计为通过。
- **去重和回调。** `helper-messages-next.log` 35 项、无界面的 `Helper-final.log` 16 项和真实 macOS 宿主的 `SystemHosts-final.log` 8 项通过。`HelperProbe` 连发两次 need，取消及关闭均无安装，同意仅一次 install 和 sync。`HostsHelperProbe` 使用生产 `createHelperSync`，先推进成功代次再独立补写。补写延迟或失败不恢复安装按钮，不自动发手工读写，显式刷新才读。失败独立可见。此前已核的图形和终端路径、迟到结果及已派发未知回执保护保持。以上为组件及受控回调验证。
- **文件与权限。** `hosts-core.log` 120 项通过、3 项忽略，含独立写入夹具和其他根分类。`go-sites.log` 中 26 项顶层测试通过，含冷启动不接管陌生块、独立失败、重启收据以及外部编辑保护。`prompt-extra.log` 7 项和 `installer-extra.log` 18 项通过，使用受控提示或脚本验证。它们均不能证明本轮已获管理员授权。

仍未在个人 Mac 实施或复验实际获权安装、替换服务及安装后同根系统文件补写。首轮第 4 项所列真实跨阶段竞争、授权期间更改登记或开关、退出清理及其他平台继续保留为隔离环境复验边界。此处 `OS_VERIFIED` 只覆盖有站点时的启动尝试、缺少可用帮助程序时的安装确认及已验证的取消与反例。已用本轮 `scope-check.py candidate all` 在内存切换候选状态并调用项目校验，以下仅登记本项摘要。

PARITY module.hosts hosts.startup-helper /root/hosts_startup_post APPROVED 6e7f0a61815c871e0b601407d5a670db6f028abccfd6ee02187ea9975096990a
