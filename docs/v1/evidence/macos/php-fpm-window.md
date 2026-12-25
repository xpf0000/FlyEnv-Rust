# 原生 PHP-FPM 窗口和定向重启

macOS arm64 的正式 App.tsx 显示实际安装的 8.3.32 和 8.4.23。选中 8.3.32 后在安装行同时启动两个版本。切到 PHP-FPM 侧栏入口看到相同的运行状态，两个入口共用一个服务提供者。[运行窗口](php-fpm-running.png)

通过 FPM master 的实际 PID 和监听 socket 发送 FastCGI 记录，请求分别返回两份 PHP_VERSION、fpm-fcgi、实际 php.ini 和查询参数。从 8.4.23 行详情打开其 php.ini，保存 memory_limit=125M。按实际代次重启 8.4.23 后，其新 PID 返回 125M。8.3.32 保留原 PID 和选择。独立停止 8.3.32 后，其 socket 消失，8.4.23 仍服务。应用确认退出后，两个初始 PID、重启后的 PID 和两个私有 socket 均回收。

- `python3 tests/ui/verify-php-fpm.py --fpm "$HOME/Library/PhpWebStudy/app/static-php-8.3.32/sbin/php-fpm" "$HOME/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm" --screenshots-dir OUTPUT`。八段正常窗口操作及外部协议断言通过。
- `PARITY module.php php.fpm-owner php.fpm-owner.reverse 1a077799` 绑定本窗口的双实例、定向重启、停止一条保留另一条和应用退出回收实测。
PARITY module.php php.fpm-owner php.fpm-owner.reverse 1a077799eaaf1f56303ad24b84dfeac41206a64c 按实际代次重启 8.4.23 后，其新 PID 返回 125M。8.3.32 保留原 PID 和选择。独立停止 8.3.32 后，其 socket 消失，8.4.23 仍服务。应用确认退出后，两个初始 PID、重启后的 PID 和两个私有 socket 均回收。
- Wire 31 个公共 DTO/枚举、35 个模块方法及负例、运行时架构、TypeScript 与调度测试通过。
- 原版 PHP 和 PHP-FPM 有不同侧栏入口；本阶段两入口使用同一服务表和文档。PHP 项目、Composer、版本库、扩展与 PHP-FPM 专属工作进程界面待接。已保存的 PHP-FPM 组成员用完整程序路径消除同前缀歧义，旧记录保留目录加已登记程序的解析。组适配有控制器回归，跨组实机待验。
- 真实 HTTP、HTTPS、日志内容及非法配置保留在 Rust 集成测试中单独验证。正常 Host 站点的保存、证书签发和系统域名配置仍有独立验收。[后端实测](php-fpm-services.md) · [原版前审](../../reviews/php-fpm-pre.md)

## 签名包内的两个 PHP-FPM 版本

2026-12-12 在 macOS arm64 签名包 `eae1a62` 从实际 PHP 页面同时启动两个已有的原版静态发行程序。应用 PID 53303 下，PHP-FPM 8.3.32 与 8.4.23 分别由 PID 53380、53393 持有不同私有 socket。两个实际 FastCGI 请求均返回对应版本、`fpm-fcgi`、各自的 `php.ini` 和请求参数。切换到 PHP-FPM 入口仍显示两个运行实例及同一选择。

从 PHP-FPM 入口停止 8.3.32，实测其 PID 和 socket 消失。8.4.23 继续用原 PID 响应。正常退出后回收 8.4.23。重开仍选择 8.3.32，两行均可启动。脚本退出 0。[签名包记录](release-preflight-eae1a62.md)

```sh
python3 tests/ui/verify-php-fpm.py --app "$app" --fpm "$php83_fpm" "$php84_fpm"
```
