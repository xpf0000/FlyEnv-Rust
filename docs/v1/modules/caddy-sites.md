# Caddy 与 FrankenPHP 站点

固定原版的 Site 保存同一站点定义，再由各 Web 服务保有自己的生成文档和日志。首次交付应从现场正在测试的 Site 与 Caddy 普通权限路径开始，同时追踪 FrankenPHP 的独立端口与旧配置回退。启用本地高端口只核验隔离生成文件、真实监听和私有目录。

| 原版入口 | 验收 |
| --- | --- |
| Host Edit.vue、ListTable.vue、Host/index.ts，历史 26f18f30、909a48de | 当前名称、别名、实际 HTTP/TLS 端口和服务归属一致。同名不同端口生效，同名同协议端口拒绝，重开保持稳定 ID。环回名称无须触碰真实 hosts。跨服务部分失败要保留成功结果和可重试的错误。 |
| Caddy/Host.ts 与各平台 CaddyfileVhost 模板 | 实际响应静态页，保持路径、文档根和别名。选定 PHP-FPM 时使用该安装实际 socket，转发规则保留查询串、HTTP 语义和按路径匹配。提供证书和原 Caddy internal 实现须分别验收。只允许正常拥有的连接和文件。 |
| FrankenPHP/Host.ts、FrankenphpVhost | 独立端口优先，只有未记录该字段的旧站点沿用 Caddy 值。使用嵌入 PHP；同根的 Caddy PHP-FPM 与 FrankenPHP 各自回应。内嵌 SAPI、代理、HTTP/TLS 和旧端口重开分别验收。 |
| 两个 Host.ts 的 update/del 与 Caddy/index.ts | ID 命名的配置、访问日志改名后保持，原文件中的自定义指令需要迁移路径。失败切换保留旧服务，删除应用实际成功后仅清理该 ID 的日志。未受管旧文件由显式迁移处理。 |

原版真实回放命令如下。将普通站点限制在临时根与三个回环高端口，使用一次性签名证书。2.8.4 与 2.11.2 均实际验证两个同名站点、别名与 TLS 证书、代理传递查询串和独立日志。随后对实际原版文本执行更新与删除，核实自定义标记与兄弟文件。FrankenPHP 1.10.1 与 1.12.2 分别在独立 HTTP/TLS 端口执行实际 PHP，通过一次性证书、反向代理、稳定 ID 与旧 Caddy 端口回退验证。新版的两个普通窗口已验证同一站点的独立 HTTP 或 HTTPS 端口、逐站活跃链接、端口冲突和退出回收。新后端还用两组实际引擎核对用户证书的所有登记域名、私有 CA 与外部文件的隔离、异常配置保留旧实例。[HTTP 证据](../evidence/macos/caddy-sites-http.md) · [HTTPS 证据](../evidence/macos/caddy-sites-tls.md)

```sh
../FlyEnv/node_modules/.bin/tsx --tsconfig ../FlyEnv/tsconfig.json \
  tests/parity/verify-original-host-sites.mjs ../FlyEnv \
  /opt/homebrew/bin/nginx /opt/homebrew/bin/openssl \
  /opt/homebrew/bin/caddy "$HOME/Library/PhpWebStudy/env/caddy/caddy" \
  --frankenphp "$HOME/Library/PhpWebStudy/app/frankenphp/1.10.1/frankenphp" \
  "$HOME/Library/PhpWebStudy/app/frankenphp/1.12.2/frankenphp"
```

初段的低端口、自动 DNS 信任、真实 hosts 系统文件、选定进程外的站点内容与跨平台保持独立边界。不能用以上原版结果推断新版已经有相关 Site 路由。
