# MariaDB 共享注册增量后审

独立审查人 `/root/post`。仅复核 `module.mariadb` 的 `mariadb.entry`。依据[原有后审](mariadb-post.md)、[补录的 L2 前审](frankenphp-composition-pre.md)及[实窗证据](../evidence/macos/frankenphp-composition.md)。原版固定于 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `7315700bef3dc359b74c63fcaa6499346855b4d7`，审至 `a826c4f088fae00b55623ef2935ae1f993636a95`。共享注册变更后才补录机器计划，未将补录视为变更前执行。

- `mariadb.entry.composition.registration` 通过。固定原版 MariaDB/Module.ts 与现有 MySQLFamily/Module.tsx 均以 mariadb、dataBaseServer、asideIndex 7 注册，服务和托盘标记保留。首测误用工厂顺序。核实原版 Aside/Index.vue 第 358 行和 AppModules.navigation 第 130 行后，确认侧栏组内按小写 typeFlag 排序。修正断言后的 App.tsx 实窗中 MariaDB 在 MySQL 上方，MariaDB 与 FrankenPHP 均有独立开关。点进 MariaDB 可见服务、版本、配置、错误日志、慢日志五页。
- `mariadb.entry.composition.isolation` 通过。独立将起点 Composition.ts 中的 createFrankenPhpModule() 替换为 createFrankenPhpModule(sessions)，与现文件 cmp 一致。MariaDB 工厂、导航和开关实现未改。Aside.tsx 按当前项 ID 绑定导航和开关，各自调用所属服务。复核 tests/ui/franken-composition.py 与两步实窗输出，切到 FrankenPHP 可见其日志页且无慢日志，返回 MariaDB 后慢日志恢复且没有 FrankenPHP 日志页。隔离数据根，未启动数据库或操作托盘，开关回调归属由源码核实。

**同意仅继承 mariadb.entry 的既有结论。** 本次共享参数注入没有改变上述注册、排序或事件绑定。原服务、SQL、端口、数据和失败场景的实测范围仍以原有后审为准。

PARITY module.mariadb mariadb.entry /root/post APPROVED 407b4ca7052b5f1b1b93dece7bf0252cb5c629d32c9616f4ba5940b63aac9a23
