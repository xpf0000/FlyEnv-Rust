# FlyEnv-Rust macOS V1 交接

2026-12-19。产品仍为 `IN_PROGRESS`。本次约 77 小时的会话按用户要求收尾，留待新会话接手。

## Git 与范围

- 本文提交的父节点是 `main` 的代码检查点 `f7a13f57a55fdbb4a92f138fbbff76d158c0e4c3`。此前 `5c7fbef4805b72565a1a451e8013bbf0552a09cf` 移除了三个撤项工具。记录时本地 `origin/main` 指向 `8d0ffb84c8cee071a3b0fd5882bda7a177046d81`。本轮提交保存在本地。
- 检查点提交后，已跟踪工作区和暂存区均干净。保留了接手前即存在的四份未跟踪任务书 `FlyEnv-Rust-Architecture-Refactor.md`、`FlyEnv-Rust-Gate-A7.md`、`FlyEnv-Rust-Gate-A8-Version-Parity.md`、`FlyEnv-Rust-V1-Goal.md`，以及 `ui-reference/` 的六张用户参考图。忽略目录 `dist/` 中还有两份预检包，`target/` 是约 19 GiB 的可重建 Rust 缓存。
- 开发起点为 A8.6 `b65459a60bd697b2a91b2546cc61fd67ab6df697`。相邻 `../FlyEnv` 的工作区干净，固定原版为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。当前验收环境为 macOS arm64。只实现 macOS，第三方软件构建由原版集成的包管理器负责，保留 NSH + Rust、服务监管及 A8.6 版本缓存。主窗口从原版最小 800 点起验证。原版 Vue 源码用于逐段转写，截图用于核查同状态。代码图书馆、代码演练场和网站抓取由用户明确撤项。[范围](GOAL.md) · [UI 基准](UI-BASELINE.md) · [撤项清单](migration/tools/excluded.json)

## 已完成且有验收证据的行为

[分拆迁移清单](migration/README.md) 有 142 个文件、709 条行为记录。16 条为 `VERIFIED`，601 条为 `IN_PROGRESS`，71 条为 `IMPLEMENTED`，18 条为 `MISSING`，3 条为 `N/A`。macOS 的 544 条 `OS_VERIFIED` 包含部分行为已经实测的进行中条目。125 条仅有 `FIXTURE_VERIFIED`，37 条为 `NOT_RUN`。这些状态按行为计数。

