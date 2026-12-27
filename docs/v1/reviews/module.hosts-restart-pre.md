# module.hosts · 站点登记后重启与提示独立前审

独立 reviewer `/root/review`。先从固定原版调查入口、时序及历史，再核对起点和主清单。B1–B8 对账结果为**允许进入限定实现**。不新增重复 PARITY 计划，不提前签署后审或其他服务目标。

## 起点与授权

- 用户要求“这个提示也去掉. 原版添加/编辑/删除站点后, 会自动重启已启动的web服务.”。截图文字为 Saved. Start Nginx to validate and serve the sites.。范围为站点结果反馈及已运行 Web 服务对正式站点登记的响应，macOS。没有要求移除失败信息、自动开启所有已停引擎或改变系统解析。
- 固定原版 `../FlyEnv` 在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，核实时干净。继承[站点原计划](module.hosts-pre.md)首次起点 `793c0b0c920765683e463c1531a9408cc0525482`、[主界面](module.hosts-main-pre.md)、[四引擎配置](module.hosts-vhost-pre.md)和[自动接入后审](module.hosts-nginx-include-post.md)的原有约束。本轮 Rust 起点 `ee88b36566c4aa1b03f7676a33cc184a7fa6ab1a`。
- `/tmp/flyenv-site-refresh.OEg3WRRe/start` SHA-256 为 `357afda35e201279791ea0c59354e8e2ead25b7303a006faa4f92253aaa56d42`，`start.diff` 为 `81844b03fab0526871d10d9c7105659493f780871395bdf4ee1d73b4fffd95fd`。保留起点 109 处已跟踪改动、两项未跟踪文件，包括 Hosts/Module.tsx、Page.tsx 等已有加载状态、共享规则和其他工作包内容。后审按实际起始文本核实增量。本次前审只读代码与既有断言，未运行构建、窗口或服务。

## 原版独立清单

**B1 · 入口与反馈。** `src/render/components/Host/Edit.vue:752–776` 新增和编辑完成校验后交给 handleHost，静态新增仍有未选 PHP 的确认。ListTable.vue:465–493、548–578 涵盖确认删除、park 和离开行时确实有变化的快编。删除取消、输入校验失败、未改快编不触发登记。fork/module/Host/index.ts 完成站点文件和登记后返回。render/util/Host.ts:13–29、50–81 的成功回调先调用 reloadWebServer，仅新增传返回的完整数组，随后更新列表、异步写 hosts 和通用成功提示。没有截图中的永久启动指导条。失败或解析错误与正常结果分开。Vhost.vue:73–74 手工保存用通用成功提示及无参重载。原版没有以此启动未运行的首站。

**B2 · 多服务。** render/util/Service.ts:4–35 依次向 Apache、Nginx、Caddy、Tomcat 发起请求，不等待上一个完成。逐模块判断 installed 中存在 run 且没有任何 running 的任务，再向 currentVersion 请求一次 restart。不是逐行重启多个版本。没有按备注、配置摘要、是否给本行配置该引擎端口筛选。已停止服务不因普通编辑或删除而启动。61474273 追溯 Tomcat 联动。原列表没有 FrankenPHP，不能声称原版此函数已逐项调用它。

**B3 · 首站例外。** 同一函数在已发起重启、未传列表或列表多于一行时返回。仅新增后恰好一行且无已处理重启才在安装列表按 Caddy、Nginx、Apache 选首个可用模块启动，另按该站 PHP 数字版本匹配具体安装。045c01f7 由当前版本筛选改为按安装列表并启动匹配 PHP。失败不依次尝试另一引擎。park 一次生成多行也不逐个执行首站。无常规 PHP-FPM 重启动作。

**B4 · 从选择到进程。** render/store/brew.ts:101–124 对 current 按 path 和 version 匹配，无偏好时取首项并记录。core/Module/ModuleInstalledItem.ts 的 restart 先 stop 后 start，单实例操作共用正在进行的任务，准备和 fork 请求有超时。f84aed13 明确停止返回错误字符串或 false 不能继续启动，避免重复授权及旧 PID 被掩盖。forkTerminalRequest 下发 stopService 和 startService，启动成功应有有效 PID。原版直接调用 restart，没有等待所有服务完成再反馈登记成功。不能把该成功提示当作重启证据。Rust 使用原有 owner、实际 bin、运行代际、配置预检、关停和恢复机制，不因对齐界面自动选择另一安装、覆盖偏好或终止外部服务。

## 反查、差异和主清单处置

**B5 · 提示范围。** 起点 Hosts/Page.tsx:203–211 有独立 applyError 行和单引擎 staged、多引擎 stagedServers 的成功提示。移除后两种启动指导条，连同 Module.tsx:205–215 项目回填后的同义通知。SiteVhost.tsx:66 手工配置保存成功使用既有普通 saved。不得把同义文案移到新对话框、弹层或其他位置。保持真实失败、应用重试、DNS 和 hosts 状态、配置保存错误及必要确认。保持 SiteList/VhostReply.staged 的协议和已有非页面消费者，不能用清除状态、编造运行成功或隐藏错误实现。未要求增加新的成功交互。

