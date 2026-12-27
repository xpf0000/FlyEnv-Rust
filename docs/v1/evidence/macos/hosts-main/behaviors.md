# macOS 站点双向行为实测

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 793c0b0c920765683e463c1531a9408cc0525482。复现命令、界面与观测编号见[本轮实测](README.md)，历史保护与数据目录见[工作包](../../../modules/module.hosts-main.md)。每组第一项按原版入口核对去向，第二项从 Rust 入口反查来源。提交号绑定本组对应实现，未受后续修改影响的子断言沿用前次结果。

## Nginx 站点增删改、重写与 PHP

WEB01、03、06、08–10、15–18 和 MAIN22–30。原版 Nginx/Host.ts 与 Host/index.ts 负责生成配置，保存后服务处理见 util/Host.ts。真实 FastCGI 测试用 host_sites 的 php_create_rewrite_reaches_front_controller_only_for_its_site。

PARITY module.hosts hosts.nginx-sites hosts.nginx-sites.forward 575c5cf5e374113760e5fb2d986b0ff0f83a2fd0 同一项目的三条登记中，Laravel 站点由真实 PHP-FPM 处理路径和查询串，静态资源直接返回，未设重写的相邻站点仍为 404。

PARITY module.hosts hosts.nginx-sites hosts.nginx-sites.reverse 58ddecdbaa202ecff9ed445ed3de9ed226c06005 从站点页首次保存可直接请求 Nginx 与 PHP 8.4.23，未访问服务器页，登记的是隔离副本。关闭后回环监听消失。用户明确清空重写后同一路径为 404。

## Apache 站点与 PHP 绑定

WEB01、03、07–10。原版 Apache/Host.ts 与站点保存入口。真实双 PHP-FPM 与两个域名测试见 apache_and_nginx_named_sites_share_roots_with_owned_tls_and_fastcgi。

PARITY module.hosts hosts.apache-sites hosts.apache-sites.forward e30b4e2ffddbec629dfefc109af93d70ca17cc65 同一目录的两条登记可独立编辑和移除。Apache HTTP 50820、按名称验证的 HTTPS 50821 与 Nginx 同时提供响应，修改索引后重读请求生效。

PARITY module.hosts hosts.apache-sites hosts.apache-sites.reverse 58ddecdbaa202ecff9ed445ed3de9ed226c06005 只有 Apache 时，私有站点静态端口 60082 及复测的 60832 返回 200，PHP 实例端口 60273 返回 8.4.23。两个入口都只回收本次启动的监听。

## Caddy 和 FrankenPHP 的 HTTP 站点

WEB02、03、08。原版引擎路由和 util/Service.ts，运行 verify-caddy-sites.py、verify-caddy-first-site.py，以及 caddy_and_frankenphp_serve_their_registered_sites_and_retain_the_other_owner。

PARITY module.hosts hosts.caddy-family-http hosts.caddy-family-http.forward e30b4e2ffddbec629dfefc109af93d70ca17cc65 分别从 Caddy 53888 和 FrankenPHP 53889 读到同一站点的 HTTP 响应。编辑虚拟主机后通过请求核对压缩配置。

PARITY module.hosts hosts.caddy-family-http hosts.caddy-family-http.reverse 58ddecdbaa202ecff9ed445ed3de9ed226c06005 首站启动按可用顺序选择 Caddy。端口占用后不会改选另一引擎。发生 Caddy 路由冲突后，刷新和重开均禁用冲突链接，FrankenPHP 仍可访问。

## Caddy 和 FrankenPHP 的 HTTPS 站点

WEB02、03、05。原版 TLS 端口和证书选择见 Host/Edit.vue 与两引擎 Host 生成器。执行 caddy_sites_tls 的 caddy_family_issues_private_tls_and_loads_named_certificates。

PARITY module.hosts hosts.caddy-family-https hosts.caddy-family-https.forward e30b4e2ffddbec629dfefc109af93d70ca17cc65 真实界面分别在 Caddy 51814 和 FrankenPHP 51815 注册 HTTPS 并访问。退出回收两个监听，无需将私有 CA 导入系统。

PARITY module.hosts hosts.caddy-family-https hosts.caddy-family-https.reverse 03967ad8651e7dd4f48a7a10a262716c44c2d3f5 对共用端口上的站点关闭 TLS 后，旧别名 HTTPS 请求失败，该站 HTTP 仍可用，邻站 SNI 和手工文件保持有效。两组引擎版本均通过。

## 站点自动签发及别名更新

