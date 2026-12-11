# Host 私有站点后审

对照[固定原版前审](host-sites-pre.md)、实际 Host 存储、Nginx 主配置迁移和 PHP-FPM socket provider。验证在 macOS arm64 的隔离数据根进行，使用已有 Nginx 1.27.5、PHP-FPM 8.3.32 / 8.4.23 及本次生成的测试证书。系统 hosts、证书信任、软件包和现有用户数据库均未改动。

| 验收项 | 独立复核 |
| --- | --- |
| 主配置迁移 | 初版将解码得到相同文本的 UTF-8 BOM 配置误作原厂字节。修订后只有原厂字节完全一致且此前未发布 include 才会迁移。BOM 夹具字节未变；用户主动移除 include 后重复应用仍保留所作选择。有效的空格、引号写法可以使用同一生成文件。在首次只读主配置上复现错误，恢复文件权限后可重试完成，未遗留阻断下一次迁移的半成品。 |
| 站点身份和文件 | 实测同一文档目录内同域名不同端口，ID 在编辑域名和别名后保持。移除一站后，另站仍按原端口服务，项目和证书保持原样。清单保存拒绝过期 revision。原先 host.json 和 flyenv-sites.conf 只要求解析路径落在模块根内；修订在读取和原子写入前核验确切文件身份与硬链接数。已有多种站点的清单修改只替换目标记录的已接入字段。 |
| 监听与 TLS | 初版允许新增站点的 HTTPS 端口与现有站点 HTTP 端口相同；真实应用曾返回成功，原 HTTP 随即由 200 变成 400。修订先拒绝跨协议冲突再发布，原 HTTP 保持 200。旧实现也曾将受管 Nginx 主配置已经监听的端口误报为外部占用。修订对争用端口核验监督器回执和真实监听 PID：新域名复用同一受管 master 的既有 127.0.0.1 端口返回 200，外部进程占用新端口时仍返回具体错误，已运行主进程 PID 不变，旧 TLS 站点仍可访问。停止态原本会对无效证书报告成功；修订在没有选择时标明 staged，选中并验证 Nginx 后返回真实证书解析错误。正常 HTTP、按对应域名和证书验证的 HTTPS 均可读回站点正文。 |
| PHP-FPM 和隔离失败 | 同时运行真实 8.3.32 / 8.4.23 两个 FPM，分别将两个 Host 绑定到实际二进制。请求依次返回 8.3.32:fpm-fcgi:one、8.4.23:fpm-fcgi:two。仅停止 8.3 后，该站动态页返回 502，8.4 返回原版本及查询参数，静态 HTTP 和 HTTPS 继续 200。运行 socket 由 PHP owner 解析，站点输入中没有调用方指定任意 socket 的入口。 |

生产 AppContext 用例可复跑：

```sh
FLYENV_TEST_NGINX=/opt/homebrew/bin/nginx \
FLYENV_TEST_FPM="$HOME/Library/PhpWebStudy/app/static-php-8.3.32/sbin/php-fpm" \
FLYENV_TEST_OPENSSL=/opt/homebrew/bin/openssl \
cargo test --locked -p flyenv-application --test host_sites -- --include-ignored
```

独立重跑实现方集成和四个补充探针，五项均通过，补充覆盖双 FPM、已分配的监听、只读迁移重试及同一错误的修复前后比较。另从正常 App.tsx 窗口运行 `python3 tests/ui/verify-host-sites.py --nginx /opt/homebrew/bin/nginx --openssl /opt/homebrew/bin/openssl --screenshots-dir /tmp/flyenv-host-ui-independent`，退出码为 0。逐项核对新增两个共用目录的站点、重命名/别名、HTTP/可信 TLS 响应、取消和确认删除、保留另一站、关闭回收。两张 2400×1600 原生截图展示不同 ID 共用 docroot，以及 TLS 编辑器中的名称、别名、端口、证书和私钥路径。原版复杂管理表、其他 Web 服务、系统域名写入与信任、依赖 DNS 的浏览器访问，以及 Linux/Windows 均需单独验证。

裁定为 macOS 的普通静态/PHP 私有站点首段通过，包含上述清单、真实服务和窗口操作。原版同状态窗口的逐项视觉对照仍需单独补证。
