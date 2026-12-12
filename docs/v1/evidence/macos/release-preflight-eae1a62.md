# macOS arm64 集成包预检 eae1a62

2026-12-12 从干净 Git 归档 `eae1a6273ed530942ee39d649012b35c1d2027d0` 构建。环境为 macOS 15.0.1 arm64、NSH 0.8.1（98b97b1）和 Rust 1.100.1。锁文件与 `1044e6e` 预检逐字一致，构建器记录三个已知的 `@font-face` 跳过警告。[前一轮锁文件与构建记录](release-preflight-1044e6e.md)

| 项目 | 实测 |
| --- | --- |
| ZIP | `dist/v1-preflight-macos-eae1a62/FlyEnv-Native-PoC-macOS-arm64.zip`，21,739,585 字节，SHA-256 `92cbd22a3a490e602512f28e64db6383e2c4a21ceab83d7aeb36b01dcaf55d0b`，CRC 校验通过。 |
| 应用 | `com.flyenv.native.poc`，`0.1.0` build 1，arm64 可执行文件 SHA-256 `bf59b45024f772e4da56d9e566c3b78914a0459986dc058e78dc941c67e38e98`，44,328,176 字节。解包后本地 ad hoc 签名通过 `codesign --verify --deep --strict`。 |
| 发行声明 | 归档顶层 `Licenses/` 含 621 个文件。构建包装脚本首次按子目录匹配而将数量错计为零。对同一次生成、同一文件的归档复核根路径、全部 CRC 和解包签名后执行实际工作流。 |

```sh
nsh package --target macos --arch arm64 -o "$package_dir"
python3 scripts/archive-macos.py --dist "$package_dir"
unzip -tq "$package_dir/FlyEnv-Native-PoC-macOS-arm64.zip"
codesign --verify --deep --strict "$app"
python3 tests/ui/verify-packaged-nginx.py --app "$app" --nginx /opt/homebrew/bin/nginx \
  --check-folder-cancel --check-scan-folders --check-config-panels --check-config-export \
  --check-config-import --check-app-log-reveal --check-window-drag --check-tab-keyboard \
  --check-package-sources
python3 tests/ui/verify-packaged-postgresql.py --app "$app" --pg-ctl \
  /opt/homebrew/opt/postgresql@17/bin/pg_ctl /opt/homebrew/opt/postgresql@18/bin/pg_ctl
python3 tests/ui/verify-php-fpm.py --app "$app" --fpm "$php83_fpm" "$php84_fpm"
python3 tests/ui/verify-packaged-mongodb.py --app "$app" \
  --mongod /opt/homebrew/opt/mongodb-community@7.0/bin/mongod /opt/homebrew/opt/mongodb-community@8.2/bin/mongod \
  --mongosh /opt/homebrew/bin/mongosh --node /opt/local/bin/node
python3 tests/ui/verify-packaged-legacy-site.py --app "$app" --nginx /opt/homebrew/bin/nginx \
  --caddy /opt/homebrew/bin/caddy --fpm "$php83_fpm" --switch-fpm "$php84_fpm"
python3 tests/ui/verify-packaged-site-tls.py --app "$app" \
  --nginx /opt/homebrew/bin/nginx --caddy /opt/homebrew/bin/caddy
python3 tests/ui/verify-packaged-redis.py --app "$app" --redis-server "$redis7" \
  /opt/homebrew/bin/redis-server --redis-cli /opt/homebrew/bin/redis-cli
```