WEB01、03–05、07。Host/SSL.ts 与 Host/Edit.vue。生成、旋转与恢复由 generated_site_certificate_preserves_authority_and_rotates_aliases 断言。手工子站证书边界见 DATA02 和 WEB05。

PARITY module.hosts hosts.automatic-site-certificate hosts.automatic-site-certificate.forward 03967ad8651e7dd4f48a7a10a262716c44c2d3f5 主名和别名变化后签发新站点证书，私有根证书不动。分别缺失证书或私钥都能重签并恢复使用。

PARITY module.hosts hosts.automatic-site-certificate hosts.automatic-site-certificate.reverse 0dfe774d9f4c17b61486217e9f2de5851d275e50 实窗以 Nginx 59416、Apache 59418 验证 TLS，再修改和删除站点。显式证书、手工文件与其他站点由独立路径保护。

## macOS 系统钥匙串 CA 查询

WEB04、07。原版 Host/SSL.ts 及 helper-go/darwin_ca.go 的查找和导入职责分开。仅查找、验信属于本行为。真实系统查询和模拟命令错误各自标明。

PARITY module.hosts hosts.macos-ca-trust-query hosts.macos-ca-trust-query.forward 0dfe774d9f4c17b61486217e9f2de5851d275e50 查询同名 CA 时系统钥匙串存在同名条目，实际私有 CA 仍显示未受信。命令未找到和执行错误的分支分别验证。

PARITY module.hosts hosts.macos-ca-trust-query hosts.macos-ca-trust-query.reverse 0dfe774d9f4c17b61486217e9f2de5851d275e50 使用本机系统钥匙串完成只读查询。替换查询对象为指向其他文件的软链接时拒绝操作，未导入、改信任或改写所指文件。

## macOS 站点系统 hosts 读写

DATA03、MAIN05、20–21。原版 Host/Hosts.vue 和 Host/HostsSettingsController.ts。应用级 system_hosts_preview 与原生页面分别验证。私有 app.hosts.txt 启动与保存更新，关闭系统写入时仍能复制。预览不代替写入验收。

PARITY module.hosts hosts.system-file-preview hosts.system-file-preview.forward e30b4e2ffddbec629dfefc109af93d70ca17cc65 从站点页打开系统 hosts，查看原有文件和历史登记的计划条目。临时损坏登记后仍能读系统文件，修复重试、空清单和重开均通过。

PARITY module.hosts hosts.system-file-preview hosts.system-file-preview.reverse e30b4e2ffddbec629dfefc109af93d70ca17cc65 应用路由固定读取系统目标，登记错误与文件错误分开。操作前后 inode、修改时间及字节未变，打开预览不安装服务。

## macOS 站点系统 hosts 读写

NET10–14、16–18。原版 Hosts.vue、Host/index.ts 的合并、同步与清理，沿用原服务、套接字和自动标记。运行 [系统测试](network.md)，核验快照确认、防止重放、独立失败与退出。

PARITY module.hosts hosts.unix-writer hosts.unix-writer.forward f25f5d9d973d1bd47c5b288ef10dddad47da5b44 同名服务通过应用的 hosts 编辑与确认入口实际改写系统文件。更换绑定根后旧托管块保留至明确同步，取消不写入。手工增删测试注释后摘要恢复，清空和重建只影响原版托管区域。

PARITY module.hosts hosts.unix-writer hosts.unix-writer.reverse d09f23ff1fb59630c2186aae4344f564048f139c 默认根的原生站点界面通过鉴权的 v51 同步登记。切换到仅 DNS 后文件不含该站点，重新启用 hosts 后仍只有一个原版标记块，含 IPv4 和 IPv6。登记未改动。

## macOS 站点主域和别名分域解析

NET10–18。按用户决定，用原版常驻服务处理额外的登记分域。实际操作和范围见 [默认根验收](network.md)。已有外部规则默认冲突，根权限凭据仅授权此机器的原件。

PARITY module.hosts hosts.split-dns hosts.split-dns.forward f25f5d9d973d1bd47c5b288ef10dddad47da5b44 主域与别名经同一 Helper 的 UDP A、TCP AAAA 和系统查询生效。原生编辑器同时修改两者后旧名失效、新名生效。关闭 IPv6 后无 AAAA，删除最后一个站点撤销受管路由。

PARITY module.hosts hosts.split-dns hosts.split-dns.reverse d09f23ff1fb59630c2186aae4344f564048f139c 默认根仅开启 DNS 时系统 hosts 不含测试站，系统解析仍返回两个回环地址。关闭后原 21 字节 test 文件和 inode 恢复，双协议端口释放。第二次启用两开关无需重新授权。
