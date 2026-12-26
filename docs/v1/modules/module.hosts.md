# module.hosts · macOS V1

本轮只迁移站点。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 793c0b0c920765683e463c1531a9408cc0525482。已有用户修改含站点、Tomcat 加载态、PHP、全局索引及桥接文件。参见[冻结前审](../reviews/module.hosts-pre.md)、[独立后审](../reviews/module.hosts-post.md)与[新增证据](../evidence/macos/hosts-v51/README.md)。

## NOW · IN_PROGRESS

最新用户决策覆盖早期去掉 hosts 和单次提权的设想。原版 Go Helper 复制到本仓库 [helper-go](../../../helper-go/README.md)，在此修改、构建、测试和归档。相邻仓库仅作历史参考。沿用 com.flyenv.helper、原套接字和原托管块。测试后本机恢复原 v50，日常使用新增操作需安装 v51。

- Go Helper 持有回环 UDP/TCP 服务、分域文件、系统 hosts 变更和刷新。所有站点以主名和别名登记，.test 共享规则；其他域名单独配置。无法使用的外部 resolver 不接管。应用只在策略绑定根默认开启系统 hosts，IPv6 默认开，分域默认关。未绑定根可读预览。
- HostModule 负责提交站点、单飞更新和反馈。常驻程序串行执行网络操作，发布缓存和清理责任分离。退出排空在途操作，清理本实例资源并回收监听，保留服务。手工全文编辑保留快照、有效期及单次确认。
- 原版开关和保存、退出顺序见前审 H04、H07。DNS 为[明确新增](../approvals/module.hosts-dns.json)。入口为 Hosts/Module.tsx、SiteDns.tsx、SystemHosts.tsx。站点操作复用平台认证会话和固定安装入口。Pure-FTPd 延续版本 50 兼容。
- 列表、快速编辑、URL 与端口、三站限制、二维码、项目目录和 Tomcat 直接消费者见 H01–H03、H08。手工回归保留受管进程、证书与路径保护。

## 添加与编辑样式复查

从 39ecc117 按原版 Host/Edit.vue 重排侧栏表单、端口、SSL、模板及反向代理。见[四组原版与正式入口截图及复现步骤](../evidence/macos/hosts-editor/README.md)。子站开关接入私有登记和保存后刷新。子站手工证书、任意重写、模板监听与编辑器联动仍有差异。独立后审核对第二轮截图，第三轮补齐自动证书提示、浅色预览及端口联动保存，原版截图同时恢复 SSLTips。复测 verify-site-dns.py 通过，未请求系统提权。

## 冻结分类与待办

目标计划 FULL，9 个行为，12 个基础检查。0 项直接按 CLOSED 关闭。8 项 DELTA 涉及 Nginx、Apache、Caddy 家族 HTTP/HTTPS、自动证书、信任查询、hosts 预览和写入。保留[既有站点记录](../migration/host-sites.json)及[手工写入基线](../migration/unix-hosts-writer.json)，仅复用未受改动影响的断言。NEW 为 [hosts.split-dns](../migration/module.hosts.json)。正式双向证据和目标验收索引未齐，不计为 VERIFIED。

从 815f8b58 继续主界面与 Helper 实接。新增授权和验收范围见[增量前审](../reviews/module.hosts-main-pre.md)，按[实施记录](module.hosts-main.md)复用主界面、配置、日志、证书、恢复、首站和直接消费者的实测。Helper 的同名升级与恢复已获用户同意，实机授权弹窗仍待确认，旧版服务及 .test 未改变。下一步在独立目录验证原生文件选择、二维码和交互，其后复核系统实测和独立后审。Linux、Windows 和发行签名产物未验。