| 工作 | 已验证范围 |
| --- | --- |
| 公共页面与设置 | 模块显隐、首次引导、Static 表格、版本来源声明、设置语言提交、About、受管配置保存和服务重启属于已关闭行为。签名预检覆盖英中切换、偏好拒写恢复和两类原生托盘。共享日志、表格与配置的其余差异见 STATUS。[引导实测](evidence/macos/packaged-onboarding-9fcd5da.md) · [表格实测](evidence/macos/static-table.md) · [设置预检](evidence/macos/release-preflight-a9130f5.md) |
| 真实服务与项目 | MongoDB 已安装服务、Redis 按主版本文档及公共表单、etcd 生命周期、Node 已安装运行时、项目登记、前台监管和包脚本有已关闭行为。旧预检包还验证了 Nginx HTTP、日志、配置和文件面板，PostgreSQL、Redis、MongoDB 双版本数据重开，及 PHP-FPM 并行。验收范围以各条实际断言为准。[集成预检](evidence/macos/release-preflight-eae1a62.md) · [etcd](evidence/macos/etcd-service.md) · [Node 脚本](evidence/macos/node-package-scripts.md) |
| 插件与撤项 | Command Shortcuts 独立包实测构建、下载安装、调用、失败更新保护、成功更新、重启读回和卸载。普通应用保留静态渲染注册。AI Memory 有本地包、专属 worker、回环 MCP 和隔离旧数据验证。三个撤项工具已删除，移除后通过 Rust、wire、架构、独立审查和原生工具箱收藏回归。[快捷命令](evidence/macos/command-shortcuts.md#独立插件包) · [AI Memory](evidence/macos/ai-memory-engine.md) · [撤项回归](evidence/macos/tools-favorites.md#2026-12-19-撤项回归) |

## 已接入且仍需验收

- 71 个内置模块有正常入口，全量发现、来源、安装与卸载、配置、回收、数据与公共消费者覆盖仍按行为逐项核对。STATUS 逐模块列出 DNS 默认端口、Git 系统安装、Podman 真虚拟机、N8N 真实 npm 变更、服务外部进程和独立语言项目等缺口。[状态和证据](STATUS.md)
- 旧应用偏好、版本备注及站点登记已经有隔离副本导入。应用偏好和版本备注通过开发宿主 AppKit。签名包中的交互尚未闭合，站点原版配置旁车还未恢复。特权 Helper 的生产部署、授权拒绝和系统写入仍须按任务书验证。私有 ACL、测试文件及回环协议验证保留各自证据范围。[偏好后审](reviews/legacy-application-preferences-post.md) · [版本备注后审](reviews/legacy-version-preferences-post.md) · [站点后审](reviews/legacy-site-registry-post.md)
- 插件市场控制器、安装事务、许可与部分真实 worker 已验证，原版外部插件兼容、市场 UI 热切换、历史身份、代理、重启和系统交接仍有待复验项。MCP 已有真进程及回环审批，真实客户端、各资源消费者和插件全生命周期仍有开放项。[市场后审](reviews/plugin-market-post.md) · [MCP 后审](reviews/mcp-post.md) · [插件宿主](modules/plugin-host.md)
- Base64 文本、URL 解析与 URI 编解码已有正常入口证据。Hash Text 已验 800、1200 点和系统剪贴板，原版同状态截图待补。时间戳历史秒级时区修订后已通过纽约、UTC 及 800 点中文深色，双击复制和弹层外点击仍待实测。自定义工具的内嵌预览、外部浏览器交接和视觉复核待验。[工具箱](modules/tools.md) · [时间戳结果](evidence/macos/tools-timestamp.md)

## 中断位置与已知缺陷

八项新工具已接入 `src/modules/Tools/Module.tsx`，代码、原版截图、可复跑测试和独立审查均保存在代码检查点。迁移状态均保留 `IN_PROGRESS`。

| 入口 | 已跑到哪里 | 复接点 |
| --- | --- | --- |
| JSON Parse | 800 和 1200 点英文浅色的真实 AppKit 打开、取消、空文件导入、编辑输出、实际保存字节和 Finder 精确选中通过。两个旧高优先级问题已修复。 | 同格式 PHP/YAML/XML/PList 输出原样透传、数字键排序不同于 JavaScript、显式 720 点分隔条宽度被当成默认值。独立后审要求修正。再验拖动后重开、中文深色及包内流程。[证据](evidence/macos/tools-json.md) · [后审](reviews/tools-json-post.md) |
| HTTP、MIME、Git、Regex | 原版隔离 Vue 及数据比对通过。新窗口 1200×800 的 HTTP 搜索和 MIME 双向选择通过。两轮合并回归均在 Git 复制按钮定位超时退出，后续 Regex 步骤未执行。 | 修复 MIME 多行扩展裁切，验证 `.buffer` 可见。确认 Git 实际点击与剪贴板，核对代码色彩和行高。复验 Regex 两条系统链接及 800 点窗口。[证据](evidence/macos/tools-references.md) · [后审](reviews/tools-references-post.md) |
| HTML、Chmod、Token | 原版隔离 Vue 通过，新版六项 NSH headless 通过。Chmod 计算覆盖全部 512 个组合。 | `tests/ui/verify-tools-basic.py` 已保存，尚未运行。验实际滑杆、长输出增高和剪贴板。HTML 原版的文本框纵向拖伸未实现，Chmod 文本选择仍需窗口证据。[夹具](evidence/macos/tools-basic-fixture.md) · [后审](reviews/tools-basic-post.md) |

本次检查点的 Rust 工具测试 15 项、TypeScript、Swift 测试助手类型检查、545 个 wire 方法、自检与架构运行时检查及迁移文件检查通过。`cargo fmt --all --check` 当前在既有的 `composition.rs`、`application/src/lib.rs`、插件 schema、AI CLI、RoadRunner 和平台模块六文件报格式差异。新工具 Rust 文件未出现在差异中。默认 MacPorts Rust 1.86 无法执行当前锁定依赖，已用 `$HOME/.cargo/bin` 的 stable 1.100.1 复跑本次 Rust 检查。独立窗口探针应顺序运行，开发宿主监视源码，其他修改引起的热重载会改变正在验证的页面。

## 尚未实现或尚未接入的范围

原版 macOS 可见工具中，以下 22 个 ID 尚未在正常 Tools 目录注册。能力由原版入口与后端实际调用链决定。[注册盘点](INVENTORY.json) · [现有工具入口](../../src/modules/Tools/Module.tsx)

- 文件与图像 `base64-file-converter`、`BomClean`、`Capturer`、`FileInfo`、`ImageCompress`、`qr-code-generator`、`wifi-qr-code-generator`。
- 开发与网络 `cron-parser`、`diff-compare`、`keycode-info`、`MarkdownPreview`、`PhpObfuscator`、`PortKill`、`ProcessKill`、`regex-tester`、`RequestTime`、`SystemEnv`、`websocket-sse`。
- 加密与证书入口 `EncryptDecryptText`、`jwt-encoder-decoder`、`rsa-key-generator`、`SSLMake`。

清单里的其他 `MISSING` 还包括 Elasticsearch 受保护本地流程与官方归档、Maven 实际归档、MySQL/MariaDB 账号及逻辑备份管理和 Python 项目模板。部分较早的汇总行也仍写 `MISSING`，例如快捷命令和 AI Memory 的早期 `plugin-catalog.json` 记录，后来的分项已具备实现与证据。新会话应从稳定行为 ID 和当前入口核对这些旧行，再更新状态。[插件分项](migration/plugin-host/) · [旧目录记录](migration/plugin-catalog.json)

## 如何解释验证证据

- 解包应用经 LaunchServices 打开、AppKit 系统面板选择、Finder 选中文件、真实数据库写读与实际进程回收均属于对应场景的 OS 结果。开发宿主的原生通过与某个 SHA 的签名包通过分开保存。
- 隔离原版 Vue/Electron 探针用真实源码生成界面，可能替换外层桌面、IPC、剪贴板或浏览器端口。新版 headless、合成许可、私有包管理器前缀及模拟控制器只证明所覆盖的流程。fixture 的成功不包含生产特权写入、真实账户、外部浏览器交接和全量发布验收。
- TypeScript、Rust 编译、wire、架构和清单门禁检查实现和记录一致性。独立视觉、真实入口和失败回归仍需相应证据。[发布门禁](RELEASE-CHECKLIST.md)

## 离可用 V1 的差距与接续顺序

1. **优先恢复当前工作包。** 从代码检查点复现 JSON 后审三项和 Git 按钮定位。补 MIME 长行、Regex 链接及三个基础工具的正常窗口测试。修复后针对受影响入口独立复验，保持证据和清单同步。
2. **关闭普通入口范围。** 按固定原版的入口、源码及历史回归拆分剩余工具和 `MISSING` 行为。核对过时的上位记录和未登记公共消费者。继续把迁移记录按子功能拆到 32 KiB 以内，保留独立前审、后审和视觉对照。
3. **完成系统与数据闭环。** 用隔离旧资料和真实 macOS 流程验证 Helper、站点和 HTTPS、启动组故障、官方插件升级与卸载、MCP 真实客户端、权限及取消恢复。按改动影响选择回归，Nginx 和 Redis 的完整工作流留给相关变更或发行集成。
4. **从最终提交重建并验收应用。** 跑锁定工作区、Clippy/fmt、NSH、wire、架构和迁移门禁，再验证实际规模的性能、多服务与 PTY 的持续运行、退出回收和重启读回。从干净提交构建 arm64 包，核对许可证、归档校验、签名、解包、启动及跨模块工作流。正式签名、公证和公开发布按用户授权处理。[任务书摘要](GOAL.md) · [发布门禁](RELEASE-CHECKLIST.md)

当前磁盘实际保留 `dist/v1-preflight-macos-0e9e0c92/` 与 `dist/v1-preflight-macos-c32cd62b/` 的 ZIP。两份 SHA-256 已在交接时重算，`c32cd62b` 为 `694978b8a1a5865a7da4bdab2cdb9e3cbcf51f8c485916d61e1d389bc39fcc3e`。其他已登记归档请依历史证据重建。尚未生成基于当前检查点的候选包，也未达到最终报告条件。[最近预检](evidence/macos/release-preflight-c32cd62b.md)
