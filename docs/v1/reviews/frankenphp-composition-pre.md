# MariaDB 共享注册增量核对

本记录引用[原有独立前审](mariadb-pre.md)的 `mariadb.entry`。2026-12-24 在 FrankenPHP 注册改动后（HEAD `a826c4f088fae00b55623ef2935ae1f993636a95`），`/root/pre` 对该历史前审做 L2 影响核对并补录机器可读计划。补录时间晚于注册变更。任务起点仍为 `7315700bef3dc359b74c63fcaa6499346855b4d7`，所核共享注册文件起始无改动，未提交规范另见 [FrankenPHP 前审](frankenphp-service-pre.md)。

- 正向核对固定原版的 `src/render/core/AppModules.ts` 汇集模块并按 asideIndex 排序。MariaDB/Module.ts 以 mariadb 登记 dataBaseServer，排序值 7，服务和托盘均启用。aside.vue 的导航与开关点击分离，运行、禁用、禁用提示及切换均取自该模块。
- Rust 正式入口 `src/app/Composition.ts` 展开 createSqlModules，`src/modules/MySQLFamily/Module.tsx` 保留 MySQL 6、MariaDB 7 和独立的 mariadb 客户端。`src/core/AppModules.ts` 按组及组内序号排列。`src/app/layout/Aside.tsx` 把导航按钮和开关分开，switch-mariadb 读取本项 running、disabled 和提示，调用本项 toggle。托盘仍按服务注册消费。
- 反向核对将起点 Composition.ts 中的 createFrankenPhpModule() 替换为 createFrankenPhpModule(sessions) 后与当前文件逐字节比较，cmp 返回 0。上述 MariaDB 工厂、排序、侧栏、LazyService 和 Tray 文件相对起点均无差异。未发现 MariaDB 重复登记、移位或开关重新绑定。本次只审共享注册兼容性，未运行 MariaDB 窗口或服务，沿用原有前审的其他结论。

PARITY {"target":"module.mariadb","behavior":"mariadb.entry","platform":"macos","reviewer":"/root/pre","categories":["UI","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/MariaDB/Module.ts","expected":"MariaDB 以 mariadb 在 dataBaseServer 按排序值 7 注册一次，保留服务和托盘标记，侧栏开关绑定本项且独立于导航","scope":"仅核对 FrankenPHP 向共享 Composition.ts 注入 sessions 对 MariaDB 既有注册、排序和开关绑定的影响","forward":"mariadb.entry.composition.registration","reverse":"mariadb.entry.composition.isolation","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}
