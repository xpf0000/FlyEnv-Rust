# 语言与运行时公共组件独立前审

review_shared 先从固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 正式窗口、历史与测试出发，形成 shared-original.md 中 SH01–15，再按 Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 和同一时刻 dirty.json、base/ 复核。两次工作之间已交换清单和拟议处置。每行 dirty 是此消费者和相关实现的起始内容 SHA-256，已逐个核对，未列入其他无关工作区文件。原版路径从 ../FlyEnv 起算。下列均为静态审查和待执行实验，本轮未运行构建、测试、窗口或系统动作。

## 交换结论

前审 PASS 仅限本文有依据的实施范围。V1 实施和后验限 macOS，覆盖 bun、deno、dotnet、erlang、flutter、golang、gradle、java、node、perl、python、roadrunner、ruby、rust、swoole-cli、zig。Gradle 无项目，Flutter、RoadRunner、Swoole CLI 的专属分支单验。PHP 和 PHP-FPM 排除。各模块版本管理与创建等专项由对应 reviewer 负责。不能以公共组件的单次通过代替各直接入口的实际核验。

1. SH01–03 原版注册初始按 asideIndex，正式侧栏 src/render/components/Aside/Index.vue:352–373 在显隐过滤后按小写 typeFlag 排。src/core/AppModules.ts 的现行顺序相符，不能按编号重排。模块页签、初次默认、切页回访、标题及版本来源按原入口核实。SH02 量测取同状态原始窗口、主题、语言、视口和长短列表。服务表不能机械套用项目表行高。SH07 以 src/main/core/IPCHandler.ts:199–208,423–470 的 IDE 拦截为准，不能从 fork 的兜底分支推断 IDE 无效果。
2. SH04–13 支持按原入口补齐菜单、三个抽屉、交互 sudo、受管 PID 与并发冷缓存。交互、通知、运行方式分开。行、侧栏及手动启动组的授权只能来自当前明确交互。后台、恢复及自动组不得弹授权或派发终端。项目文件和服务开关依项目 ID、路径、世代和所有者回收。重启失败必须反映已提交和未运行的两种独立结果。
3. SH14–15 支持仅给语言页 provider 设置纯文本版本、禁止详情、按序两项菜单、原版空表、路径、备注、环境和别名。共享入口与 Flutter、Gradle 均要接入，不得改变其他模块默认行为。普通命令 PATH 与项目目录授权是两条不同链。扫描、PATH 读取、写入和重载分别取证，后一步读取失败不能重放已完成写入。
4. 强制边界取 AGENTS.md 原文“涉及既有安全保护、数据保护或强制平台约束的冲突，保留相关保护，明确记录差异及影响，单独处理。”保留既有授权、保护外部文件和未保存内容、后台不提权、复核 PID 与启动身份、停止失败不覆盖、拒绝把未验证 bin 写入 PATH 等。若与原版不同，按具体冲突登记影响和 PROJECT_REQUIRED，不能以此批准任意额外阻断。原版按筛选索引误删、按路径串项、无归属清理 PID、chmod/chown、信任失败文件等不能复刻。环境文件选择器和导入后保存基准缺陷必须单列核对，不擅改业务。
5. 仍待决的差异包括完整编辑仅备注也短路、坏行能力及安装备注的版本身份与消失清理。前者原版完整编辑与快编不同，请按两种原版路径分别处理。后两者在无有效身份或存在用户数据损失风险时保留保护，不得仅为门禁禁用现有防护。没有清晰实施和证据前保留未决。原版历史例证见 SH 原始清单末节，复验优先 ports、renderer-operation-boundaries、终端派发、服务批量与停止快照、profile 幂等及 alias/path。
