# Cron 与表达式计算器前置调查

固定原版 c39c72d。Console 之外的 Cron Jobs 管理实际系统任务，Tools 中的 Cron Parser 是独立计算器。两者解析范围、运行上限和平台限制不同。

| 原版入口及历史 | 迁移验收 |
| --- | --- |
| `src/render/components/Cron/Index.vue`、站点编辑和 `src/fork/module/Cron/index.ts` | 区分 FlyEnv 存储、真实系统计划和按站点归属的任务。新增、改名、启停、删除、立即运行与历史都要复用同一个任务 ID。真实系统修改需要明确动作，临时数据的验证不能修改本机计划。 |
| `Cron/Storage.ts`、`Cron/utils.ts`、`src/shared/app.d.ts` | 旧文件 `cron/cron-jobs.json` 按正整数 Host ID 分组，其他旧项目归 `0`。缺 scope 时推断。日志按 `runs/<id>.jsonl` 写入，读取支持旧的 output/error 和 base64，保留最多 50 条展示历史。迁移先用副本。 |
| `src/shared/CronExpression.ts`、`Cron/SystemScheduler.ts` | 计算下次运行理解五字段、名称、L/LW/W/#、日和星期双限制的 OR。注册要求各平台都可表达的数字格式，按分钟、小时、天、周和月出具不同系统计划。计算结果不能用来证明系统已经注册。 |
| `UnixSystemScheduler.ts`、`WindowsSystemScheduler.ts`，历史 6ab3b8f0、50174c54、eb06db07 | Unix 使用用户 crontab 和每任务 wrapper，解析其他调度项，保持注释及非目标条目。Windows 使用 Task Scheduler，历史修复锁冲突、崩溃后重试及旧脚本重生成。打开列表时只整理元数据，显式保存或启用负责生成脚本。 |
| `Cron/Command.ts`、`Cron/RunRecords.ts` | 明确发起的立即运行使用相同命令和工作目录语义，60 秒超时，返回 stdout、stderr、退出值和持续时间。记录不能混入应用日志公开暴露。 |
| `Tools/CronParser/store.ts`、`cron-parser.service.ts` | 计算器可自动判断或明确选五字段、六字段秒级表达式，按本地时区计算接下来 1–30 次日期。计算器不触发真实调度。独立测试两类模式及字段错误。 |

在 macOS arm64 用 `TZ=UTC node --experimental-transform-types tests/parity/verify-original-cron.mjs` 和 `TZ=America/New_York node --experimental-transform-types tests/parity/verify-original-cron.mjs` 调用原版纯计算。两个命令均退出 0，覆盖四种可移植类型、四种不可注册表达式、五种下一次运行规则以及工具的分钟/秒与模式错配。尚未执行系统调度命令。