**B6 · 调用来源。** HostModule 的 saveSite、removeSite 成功落盘后进入登记联动，包括确认保存的同值编辑、备注快编和 park。一次登记只触发一次服务处理。手工 applySites、saveSiteVhost、模板、排序、导入、读取或刷新不扩大重启条件。尤其 application/src/composition/mkcert.rs 调用公共 save_site，起点与编辑保存共用 save_registration，需显式区分。保留这些入口既有的按需应用、证书轮换和错误恢复。MySQLSite、MCP 等若已走正式 saveSite/removeSite，复用一次，不另发重复请求。原版 main/core/MCPTools.ts:425–476 按运行版本串行处理再写 hosts，与 renderer 的异步时序不同。不能把页面局部回调复制到全部消费者。

**B7 · 正常编辑和失败保护。** Rust application/src/composition.rs:241–354 按现有 Nginx、Apache 和 Caddy 家族服务链收集结果，保留注册表及服务锁、日志清理和独立错误处理。Nginx 已向运行实例请求 RestartSaved。Apache/src/sites.rs:92–114 与 caddy/src/service.rs:82–115 对相同签名会跳过。按用户对“已启动的web服务”的要求，普通成功登记对已运行且空闲的站点 Web 引擎每种请求重启一次，包括只改备注、未配置该引擎端口及配置未变。FrankenPHP 是已接入站点的独立 Web owner，按此次用户范围与现有 Rust 四引擎链纳入。不能据原版无该分支删除其现有应用。保留既有 Rust 串行处理和进程保护，原版发起顺序与 Rust 现有处理顺序分别记录。已因配置变化完成重启的实例不得再重启一次。

- 起点 `crates/application/tests/host_sites.rs:999–1040` 是必须保留的保护反例。Caddy 目标端口被占用时，登记已写，旧 Caddy 和同签名且未受影响的 FrankenPHP PID 都不变，旧服务可用，失败目标不产生有效链接。恢复到实际仍运行的原计划时，Caddy PID 仍保持。这次是修复失败登记，不按下一次普通编辑处理。不得删除旧断言或将全局失败标志当作无限期跳过的理由。恢复后再做一次普通同签名登记，应重新满足重启要求。
- 对失败或恢复的识别应对应受管实例和正在生效的计划，防止用户切换版本、停机、过期代际或其他站点的成功变更被误判。单个引擎报错不能取消另一引擎已成功的独立步骤，另有实际配置变化的引擎仍走原应用链。不得强行停止工作实例来制造 PID 变化。
- 同一文件:617–717 覆盖 Apache 错证书、端口冲突、失败删除及恢复。caddy_sites_tls.rs:227–288 涉及 applySites 重试、错误私钥、覆盖域名不足、链接替换与恢复时的原进程保护。保留配置先验、真实启停失败和回退结果。正常重启、预检失败、恢复旧计划、服务已停、正在执行操作分别验。

**B8 · Tomcat 和状态寿命。** Web 登记继承 Hosts/Module.tsx:172–195、app/Composition.ts 和 Tomcat/Sites.tsx 的运行态、登记修订和 restartForWebSite 路径。原 TomcatSiteController 和 TomcatSiteSaveOperation 另按 wasRunning、具体 bin 和 savedWithWarning 处理自己的行。保留两种入口的差异，不为单独操作 Tomcat 行新建其他服务或目录。不得因重试、排序或 vhost 保存额外唤起 Tomcat。需核对离页与异步回收边界，区分已交付给后端的操作和依赖页面仍在的既有回调。登记成功与 DNS、系统 hosts 结果、Web 失败分别保留。

## 后审要求

1. 同状态实窗对比截图所示成功登记，含单一和多服务已停、首站启动窗口及运行中编辑删除。核实提示条及同义弹层都不出现，正常表格无空白占位。保留失败重试、静态新增确认及删除取消。配置手工成功与出错分别核对。
2. 在独立临时根按真实服务和站点身份核验新增、普通编辑、仅备注、快编、park、删除末站，含多引擎同时运行、没有相应端口和完全停机。对照操作前后 PID 或代际、启动次数、实际请求与退出回收。仅 HTTP 正文相同不能证明重启，仅最终 PID 变化不能证明恰好一次。检查页面没先进入服务页、忙态、离页、用户停止或切换服务的边界。首站例外与常规重启分开记录。
3. 保留上列冲突、回退和错误传播的起点断言，补正常操作后继续重启、失败后同计划修复、再正常登记。核对独立服务变更不被整体跳过，失败没有伪造成功或重启外部实例。用代码和可控反例核对非登记入口不扩围。共享逻辑影响其他平台时单列验证程度。
4. 按真实差异复查调用来源、遗留保护与测试。仅为站点及其直接依赖作判断，其他工作包和发行不据此通过。
