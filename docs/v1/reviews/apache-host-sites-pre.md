# Host 与 Apache 命名站点前审

原版 c39c72d，原生集成基点 758fd48。复核入口包括 Host/Index.vue、fork/module/Host/index.ts、fork/module/Apache/Host.ts、fork/module/Apache/index.ts 及 static/tmpl/macOS 下的两个 Apache 站点模板。现有 Nginx 站点验证见 host-sites-post.md，Apache 进程、配置与端口验证见 apache-service-pre.md。

| 业务操作 | 原版约束与本段验收 |
| --- | --- |
| 新建、重新打开、编辑和移除 | 原版以 site.id 选择 vhost 和站点日志，站点可以共享 DocumentRoot。完整登记还含其它服务器、项目和未知字段。原生继续用稳定 ID 和 revision，旧客户端省略 Apache 字段时保存原值，新站点默认沿用既有 Nginx 流程。 |
| 服务与端口 | 原版从 port.apache / port.apache_ssl 派生自己的 Listen 和 VirtualHost，从 port.nginx / port.nginx_ssl 派生 Nginx。相同 HTTP 端口上不同域名可以共享监听。重复的明确主域/别名与混合 HTTP/HTTPS 的端口须检查。原生保持独立回环、高端口以及父实例自有主监听；未分配 Apache 的历史行不能误绑 80。 |
| 名称与访问 | ServerName、ServerAlias、DocumentRoot、DirectoryIndex 均从已登记的站点生成。真实请求应覆盖主域、别名、同根不同站点；用 curl 的私有解析覆盖，保留系统 hosts 内容。原模板对 .user.ini、.htaccess、版本库和其它文件有访问限制。本段默认限制目录访问、关闭站点提供的 .htaccess，静态和 PHP 失效时须保护脚本源码。 |
| SSL 与证书 | apacheSSL.vhost 同时生成 HTTP 和 HTTPS VirtualHost，包含 SSLEngine、证书/私钥和 TLS 最低版本。使用本人测试根下的证书和私钥实际完成 SNI、名称和链验证。无证书、路径替换或无效密钥应向本次操作反馈，保留上一套有效服务。 |
| FastCGI | fork/module/Apache/Host.ts 根据 PHP 选择替换 SetHandler，Unix 使用已选版本的 socket，Windows 独立 TCP。原生 socket 由 PHP 模块现有身份方法提供。真实 PHP 文件返回 PHP_VERSION 和站点目录；不同站点、版本和停用 PHP 的回归要能区分 Apache/PHP/选择失败。 |
| 应用与失败 | 原版创建/编辑/删除调用每个 web server 的专属生成器，包含 #700 的同名不同端口和稳定 ID 修正。原生 Host 拥有登记，Apache/Nginx 各自拥有运行配置。服务未启动时保留登记；运行中先检查配置、候选监听及文件身份，再应用到正确实例。单引擎失败仍应执行另一引擎的独立步骤；恢复后可重试。 |
| 生命周期与权限 | 原生 Apache 已验证双安装、私有 pid/日志及等待真实 HTTP。加入站点后仍需验父主页、各站点 HTTP/TLS 与关闭回收，并保留端口冲突时原服务。Helper、全局 Apache/Nginx 配置、系统 hosts、信任库和外部文档根均保持现有访问边界。 |

历史 26f18f30 触及 Apache Host 生成器，a46ac8a3 涉及反向代理项目类型，固定原版维护 #700 的端口检查与基于 ID 的 vhost 迁移。本段仅登记普通 Web/PHP 站点，反向代理、Tomcat、Windows TCP/SCM、低端口授权、任意 .htaccess 规则和系统 DNS 单列。

计划以现有 Host 的真实读写入口接入两个可选 Apache 端口，沿用原有 open_sites 及 php_site_socket 的调用边界。Apache 提供模块内站点来源和应用方法。私有临时根使用两个命名站点、证书和已验证 PHP-FPM，与 Nginx 同时监听不同端口；后验收按进程、TLS 和响应正文分别取证。