- **配置另存**。真实 AppKit Save 面板选中私有目录并确认。磁盘生成 `nginx-custom.conf`，输出与草稿逐字节相等。受管文件和已修改状态保留到显式 Save，之后独立读取确认新内容。旧包真实面板曾产生 `nginx-custom.conf.conf`。同一包追加复跑原生覆盖提示的 Cancel 和 Replace，分别复核既有字节保留和替换。完整流程退出 0，应用 PID 41391、Nginx PID 41415、回环端口 52044。[系统面板证据](config-system-panel.md)
- **配置导入**。用真实 Open 面板选择私有配置。显式保存前受管文件逐字一致，保存后逐字等于导入文件，导入源保持。包内定向运行退出 0，应用 PID 41920、Nginx PID 41945、回环端口 52279。同一命令将全部文件面板用例与 Nginx 工作流合跑再次退出 0，回环端口为 52295。[系统面板证据](config-system-panel.md)
- **新建导出目录和应用日志**。原生 Save 面板提供 New Folder，创建后向该目录写出的文件与草稿逐字一致。应用日志抽屉的定位操作另行验证 Finder 选中含实际 Nginx PID 的 `app.log`，并核对日志字节保持。[系统面板证据](config-system-panel.md) · [应用日志证据](app-log.md)
- **Nginx**。实际 HTTP 200、访问日志、配置与选择重开和正常退出全通过。应用 PID 40228、Nginx PID 40285、回环端口 51591。实际系统选择器取消两次、增加与替换扫描目录并重开通过。配置 Open/Save 取消、两次 Finder 实际选中 `nginx.conf` 和 `access.log` 通过。测试读取本机已有的 Homebrew Nginx。
- **PostgreSQL**。现有的两版 Homebrew `pg_ctl` 用于各自的隔离数据目录。17.10 与 18.4 实际建库写入、重开读取、直接切换和退出后回收通过。该项与 Nginx 同一归档，验证进程退出 0。
- **PHP-FPM**。已有原版静态发行 8.3.32 与 8.4.23 在同一签名包的 PHP 和 PHP-FPM 页面同时通过私有 FastCGI。单行停止保留另一实例，应用退出回收、重开恢复选择通过，退出 0。[PHP-FPM 包内实测](php-fpm-window.md#签名包内的两个-php-fpm-版本)
- **MongoDB**。现有 Homebrew 7.0.34 和 8.2.9 均通过原生 YAML 导入、显式保存、真实 shell 读写、换版和退出回收。两个数据根和两条回环监听独立，重开后通过同名集合读回各自的值。运行中提交错误的数据目录被拒绝；保存合法的新端口后，应用重启该实例并保留数据。完整流程退出 0。[MongoDB 包内实测](mongodb-owner.md#签名包中的原生配置导入与双版本数据)
- **Site**。旧格式 PHP 站点经两个引擎返回真实动态响应。从原生编辑器更换为 PHP-FPM 8.4.23 后，Nginx 和 Caddy 都改用明确选择的实例。确认移除仅关闭所删站点的监听。同根静态站继续提供普通文档，PHP 请求返回 404。正常退出回收服务和所有私有监听，两种运行均退出 0。[Site 包内实测](host-sites.md#签名包读取旧站点并由两个引擎执行-php)
- **站点证书**。同一包签发私有根和叶证书，在 Nginx 和 Caddy 的真实 HTTPS 上核对链、域名和实际握手证书。原生编辑器添加别名后两个引擎均使用新叶证书。macOS 只读信任查询、重开和退出回收通过，退出 0。[HTTPS 包内实测](site-auto-ssl.md#签名包的-nginx-与-caddy-https)
- **Redis**。使用已有 MacPorts 7.2.1 包中的单个隔离可执行文件及已安装的 Homebrew 8.6.0。回环端口 54158、54159 各自通过 PING、进程及目录身份、RDB 写入和实际日志断言。重开按上一选择启动，核对另一行在实例运行时禁用。停止后切换并读回另一份 RDB。正常退出回收受测进程和监听，验证脚本退出 0。[Redis 包内证据](redis-product.md)

当前文档中的六项 Nginx 桌面附加检查已合跑，在应用 PID 43746、Nginx PID 43771、回环端口 52945 上全部通过，退出 0。

追加复跑 `--check-scan-folders` 时，在实际安装行打开新扫描目录，独立观察器确认 Finder 显示该目标并只关闭新窗口。Nginx HTTP 与应用重开同时通过，退出 0。[安装表证据](service-table.md)

追加复跑 `--check-config-panels --check-app-log-reveal` 在回环端口 54252 上退出 0。Finder 实际选中并分别确认 `app.log`、`nginx.conf`、`access.log` 和 `error.log`，应用仅关闭新开的验证窗口。两份服务日志、配置和应用日志各自与操作前逐字一致。[日志工作流](../../modules/log-reader.md)

再次合跑七项附加检查，回环端口 54572，应用 PID 46608、Nginx PID 46633，退出 0。新增系统鼠标拖动后，AppKit 窗口原点实际移动 40.0 × 28.0 点。[壳层实测](shell.md)

前八项附加检查已合跑，应用 PID 47133、Nginx PID 47157、回环端口 54767，退出 0。增加的系统左右方向键断言覆盖两个日志标签的选择与焦点。[壳层实测](shell.md)

`--check-package-sources` 在同一签名包通过 Homebrew 和 MacPorts 的真实目录、刷新及原生操作确认。取消后两套管理器的安装记录一致。应用 PID 50347、Nginx PID 50372、回环端口 56303，退出 0。[系统包管理器实测](package-catalog-ui.md#签名包的系统包管理器确认)

当前命令中的九项 Nginx 附加检查已合跑，应用 PID 50625、Nginx PID 50650、实际 HTTP 回环端口 56341，退出 0。

Redis 包内脚本分别以 `--check-tray classic` 和 `--check-tray modern` 通过真实系统状态栏测试，两轮均退出 0。确认隐藏主窗时 Redis 持续运行，托盘可以停止、重启 Redis 并恢复主窗。[托盘实测](tray.md)

共享 LaunchServices 测试启动入口后，Nginx 九项附加检查与 Modern 托盘具名组再次合跑，均退出 0。Nginx 进程为 58337，HTTP 回环端口 59133，Redis 使用 59212、59213。前一次复跑在 MacPorts 目录阶段丢失测试进程的辅助功能句柄，当次记录未能确定原因。

MongoDB 复用原生配置选择器后，Nginx 的 `--check-config-import` 再次通过，应用 PID 60056、Nginx PID 60084、HTTP 端口 60652。确认原生选择和显式保存后逐字节落盘，退出 0。

构建和复验的临时目录已回收。ZIP 保留供 macOS 本地集成预检。[V1 候选验收](../../RELEASE-CHECKLIST.md)
