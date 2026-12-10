# Redis 认证启动、保存与关停

macOS arm64，通过正式 RedisModule 启动同机真实 Redis 7.2.1 和 8.6.0，使用独立数据根及系统分配的回环端口。用户保存的 Redis 文档保留其 requirepass 原文。验收使用临时随机口令，本文不记录其值。[独立后审](../../reviews/redis-auth-post.md)

- 初始回归在保存带非空 requirepass 的配置时收到 unsupported_config。现在沿用编辑器的原始受管文档，解析合规的裸值、单双引号和转义。空引号可明确关闭认证。格式错误、空指令、NUL 和超过 512 字节的值返回行级或固定错误，保留原文档。
- Redis 只收到经过验证的启动参数。宿主将认证指令写入 0600 匿名配置文件，完成写入并回到起点后，通过专用不可回读的本地流将配置传给 Redis 标准输入。监督器在启动服务后立即关闭短流端点，再创建退出监听。进程停止信号使用独立的监管管道。在已占用 45 个描述符的条件下，用 /bin/sh 与 /bin/dash 分别执行同一监督脚本，服务均只读到一次输入并返回相符 PID。两版的实际服务与监督进程 argv 均未包含口令标记。短写可继续完成，零进展与 flush 错误不会发布文件。
- 启动期间为每个受管实例创建 0700 私有临时目录，监督器记录刚派生的服务 PID。带口令时，宿主只在该目录的 0600 Unix socket 上进行认证。在发送 AUTH 之前，使用内核 peer PID 核对已知子进程身份。登录后读取 PING 及 INFO SERVER，对照 redis.pid 和监督器记录。就绪和失败的正常返回都会清除临时目录，匿名文件与输入流随句柄释放。
- 两个版本均完成未认证 PING 被拒、正确认证后 SET/GET 成功；更改口令并保存触发受管重启，PID 改变、旧口令被拒、新口令可用。停止后回环端口已关闭，进入运行态时私有探活目录已移除。日志和配置错误未出现随机口令标记。单元检查还验证错误 Unix peer 在连接关闭前收到 0 字节，以及错误 INFO PID 无法满足就绪条件。
- 运行 `cargo test --locked -p flyenv-redis --lib --test major --test instance -- --include-ignored --nocapture`，设置 `FLYENV_TEST_REDIS_7`、`FLYENV_TEST_REDIS_8` 指向两份真实 Redis。覆盖已有配置/日志/选择绑定、私有服务和双 major RDB/AOF。当前真实系统结果为 macOS。Linux 凭据检查有 SO_PEERCRED 分支，Windows 正式进程监督另行验证。
