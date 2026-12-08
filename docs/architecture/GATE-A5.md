# Gate A5 · 模块契约、应用运行时和原生适配

起点 `575bc3b`，终点为本报告所在提交 `Gate A5: compose typed software modules in the application runtime`。

[AppContext 和注册表](../../crates/application/src/) 按数据根持有模块工厂、已创建实例、终端和关闭协调器。注册限制重复 ID，按需实例化，每个工厂独立加锁。模块初始化失败可再次尝试，同时设置页仍能使用。关闭等待在途请求，通知所有已创建模块取消/停止工作并释放终端。关闭失败保留上下文以便重试。

[模块契约](../../crates/module-api/src/module.rs) 按需提供服务、版本、配置、日志和偏好。Nginx 移至 [modules/nginx](../../crates/modules/nginx/)，仅使用强类型业务方法；旧字符串路由在应用边界解析一次。旧的空参数 null、原有模块偏好 JSON、文件游标失效时重新读取等兼容行为有回归覆盖。无服务工具可以注册并拒绝不支持的操作。

[Native Shell extension](../../ext/flyenv-native/src/lib.rs) 承接 NSH worker、可停止的回调和语法高亮，原隐式订阅由组合根提供兼容入口。TSX 使用 [ModuleClient](../../src/bridge/ModuleClient.ts) 传递具有明确参数和返回值的命令。未来特权与插件边界另见[迁移约定](HELPER-AND-PLUGINS.md)。

实测 macOS arm64：fmt、workspace test、Clippy、NSH check、TS 类型检查、AppKit 订阅注销和重新订阅、完整 Nginx 下载/HTTP/编辑/重启工作流通过。迁移后的原 Nginx 后台七项、原生终端仿真器和只读 Homebrew 通过。并发八个调用方只创建一个工具实例；关闭失败可重试；已关闭上下文拒绝请求；陌生根目录保留原文件。ohmyrust strict 仍为 A0 的生成代码条件。[证据](evidence/A5/)

结论 **CONDITIONAL**。当前平台的应用/模块边界与真实链路通过；生成 runner 的严格审计条件保留。
