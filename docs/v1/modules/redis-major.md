# Redis 主版本文档与持久化

固定原版 `c39c72d` 的 `src/fork/module/Redis/index.ts`、`Redis/Config.vue`、`Redis/Logs.vue`、`static/tmpl/{macOS,Linux,Windows}/redis.conf` 和历史 `b8607b93` 是依据。前审已用真实 7.2.1 与 8.6.0 验证原版生成的路径与 RDB 恢复。[独立前审](../reviews/redis-major-pre.md)

## 第一段的入口与可复验结果

| 用户操作 | Rust 合同与验收 |
| --- | --- |
| 首次进入正式 Redis，选择可执行文件 | 正式构造与现有显式 opt-in 验证模式共用 RedisModule、扫描与进程监管。正式模式没有选中且重新扫描验证过的 bin 时不建 major 文件。选择、scan 结果的 bin/版本与运行前重探必须一致。同一路径二进制版本被替换时先重新扫描，不能改变其他 major 的文件。 |
| 在启动前读配置、默认或日志 | 根据用户已确认的 bin 与真实版本取 major N，解析受管根中的 redis-N.conf、redis-N-default.conf、redis-N.log、db-N/ 和模块级 redis.pid。相同 major 的两个 bin 共用文件，不同 major 隔离。初次按原版平台模板生成主配置与独立默认文件；已有任一文件或已有数据必须保留，缺项单独补建。拒绝不明所有权、链接或非普通文件。日志保留缺失、空文件、正常内容三态。 |
| 编辑并保存、恢复模板、切换版本 | revision 由文件内容与目标身份共同限定。两个 major 即便配置字节相同也不能互相覆盖。显示默认或导入外部文本只改草稿，原文件一直保留到显式保存。版本切换、旧确认框、旧游标和迟到动作必须保留其目标；清空旧 major 或打开系统定位时不能按新选择重新解释。UI 一并校验当前文档代次。 |
| 在回环端口启动/停止/重启 | 使用已验证的 Redis 程序和既有 OwnedService，保留用户文档中的原版值（如 `daemonize yes`），监管强制实际前台运行、回环与保护模式，保留实际 PID/日志/数据库路径。启动仅使用已校验的配置，报告碰撞端口、外部文件或不支持指令，拒绝冒领外部 PID。已运行 A 后换选 B 时不覆盖 A 的进程；对 B 的保存后重启不可停止 A。 |
| 持久化和重开 | 真实 7、8 在新受管根使用独立回环端口，SET 同名键不同值，SAVE、停机，随后各自重新启动 GET，核验另一份 RDB 字节及日志。启用 appendonly 后验证 Redis 自建多段 AOF、manifest、重启恢复与另一个 major 数据独立。旧单实例和未归属 FlyEnv 数据保持原字节，提供显式迁移或诊断的范围单列。 |
| 使用旧验收 harness | 继续使用原有实例目录和受约束配置、动态端口、无 RDB/AOF 设置、原请求字段、真实服务/PTY 断言。正式模式独立建目录，不能将这个临时服务视作已选择的正式 Redis。 |

固定模板的默认值包括 port 6379、timeout 300、databases 16、三组 RDB save、dump.rdb、appendonly no 和 appendfsync everysec。执行前核对模板资源；替换受管路径时正确处理空格与引号。运行时明确支持的基本指令、持久化指令和固定目标路径逐项检查，对外部执行/写入或未经实现的配置给出具体诊断。Windows 原版需要二进制旁的相对配置和 Windows 进程适配，本次 macOS 实证不会计作该平台完成。

## 正式接入边界

正式后端由宿主选择产品构造，旧 harness 明确选旧构造。前端按模块配置传递绑定后的文档与日志目标并退订旧回调；验证公共 Conf / Log 与 shell 正常入口另有 UI 记录。全局组控制、托盘、Commander、Windows 静态来源、持久化历史数据的显式导入及三平台进程监督分开跟踪。
