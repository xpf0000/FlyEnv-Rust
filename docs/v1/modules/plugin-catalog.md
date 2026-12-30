# 本地插件清单与资格

macOS 正式入口按原版 RunPath 查找插件包、登记、v2 安装身份和专用 worker 数据。仅在当前账户的标准目录下按需请求系统校验，拒绝时保留原件。仅旧 Rust 安装仍留在其用户配置根。双根优先级与测试边界见[原地替换验证](../evidence/macos/plugin-desktop.md)。

设置页可调用 `plugins.catalog({})`。返回 `PluginCatalog`，包含按包目录排序的 `items` 和逐项 `diagnostics`。请求只接受空对象；数据根、平台、架构与安装身份都来自宿主。每项含原版 ID、显示名、版本、typeFlag、API 版本、相对路径、可为空的启用偏好及资格。初次读取的条目均不可执行。由正式宿主的适配器核对特定包资格后才标记可执行。设置页可以展示此前结果与此次刷新错误。数据表损坏时路由返回错误，原文件保持原样。

| 资格值 | 含义 |
| --- | --- |
| metadataVerified | 当前宿主匹配 API、平台、架构，原版原始清单字节与当前本地安装记录相符。 |
| capabilitiesUnverified | 安装记录相符，包声明专用 fork 或 MCP。完整 AJV 和运行能力授权待迁移。 |
| notInstalled、inactiveVersion | 未找到当前包的激活记录，或记录指向另一个版本。 |
| installIdentityUnavailable、installRecordMismatch | 缺少可读的安装身份、系统未授权读取原有身份，或原始清单与记录不符。 |
| legacyLicenseMigrationRequired | v1 状态未携带安装记录。原版须核实当前本地许可并迁移，当前只读操作不改写该记录。 |
| unsupportedPlatform、unsupportedArchitecture、reservedModule、identityConflict | 声明排除本机、类型被内置模块保留，或多个经本地记录核对的候选竞争同一 plugin/module/tool 名称。 |

固定原版读取安装目录同级的 `plugins.json`，支持 `plugins/<directory>/plugin.json` 与下面一层的版本目录，跳过隐藏目录与待清理的版本。旧宿主按 activeVersion 选择，普通拷入的包不能取得安装资格。新接口也列出其他候选的原因，既有 enabled:false 单独显示。原版 API 支持 1、2；清单没有额外的应用 semver 范围。只读扫描不会签发新凭据、加载声明的 JS/CSS、执行 fork 或触发下载。受支持的插件、专用 worker 与市场操作见[插件宿主](plugin-host.md)。[原版前审](../reviews/plugin-metadata-pre.md)

Unix 实现通过持有的目录描述符发现和只读校验。包入口只核对文件元数据。路径不接受软链、多硬链的清单或入口和包装目录之外的跳转。刷新期间复核所读文件，应用数据根及已发现的 plugins 目录发生替换会报错。每次最多枚举 4096 个可见名称，单份清单上限 1 MiB，整次清单输入上限 32 MiB。当前 Windows 返回明确的平台诊断；Linux 使用 Unix 实现，尚待真机验证。[macOS 证据](../evidence/macos/plugin-catalog.md)

官方 Command Shortcuts 0.1.3 已复跑固定原版的 29 项用例与实际构建、解包契约。正式接入需核对插件身份、原版存储、独立目录动作和显式终端交接，待独立前审。[原版官方插件调查](../reviews/plugin-command-shortcuts-pre.md)

官方 AI Memory 0.1.5 已复跑固定原版的本地引擎、API 2 构建契约和真实回环 MCP/renderer IPC。正式接入需验证排他资料根、作用域、回执重放及内容恢复，待独立前审。[原版 AI Memory 调查](../reviews/plugin-ai-memory-pre.md)
