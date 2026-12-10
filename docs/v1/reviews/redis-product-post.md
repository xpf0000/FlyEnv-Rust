# Redis 正式文件页与常用项独立后审

Reviewer visual。行为编号 `redis.major-documents`、`redis.common-fields`。**macOS arm64 的 7/8 配置、日志和本文所列常用编辑流程通过。** 依据固定原版 c39c72d、原版 fork/组件、真实 Redis 和正常 App.tsx，不把 Rust 验证实例的通过计为正式入口通过。

## 同内容组件对照

正常产品 App.tsx 只在临时根创建配置、默认副本和日志。各 major 的配置只修改 port 并运行该二进制。在日志打开期间截取该时点的完整文件，再交给独立 Electron 夹具挂载 c39c72d 的 Redis/Config.vue、Redis/Logs.vue、共用 Conf/Log 和 Monaco。选中 major 取自原版 AppStore 的 server.redis.current.version，只允许读取这个临时根已导出的六个文件。原版日志模型逐字节与快照相同，内容 SHA-256、配置的有效开关/六项读数、视窗与只读属性保留在[原版运行输出](../evidence/macos/original/redis/renderer.log)。

两侧窗口均为 860×640 英文浅色，以下每图左边为原版、右边为 AppKit。7 的真实 PID/端口为 7600/52405，8 的为 8582/52454，两份日志明确显示各自版本号。在截图中两端保持 port、timeout、databases 启用；maxclients、requirepass、maxmemory 未启用；按原顺序显示六项并分为两列。原版卡片有投影，底部可视范围、帮助按钮与保存状态样式有所区别。原版日志长行折行更早，缩略图和着色更细，右侧保留相同原文与只读行为。

| 状态 | 同一份数据的原版与 AppKit |
| --- | --- |
| Redis 7 配置 | [六项和有效端口](../evidence/macos/original/redis/redis-7-config.png) |
| Redis 7 日志 | [7.2.1 启动日志](../evidence/macos/original/redis/redis-7-log.png) |
| Redis 8 配置 | [六项和有效端口](../evidence/macos/original/redis/redis-8-config.png) |
| Redis 8 日志 | [8.6.0 启动日志](../evidence/macos/original/redis/redis-8-log.png) |

## 正常入口与并发

- 独立用 tests/ui/verify-redis-major.py 从 fresh 业务根进入版本页，配置中保存的每次变更只改变当份文件的一个 port。产品 INFO 返回的 PID/major 与 pidfile 相同，CONFIG GET dir 返回各自 db-N。真实 Redis 7 和 8 写入同名键、SAVE、停止。随后直接点击**未选择行**的 Start，分别核对磁盘 preferences.json 先确认实际被启动的 bin，重启读回该 major 的键。重开依然选择 8；两个 RDB 摘要不同，未创建旧 instance 根。此次完整独立运行的 PID/端口为 98967/51459 和 99052/51478。
- 单独运行 NSH 的 RedisFiles.test.tsx 1/1。7 的目标查询延迟时切到 8 再放行；同一初始内容的两个文档中，8 的未保存草稿在切页后仍能恢复并保存到 8，7 的文本与保存状态保持原值。Rust 后审再将文档 revision 和日志清空 kind 与具体目标交叉验证。见 [major 文件与进程后审](redis-major-post.md)。
- 运行 tests/architecture/redis-common.mjs 3/3，并对照[原版常用项实测](redis-common-pre.md)。重复标量取末个活动项；改值保留其他活动行与注释，关闭时移除该键的所有活动出现。引号、换行、特殊标点、未知转义、坏输入与同值不覆写均有断言。Redis 认证子段的真实服务与失效探活见[认证后审](redis-auth-post.md)。本段没有将每种 Redis 可接受的配置组合都逐个通过 GUI 运行。
- 其中一次额外采集两帧完成后热开发宿主离开，前一次完整正常入口与跨进程恢复验证已经通过。第一次 Electron 采集因离屏宿主退出而中断；重新建立私有窗口后四幅原版图的文件值、内容校验和与控件断言均通过。Finder、Windows/Linux 实机、Commander 和外部旧数据迁移分别验收。

重放时可在 tests/ui/verify-redis-major.py 的正常命令追加 `--original-fixtures /tmp/flyenv-review-redis-fixtures`。随后运行以下命令取得同内容原版截图。示例目录仅用于该次运行生成的验证数据。

```sh
python3 tests/parity/verify-original-renderer.py --views redis \
  --redis-fixtures /tmp/flyenv-review-redis-fixtures \
  --screenshots-dir /tmp/flyenv-original-redis
```
