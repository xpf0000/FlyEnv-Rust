# FrankenPHP 前台服务验收

固定原版的 FrankenPHP 入口使用自己的 Caddyfile、启动输出和错误文件。新模块独立登记，沿用共用的 Caddy 校验和监管，服务、数据根、配置和日志分别归属实际引擎。

- 安装记录返回真实 FrankenPHP、内嵌 PHP 和 Caddy 版本。Caddyfile 文档按当前行检查，运行中保存可受管换代。入口确认每个监听由当代 PHP SAPI 回应，实际引擎 PID 必须和监管一致。
- 包含默认故障的候选不得破坏既有引擎。两个正式模块各自启动和停止，清理自己的监听。启动输出和错误在所选安装的日志中读取和清空。
- 已验证普通权限的 Unix 回环 HTTP。独立 Host、TLS、Worker、包来源、Windows PHP.ini、受托低端口和跨平台仍需完整验收。

[固定原版前审](../reviews/frankenphp-service-pre.md) · [两套引擎实测](../evidence/macos/frankenphp-service.md)
