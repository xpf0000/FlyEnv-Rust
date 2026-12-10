# DbGate 的消费者、运行环境与数据库连接

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。调查 `src/fork/module/{DbGate,Mongodb}/index.ts`、`src/render/components/MongoDB/{Index.vue,DbGatePanel.ts}`、两个 cluster 插件的 render/fork/tests，以及 f6314ba2、fb85ee13、fadbac86、92dd52fa、02c0e3ba 的变更。面板需要已有数据库入口及受管 Node；其 workspace 与安装是全应用共享的。

| 固定入口 | 行为及后续验收 |
| --- | --- |
| MongoDB 服务工具栏 | Index.vue 仅在有运行的已安装 MongoDB 行时显示。按钮由正在打开及是否已选 Node 控制。DbGatePanel 读取 BrewStore.currentVersion('node')，将该 Node 快照交给 MongoDB fork；面板类和 fork 本身均未再次确认 mongod。宿主动作必须在适当边界复核运行身份。 |
| MySQL Cluster / MariaDB Cluster | 至少一个真实 running 实例且没有冲突操作。首选按 Node path 和 version 匹配且 enable，失败回退第一个 enable 行。没有缓存行才 fetchInstalled，隐藏 Node 侧栏也可发现。当前 Node 偏好保持原值。等待期间父实例停止则不发迟到请求或浏览器导航。两个插件都使用同一全局路径，夹具实证复用 PID。 |
| 数据源 | 生产代码将 Node 传给 open。DbGate 环境提供 WORKSPACE_DIR、PORT、BASIC_AUTH、LOGIN、PASSWORD 以及关闭 SHELL_CONNECTION、SHELL_SCRIPTING。既无 mongod 端口输入，也无 cluster SQL 登录参数或预建 MongoDB 连接。导出的 mongodbPortFromConfig 在固定生产树未被调用。用户在真实界面自行配置连接并使用私有 workspace；数据库状态来源只决定业务按钮及关停。 |
| 安装、登录与退出 | root/dbgate 保存包、workspace、PID、端口、0600 凭据及日志。dbgate-serve 的 Node 邻接 npm 私装保留 overrides，公共 installer 固定 dbgate-pg-dumper，cluster 修复另固定 dbgate-mysql-dumper；新版不得把 Commander 的 ignore-scripts 假定为 DbGate 原生依赖可用。默认端口 3000、20 个候选、健康 HTTP + 监听归属。原版采用带 Basic 凭据的 URL，不是 Commander 的 60 秒 JWT。仅可信回环可接凭据，所有公开日志必须脱敏，并要实测 IPv4/IPv6 是否对外监听。 |
| 进程所有者 | MongoDB 支持 DbGateOnly、普通 stop 先等面板退出。cluster 对最后一个已确认父实例才做伴随 stop，unknown 不能触发清理。清理失败应保留最后数据库实例，其他已完成的 stop 保留结果。全局共享面板必须统一处置多消费者，不能另开多个每模块 npm 根、误杀其他消费者或系统 Node。 |

在固定原版目录用 `node_modules/.bin/tsx --test plugins/{mysql-cluster,mariadb-cluster}/tests/dbgate{Controller,Fork,Install,Request,Node}.test.ts` 分插件运行，MySQL 25/25、MariaDB 25/25。安装测试使用专用 npm 夹具。此轮未运行真正的 dbgate-serve HTTP 服务器对 MongoDB/MySQL 的查询，也未操作全局 npm、系统浏览器或个人 workspace。后续应在有真实 MongoDB owner 后以非特权端口、私有 workspace、真实数据库往返和共享面板复用独立验收。
