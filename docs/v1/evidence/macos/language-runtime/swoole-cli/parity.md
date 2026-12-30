# Swoole CLI 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## SWC1

[独立前审](../../../../reviews/language-runtime/swoole-cli-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/SwooleCli/Index.vue)

PARITY module.swoole-cli SWC1 SWC1-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d Swoole CLI Project、服务、版本按原顺序进入。图标实际宽 26，服务页只有运行时行操作。

PARITY module.swoole-cli SWC1 SWC1-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 没有 FPM 开关。MCP 未取得独立服务 provider，项目启动和版本文件查询各走独立入口。

## SWC2

[独立前审](../../../../reviews/language-runtime/swoole-cli-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/SwooleCli/index.ts)

PARITY module.swoole-cli SWC2 SWC2-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 5.1.8 真实探测以及相邻 php.ini 改写失效复测通过。没有 ini 时按原调用次序重试两轮 --ri swoole 和 -v，最后才查 --version。

PARITY module.swoole-cli SWC2 SWC2-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 损坏的项目列表不阻止版本页。失败探测重试，不向外部安装写入运行文件。已完成的受管修复可留存，取消的临时副本不会发布。

## SWC3

[独立前审](../../../../reviews/language-runtime/swoole-cli-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/SwooleCli/index.ts)

PARITY module.swoole-cli SWC3 SWC3-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 官方包安装、探测和卸载完整通过，嵌套可执行文件必须唯一。已存在的受管 Composer 修复为 0755，存在的附属文件不重新下载。

PARITY module.swoole-cli SWC3 SWC3-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缺失修复拒绝软链、外部硬链及换目录，未完成下载只回收私有暂存。校验失败不写入替换目录。

## SWC4

[独立前审](../../../../reviews/language-runtime/swoole-cli-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/SwooleCli/ProjectEdit.vue)

PARITY module.swoole-cli SWC4 SWC4-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d SwoolePresets 三例验证六种命令、旧命令推断和编辑保留。正式项目从 Hyperf 切回 Native 后执行 server.php 并返回 5.1.8。

PARITY module.swoole-cli SWC4 SWC4-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 已保存的预设不被新发现文件覆盖，隐藏端口保持原值。快编同一版本重建环境，取消不改变旧记录。

## SWC5

[独立前审](../../../../reviews/language-runtime/swoole-cli-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/SwooleCli/index.ts)

PARITY module.swoole-cli SWC5 SWC5-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗启动的 5.1.8 回传项目目录、邻近 ini 目录和两处证书路径。版本文件清单与普通项目配置分开获取。

PARITY module.swoole-cli SWC5 SWC5-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 环境按单个变量补齐，用户显式值保留，缺失文件不指向其他版本。版本日志查询没有附带启动 FPM 的副作用。

## swoole-cli.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/SwooleCli/Index.vue)

PARITY module.swoole-cli swoole-cli.project-file-bindings swoole-cli.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Swoole CLI 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.swoole-cli swoole-cli.project-file-bindings swoole-cli.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Swoole CLI 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。
