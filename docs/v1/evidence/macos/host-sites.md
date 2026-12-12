# Site、Nginx 与 PHP-FPM 的 macOS 实测

正常 Site 侧栏创建两个共享目录的站点，以原生表单输入主名、别名、端口和临时证书。启用后通过真正 Nginx 返回 HTTP。指定临时 CA 的 curl 客户端校验证书及域名后，HTTPS 返回相同内容。编辑主名保留第一站点原 ID。取消移除后该站点仍可访问。确认移除只关闭所删除站点的两个端口，第二站点、项目目录与手选证书继续存在。退出关闭最后的实际监听。本机正常窗口使用 HTTP 61193/61194 与 TLS 61195。[站点列表](host-sites.png) · [编辑抽屉](host-edit.png)

AppContext 真实路由单独运行已安装 PHP-FPM 8.4.23。站点通过 PHP provider 的具体二进制和私有 socket 返回真 fpm-fcgi、版本及传入参数。无 PHP 绑定的静态路径拒绝 PHP 源。受管 Nginx 已有的精确回环监听可复用，独立外部监听拒绝应用且原 Nginx PID 与 TLS 请求持续不变。复用以真实 Nginx 私有启动回执及指定 PID 的 LISTEN 记录为依据。Nginx 实际重启后也继续使用原服务层和日志。

主配置仅首次、字节等于旧出厂模板时自动添加受管 include。测试覆盖 BOM、自定义或后来移除 include、同目录文件别名、无效证书、明文与 TLS 混用同端口。运行中的 Nginx 在停止旧进程前先用自己的二进制检查配置。未启动且已有明确选择时也运行真实配置检查；没有可信选择时向用户显示暂存状态。详细验证条件来自[原版前审](../../reviews/host-sites-pre.md)。

- `python3 tests/ui/verify-host-sites.py --nginx /opt/homebrew/bin/nginx --openssl /opt/homebrew/bin/openssl --screenshots-dir OUTPUT`。初次窗口的动态输入控件替换导致两个端口未完整保留，改成稳定的公共 Field 后在脚本逐项读回真实控件值，再完成八段工作流。
- `FLYENV_TEST_NGINX=/opt/homebrew/bin/nginx FLYENV_TEST_OPENSSL=/opt/homebrew/bin/openssl FLYENV_TEST_FPM="$HOME/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm" cargo test --locked -p flyenv-application --test host_sites -- --ignored`。真实 HTTP、TLS、FastCGI、冲突与回收通过。
- 本阶段由回环地址和显式域名解析进行验证。系统 hosts、系统证书信任、自动签发证书、反向代理、停放子项目、Apache/Caddy 和完整用户数据迁移继续单列。

## 签名包读取旧站点并由两个引擎执行 PHP

2026-12-12 在 macOS arm64 签名包 `eae1a62` 中初始化空站点目录，再使用原版字段创建两条私有测试记录。一条旧记录含稳定 ID 231、`phpVersion: 83`、`phpVersionFull: 8.3.32` 和原有备注。打开原生 Site 编辑器确认显示已验证的 PHP-FPM 路径，取消后登记文件逐字一致。

原生服务入口启动 PHP-FPM 8.3.32、Nginx 1.27.5 和 Caddy 2.8.4。回环端口 57434 和 57435 的 HTTP 请求分别经两个引擎返回 `8.3.32:fpm-fcgi:legacy`，共用受管 PHP-FPM PID 53998。另一条同目录的静态记录在 57436、57437 返回独立正文。取消删除时四条响应均保持。确认删除后，旧站两条监听关闭，另一条记录保持原字段，两个静态站端口继续响应。正常退出后六个私有 HTTP 端口和 FPM PID 均回收，脚本退出 0。[签名包证据](release-preflight-eae1a62.md)

```sh
python3 tests/ui/verify-packaged-legacy-site.py --app "$app" --nginx "$nginx" \
  --caddy "$caddy" --fpm "$php83_fpm"
```

追加 `--switch-fpm "$php84_fpm"` 时，从真实 Site 编辑器打开 PHP-FPM 选择器并点击 8.4.23 对应的完整路径。Nginx 和 Caddy 对原地址的请求随后均返回 PHP-FPM 8.4.23。原版 ID、备注、两引擎端口及缺省的 FrankenPHP 端口字段保持原值。登记文件只保留明确选中的执行文件作为 PHP 绑定，两个 FPM 实例保持各自的原 PID，分别为 55320 和 55335。

最终复跑的 Nginx 和 Caddy 动态站端口为 58067、58068，同目录静态站端口为 58069、58070。静态站的 PHP 请求在两引擎均返回 404。重跑基础场景使用端口 58225 至 58228。两种运行均退出 0，关闭后相应 PID 及端口已回收。
