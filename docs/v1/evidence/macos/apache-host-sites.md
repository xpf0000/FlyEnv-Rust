# 站点登记、Apache 与 Nginx

2026-12-11，macOS arm64。正常窗口从主侧栏打开站点、Nginx 与 Apache。两套网站使用同一个临时文档根，系统 hosts、系统信任库和全局服务配置保持原样。原版对照固定于 c39c72d。[业务与历史前审](../../reviews/apache-host-sites-pre.md) · [站点编辑](apache-host-edit.png) · [同根站点列表](apache-host-sites.png)

| 验收 | 实测结果 |
| --- | --- |
| 原生 App.tsx 正常窗口 | 正常新建 first.test、绑定用户选定的临时证书和密钥，分别启动 Nginx 1.27.5 与 Apache 2.4.66，核对外部 HTTP 与 TLS 正文。第二轮 Nginx 端口 54474、54475、54476，Apache 端口 54478、54479。编辑时重新读取之前登记的 Apache 端口；改名、增加别名、取消及确认删除第一项后，另一项继续访问，原始文件完整，退出后两引擎的监听消失。 |
| 正式 AppContext 路由 | 两个不同名称和 PHP-FPM 安装共用同一目录及每引擎的监听。用域名、SNI 和测试 CA 验证 HTTPS，真实响应包含 PHP 8.4.23、8.3.32 的 fpm-fcgi 与请求参数。最终六个监听为 54839–54844。两个域名使用独立身份，在同一 TLS 端口用另一站点的 CA 校验会失败。单独停止第一个 PHP-FPM 后，Nginx 对其 PHP 请求返回 502、Apache 返回 503，静态文件和另一版本的 PHP 正常；重新启动后原 PHP URL 恢复。第三方占用 Apache 的新监听、密钥不匹配均返回来源明确的反馈，Apache 原 PID 和 HTTPS 仍可用；相邻站点继续响应。 |
| 证书替换 | 相同证书和密钥路径下替换为新的私有测试身份后，点击应用的正式路由会令运行服务重新读取凭据。curl 用新证书验证成功，两引擎用旧证书验证均返回 60。Apache 启动时使用运行私有目录的密钥副本，现场 mode 为 0600。 |
| 登记与外部数据 | 删除、重命名以 site.id 和修订为准。已存在的 Apache 端口在旧调用方省略字段时得以保留。第一次全套回归发现省略字段的新登记会继承旧默认 80/443，修订后新站保持未分配；历史确有低端口的行保持原数值，编辑时能改为高端口。静态配置下请求 PHP 文件得到 HTTP 403。 |
| 回归与协议 | 新旧 Host 真实路由、双版本 Apache 普通服务与切换、Apache/Host 模块测试、Clippy、TypeScript、wire 和架构检查均退出 0。独立 AppKit 复核及其它平台分开记录。 |

使用既有二进制设置测试环境。FLYENV_TEST_NGINX、FLYENV_TEST_HTTPD、FLYENV_TEST_OPENSSL 分别为 /opt/homebrew/bin 内的 nginx、httpd、openssl。FLYENV_TEST_FPM 和 FLYENV_TEST_FPM_2 指向上述两个发行版的 sbin/php-fpm。测试证书由 OpenSSL 4.1.0 生成，生产预检从 /usr/bin/openssl（LibreSSL 3.3.6）读取公钥以核对配对。所有请求都通过私有回环及 curl --resolve 完成。

```sh
python3 tests/ui/verify-host-sites.py --nginx "$FLYENV_TEST_NGINX" --httpd "$FLYENV_TEST_HTTPD" --openssl "$FLYENV_TEST_OPENSSL" --screenshots-dir docs/v1/evidence/macos
cargo test --locked -p flyenv-application --test host_sites -- --ignored --nocapture --test-threads=1
FLYENV_TEST_APACHE_BINS=/opt/homebrew/bin/httpd:/usr/sbin/httpd cargo test --locked -p flyenv-application --test apache_service -- --ignored --nocapture --test-threads=1
cargo test --locked -p flyenv-hosts -p flyenv-apache
cargo clippy --locked -p flyenv-apache -p flyenv-hosts --all-targets -- -D warnings
tsc --noEmit --skipLibCheck -p tsconfig.json
python3 scripts/check-wire.py --self-test
python3 scripts/check-architecture.py --self-test
python3 scripts/check-architecture.py --runtime
```

原生首段只运行普通用户高端口和系统允许的 Apache 模块。低端口授权、系统 DNS、全局证书信任、Windows 及 Linux 各种打包布局仍单列。Nginx 沿用此前的应用策略，在有运行实例时按自己的当前代次复查并重启；Apache 的配置签名包含实际证书链，未改变时保留运行实例。Apache 的目录规则关闭 .htaccess 和站点提供的任意指令。

## 移除时回收 Apache 站点日志

在真实 Apache 2.4.66 和 Nginx 1.27.5 的正常窗口，删除 first.test 改名后的登记，按稳定 ID 命名的 access_log 与 error_log 均已删除，共用同一文档根的 second.test 两份日志都仍在。此轮 Apache HTTP/TLS 为 49775/49776，Nginx HTTP 为 49771/49772、TLS 为 49773。

Host 在验证 revision 和 ID 后把待回收 ID 写到私有登记根，再提交站点移除。Apache 成功应用后，清理与它的实例操作共用同一把锁；如当前运行配置仍包含该 ID，保留日志供重试。文件删除相对于已打开的受管目录，仅接受该 ID 的两份普通、单链接日志。完整回收后才确认该 ID。新旧客户端继续使用同一组 sites/removeSite/applySites 路由。

正式 AppContext 的双 FPM/双 TLS 回归验证旧 revision 不触及文件；在邻站密钥不匹配时移除本站，旧 Apache PID 和 TLS 继续服务，两份目标日志保留。修好凭据再 Apply，目标日志消失，邻站不受影响。删除最后一个站时将其日志位置替换为目录，登记独立成功、两份文件均未误删。重开应用的空站点列表仍有待处理提示，恢复普通文件再 Apply 会完成回收。证书、私钥、文档根和日志目录内的另一个文件内容都保留。

另一个回归模拟在待办已写入、登记尚未替换时中断。重开后保留该数字 ID 的原登记并撤销无效待办。此次仅按新版登记中的稳定 ID 处理两个受管文件；原版兼容的旧域名同名文件和无登记可追溯的早期孤立日志未做批量清扫。[独立红灯与原版对照](../../reviews/apache-host-sites-post.md)
