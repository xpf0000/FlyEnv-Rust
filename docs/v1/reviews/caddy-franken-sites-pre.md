# Caddy 与 FrankenPHP 站点独立前审

## 固定原版清单

本节仅依据 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，在打开迁移主清单前冻结。关键历史为 `26f18f30`（#700 同名不同端口、ID 文件名、独立 FrankenPHP 端口）、之后的 `909a48de`、`361e0a02`。历史对象 `26f18f30:docs/issue-700-localhost-port.md` 是当时的变更说明，可执行行为以当前代码为准。

| 行为 | 源码与验证条件 |
|---|---|
| 旧记录与主端口 | `FrankenPHP/Host.ts` 使用 `frankenphp ?? caddy`、`frankenphp_ssl ?? caddy_ssl ?? 443`。`Host/Edit.vue` 主字段取 Nginx 端口值；编辑主 HTTP/HTTPS 时仅同步对应协议未手改的 Caddy、Apache、FrankenPHP。展开/收起不清除触摸记录。编辑已有记录时任一协议的任一端口分叉则自动展开高级，HTTP/HTTPS 的全部六个从属都冻结。`merge(defaults, props.edit)` 的默认 80/443 掩盖旧记录缺失的 FrankenPHP 值；兼容读取应保持其实际 Caddy 端口，单纯打开保存不应改服务。严重分歧需用旧 JSON 与已验证监听对照。 |
| 显隐、链接与冲突 | 编辑器高级区列四个引擎，SSL 字段受 `useSSL` 等表单状态控制；列表中的各引擎配置和日志选项受 `showItem !== false` 且已安装决定。站点名同名、不同 ID，四引擎中任何同类 HTTP 端口相等即冲突；只有两站均启用 SSL 才比较它们各自 HTTPS 端口。不同域名可共享同一协议端口，跨协议占用仍需实机把关。`ListTable.siteName` 当前优先 Nginx、Apache、Caddy、FrankenPHP，具证书和密钥才展示 HTTPS。`Host/Link.vue` 非 Tomcat 的列表只枚举 Nginx/Apache 端口，会漏独立 Caddy/FrankenPHP 链接。 |
| 静态与运行时 | `Caddy/Host.ts` 的静态选项即不设 `phpVersion`，去掉模板的 `enable-php-select`；指定版本时传数值版本，Unix 主模板走 PHP-FPM Unix socket，Windows 走 TCP `90{args[0]}`。`FrankenPHP/Host.ts` 两个模板无论该选择均调用嵌入式 `php_server`；`.php` 在其原版所谓静态站点仍能执行。运行和预览应能区分静态文件、FPM 响应、嵌入 SAPI 与不健康的后端。 |
| 代理、MCP 与别名 | 两引擎以 `hostAlias` 生成排序且去重的主域名与逐行别名，各自按路径插入 `reverse_proxy`，转发真实客户端地址和协议。HTTP/HTTPS 独立生成。MCP `defaultHost/buildHost...` 默认 type=php、未选 PHP、80/443 与 SSL/autoSSL；`siteRuntime.resolvePreferredWebServer` 的运行和安装优先级为 Caddy、Nginx、Apache、FrankenPHP、Tomcat，直接语言项目与 Tomcat 另分支。`MCPContextResolver` 按实际偏好和专属端口（含回落）给 URL、ID 配置及日志；`MCPTools.reloadWebServer` 的运行重启/首次启动列表均漏 FrankenPHP，异常只写日志。应区分“登记/生成”和“已由实际监听提供服务”。 |
| TLS、模板与信任 | 两引擎 `useSSL` 表示另加 HTTPS 区块，保留 HTTP。cert 与 key 都有值时使用显式文件；任一缺失时生成 `tls internal`。`Host/SSL.ts` 另有自动 CA/每站证书，与内部签发和系统信任是不同操作。macOS/Linux/Windows 的 Caddy 主模板和固定 FrankenPHP 主模板使用不同参数，真实测试应限制回环、使用私有 CA 或专属自签证书，保持系统信任库完整。 |
| 稳定身份和用户配置 | `<id>.conf` 按引擎分目录，日志 `vhost/logs/<id>.caddy.log` 与 `<id>.frankenphp.log` 独立。改名保留 ID。模块默认模板可被 `VhostTemplate/{caddy,caddySSL,frankenphp,frankenphpSSL}.vhost` 覆盖，`Host/Vhost.vue` 也支持编辑单站配置。普通增量在原文上替换管理区，须保留用户其他文本；切换 useSSL 或部分文件缺失时旧 `Host/index.ts` 会删后重建；遗留 name 清理可能命中另一站的 ID。删除、迁移、失败重试应仅影响已证明的本站文件，并保留用户可恢复内容。 |
| 失败与修复 | Caddy 启动修复、FrankenPHP `fixVHost` 的行为不同；后者遇到现存文件会跳过，补建时没有调用 `handleReverseProxy`。两引擎增量代理取第一个标记块的匹配文本，连续两次替换后仅向第一个锚点插入新块；下节用真实模板确认了两个协议更新不一致。外部证书清空时增量会渲染两个空路径，与新建的 `tls internal` 不同。原版生成后并未证明 HTTP、TLS、代理或 PHP 返回值。准入应覆盖两协议的增删、坏语法、占用端口、旧 owner、另一 ID 的配置与日志存活。 |

