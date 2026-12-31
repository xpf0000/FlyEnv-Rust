# 共享验收文档的历史归属 · 独立后审

2026-12-31，governance_post。对照[独立前审](governance-binding-pre.md)、原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、Rust 起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 与固定边界 `3cca37462e839e5d330dd2ed3ff314ec2deebfe0`。本次复查只涉及迁移门禁和回归用例。

## 固定数据及实际改动

- 从固定树和当前工作区分别读取 174 个库存目标、805 和 1003 项行为。逐目标对比旧关联与现有关联，14 个旧关联在各自原目标中消失。其中一个是当前关闭的模块所受影响，即 module.temporal 下的 TM4。另 13 个属于未关闭的工具及 surface，未借此更动其归属或验收结果。
- 复查 scripts/migration_parity.py。只在旧归属消失时回查固定树。旧文档推断出的模块、历史记录和目的模块均须为 IN_PROGRESS。旧项不能显式绑定、以原模块 ID 为前缀或含原注册。旧组件路径必须唯一指向某一模块，旧实现中命中的模块入口也必须唯一且相同。TM4 唯一指向 TemporalCli。对照旧包中还含两个前端的 TM1 和 TM3，不可套用此判定。
- 目的模块必须已经 VERIFIED，原版注册、TSX 入口和路由与固定记录一致。现有条目必须显式绑定且列出真实注册与实现，计划须对应旧来源。按目的索引重验本 ID 绑定的合法场景、原版依据、独立签章、正反证据、后审评语与实测结果。其类别不计入原模块覆盖，旧模块自身仍须完成全部适用类别。其他目标的无关项继续由各自严格门禁及全库检查负责。
- 核对 scripts/migration_acceptance.py，抽出的 check_cases 与原 check_target 末尾两条语句逐节点 AST 相同。目标全量检查原有的适用条件、探针、排除理由、场景完整性和实效检查均保留。没有按 Temporal 名称、TM4 或某份历史文件列例外。

## 回归与复测

修前已复现 Server 严格门禁的 wrong consumer，CLI 单独通过。核对 scripts/test-check-migration.py 新增的共享文档夹具及本轮 bind-red、bind-green 记录。同一夹具先在 module.suite/example.local 失败，再通过。检查覆盖旧记录已验证、显式绑定、未知或冲突目录、目的入口被改写、删除、索引缺失、伪造场景、签章过期、类别不得相互借用、计划须暴露未解项和单目标隔离。

独立在内存对固定快照及本次数据的副本做 24 个验证，未改库存、实际证据或审批。21 个反例均被拒绝，包括旧项已关闭、旧绑定明确、组件或实现有多个归属、改变路由、缺计划、缺任一方向材料、macOS 未验和旧签失效。仅删去 TM4 的 core.failure 后审文字或 lifecycle 实效评语，同样阻断 Server。三个允许场景分别是真实绑定、只改其他 CLI 文件行为的 owner、只移去另一行为的 ui.frame 评语。后两项用于检验 Server 不会顺带关闭其他 CLI 行为。

`python3 -B scripts/check-migration.py --plan` 分别查询 module.temporal 和 module.temporal-cli。修前 Server 的 missingBehavior 与 missingPlan 均列 TM4。修后两份计划未见缺项，Server 仍需 7 项，sharedBindings 单列 TM4 归 module.temporal-cli。CLI 仍需 6 项且包含 TM4。

对 consul、etcd、rnacos、temporal、temporal-cli 顺序执行 `python3 -B scripts/check-migration.py --target module.<名称> --self-test`。五项均通过，各自运行同一套 57 个测试。三份脚本的摘要在执行前后相同，`git diff --check -- scripts/` 通过。没有重跑 GUI、服务或交叉构建，平台范围仍以各模块后审为准。

## 全库遗留项

默认 `python3 -B scripts/check-migration.py` 返回 1，首项为 module.apache/apache.foreground-service 的旧独立签章过期。为确认归因，我复核 `/tmp/fly-gov-5bf84/accept` 内的对比方法和记录。用 `git ls-tree` 与 `git hash-object --no-filters --stdin-paths` 核对起点副本 1509 份文件，全部匹配 Rust 起点。随后用当前 verify 分别读取该副本与实际工作区，逐项结果与 initial-parity 和 final-parity 完全吻合。

- 起点共 374 项，工作区 410 项。130 个失败 ID 和错误类别均相同，129 个签章缺失或过期，另 1 个不能沿用既有消费者依据。其中 76 项错误文本逐字相同，包含 Apache 首项。其余 54 项期望指纹变化。
- 既有通过项未转为失败。新增 36 项全部通过。共享代码的复核范围见[共享后审](governance-shared-post.md)。此处只比较历史结果，不更新历史签章。

独立后审通过本次历史归属修正。TM4 仍由 CLI 单独验证，Server 无法继承其场景覆盖。默认全库门禁仍有上述基线遗留失败。
