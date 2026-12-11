# PostgreSQL 17.10 和 18.4 原生窗口

2026-12-11，macOS arm64，正常 App.tsx，集成提交 `d96517f`。真实安装来自本机 Homebrew。数据库、日志和应用偏好使用同一个本次临时根；应用关闭后以相同根重新打开。

```sh
nsh check
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
python3 scripts/check-wire.py --write --self-test
node --experimental-transform-types tests/architecture/scheduling.mjs
python3 tests/ui/verify-postgresql.py \
  --pg-ctl /opt/homebrew/opt/postgresql@17/bin/pg_ctl /opt/homebrew/opt/postgresql@18/bin/pg_ctl \
  --screenshots-dir /tmp/flyenv-postgresql-appkit-final
```

- 两份已安装表中选择精确版本，确认建库，原生编辑器保存两个临时端口并通过真实引擎配置检查。实际端口为 62467 和 62468。各自的 psql 通过 0700 套接字查询完整版本并写入独立的同名表。原生日志均读取到实际 `ready to accept connections`。
- 17.10 在线保存 `max_connections = 42`。检测到进程换代，真实 SQL 返回新配置，旧 PID 已退出。切换到 18.4 后选择 17.10，运行栏仍按实际 18.4 显示数据目录，18.4 保持 PID 38587。按行停止后，实际 PID、pidfile 与监听端口均回收。
- 关闭并用同一根启动第二个正常窗口，18.4 仍为选中行，两版本先后启动并查询到各自原值。完整脚本退出 0。截图和本次临时配置、日志保存在 `/tmp/flyenv-postgresql-appkit-final`，其中配置与日志用于独立视觉对照。
- TypeScript、NSH check、Rust Clippy、fmt、架构运行时与负例通过。Wire 匹配 31 类 DTO、43 个专属方法。AppContext 的真实双引擎回归、应用日志五项与轮换两项在同一源码通过。第一次原生验收发现 `SHOW server_version` 附带 Homebrew 构建描述，断言现核对确切版本字段。

数据选择器的系统点击与 Finder 定位未实测。自定义目录、旧数据保护和数据持久化的底层实测见[服务证据](postgresql-service.md)。

独立后审又验证了 18.4 运行中选择 17 时，17 的配置可独立保存且其日志仍显示 17 的端口，18 的 PID、配置和 SQL 均持续。原版使用这次实机快照在真实 Vue/Monaco 组件重放。之后长目录改为中间省略，运行行展示实际 major，正常双引擎流程再通过。[独立后审与对照图](../../reviews/postgresql-post.md)
