# module.hosts · macOS V1

本轮只迁移站点。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 793c0b0c920765683e463c1531a9408cc0525482。已有用户修改含站点、Tomcat 加载态、PHP、全局索引及桥接文件。参见[冻结前审](../reviews/module.hosts-pre.md)、[独立后审](../reviews/module.hosts-post.md)与[新增证据](../evidence/macos/hosts-v51/README.md)。

## NOW · IN_PROGRESS

最新用户决策覆盖早期去掉 hosts 和单次提权的设想。原版 Go Helper 复制到本仓库 [helper-go](../../../helper-go/README.md)，在此修改、构建、测试和归档。相邻仓库仅作历史参考。沿用 com.flyenv.helper、原套接字和原托管块。测试后本机恢复原 v50，日常使用新增操作需安装 v51。

- Go Helper 持有回环 UDP/TCP 服务、分域文件、系统 hosts 变更和刷新。所有站点以主名和别名登记，.test 共享规则；其他域名单独配置。无法使用的外部 resolver 不接管。应用只在策略绑定根默认开启系统 hosts，IPv6 默认开，分域默认关。未绑定根可读预览。
- HostModule 负责提交站点、单飞更新和反馈。常驻程序串行执行网络操作，发布缓存和清理责任分离。退出排空在途操作，清理本实例资源并回收监听，保留服务。手工全文编辑保留快照、有效期及单次确认。
- 原版开关和保存、退出顺序见前审 H04、H07。DNS 为[明确新增](../approvals/module.hosts-dns.json)。入口为 Hosts/Module.tsx、SiteDns.tsx、SystemHosts.tsx。站点操作复用平台认证会话和固定安装入口。Pure-FTPd 延续版本 50 兼容。
- 列表、快速编辑、URL 与端口、三站限制、二维码、项目目录和 Tomcat 直接消费者见 H01–H03、H08。手工回归保留受管进程、证书与路径保护。

## 添加与编辑样式复查

从 39ecc117 按原版 Host/Edit.vue 重排侧栏表单、端口、SSL、模板及反向代理。见[四组原版与正式入口截图及复现步骤](../evidence/macos/hosts-editor/README.md)。子站开关接入私有登记和保存后刷新。当次还未接通子站手工证书、模板监听与编辑器联动，本轮已续做，见 MAIN28–30 和 WEB05、17–18。沿用原有安全边界，任意指令不能直接运行。独立后审核对第二轮截图，第三轮补齐自动证书提示、浅色预览及端口联动保存，原版截图同时恢复 SSLTips。复测 verify-site-dns.py 通过，未请求系统提权。

## 冻结分类与待办

目标计划 FULL，9 个行为，12 个基础检查。0 项直接按 CLOSED 关闭。8 项 DELTA 涉及 Nginx、Apache、Caddy 家族 HTTP/HTTPS、自动证书、信任查询、hosts 预览和写入。保留[既有站点记录](../migration/host-sites.json)及[手工写入基线](../migration/unix-hosts-writer.json)，仅复用未受改动影响的断言。NEW 为 [hosts.split-dns](../migration/module.hosts.json)。正式双向证据和目标验收索引未齐，不计为 VERIFIED。

## 当前工作包

从 815f8b58 继续主界面与 Helper 实接。当前代码 00e7578f，原版只读。授权和范围见[增量前审](../reviews/module.hosts-main-pre.md)，复现命令、窗口和真实进程见[主入口证据](../evidence/macos/hosts-main/README.md)、[交接、重写和网络设置](../evidence/macos/hosts-main/workflows.md)及[实施记录](module.hosts-main.md)。原版选中侧栏图标、表格、双分组、项目、菜单、筛选、空表、加载失败和恢复、编辑抽屉、重写与代理均按相同状态核对。常态更多菜单六项。额外入口有 DNS、刷新、尚有旧格式 Web 登记时的显式应用及失败重试。只接站点分域设置，不改独立局域网 DNS 模块。

- 1dc1d5b6 涵盖 36 个站点模板、外部文件监听、冲突保护、清空和重开。72 项库检查通过，包括真实 Nginx 和 Vision。00e7578f 处理审计指出的缓存及测试初始化，针对 9 项重写文件断言复测通过。两项 IPv6 布尔参数保留与原选项一致的表达。ohmyrust audit 全仓 0 错误、226 警告。常规 check-migration 先报其他目标 apache.foreground-service 的旧后审摘要与当前实现不符。本次对 Apache 只读安装状态和首站、日志、TLS、访问等直接消费做回归，不替其他模块签结。
- 专项计划 13 组适用，共 21 项，13 组有条件排除。公共探针收据有效。20 项已整理候选，尚未签结。macOS 原生文件面板需解锁后按受测 PID 执行，原版 v50 的升级、原生界面触发系统写入、自动刷新与恢复需系统授权。保留已有 .test，使用独立测试根，退出并复查原系统文件和服务。上一轮 v51 结果只证明当次版本。Linux、Windows 及正式签名发行包未验。

下一步在已授权的备份保护下执行 tests/ui/verify-site-helper.py，确认当前 Helper 真实安装、设置、解析、重启、关闭与还原，再归档剩余的界面验证、独立后审和目标门禁。
