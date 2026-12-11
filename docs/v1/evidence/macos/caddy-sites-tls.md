# Caddy 与 FrankenPHP 站点 HTTPS

macOS arm64，2026-12-11。从正常应用的 Site 新增表单启用 HTTPS，分别写入 Caddy 53732 和 FrankenPHP 53733 的高端口。Nginx 的 TLS 端口、用户证书和私钥留空，两种引擎各自签发私有证书。测试客户端分别使用对应私有 CA 校验 DNS 名与证书链。实际 Caddy 返回静态文档并以 404 拒绝 PHP 源码，FrankenPHP 在自己的 HTTPS 端口执行并返回其 SAPI。测试使用隔离回环端口和显式解析。系统 hosts 和信任库未改写。

将 Caddy 的 HTTPS 端口改成被另一个测试监听占用的 53736 后，正常站点列表显示 bind 错误并禁用新链接。旧 TLS 请求仍成功，FrankenPHP 链接与实际 PHP 响应仍有效。刷新维持这一状态。正常退出回收两种引擎的四个监听。换第二个窗口重开同一目录时，保存的端口存在，两个链接都等服务启动，独立监听没有收到连接。两次初始自动化在超出视口的字段上点不到，加入普通滚动后九段操作全部通过。

AppContext 使用两组真实 Caddy 2.8.4 / 2.11.2 与 FrankenPHP 1.10.1 / 1.12.2。在同一 TLS 端口分别访问用户证书及私有 CA 两个域名，校验显式证书的别名，验证 TLS 逐站运行回执和错误协议拒绝。替换私钥为无效内容后在停旧进程前拒绝重启，两种引擎的旧 PID 与原证书响应保持。后审修正后再用缺失别名的有效证书及替换 CA 子树的链接实测。两种引擎均保持旧 PID，外部文件保留。改正后使用同一正常脚本复跑，两次窗口均通过。Nginx、Apache、Caddy 家族的三个真实组合回归全部通过。Wire 匹配 39 个类型和 69 个操作，Clippy、NSH TypeScript 和静态架构检查通过。

```sh
FLYENV_TEST_CADDY_BINS=CADDY_284:CADDY_2112 \
FLYENV_TEST_FRANKENPHP_BINS=FRANKENPHP_1101:FRANKENPHP_1122 \
FLYENV_TEST_OPENSSL=/opt/homebrew/bin/openssl \
cargo test --locked -p flyenv-application --test caddy_sites_tls -- --ignored

python3 tests/ui/verify-caddy-sites.py --https --caddy CADDY_284 \
  --frankenphp FRANKENPHP_1122 --screenshots-dir OUTPUT
```

系统证书信任授权、浏览器交接、低端口、旧自定义模板、Windows/Linux 和公网证书链仍待单独验证。

[HTTPS 表单](caddy-frankenphp-site-edit-tls.png) · [两种运行态链接](caddy-frankenphp-site-running-tls.png) · [端口冲突的部分成功](caddy-frankenphp-site-partial-tls.png)
