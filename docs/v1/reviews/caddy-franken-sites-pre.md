# Caddy 与 FrankenPHP 站点独立前审

## 固定原版清单

本节仅依据 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，在打开迁移主清单前冻结。关键历史为 `26f18f30`（#700 同名不同端口、ID 文件名、独立 FrankenPHP 端口）、之后的 `909a48de`、`361e0a02`。上游 `docs/issue-700-localhost-port.md` 是变更说明，可执行行为以当前代码为准。

| 行为 | 源码与验证条件 |
|---|---|
| 旧记录与主端口 | `FrankenPHP/Host.ts` 使用 `frankenphp ?? caddy`、`frankenphp_ssl ?? caddy_ssl ?? 443`。`Host/Edit.vue` 主字段取 Nginx 端口值；编辑主 HTTP/HTTPS 时仅同步对应协议未手改的 Caddy、Apache、FrankenPHP。展开/收起不清除触摸记录。编辑已有记录时任一协议的任一端口分叉则自动展开高级，HTTP/HTTPS 的全部六个从属都冻结。`merge(defaults, props.edit)` 的默认 80/443 掩盖旧记录缺失的 FrankenPHP 值；兼容读取应保持其实际 Caddy 端口，单纯打开保存不应改服务。严重分歧需用旧 JSON 与已验证监听对照。 |
| 显隐、链接与冲突 | 编辑器高级区列四个引擎，SSL 字段受 `useSSL` 等表单状态控制；列表中的各引擎配置和日志选项受 `showItem !== false` 且已安装决定。站点名同名、不同 ID，四引擎中任何同类 HTTP 端口相等即冲突；只有两站均启用 SSL 才比较它们各自 HTTPS 端口。不同域名可共享同一协议端口，跨协议占用仍需实机把关。`ListTable.siteName` 当前优先 Nginx、Apache、Caddy、FrankenPHP，具证书和密钥才展示 HTTPS。`Host/Link.vue` 非 Tomcat 的列表只枚举 Nginx/Apache 端口，会漏独立 Caddy/FrankenPHP 链接。 |
| 静态与运行时 | `Caddy/Host.ts` 的静态选项即不设 `phpVersion`，去掉模板的 `enable-php-select`；指定版本时传数值版本，Unix 主模板走 PHP-FPM Unix socket，Windows 走 TCP `90{args[0]}`。`FrankenPHP/Host.ts` 两个模板无论该选择均调用嵌入式 `php_server`；`.php` 在其原版所谓静态站点仍能执行。运行和预览应能区分静态文件、FPM 响应、嵌入 SAPI 与不健康的后端。 |
| 代理、MCP 与别名 | 两引擎以 `hostAlias` 生成排序且去重的主域名与逐行别名，各自按路径插入 `reverse_proxy`，转发真实客户端地址和协议。HTTP/HTTPS 独立生成。MCP `defaultHost/buildHost...` 默认 type=php、未选 PHP、80/443 与 SSL/autoSSL；`siteRuntime.resolvePreferredWebServer` 的运行和安装优先级为 Caddy、Nginx、Apache、FrankenPHP、Tomcat，直接语言项目与 Tomcat 另分支。`MCPContextResolver` 按实际偏好和专属端口（含回落）给 URL、ID 配置及日志；`MCPTools.reloadWebServer` 的运行重启/首次启动列表均漏 FrankenPHP，异常只写日志。应区分“登记/生成”和“已由实际监听提供服务”。 |
| TLS、模板与信任 | 两引擎 `useSSL` 表示另加 HTTPS 区块，保留 HTTP。cert 与 key 都有值时使用显式文件；任一缺失时生成 `tls internal`。`Host/SSL.ts` 另有自动 CA/每站证书，与内部签发和系统信任是不同操作。macOS/Linux/Windows 的 Caddy 主模板和固定 FrankenPHP 主模板使用不同参数，真实测试应限制回环、使用私有 CA 或专属自签证书，保持系统信任库完整。 |
| 稳定身份和用户配置 | `<id>.conf` 按引擎分目录，日志 `vhost/logs/<id>.caddy.log` 与 `<id>.frankenphp.log` 独立。改名保留 ID。模块默认模板可被 `VhostTemplate/{caddy,caddySSL,frankenphp,frankenphpSSL}.vhost` 覆盖，`Host/Vhost.vue` 也支持编辑单站配置。普通增量在原文上替换管理区，须保留用户其他文本；切换 useSSL 或部分文件缺失时旧 `Host/index.ts` 会删后重建；遗留 name 清理可能命中另一站的 ID。删除、迁移、失败重试应仅影响已证明的本站文件，并保留用户可恢复内容。 |
| 失败与修复 | Caddy 启动修复、FrankenPHP `fixVHost` 的行为不同；后者遇到现存文件会跳过，补建时没有调用 `handleReverseProxy`。两引擎增量代理匹配仅移除第一个标记块、插入首个锚点，双协议修改/删除的第二块可能保留旧上游。外部证书清空时增量会渲染两个空路径，与新建的 `tls internal` 不同。原版生成后并未证明 HTTP、TLS、代理或 PHP 返回值。准入应覆盖两协议的增删、坏语法、占用端口、旧 owner、另一 ID 的配置与日志存活。 |

原版入口包括 `src/fork/module/{Caddy,FrankenPHP}/Host.ts`、两个 `index.ts`、`src/fork/module/Host/{Host,SSL,index,vhostName}.ts`、`src/render/components/Host/{Edit,ListTable,Vhost,Link,Logs}.vue`、`src/shared/siteRuntime.ts`、`src/main/core/{MCPTools,MCPContextResolver,MCPServer}.ts` 和 `static/tmpl` 下的主文件及 vhost 模板。原版 `test/` 未收录覆盖上述组合的双引擎 socket/HTTP/TLS 验收。
