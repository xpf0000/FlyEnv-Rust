# MongoDB 首段

基于 `c39c72d` 的 MongoDB/Module.ts、MongoDB/{Index,Config,Logs}.vue、fork/module/Mongodb/index.ts、三平台 mongodb.conf 模板以及历史修复 defd79ab、ba4cb5c2、f6314ba2。独立依赖调查见 [DbGate 前审](../reviews/dbgate-pre.md)。

| 初次可运行的用户流程 | 验收证据 |
| --- | --- |
| 刷新真实 mongod、明确选择版本 | 自定义目录、既有 FlyEnv 安装、macOS Homebrew cellar 与 MacPorts bin/sbin 通过公共扫描及 `mongod --version`，以实际可执行路径去重。mongosh 工具不能列成服务器。失败、过期路径与未选择时禁止启动，保存于本模块。 |
| 配置、日志与数据 | 原版维度为 major.minor。mongodb-X.Y.conf、mongodb-X.Y.log、data-X.Y 和共享 mongodb.pid 均限制在本模块根。选择不等于启动；切换和旧 revision 不得修改新的目标。任一未知共享目录、链接或冒名 PID 应在启动前拒绝。 |
| 正常生命周期 | 在自有目录与未占用的非特权回环端口前台启动实际 mongod，监督实际子进程、真实协议握手、stop、restart 和应用退出。用 mongosh 分别对真实 7.0/8.2 写入同名集合并读回重开后的不同文档；碰撞端口不能影响原监听者。 |
| 后续 | MongoDB 的 Brew community/enterprise 与版本化变体、tap 特例，MacPorts mongodbN、Windows 静态包与专有 mongosh 安装，完整 YAML 配置、DbGate 和 cluster 插件分别需要实际验收。首段不推断这些入口全部完成。 |
