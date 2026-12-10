# A7.4 · 终端身份与包任务

起点 `b258c0c`。TSX 会话使用 (namespace, key) 绑定一次打开的生命周期，读写以 native session id 定位。呼应原版 NodePTY 与 XTerm 的挂接、断开与真正关闭的区别。不同模块可使用相同业务 key，同时保留全局 Shell 和隐式包路由。包动作由 Controller 确认和互斥；重试已完成动作要收回旧会话，操作成功后的刷新单独报告。[原版证据](evidence/A7.0/lifecycle.md)

**PASS。** 在同一 macOS 原生窗口打开 Nginx、Redis 的两个 shell（业务 key 均为 shell）及一个全局 Shell。测试分别输入标记，隐藏/恢复后核验屏幕隔离，结束 Nginx 后 Redis 可执行新命令。实际退出码按相应 owner 回到 UI，依次为 7、3、11。另测同身份并发打开、打开中隐藏、迟到 receipt、过期回调、显式重试与部分刷新失败。首次 TS 联检发现模块回调仍引用旧 scan 名称，修改为该模块现有的 refreshAfterChange 后通过。[AppKit、类型检查与双服务工作流](evidence/A7.4/commands.tsv) · [控制器断言](evidence/A7.4/controllers.cjs)
