# AI Memory 维护、项目重连及桌面导出独立后审

审查人 worker_parent。2026-12-16，macOS arm64。审查 FlyEnv-Rust 的 e89758e3aa136c8744770f4a4419accb092c4352 及同时在开发的工作树，含未跟踪的 maintenance.rs、maintenance/、projects/、plugins/memory/ 和 maintenance.mjs。原版基准为相邻仓库 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。范围见[前审](ai-memory-pre.md) AM25–30 的 Rust 及调用边界，另查桌面规则文本导出。结论为本轮发现的三处实现问题已经修订并复核。原生面板、跨页操作和实际退出仍需桌面验收。

## 发现

1. AM29 项目可用性误报。合成 v1 projects.json，revision 为 1，单项目使用随机 UUID、有效 ISO 时间、名称 demo，canonical_path 为真实临时目录绝对路径末尾再加一个斜线。原版 MemoryWorkspace.run 调用 listProjects 返回 missing。Rust 实际 worker 返回 available，同一进程按无尾斜线的实际路径 search 却返回 unregistered 为 true 且将该映射本身列为候选。projects.rs 的 list 使用 Path 相等，忽略尾斜线及中间单点，resolve 则先按字符串精确匹配、再按 starts_with 查候选。原版 ProjectRegistry.ts 的 listProjects 要求绝对路径且 realpath 字符串完全相同，isAncestor 要求相对路径非空。应恢复精确状态比较和严格祖先筛选，覆盖修复前的复现以及显式重连后可用的情形。
2. 桌面规则导出缺少 Markdown 文件类型过滤。原版 render/manager.ts 的 downloadRules 同时给出默认文件名 flyenv-memory-rules.md 和 Markdown 的 md 扩展限制。ext/flyenv-native/src/lib.rs 的 export_memory_rules 初版只设置文件名。macOS 上可沿用同文件 export_config_snapshot 使用的无后缀名称及 FileFilter。需复验改名、取消、覆盖确认及不重复添加后缀。

## 已核对行为

- 1fdef17b、173b545a 的项目映射和重连。核对 fork/ProjectRegistry.ts、ProjectMerge.ts、MemoryEngine.ts 对应 projects.rs、projects/{scan,relink}.rs 和 memory/mod.rs。主表及 previous 独立检查，不读正文即可报告孤立目录。重连核对预期旧路径，已有目标需同时匹配合并 ID 和映射 revision，失败保留原表。按成员记录文件名检查重复 ID，64 个范围及 10 万个 ID 的限制存在。新映射保留原目录和记录，回执保留已验证选择路径。未知提交重试重新确认，不再增版。
- AM25–26。对照 MemoryWorkspace.ts 和 render/maintenance-controller.ts，主进程以固定方法名转发。worker 按票据排空，后续请求等待，维护后清搜索缓存、旧选择证明和记录恢复状态。相同操作 ID、种类及路径重放回执，异参冲突，最多保留 100 项。前端适配保留 120 秒观察窗口和 maintenanceResult 查询。未实测 120 秒超时。
- AM27–28。对照 fork/memory-backup.ts，Rust 在目录描述符下逐项复制并校验 SHA-256、文件类型、树一致性和大小。先暂存并创建安全备份，再移动载荷，保留根和宿主锁。日志 v2 未提交回滚，已提交保留，辅助清理失败可告警。Rust 另拒绝锁文件 ASCII 大小写别名、超出读取上限的清单及符号链接目录，避免产生无法恢复的快照或碰触锁。
- 桌面宿主只接收语言选择和原生面板所选路径，授权后从固定资产写入同目录临时文件、同步再替换，取消返回 false。对照 8a718e02 的原版 assets 与 application/src/plugins/memory 两份文件，SHA-256 英文 c93e71a513345c9840a9ec7f878b1506eb98af6e9db1b0ba314a88f0d3ea9be5，中文 2953fc7bd1a19827ed317629656b9fb0d9b711d249f0d6aa29a1408a9cd815ea，分别逐字节一致。检查了偏好读写、目录和终端打开的宿主入口。未实际唤起 Finder、Terminal 和保存面板。
- 当前 src/plugins/AIMemory/render/manager.ts 转发 diagnostics，plugins/runtime.rs 尚未声明相应分支。会话调用诊断和 MCP 发布另验，不计为本次维护已通过项。

## 独立复跑

