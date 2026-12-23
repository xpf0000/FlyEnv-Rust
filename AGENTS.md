# FlyEnv-Rust 开发入口

本仓库验证 Native Shell TSX + Rust 能否承载 FlyEnv 的桌面业务。Nginx 有实际的扫描、下载安装、服务控制、配置编辑和日志流程。侧栏还列出其他内置模块及其迁移状态。Redis 的正常入口按主版本管理受管文件；第二模块验证继续从隔离 harness 进入。已实测的平台是 macOS arm64。首次接手从[开发手册](docs/DEVELOPMENT.md)按任务定位源码和测试；查历史决策、原版行为或运行证据时使用[文档索引](docs/README.md)。

## 开始改动

**Behavior Parity First。** 对纳入迁移的能力，先继承原版实际业务行为、历史修复、回归断言及已验证的性能优化，再改变实现。保留既有安全与数据保护，记录刻意差异、适用平台和用户明确延期的范围。

**迁移须双向核对。** 原版行为逐项有去向，Rust 正式入口的外部行为也逐项有来源。以固定原版提交确定业务基线，以本轮开始时的 Rust HEAD 和已有工作区改动区分存量与新增。测试通过、其他模块已有实现、公共库默认值和 Reviewer 建议均不能代替需求授权。

允许自行选择等价实现。新增外部依赖、请求、权限、写入、用户操作或失败条件，须在实现前找到对应原版依据、明确适用的项目强制条款或用户决策。无依据的改进仅记建议，继续原定工作。存量差异先核实，涉及既有保护时保留并报告冲突，不擅自削弱或扩大适用范围。

普遍涉及业务迁移、修复、公共能力或性能调整时，先按[迁移 Skill](.agents/skills/flyenv-migration/SKILL.md)调查原版入口、历史修复与回归断言，在工程记录中写明选择和差异。

- 在仓库根运行 `git status --short --branch`，确认当前修改。工具安装、运行和打包命令见[项目 README](README.md)。使用新数据目录调试，例如在当前 shell 执行 `export FLYENV_POC_HOME="$(mktemp -d)"`，再启动应用。复测偏好持久化时，两次启动使用同一目录。
- 原版 FlyEnv 是业务和视觉参考。开发在本仓库进行；需要对照原实现时，从[功能映射](docs/FEATURE-MAPPING.md)定位相邻的 `../FlyEnv`。它是独立仓库，新检出可能没有这个目录。
- UI 从原版 Vue 源码按组件逐段转为 TSX，保留层级、可用的 Tailwind 类、状态及事件顺序。查共享样式、控件默认值和原版调用链，截图用于同状态验收。按 [UI 基准](docs/v1/UI-BASELINE.md) 处理 NSH 适配。
- UI 使用 NSH 原生控件、signals、公共主题和中英文词典。文件、网络、进程、PTY 和持久化由 Rust 处理。修改 NSH API 或页面前可查仓库内的 [NSH 编程指南](.agents/skills/nsh/SKILL.md)和[设计指南](.agents/skills/nsh-design-guides/SKILL.md)。Rust 质量工具说明见 [ohmyrust](.agents/skills/ohmyrust/SKILL.md)。
- 修改可维护的源码。NSH 生成类型和 runner 工作区位于 `.nsh/`；依赖变更时检查根 `Cargo.lock` 和单独跟踪的 `.nsh/rust/Cargo.lock`。发行产物位于本地 `dist/`，新检出可按 README 重建。

## 模块与失败边界

添加模块、能力、跨页任务、系统进程或桥接路由时，先读 [模块工程 Skill](.agents/skills/flyenv-module-boundaries/SKILL.md) 和 [接入手册](docs/architecture/ADDING-A-MODULE.md)。由模块定义和 provider 提供专属行为、状态、文案与策略；AppShell 与公共组件根据注册信息展示。Rust 公共层向契约和基础设施依赖，宿主扩展负责适配。

动手前写清长任务的所有者、终态及回收条件。失败向真实依赖链传播，已经完成的独立步骤保留结果。涉及功能模块或契约变更时运行 `python3 scripts/check-architecture.py`，再按开发手册执行 Rust、NSH、ohmyrust 和真实工作流检查。

## 交付改动

按[开发手册的验证表](docs/DEVELOPMENT.md#按改动选择验证)选择覆盖用户操作的检查。记录实际执行的命令、平台、结果和待验项。改变业务行为时更新对应 Gate 或功能映射；改变入口、测试前提或数据边界时同步更新开发手册。原始任务和历次验收可用来追溯决策，下一轮以用户当次要求为准。

## 协议与自动验证

变更跨桥类型时同步对应 contract JSON，运行 `python3 scripts/check-wire.py --write --self-test`。注册变更运行 `python3 scripts/check-architecture.py --runtime` 与 `--self-test`。标准业务接口、可信模块专属操作和旧客户端请求都要覆盖。

## 独立迁移完整性审查

公共行为与模块工作包使用[迁移 Skill](.agents/skills/flyenv-migration/SKILL.md)的前置与后置审查流程。实现前由独立 reviewer 在未知主清单时从固定原版提交提取行为，再核实双方差异的处置。实现后根据真实 diff、测试、系统结果和同状态截图复核。行为记录按工作包保存于[迁移清单目录](docs/v1/migration/README.md)，单文件最多 32 KiB，超过时按子功能拆分。开发提交前从仓库根运行 `python3 scripts/check-migration.py`，并将未验平台、未解决问题与下次可复现动作更新在 [V1 状态](docs/v1/STATUS.md)。

单模块或工具迁移先按 [目标验收门禁](docs/v1/migration/README.md#单目标验收) 运行 `python3 scripts/check-migration.py --plan <库存ID>`。从正式入口独立推导适用条件，补齐公共探针和业务反例。关闭时同步 INVENTORY 目标状态和证据索引，运行 `python3 scripts/check-migration.py --target <库存ID> --self-test`。缺项或失败不得宣告 COMPLETE。复盘优先改公共断言和门禁负例，保留不能自动判断的独立后审。

前审冻结任务起点和行为范围，关闭前按[双向行为门禁](docs/v1/migration/README.md#双向行为门禁)核对来源、双向断言及后审摘要。
