# 专属进程与 AI Memory 引擎独立后审

审查人 memory_post。结论 RECHECK_PENDING。macOS arm64，FlyEnv-Rust 起点 0bfd31627b7dee0ac4d99133da2b52eb59fc6f83 及随后工作树。只审查 [PH19–20](plugin-host-pre.md)、[AM01–11](ai-memory-pre.md) 在 crates/application/src/plugins/workers.rs、workers/、crates/plugin-worker 与相关测试中的实现。基准为相邻干净仓库的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。没有使用真实记忆、用户项目目录或线上插件。

## 复现与复核

- PH20、AM11。初版父进程读取回包只容纳 1 MiB。以 record/original.json 的合成草稿发起 250 个不同请求，将标题、摘要和来源描述分别设为 120、600、600 个汉字。实机 worker 的 universe 成功返回 250 条、1,076,079 字节。初版 receive 读不到换行会强退整个进程，连带未完成写入失去回执。修订后 process.rs 分开限制请求与回复，回复预算覆盖 64 个成员与全局范围。复跑父进程 9 项通过，其中 universe_replies_can_exceed_the_request_limit_without_losing_owner 使用模拟管道复核大回复后捕获不变。真实子进程大回复与父端大回复分别取证，尚未测合并组极限内存。
- AM09。临时根先存一条，搜索一次，再将 global 更名并原位创建空目录。初版 get 已返回 record_not_found，search 却仍返回原来的标题等元数据。修订后缓存关联范围与 records 两层设备号及 inode，实机复跑搜索为 0。已核对增量发布、插入顺序及失败后失效，沿用 487d242f 的优化方向。
- AM09。反向复现时先对不存在的 global 搜索，再创建 global/records 并放入 record/original.json 的 doc 作为合法元数据文件，再用另一个请求 ID 写入。第一轮修订的 publish 只比较先前存在的目录，实测盘上 2 条、搜索 1 条。再次修订后比较完整目录身份，覆盖缺失到存在。独立复跑盘上 2 条、搜索 2 条，同时重跑上一项仍命中 0 条。
- AM11。42 个合并项目成员、两条合法记录、每页 1 条，Rust 实测首次游标长 5103 字符，下一次 invalid_input。原版 core/search.ts 以相同组数和默认代次格式直接运行，游标长 5215，下一次同样拒绝。共同限制源于游标载入所有范围代次而输入最多 4096 字符，保留为原版限制，未修改协议。

## 逐项判断

| 项目 | 证据及待验 |
| --- | --- |
| PH19 | 对照 PluginWorkerRegistry.ts、DataRootLease.ts、fs-native-extensions/src/apple.c 与 9cd4d920 的生命周期测试。首次争用共享 opening，真实根与安装代次分离，默认目录 0700、锁 0600，打开后核对 dev/ino，持有 flock，不删除锁。别名争用、退出重开、锁替换和旧捕获已有进程实测。 |
| PH20 | 对照 PluginWorkerRuntime.ts、ForkItem.ts 与 test/plugin-worker-lifecycle.test.ts。关门早于路径解析结束，退出用 OS 状态确认，授权在发送前复查，崩溃与强退未完成结果为 unknown。未验普通应用停用、替换、失败回滚和退出路径。当前适配只传终态，未覆盖带进度的方法。 |
| AM01、AM02 | 0.1.5 清单声明专属进程。验证了手工构造的受信描述符、进程互斥与运行信息。普通入口安装授权、启用、卸载保数据及前后台共用同一实例待验。空 URL 不能作为可下载证据。 |
| AM03 | 五工具均有引擎入口，检查 success、already_deleted、partial search 与 partial forget 分流。实际 MCP 发布、动态权限、审批后重查、审计和管理方法隔离仍须在宿主验证。通用 dispatch 的方法名语法检查不能替代工具白名单。 |
| AM04 | 对照 ProjectRegistry.ts 与 project-registry.test.ts。按绝对路径解析，祖先候选不自动绑定，注册先保留旧映射。子进程测链接别名、显式创建子项目、移动后按 ID 读取、主表丢失与全局独立。仍需原生 previous 写失败、主表同步结果未知、孤立目录及恢复检查的对应断言。 |
| AM05 | validation.rs 核对 scope、路径、字段白名单、UUID、UTC 时间、标签和 UTF-8 16 KiB 正文。检查工具输入与落盘格式分开。 |
| AM06、AM07 | 对照 bd29ebda、RecordStore.ts、RegularFile.ts、AtomicFile.ts。受管目录逐层打开，读取前后核对身份，正文先落盘，提交点在 JSON 重命名。原版写入两版，Rust 重放并写第三版，原版读回和重放通过。并发改同版、超容量保留全历史仍需最终入口验收。 |
| AM08 | 对照 682356aa 与 Deletion.ts。先 pending 再清理再 complete，保留用户文件，不能复活旧写。实跑两向回执与原版遗留 pending 恢复。部分成功、未确认及坏兄弟恢复见 record/tests/deletion.rs。未据此保证外部副本或物理擦除。 |
| AM09 | 原版 ScopeCoordinator.ts 要求同范围串行、异范围独立、冻结未知提交、关闭排空。初审 main.rs 单线程读一条执行一条，所有范围共用阻塞路径。仍需并发调度及维护屏障复核，尤其项目首次注册互斥、同组写入、并发冷加载合并和缓存容量不足时保留活跃项。 |
| AM10、AM11 | 对照 core/search.ts、memory-api.test.ts 与 search-pagination.test.ts。仅当前元数据参与查询，排序、置顶、过期、过滤、游标绑定、预算及省略字段有单测。进程测写后游标失效、星图无正文、删除后历史不可读。大回复及原版限制见上。 |

## 本次复核入口

- 在 FlyEnv 运行 node --import tsx --test plugins/ai-memory/tests/{scope-cache,scope-coordinator,project-registry}.test.ts，23 项通过。
- 在 FlyEnv-Rust 运行 ../FlyEnv/node_modules/.bin/tsx tests/parity/ai-memory-record/compatibility.mjs ../FlyEnv "$CARGO_TARGET_DIR/debug/flyenv-plugin-worker"，原版与原生互读、删除与恢复两条通过。
- FLYENV_TEST_WORKER_BIN="$CARGO_TARGET_DIR/debug/flyenv-plugin-worker" cargo test --offline --locked -p flyenv-application --lib plugins::workers -- --include-ignored，9 项通过。仅运行宿主进程相关断言。
- 检查主代理提供的 worker.log，初版 28 项单测、4 项真实进程测试，修订后 29 项单测、5 项真实进程测试通过。独立复现另用临时目录及清空环境的同一 Rust 子进程，逐行传输合成请求。
