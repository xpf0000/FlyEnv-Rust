# RoadRunner 原版及官方运行时

固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。macOS 15.0.1 arm64。

在原版目录执行 `node ../FlyEnv-Rust/docs/v1/evidence/macos/original/roadrunner/original-assertions.cjs`。独立审查与主线复跑均通过。直接加载 Vue 编辑器脚本和 project.ts，断言五种预设、配置发现、转义、写入与 JSON 边界。响应式、文件和回调由内存夹具提供。共享端口原版断言通过，renderer-operation-boundaries 通过相关步骤后在 NTP 插件断言失败，详见[前审](../../../../reviews/roadrunner-pre.md)。

原版 OneEnv POST app=roadrunner、os=mac。arm 与 x86 各 29 条。首项均为 2025.1.15。GitHub tag API 本次返回 403，通过[官方资产清单](https://github.com/roadrunner-server/roadrunner/releases/expanded_assets/v2025.1.15)核对摘要。

| 官方归档 | SHA256 | 本次结果 |
| --- | --- | --- |
| roadrunner-2025.1.15-darwin-arm64.tar.gz | cc0521bd31478cc39403c2f090fc73db45e87e33a66b6783e9bcf096f321729a | 直接下载核验相符，单层同名目录的 rr 可执行 |
| roadrunner-2025.1.15-darwin-amd64.zip | 2059b1564de0352c8d010ffc9f630f9da2174e9430ee1a6aa83d6c2b38bdc6c6 | 仅核对元数据 |

直接运行 rr --version 得到 rr version 2025.1.15，darwin arm64。探测 rr plugins 返回 unknown command。加载固定提交的 roadRunnerFileserverConfig(57174) 写入临时根 .rr.yaml，执行 rr serve -c .rr.yaml -w .，GET /index.html 正文为预置的 rr-private-ok。TERM 后退出码 0，端口已关闭。这些证据只覆盖官方程序与 Vue 生成的模板。

[原版双语视觉与交互基准](VISUAL.md)
