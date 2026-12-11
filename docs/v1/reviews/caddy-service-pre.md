# Caddy 普通前台服务前审

固定原版 c39c72d。原生基线 a86b88b。本次调查覆盖本地已安装版本、一份可编辑并持久的 Caddyfile、由 app 拥有的前台进程、真实 HTTP 与 caddy.log。Host 生成站点、PHP 和反向代理模板、真实 TLS、系统信任、静态包、Helper 及跨平台继续独立验收。

| 原版入口或历史 | 首段验收 |
| --- | --- |
| `src/fork/module/Caddy/index.ts::allInstalledVersions` 与 `Caddy/Module.ts` | 原版按精确 `caddy version`、自定义目录、PATH 及包来源识别。共享版本缓存须保留。两真实版本在正常服务表可独立选择。 |
| `initConfig`、三个平台的 `static/tmpl/*/Caddyfile`、`Caddy/Config.vue` | 原版首次生成共用 Caddyfile 与默认副本；固定存储根、全局滚动日志、局部站点日志、跳过自动系统信任。原生首段同样保留用户保存及默认副本，通过当前引擎真正 adapt/validate。私有回环 HTTP 数据根与自动系统信任分开。 |
| `_startServer`、共享 ServiceStart，548e4c52、d728f6a3、4ce79270 | 原版 `run --config … --watch` 保持前台。Linux 由引擎原生适配解析端口，包含管理 API、HTTPS 重定向的隐式监听。服务启动前要查真实监听，不把 validate 成功当作就绪。停止或配置应用失败需归到实际 owner。已占端口不停止外部进程。 |
| `Caddy/Host.ts`、`#fixVHost`、`Host/vhostName.ts` 与两类 vhost 模板 | 原版生成站点 ID、证书、域别名、访问日志与 PHP FastCGI。历史域名文件迁移时要复用 Host 独占归属保护，合流到 Apache/Nginx/Caddy 对应不同端口。首段仅在应用私有目录提供可验证的 HTTP 流程。 |
| `Caddy/Index.vue`、`brewinfo/portinfo` 与静态版本 API | 原版页签为 Service、Versions、Configuration、Log。MacPorts 对描述与实机安装结果有明确判断，静态发布包的引擎、架构及卸载要分开实测。 |

运行 `python3 tests/parity/verify-original-caddy.py /opt/homebrew/bin/caddy "$HOME/Library/PhpWebStudy/env/caddy/caddy"`，本机 macOS arm64 两套真实引擎 2.8.4 与 2.11.2 退出 0。测试使用原版 foreground + watch 的命令形态和 native adapt，配置使用新的临时数据/静态目录、动态回环端口以及自行捕获的日志。两套 `validate` 在临时外部监听占用时均成功，但实际启动均报告 address already in use；释放测试监听后，前台实际 PID 均返回 HTTP 200、真实访问日志，SIGTERM 后退出。没有请求授权或接触系统证书信任。
