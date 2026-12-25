# PHP 迁移复盘

## 范围与依据

本复盘以固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 为业务基线，覆盖 PHP 目标链 `865a751a` 至 `9bc2cae6`，并按本轮启动时 HEAD `9bc2cae6bc69d41a9594fbf1781951c2730995b6` 截止。仓库没有先前的 PHP 专项复盘，范围根据 PHP Goal、Git 历史、当前可见反馈、PHP 行为记录与实测材料重建。原工作区已有用户修改保留在提交范围外。

PHP 目标于 `9bc2cae6` 关闭。`docs/v1/acceptance/module.php.json`、`php-fpm` 双向记录与正式入口实测属于该目标已有验收，不在本复盘重新生成产品结论。PHP 服务、Composer、终端授权等调查证据链接见 [`php-fpm-pre.md`](php-fpm-pre.md)、[`php-fpm-post.md`](php-fpm-post.md) 和 [`php-goal-gate.md`](../evidence/macos/php-goal-gate.md)。

## 反馈轮次与漏验原因

| 反馈或发现 | 当时结果与漏验位置 | 本轮结论 |
| --- | --- | --- |
| 在线创建返回 EPERM，以及 Composer 子进程身份读取 | EPERM 被留作对应产品路径的失败边界。Composer 监管逻辑额外读取 macOS 子进程身份，用户指出这不是所需行为。`18f7ae46` 改用交互式 PTY，并移除该身份读取。 | Composer 这项不必要的身份读取已修复。真实 Terminal 的既定 PTY 行为仍按 PHP 记录验收。 |
| 外部 PID 与停止失败 | `8cba013a` 增加 PHP 项目 Terminal 进程身份及停止路径。该边界处理超出用户所需。用户明确表示外部 PID 不需特别处理，停止失败显示可获得原因，否则提示查看日志即可。 | 本复盘不继续扩展产品策略。把现有实现和用户边界作为待核实项保留，不能仅凭历史通过签章推断用户接受了该额外处理。PHP-FPM 自身按实例归属管理是另一个已有原版行为。 |
| Rust 版本始终选错 | 本机 stable 为 1.86.0，低于锁定依赖要求。此前检查未始终使用仓库要求的 Rust 1.100.1。 | `1a077799` 已记录工具链和真实 Homebrew 写入证据。后续检查应从仓库锁定工具链入口执行，不以系统 stable 代替。 |
| PHP 目标缺少接受索引 | 缺少 `docs/v1/acceptance/module.php.json` 时，关闭门禁拒绝继续。这是有效阻断，需补齐正式入口证据后才能关闭。 | 索引和 PHP 目标门禁现已通过。 |
| 系统包写入和 Homebrew 依赖变动 | 只做静态计划不足以证明真实包写入及回收。用户先批准 PHP 安装/卸载与六个升级项，后批准当时预览的八个升级项，并限定只信任 `shivammathur/php/php-zts`。 | `1a077799` 中的实测记录为实际执行依据。此授权是该次 PHP 操作的具体边界，不向其他目标或后续包操作推广。 |
| PHP FPM 正式入口和双向证据 | 真实 FPM 结果先有部分记录，接受索引和严格目标门禁尚未齐备。 | `baf588f4` 和 `9bc2cae6` 补齐记录与接受索引。`python3 -B scripts/check-migration.py --target module.php --self-test` 现通过。 |
| PHP 关闭时被其他目标阻塞 | `--target module.php` 仍将其他 VERIFIED 目标、接受索引和待签章行为加入本次检查，PHP 关闭因此受 Caddy、MinIO、Nginx 等无关记录影响。门禁本意是对所选目标严格，实际集合却被全库索引扩宽。 | 根因在公共目标选择与最终 pending 判定，不在 PHP 专项规则。修正显式目标只检查该目标，同时保留全库默认检查。 |

## 公共保护改动

- `scripts/migration_acceptance.py` 的显式 `--target` 现在只运行所选目标的验收检查。未传 `--target` 时仍枚举 VERIFIED 目标与现有接受索引。
- `scripts/migration_parity.py` 的显式 `--target` 只关闭该目标关联行为，并只检查其待处理行为。默认模式仍检查全库索引、已 VERIFIED 行为及计划。
- `docs/v1/migration/README.md` 说明单目标与默认全库检查范围。
- `scripts/test-check-migration.py` 增加不带 PHP、Caddy 等专名的 `module.example` 与 `module.other` 夹具。它注入兄弟目标过期验收及双向签章，证明显式目标忽略兄弟目标而默认检查会命中；再注入所选目标失败，证明失败阻止通过，恢复后成功。

## 新目标迁移流程的验证

**目标 A，PHP。** `python3 -B scripts/check-migration.py --target module.php --self-test` 通过，内含 51 项脚本测试，并报告 `Checked V1 inventory and migration behavior records`。原 PHP 接受索引仍由严格目标门禁验证。

**目标 B，隔离同风险夹具。** 本仓库其他真实目标当前不能作为干净的 B 通过样本。MinIO 的独立 wordmark 探针回执已过期，Caddy 和 ClickHouse 有各自的既有验收缺项。为避免把无关问题伪装成目标隔离验证，新增测试使用通用 `module.example` / `module.other` 标识走同一验收和双向门禁函数。兄弟目标的过期资料不阻挡选定目标；选定目标自身错误阻断；恢复后通过。此结果证明公共判定路径，不替代另一真实模块通过其正式入口的运行证据。

**对照 C。** `python3 -B scripts/check-migration.py --plan tool.ImageCompress` 返回无系统包和服务组，说明缺少这些能力的目标不会被 PHP 包操作要求强加。默认全库模式仍保留。

**全库当前状态。** `python3 -B scripts/check-migration.py --self-test` 的脚本自测通过后，默认审核在 `module.caddy/caddy.consumers` 停止，报告 `docs/v1/reviews/ohmyrust-pre.md` 对应的独立后审签章缺失或过期。该问题与本次 PHP 目标隔离修正无关，未修改 Caddy 审查记录。

上一轮 `9bc2cae6` 曾在关闭 PHP 时连带改写其他目标的双向签章或探针摘要。那些改写没有对应的本轮独立后审，不足以作为行为证据。本复盘将这些无关记录恢复到 `9bc2cae6` 之前的内容，再以目标隔离回归覆盖根因。恢复产生的差异属于本复盘修复，随本记录一并提交。

## 开放项与续接

- 用户要求的停止失败展示边界仍需对照当前 Terminal PID 实现及正式 UI 路径核实。范围是 PHP 项目终端停止失败的可见反馈，不涵盖已有 PHP-FPM 按实例停止语义。此复盘未改产品代码。
- 真实第二目标 B 尚未取得干净的正式入口运行证据。当前通用夹具已验证公共门禁路径及选定失败阻断，后续另行复盘其他目标时可用其正式入口确认运行路径。
- 默认全库门禁仍被 Caddy 独立后审签章阻塞。没有为通过 PHP 专项验收重写其签章或邻近目标证据。

本轮新增公共机制及夹具均通过 `python3 -B scripts/test-check-migration.py` 与 PHP 目标门禁。独立后审和系统级验证的边界保留在上述记录中。复盘截止为 `9bc2cae6` 加本轮门禁和文档改动，尚未包含本轮复盘提交。
