# 共享验收文档的历史归属 · 独立前审

2026-12-31，governance_post。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f`。本项只审迁移检查器。发现问题时五份行为后审已落盘，检查器仍为起点实现。保留[前审计划](governance-plans-pre.md)的 ID、归属、断言和审批人。

## 从原版和历史独立核实 TM4

- 原版 `src/render/components/TemporalCli/Module.ts` 以 `temporal-cli` 注册并加载本目录的 Index.vue。该页第 9、46、57–76 行只读 CLI 的运行态和当前版本，从 CLI 的 conf 取 ui-port，回退 8233。历史 `730f0e25` 令网页工具随运行态显示。
- 原版 `src/fork/module/TemporalCli/index.ts` 第 29–38、66–85 行使用独立的类型、PID 和版本配置。调用同目录 util.ts 的参数解析，以 `temporal server start-dev` 运行。核对初始实现 `045329c1` 与 Windows 修复 `476377c5` 后的启动链。原版 Temporal 另有 `temporal` 注册和 `temporal-server`，启动路径是 buildServerStartArgs。主服务引导命名空间时调用 CLI 子命令，没有启动 CLI 的开发服务。
- 用 `git show` 核对检查器固定边界 `3cca37462e839e5d330dd2ed3ff314ec2deebfe0` 和上述 Rust 起点。两份 INVENTORY 中两个目标均为 IN_PROGRESS，注册文件分别在 Temporal、TemporalCli 下。两份 `docs/v1/migration/temporal.json` 的 TM4 都为 IN_PROGRESS，旧后审 PARTIAL，无 acceptanceTarget。原版来源仅 TemporalCli/Index.vue、TemporalCli/index.ts 和 TemporalCli/util.ts。实现只有一个模块前端 `src/modules/TemporalCli/Module.tsx`，另两个 Rust 文件在共享 crate 内。既无 Temporal 组件或注册，也无 `temporal.` 行为前缀。旧归属只来自共用的 `docs/v1/modules/temporal.md`。
- 现有显式归属和独立前审均指向 module.temporal-cli，计划所引 `src/fork/module/TemporalCli/index.ts` 即旧来源。核现有 CLI 验收索引中的 core.failure、service.direct、service.transition、messages.error、messages.lifetime 均绑定 TM4。主服务与 CLI 的入口、进程、配置和面板必须分开验。

## 复现与原因

独立运行 `python3 -B scripts/check-migration.py --target module.temporal --self-test`，在 TM4 报 `missing behavior or wrong consumer; restore binding`。同命令指定 module.temporal-cli 通过 56 项。检查器从固定树读取旧记录，related_items 以文档名推断出主服务 TM1–TM7，旧 CLI 集为空。现有记录优先采用显式归属，主服务不再包含 TM4。自 `def1b833` 起，evaluate 将消失的旧关联交给原目标 close，因 CLI 的前审目的地不同而失败。该保护应继续拦截真正的漏迁、改绑和删除。另核对 `793c0b0c` 的单目标隔离以及既有的错误绑定、误扩同族、遗漏行为和历史复用反例。

## 允许的修正范围与复验要求

1. 只识别固定树中尚未关闭、没有显式归属且仅因共享文档名被推断到旧模块的行为。用固定库存及旧行为的真实组件路径核对目的模块，旧来源必须指向新模块且不含旧组件。不得以当前清单单方修改、名称相似、共用 crate 或同一分类作证明。保留原 ID，禁止按模块名或 TM4 设置例外。
2. 新记录须明确绑定实际注册，且与独立计划、原版依据和验证结果相符。目的目标与行为须已验，不能把该 ID 从差集直接删掉。严格检查旧目标时，也要用新目标对应的验收索引与真实记录复核这个 ID 的正反证据、来源和独立签章。不得借此补足旧目标自己的类别或放宽其他目标的范围。
3. 已关闭行为、原有显式绑定、真实旧入口、来源归属不清、目标未知、未经验证、缺计划或缺证据及过期签章均不得通过此修正。删除 ID 和未处理的实质遗漏依然失败。保留默认全库、显式目标和只读计划模式的职责边界。
4. 先在通用夹具复现，补相反情形和单目标隔离断言。复跑两项 Temporal 严格门禁、其余三个目标及全库审核。不得改旧审批或业务记录来规避检查。本前审同意按以上范围修正，未对实现和回归预判通过。
