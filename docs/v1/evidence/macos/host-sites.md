# Site、Nginx 与 PHP-FPM 的 macOS 实测

正常 Site 侧栏创建两个共享目录的站点，以原生表单输入主名、别名、端口和临时证书。启用后通过真正 Nginx 返回 HTTP。指定临时 CA 的 curl 客户端校验证书及域名后，HTTPS 返回相同内容。编辑主名保留第一站点原 ID。取消移除后该站点仍可访问。确认移除只关闭所删除站点的两个端口，第二站点、项目目录与手选证书继续存在。退出关闭最后的实际监听。本机正常窗口使用 HTTP 61193/61194 与 TLS 61195。[站点列表](host-sites.png) · [编辑抽屉](host-edit.png)

AppContext 真实路由单独运行已安装 PHP-FPM 8.4.23。站点通过 PHP provider 的具体二进制和私有 socket 返回真 fpm-fcgi、版本及传入参数。无 PHP 绑定的静态路径拒绝 PHP 源。受管 Nginx 已有的精确回环监听可复用，独立外部监听拒绝应用且原 Nginx PID 与 TLS 请求持续不变。复用以真实 Nginx 私有启动回执及指定 PID 的 LISTEN 记录为依据。Nginx 实际重启后也继续使用原服务层和日志。

主配置仅首次、字节等于旧出厂模板时自动添加受管 include。测试覆盖 BOM、自定义或后来移除 include、同目录文件别名、无效证书、明文与 TLS 混用同端口。运行中的 Nginx 在停止旧进程前先用自己的二进制检查配置。未启动且已有明确选择时也运行真实配置检查；没有可信选择时向用户显示暂存状态。详细验证条件来自[原版前审](../../reviews/host-sites-pre.md)。

- `python3 tests/ui/verify-host-sites.py --nginx /opt/homebrew/bin/nginx --openssl /opt/homebrew/bin/openssl --screenshots-dir OUTPUT`。初次窗口的动态输入控件替换导致两个端口未完整保留，改成稳定的公共 Field 后在脚本逐项读回真实控件值，再完成八段工作流。
- `FLYENV_TEST_NGINX=/opt/homebrew/bin/nginx FLYENV_TEST_OPENSSL=/opt/homebrew/bin/openssl FLYENV_TEST_FPM="$HOME/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm" cargo test --locked -p flyenv-application --test host_sites -- --ignored`。真实 HTTP、TLS、FastCGI、冲突与回收通过。
- 本阶段由回环地址和显式域名解析进行验证。系统 hosts、系统证书信任、自动签发证书、反向代理、停放子项目、Apache/Caddy 和完整用户数据迁移继续单列。