1. 原版目录执行 `TSX_DISABLE_CACHE=1 node --import tsx --test plugins/ai-memory/tests/{maintenance,maintenance-controller,project-merge,project-relocation}.test.ts`，41 项通过。HOME、CFFIXED_USER_HOME、TMPDIR 均指向临时目录。
2. 本仓库执行 `cargo test --offline --locked -p flyenv-plugin-worker -- memory::maintenance memory::projects memory::coordinator`，19 项通过，覆盖失败回滚、安全副本回执、篡改与路径拒绝、旧表保存失败、确认选择过期、重试、合并后历史及并发。未跑无关模块。
3. 采用 /tmp/flyenv-etcd-backend-target 的 debug worker，隔离环境执行 `../FlyEnv/node_modules/.bin/tsx tests/parity/ai-memory-record/maintenance.mjs ../FlyEnv "$CARGO_TARGET_DIR/debug/flyenv-plugin-worker"`。原版改名快照恢复至 Rust，Rust 生成的快照及安全副本分别恢复至原版，两方向均通过。包含历史版本、项目映射、删除回执和锁 inode。
4. 另用四组临时根与实际进程 initialize 复核冷启动日志。originalNames、incomingNames 都为单元素 global。安装中且旧内容位于 rollback 时恢复旧内容，已回滚但日志尚存时继续保留旧内容，已提交保留新内容。三者均清除日志和临时目录。将 incomingNames 改为父级路径时初始化拒绝并返回 restore_recovery_required，日志、暂存及旧副本原样保留。四组锁 inode 均未变化。测试临时根已清理。

## 修订复核与规则安装

- AM29 修订后，list 使用 as_os_str 精确比较，只对本机绝对路径探测，resolve 排除路径相等的候选。以新 debug worker 重做上述尾斜线案例。listProjects 为 missing，search 为 unregistered 且无候选。显式 relinkProject 返回 changed 为 true 后，项目 available，搜索不再未注册。重跑上述 Cargo 命令，20 项通过，新增 noncanonical_mapping_is_missing_and_not_its_own_ancestor。
- 桌面导出改为名称 flyenv-memory-rules 配合 Markdown 的 md 过滤器，符合现有 AppKit 保存面板调用方式。源码差异已修正，面板实操留给桌面验收。
- 追加审查 fork/index.ts、fork/rules-installer.ts、fork/RegularFile.ts 与 crates/application/src/plugins/memory/install.rs、install/tests.rs、render/connect/connect-manager.ts。仅从固定双语资产选择，核实六种客户端的路径和环境变量优先级、项目目录 realpath、Copilot 的 .github 子目录、Codex 优先 AGENTS.override.md。已有唯一完整标记块不重写，损坏标记、非 UTF-8、符号链接、非普通文件和超限内容均拒绝。Codex 上限 32 KiB，其余 1 MiB。以临时目录运行原版 `node --import tsx --test plugins/ai-memory/tests/rules-install.test.ts`，4 项通过。运行 `cargo test --offline --locked -p flyenv-application --lib plugins::memory::install`，3 项通过，含 8 线程追加一次。
- 新发现的宿主等待风险。初版 append 对已打开文件调用阻塞式 file.lock()，外部长期占用同一锁时，前端 connect-request 的观察超时无法释放 admission 请求，shutdown 排空也受阻。独立使用同一 Rust 标准库调用和临时 AGENTS.md 验证，外部进程持有排他锁 1.5 秒时探针仍在等待，释放后才追加。此为锁原语验证，未模拟完整应用退出。建议将等待限定在请求观察期内，超时返回 rules_unavailable 并保留原字节。

- 锁修订复核。append 改为 try_lock，仅在 WouldBlock 时每 5 毫秒重试，等待约 500 毫秒后返回 rules_unavailable。重跑 application 安装定向命令，4 项通过，用时 0.51 秒，包含新增 external_lock_does_not_defer_writes_past_timeout。释放锁后原字节保持不变，原并发追加用例仍通过。
- 另在临时目录将原版 connect.test.ts 的导入改指向本仓库 connect 目录，原版 15 项通过，移植后的控制器、请求与服务层 13 项通过，包括前置失败不写配置、规则重试跳过已成功的配置、未知结果不安装规则及项目规则独立安装。另 2 项依赖 navigation.ts 的 nsh 信号，Node 直接加载时报模块缺失，定向复跑时排除，未计为已通过。
