# FrankenPHP 对共享注册的 L2 影响

macOS arm64，正式 App.tsx，独立目录。原有行为和证据沿用[既有后审](../../reviews/mariadb-post.md)。本次仅核对 Composition.ts 的参数变动，未启动数据库或重新迁移其他目标。

运行 `python3 -B tests/ui/franken-composition.py`。首轮将工厂注册顺序当作侧栏顺序而失败。固定提交 Aside/Index.vue 358 和本仓库 AppModules.navigation 均按 typeFlag 小写排序。修正测试后两步通过，退出 0，宿主无热更新。前后审分别核对工厂声明、开关与导航绑定及未改动的消费者。

PARITY module.mariadb mariadb.entry mariadb.entry.composition.registration a826c4f088fae00b55623ef2935ae1f993636a95 MariaDB 在 MySQL 之前，独立导航和开关均可见，进入后五页齐全

PARITY module.mariadb mariadb.entry mariadb.entry.composition.isolation a826c4f088fae00b55623ef2935ae1f993636a95 切到 FrankenPHP 后无慢日志页，返回后慢日志页恢复且未混入 FrankenPHP 日志页
