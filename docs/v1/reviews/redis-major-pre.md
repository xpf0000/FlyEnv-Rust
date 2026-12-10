# Redis 主版本文档与数据独立补审

行为编号 `redis.major-documents`。独立前审 visual。

本补审衔接 [Redis 原始调查](redis-pre.md) 和 [明确版本选择的持久化](../evidence/macos/redis-selection.md)。适用于公共组件已有的日志三态、文件 revision、异步保存与受管重启。Redis 正式服务与 major 布局还需各自的后审。

## 旧数据有三种来源

| 来源 | 从源码确认的文件 | 迁移验收 |
| --- | --- | --- |
| FlyEnv 历史 `b8607b93^` 的单实例 | `common/redis.conf`、`common/redis.conf.default`、`common/db`、`common/logs/redis.log`、`common/run/redis.pid` | 用户提供的隔离副本上，保留旧目录及其字节。该格式自身不能证明某个 Redis major；选择迁移目标须有明确归属。不能把一个旧 DB 自动同时复制到多个 major。 |
| 当前 FlyEnv-Rust 验证实例 | `redis/instance/redis.conf`、`server.pid`、`server.log`、目录可能有既有用户文件；生成的测试配置选择临时端口、`save ""`、`appendonly no` | 保留旧客户端/隔离 harness 与原字段。不得把空的验证实例误当作用户已选择或已有 RDB 的证据。若正式路线接管已修改的同根实例，应有可重放的所有权、目标 major 和配置映射，验证重复打开、中断后重试、未知文件、活跃实例与端口保留。 |
| 原版 c39c72d 按 major 的业务数据 | `redis-N.conf`、`redis-N-default.conf`、`redis-N.log`、`db-N/`，每模块一个 `redis.pid` | 当前已导入的匹配文件优先。已有内容、默认副本和 DB 均需核对独立 SHA/文件身份；缺一项只处理该项。现有路径或所有权无法证明时，应保留副本和诊断。 |

历史 `b8607b93`（issue #56）从单实例改为按版本建目录，删去原版 Application.ts 的通用初始化；其 RedisManager 在目标配置缺失时创建新模板，没有把旧 `common/db` 自动搬到另一个版本的逻辑。`ba4cb5c2` 后，工具通过 Redis 的 getConfigFiles/getLogFiles 获取相同路径；`4af40e53` 引入 Commander 独立日志。本次产品包只需真正接通已交付的消费者。多文件迁移结果写清“发现、保留、导入或因冲突未导入”，不要声称原版已经替用户迁移。

## 模板、归属与切换

- 三份系统模板的实际值都是 `timeout 300`、`port 6379`、`databases 16`、`save 900 1`、`save 300 10`、`save 60 10000`、`dbfilename dump.rdb`、`appendonly no`。Common 控件的缺省 timeout 是 0，读取真实文件时展示 300。Windows 的模板给 PID/log/db 路径加引号；原版运行时另外将配置拷贝为二进制旁的相对 `pws-app-redis-N.conf`。Unix 旧模板 daemonize yes；原生监管若要求前台，应保留用户文档、明确实际运行覆盖，并验证选中版本和被监管 PID 一致。
- 原版 initConf 同时要求 bin 存在和版本字符串；Redis/Config.vue 的首次补初始化却只发 version，能在打开配置时失败。正式 owner 应从明确选择并重新核验的真实 bin 提取主版本，再生成目标文件。只扫描到候选、假路径、过期版本字符串、同一 bin 被替换、版本输出异常时，不能创建/改写其他 major。已运行旧版本时换选，区分当前文档和实际受管进程；对新文档保存的延迟重启不能控制旧服务，确认停止前不得跨版本覆盖原进程归属。
- 用 7.2.x/7.x 另一安装验证同 major 共用配置、默认和日志；用 7 与 8 验证不同文件和数据根。保存不只是比较内容 revision；两个文件内容相同也可能有相同 revision，发送读/写/清空/定位/导入/另存以及跨页异步返回时须绑定原目标和操作代次。尤其在 A 打开清空确认后切到 B，不得清空 B。用长 UTF-8 行、增量游标及两份零字节日志验证切换后不串行；默认与导入回到草稿，只有显式保存覆盖目标。
- _initConf 只在主 conf 不存在时写主 conf 和默认；若主 conf 已有而默认缺失，它不会修复默认。另一个方向若默认先存在而主 conf 缺失，原版会写两份。新版应保留已有用户文件，可只补缺失模板或报告缺失；旧数据副本、两份同时初始化、失败后再入、默认不可读、外部修改和存在 RDB/AOF（含多段 manifest）的情况逐项验收。不要读写本人的实际 FlyEnv 配置或触碰未知 PID。
- 使用两份真实二进制、隔离目录和回环端口测试 SET、SAVE、停止/再启动、GET，断言两个 major 同名键不同值、更新一个文件不影响另一个。显式启用受支持的 AOF 时应验证实际文件/manifest 与恢复；不支持的外部路径、加载模块、认证或持久化模式应给出真实限制。Redis 版本新写出的 RDB 不保证可以交给旧二进制加载，不应据此推断可双向降级。

## 独立实测

macOS arm64，在新临时目录提取原版 Redis fork 的 `src/fork/module/Redis/index.ts`、原版 ForkPromise、隔离加载器与 macOS 模板。通过真实文件适配器分别调用原版 initConf/getConfigFiles，确认仅传 version 时拒绝；7/8 各生成主配置、默认副本和独立 db。删去 7 的默认副本，在主配置追加注释后以同一 major 重试：主配置保留注释，缺失的默认无重建。

执行实际服务时使用 Homebrew Redis 8.6.0，以及从已有 inactive MacPorts 包 `redis-7.2.1_0.darwin_22.arm64.tbz2` 只读提取到临时目录的 7.2.1。分别使用上述原版生成的配置，仅在启动参数中限定 `--bind 127.0.0.1 --port <临时端口> --protected-mode yes --daemonize no`。两版都在自己的 Redis 日志中写入启动/退出记录，各生成 109 字节 RDB；启动 8 时 7 的 RDB 保持原字节，两版重新启动都读回自己保存的键。该结果提供可复现的双 major 产品测试前提；FlyEnv-Rust 新 owner、Windows/Linux 及 AOF 实机仍待验收。

## 第一段前审裁定

已与实施者 inventory 核对[实施清单](../modules/redis-major.md)。**通过正式 Redis major 文件与进程子段前审，可开始实施。** 保留现有验证构造，正式模式复用同一模块、安装扫描与 OwnedService。按持久化选择、已验证扫描和实际版本三者一致解析 major。磁盘文件与 UI 文档/日志动作绑定目标身份，检查活动 A 的进程与切换到 B 后的迟到写入。原有业务文件、默认副本、数据及旧验证实例分开保护。

后审使用真实 7/8 二进制、临时端口与私有目录。检查 RDB 的独立同名键，并让 AOF 用例写入仅 AOF 持有的新键，检查多段文件、manifest 与重启读回，记录另一 major 及旧数据的字节身份。验证模式继续原有约束与回归。显式导入未知归属旧数据、Commander、托盘和 Windows/Linux 实机另验。本裁定限定了实现边界，后审须独立执行实际产品入口与两种持久化。
