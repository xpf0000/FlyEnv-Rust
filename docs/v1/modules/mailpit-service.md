# Mailpit · module.mailpit · COMPLETE

macOS arm64 开发宿主。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 58dcf162，最终功能 b0c80232，冻结窗口与测试驱动 49cc012d。仅验收 Email Server 下的正式 Mailpit 模块。插件示例、容器和其他模块不在范围。Windows、Linux、发行包未验。

## NOW

五项行为 VERIFIED，35 条断言 PASSED，未通过 0。八组不适用及原因已由[独立后审](../reviews/mailpit-post.md)核对。无待执行工作包。本目标结束，不自动切换。

| 行为 | 断言 | 所有者与验收边界 |
|---|---:|---|
| mailpit.entry-rows | 10 | 安装表负责扫描、选版、备注、PATH 与别名；版本缓存只重探变化项。 |
| mailpit.dual-listener-inbox | 7 | OwnedService 和运行快照负责 PID、监听、信号与退出回收；浏览器、组、Tray、MCP 使用实际目标。 |
| mailpit.config-log | 7 | DocumentController 持有草稿和修订，Rust 交接环境并按文件身份处理日志。 |
| mailpit.releases | 7 | StaticController 和 Packages 持有下载及取消，校验通过才发布，卸载只移除对应受管文件。 |
| mailpit.brew | 4 | CatalogOperations 和 TerminalSessions 持有内联 PTY；退出与刷新结果分别保留。 |

CLOSED 沿用[历史回滚与存储](../evidence/macos/mailpit-service.md)和日志身份反例。DELTA 补测首次选版、运行切换、意外退出、消费入口、配置交接与日志。NEW 补静态安装、Brew、常用表单、浏览器交接和缓存证据。前后审发现与每次补测原因见[前审](../reviews/mailpit-pre.md)、[后审](../reviews/mailpit-post.md)及[运行记录](../evidence/macos/mailpit-delta/README.md)。

## 使用与差异

按用户定界，FlyEnv 管理软件与配置交接，不判断 Mailpit 自身业务或模板语义。新建配置沿用原版 0.0.0.0 监听，网络可达性取决于系统环境。若仅需本机访问，配置中使用 127.0.0.1。不会覆盖现存配置。相对路径以 Mailpit 数据目录为基准，绝对路径与外部地址按配置交接。查看与清空日志只接受 logs 目录或 .log、.out 文件并核对身份。浏览器采用当前运行实例的协议和根路径。版本卸载不接管用户目录。

正式窗口只用私有目录和回环端口。Static 实际下载安装，Homebrew 通过真实 PTY 调用隔离替身，不更改系统包。原版整窗为固定 Vue 组件夹具，侧栏留空。全仓 nsh check 在 Neo4j/Module.tsx:76 报 ProcessStatus 缺 generation，未改该模块。

[行为记录](../migration/mailpit-service.json) · [验收索引](../acceptance/module.mailpit.json) · [公共探针](../evidence/macos/mailpit-delta/probes.json)

从仓库根执行 `python3 scripts/check-migration.py --target module.mailpit --self-test` 可核验索引。仅在相关代码、夹具或证据失效时按运行记录定向复测。
