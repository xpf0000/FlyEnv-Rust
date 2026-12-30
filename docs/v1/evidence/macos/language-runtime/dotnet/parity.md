# .NET 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## DNT1

[独立前审](../../../../reviews/language-runtime/dotnet-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/DotNet/Index.vue)

PARITY module.dotnet DNT1 DNT1-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d .NET 在项目页首开，实窗菜单保留公共 VSCode 以及靠近排序的专属 VSCode，两项都按原版位置检查。

PARITY module.dotnet DNT1 DNT1-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 服务行不显示项目启动按钮，版本页同时排除 SDKMAN、Rustup 和不存在的发布链接。

## DNT2

[独立前审](../../../../reviews/language-runtime/dotnet-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/DotNet/version.ts)

PARITY module.dotnet DNT2 DNT2-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d runtime_only_regression_and_sdk_selection 与旧版 dotnet-runtime-version-detection 均通过。SDK 优先，失败回退英文 Host 下的 Version。

PARITY module.dotnet DNT2 DNT2-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 可执行文件退出 3 时正式窗口只显示目录提示 12.0.101-preview，不能据此选择、绑定或维护 PATH。真实 9 和 10 仍可用。

## DNT3

[独立前审](../../../../reviews/language-runtime/dotnet-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/DotNet/aside.vue)

PARITY module.dotnet DNT3 DNT3-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 项目实际回复 SDK 10.0.405、9.0.321 与各自工作目录，侧栏停启和单行重启分别核到进程回收。

PARITY module.dotnet DNT3 DNT3-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 一项换代时另一项 PID 保持。项目启动没有强制写 DOTNET_ROOT，坏目录标签没有取得执行授权。

## DNT4

[独立前审](../../../../reviews/language-runtime/dotnet-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/DotNet/index.ts)

PARITY module.dotnet DNT4 DNT4-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 频道按数值顺序投影，两个频道指向同一个 SDK 时实窗保留两行。10.0.405 完整 SDK 从归档缓存安装再离线移除。

PARITY module.dotnet DNT4 DNT4-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 保留 1.0、1.1 共用 1.1.14 的反例，不能把频道当成唯一 SDK。异常 URL、链接或无收据目录不授予删除权限。

## DNT5

[独立前审](../../../../reviews/language-runtime/dotnet-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/DotNet/index.ts)

PARITY module.dotnet DNT5 DNT5-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d .NET 版本页实测 Static、Homebrew、MacPorts，私有管理器记录的 Brew 查询目标是 dotnet，Port 返回空。

PARITY module.dotnet DNT5 DNT5-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d runtime_port_rows_do_not_issue_unrelated_installed_queries 直接确认空来源不查询无关包，不用运行时目录伪造端口行。

## dotnet.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/DotNet/Index.vue)

PARITY module.dotnet dotnet.project-file-bindings dotnet.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d .NET 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.dotnet dotnet.project-file-bindings dotnet.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d .NET 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。

## language.static-cached-archive-progress

[独立前审](../../../../reviews/language-runtime/cache-state-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Base/index.ts)

PARITY module.dotnet language.static-cached-archive-progress language.static-cached-archive-progress.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缓存包进入处理器时快照已为 Installing 且 100%，字节数 0，未发布。Bun、Deno、Gradle 和 .NET 真实归档离线再装的网络字节均为 0。

PARITY module.dotnet language.static-cached-archive-progress language.static-cached-archive-progress.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无本体缓存的初态不预报百分比。零字节与下载完成分别检查，解包未验证不发布。非参与的 provider 不改变阶段，Node 默认来源没有新增本地 100%。

## language.static-archive-terminal-reentry

[独立前审](../../../../reviews/language-runtime/cache-state-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/VersionManager/static/setup.ts)

PARITY module.dotnet language.static-archive-terminal-reentry language.static-archive-terminal-reentry.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 控制器核对成功和失败都先发起目录读取再启动安装扫描。活动期间切页、恢复后仍可接收同一个任务，清理后另一次点击才再次下载。

PARITY module.dotnet language.static-archive-terminal-reentry language.static-archive-terminal-reentry.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 旧事件和取消均不触发额外扫描。坏包不能虚报已装。发布后迟到取消不撤销文件，发布前取消清理暂存并保留原来的有效本地包。