原版入口包括 `src/fork/module/{Caddy,FrankenPHP}/Host.ts`、两个 `index.ts`、`src/fork/module/Host/{Host,SSL,index,vhostName}.ts`、`src/render/components/Host/{Edit,ListTable,Vhost,Link,Logs}.vue`、`src/shared/siteRuntime.ts`、`src/main/core/{MCPTools,MCPContextResolver,MCPServer}.ts` 和 `static/tmpl` 下的主文件及 vhost 模板。原版 `test/` 未收录覆盖上述组合的双引擎 socket/HTTP/TLS 验收。

## 与主清单核对及实证

独立清单冻结提交 `5c818d6` 后对照[主清单](../modules/caddy-sites.md)。稳定 ID、端口回退、两类 PHP、代理、证书和独立 owner 范围一致。主清单另须覆盖以下实际差别。

- 重放固定 `Edit.vue` 的初始化、Vue 计算属性和用户触摸逻辑。旧 JSON 仅有三引擎 `18081/18443` 时，fork 补建会用正确端口，打开旧表单得到 FrankenPHP `80/443`，并直接将两组从属都冻结。高级表单统一读取已解析的 legacy 数据才会在普通保存后保留用户的实际监听。创建页会跟随已安装 PHP 首项，显式选择静态并首次保存会要求确认。MCP 新建默认未选 PHP，默认启用 SSL/autoSSL；`updateSite` 按名称取第一条，存在多个同名站时需要稳定 ID 才能无歧义地操作。
- 固定 Caddy、FrankenPHP 的 `make*Conf` 两协议均含代理。`update*Conf` 将 `/probe*` 改为 `/changed*` 后，两个原文件里的旧代理都被删，只有 HTTP 服务块得到 `/changed*`，HTTPS 失去代理。独立追加的用户文本保持。另用原版 `saveHostList` 写入缺少 FrankenPHP 端口的记录；`fixVHost` 按两个 Caddy 端口补出 FrankenPHP 配置，漏了该站已有的 proxy。正式修订应同时保全当前两协议的规则与用户编辑。
- 从普通用户的原版生成器读取站点配置，两个独立 Web 引擎和一个前台 FPM 同时工作。A 域同一对 Caddy 端口提供静态文件，B 域复用这些端口并经该版本的私有 Unix socket 返回 `fpm-fcgi`。独立 FrankenPHP 的两端口同根返回 `frankenphp`。两个 Web 引擎均在 HTTP/HTTPS 上把查询串传到独立回环上游。测试客户端以当次 `tls internal` 产生的私有根 CA 校验证书和 hostname；只有测试主配置补了回环 bind、禁系统 trust、禁自动重定向和私有文件存储。这个测试不操作系统 hosts、证书库、现有服务、默认浏览器或 NSH。

| Caddy | 私有 PHP-FPM | FrankenPHP | 实测 PID 和 HTTP / HTTPS |
|---|---|---|---|
| 2.8.4 | 8.3.32 | 1.12.2 | Caddy 42670（55424 / 55425），FrankenPHP 42705（55426 / 55427） |
| 2.11.2 | 8.4.23 | 1.10.1 | Caddy 43345（55472 / 55473），FrankenPHP 43354（55474 / 55475） |

复跑需要原版检出中已有的 TypeScript/Vue/tsx、三个明确指定的真实二进制和 macOS 受支持的私有监听。[独立夹具](../../../tests/parity/verify-original-franken-sites.mjs)

```sh
../FlyEnv/node_modules/.bin/tsx --tsconfig ../FlyEnv/tsconfig.json \
  tests/parity/verify-original-franken-sites.mjs ../FlyEnv /opt/homebrew/bin/caddy \
  "$HOME/Library/PhpWebStudy/app/frankenphp/1.12.2/frankenphp" \
  "$HOME/Library/PhpWebStudy/app/static-php-8.3.32/sbin/php-fpm"
```

普通回环 HTTP 的静态、FPM、嵌入 PHP 与按路径代理具备开发前置证据。新版 TLS、自动证书/外部证书、同状态窗口、旧配置和失败事务仍要在各自正式入口验收。主清单中的外部签名证书回放与本次内部 CA 相互补充。

## 夹具退出复验

历史第一轮完成请求后残留了 FrankenPHP 42705、Caddy 42670 和 PHP-FPM 42664，原夹具在等子进程退出时没有超时。三个进程及私有监听已回收。修正后两组 HTTP、私有 CA 校验的 HTTPS、代理和两类 PHP 响应重跑通过，夹具均退出 0。两套 FrankenPHP 的终止都触发了三秒超时，夹具只对自己启动的 PID 补发 SIGKILL，并等待退出。第一组 Caddy 4720、FrankenPHP 4725 的四个端口为 58322、58323、58325、58326。第二组 Caddy 4820、FrankenPHP 4822 的端口为 58434–58437。进程均已退出，所有八个端口均拒绝新连接。额外在最后一次 HTTP 断言后暂停一个夹具子进程，确认强制回收路径在可重复施加的卡死中也释放四个端口。此处记录的是原版对照夹具的退出方式。
