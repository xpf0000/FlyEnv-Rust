# macOS arm64 的两个受管 PHP-FPM 服务

应用测试调用正式 AppContext 注册表，在临时数据目录中打开两个真实安装。用 application.installed 扫描，选择 8.4.23 时同时按 bin 启动 8.3.32 与 8.4.23。每次启动先做 FPM 原生语法检查，然后用本次监督收据、FPM PID 和私有 Unix socket 的 FastCGI ping 确认就绪。用真实 Nginx 和临时证书的客户端发送 HTTP 与 HTTPS，分别返回正确版本、SAPI fpm-fcgi、所配置的专用 ini、precision=13 与实际查询参数。

| 操作 | 实测结果 |
| --- | --- |
| 多行配置、日志 | 点名行可以读取、保存自己的 ini 与 FPM 配置，另一行的全局选择不变。相同内容被外部编辑器换成新文件时，旧 revision 拒绝。冒用的日志目标遭拒。真实 FPM 日志包含就绪信息。 |
| 配置校验 | 受控 socket 地址和日志目录由模块绑定。试图写入其他 socket 地址或非法的 pm.max_children 都返回错误，原文件保持。公共 check 路由调用真实 FPM -t。 |
| 定向重启 | 保持选中 8.4 时按实际 generation 调用 8.3 的 restartSaved。8.3 返回新 PID，8.4 延续原 PID。stopVersion 停止 8.3，原 socket 消失；8.4 继续为 HTTP 与 HTTPS 提供服务。 |
| 独立退出及冲突 | 在已停止安装的私有 socket 位置放入占位文件，重启会拒绝并保持该文件。application.shutdown 关闭另一个受管进程与 socket。首轮尝试用项目进程组 supervisor 停止 FPM，macOS 返回 EPERM；定稿沿用数据库服务的直接前台监督管道，以 TERM 交由 FPM master 回收 workers。 |
| 安装负例 | 临时工具仅用于扫描边界测试。两条同版安装能获取不同文件与 socket 身份，CLI banner 被排除、无明确选择的旧式配置读取拒绝。删除 A 的已验证程序后，旧 revision 不能写入原文档。 |

运行方式如下。两个集成测试全部通过，程序目录、系统服务、hosts 和系统证书信任库均保持原状。

```sh
FLYENV_TEST_FPMS="$HOME/Library/PhpWebStudy/app/static-php-8.3.32/sbin/php-fpm:$HOME/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm" \
FLYENV_TEST_NGINX=/opt/homebrew/bin/nginx FLYENV_TEST_OPENSSL=/opt/homebrew/bin/openssl \
cargo test --locked -p flyenv-application --test php_fpm -- --include-ignored
cargo clippy --locked -p flyenv-php -p flyenv-application --all-targets -- -D warnings
```

应用为每个完整 FPM 可执行路径持有独立配置、错误日志、进程和应用会话内的短 socket 路径，避免原版两个同 minor 安装共用端点。FPM 文档当前支持原模板和受控 pool 设置，任意外部 listener/include 暂未接入。正常业务站点的 Host 绑定、Apache/Caddy、证书签发/信任、Composer、扩展管理、软件包安装及 Windows php-cgi 均需各自验收。此次 HTTP 与 TLS 属于独立 Nginx 的真实运行验证。Linux 原生运行、正常窗口和跨层 Wire 门禁由集成后继续核对。[原版前审](../../reviews/php-fpm-pre.md)

PARITY module.php php.fpm-owner php.fpm-owner.forward 1a077799eaaf1f56303ad24b84dfeac41206a64c 每次启动先做 FPM 原生语法检查，然后用本次监督收据、FPM PID 和私有 Unix socket 的 FastCGI ping 确认就绪。
PARITY module.php php.fpm-owner php.fpm-owner.reverse 1a077799eaaf1f56303ad24b84dfeac41206a64c 8.3 返回新 PID，8.4 延续原 PID；stopVersion 停止 8.3，原 socket 消失；8.4 继续为 HTTP 与 HTTPS 提供服务。
