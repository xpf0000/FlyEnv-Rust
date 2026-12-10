# Redis 7 与 8 的受管配置、RDB 与 AOF

macOS arm64，临时数据根。正式构造为 `RedisModule::with_major_discovery`。旧 `open` / `with_discovery` 测试继续使用 `redis/instance`。专用产品集成测试走相同 RedisModule、版本探测、偏好 provider、标准服务及文件接口。原版 Unix 平台模板恢复自 c39c72d 的同一 blob `8e1a3999`；Windows 模板在该提交单独维护。

| 命令 | 结果 |
| --- | --- |
| `cargo test --locked -p flyenv-redis --test major --test discovery --test instance -- --include-ignored --nocapture` | 通过。产品日志缺失与清空、切换目标、不同 bin 共用 major、旧内容及缺失默认、旧验证根兼容、受约束数据文件。两个真实服务各有独立 RDB 和多段 AOF 恢复证据，验证模式原有私有 Redis 启停、占用端口及恢复测试也通过。 |
| `cargo test --locked -p flyenv-application --test redis_major` | 1/1，通过公开模块路由选择版本及获取 major/日志标识；携带过期标识的读取、恢复默认、清空、系统定位均拒绝。 |
| `python3 scripts/check-wire.py --write --self-test`、`python3 scripts/check-architecture.py --runtime` | 26 个 DTO/枚举、3 个模块方法一致，架构检查通过。 |

实测设置 `FLYENV_TEST_REDIS_7` 和 `FLYENV_TEST_REDIS_8` 为两份已存在的 Redis 可执行。7 由本机 inactive MacPorts 包 redis-7.2.1_0.darwin_22.arm64.tbz2 的 `./opt/local/bin/redis-server` 只读解包到临时路径；8 为已安装的 Homebrew 8.6.0。分别扫描并明确选择 7 / 8，把各配置 6379 修改为系统分配的临时回环端口。

两次 SET 同名键、SAVE 都返回 OK，停机后两份 `db-N/dump.rdb` 非空；8 的启动与落盘期间，7 的快照字节不变。创建新 RedisModule、重新扫描和逐一重启后，GET 分别返回 7、8。随后两个 major 都显式采用 `appendonly yes`、`save ""`，各自写入先前 RDB 不含的新键，检查 `appendonlydir/appendonly.aof.manifest` 有增量段，重新启动并读回各自值；另一个 major 的 manifest 字节保持一致。INFO SERVER 显示的 PID 与应用记录相符。运行 A 时改选 B 后，保存触发的受管重启不能停止 A。命令不触及系统包或已运行的外部服务。

`redis.ext.documentTarget` 接受 `{}` 或 `{bin}`。返回的 `{major,kind}` 中，kind 是不透明的已选文档身份。配置读取与默认请求可传 `{target:kind}`，配置保存使用读回的 revision，日志读取、清空及定位传 kind，配置定位使用 `FlyEnv.revealConfig(moduleId,target?)`。旧 harness 保留无 target 配置与 server 日志。带认证的运行结果见[认证启动与重启](redis-auth.md)。本次来源表、托盘、Commander、旧数据显式导入与 Windows/Linux 实机均不在此结果中。
