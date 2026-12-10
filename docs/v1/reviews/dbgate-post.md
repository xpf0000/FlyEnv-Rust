# MongoDB 的 DbGate 后审

Reviewer visual。对应 mongodb.dbgate。复核实现 3724526、固定原版 c39c72d 的 MongoDB/Index.vue、DbGatePanel.ts、DbGate/index.ts 及先前的消费者审查。macOS arm64 的 MongoDB 单消费者范围通过。两项在本次后审发现的问题都已修订并复验。[原版前审](dbgate-pre.md) · [实现证据](../evidence/macos/mongodb-dbgate.md)

| 覆盖 | 独立观察 |
| --- | --- |
| 数据库与安装 | 正常 AppContext 使用全新测试根与私有上游 npm 缓存，运行 mongod 8.2.9、明确选择的 Homebrew Node 22.23.3 和 DbGate 7.3.7。数据库未运行及 Node 未选择均拒绝。冷安装使用实际分发包，保留已有清单字段和 dumper overrides。并发打开同一面板，暖启动重用已安装包。 |
| 登录与插件 | 独立执行 mongodb_dbgate 集成两次。未认证的实际 HTTP 请求得 401，受管连接认证得 200，实际 Mongo 插件列出了新建测试库。端口已占用时换用候选地址，所有 20 个候选均占用时保留运行的 mongod。监听归属、凭据文件和参数、两份日志脱敏、缓存和收尾均由同一真实测试断言。 |
| Shell 权限 | 原版 dbGateEnv 写入 SHELL_CONNECTION 和 SHELL_SCRIPTING 的字符串 0。该版 npm 包的 platformInfo.js 第 48、54 行使用 JS 布尔转换，字符串 0 会被视为真。新进程清除环境并省略这两个变量；实际服务的 /config/get 返回两项 false。 |
| 父进程和私有文件 | 旧的 stopped 观察与新代启动之间原有清理窗口。实现现复用 files 锁复核代次和子进程，再清理运行标记和面板。独立运行 a_late_stopped_observation_cannot_remove_the_new_runtime 通过。DbGate 独占根现在明确为 0700、日志及凭据为 0600，现有文件亦复核。面板独立停止保留父数据库；停父后端口、受管子进程及 PID 标记均回收。 |
| 原生入口 | 从正常 App.tsx 启动新根、选择真实 Node、启动真实 mongod。在 DbGate 日志页切换三种文件，独立填写的 stdout 能读回。受管目录内出现本次测试自身的异主 PID 时，点击打开返回错误、保留该活进程；按钮恢复，停数据库后消失。测试未启动个人浏览器。 |

```sh
cargo test -p flyenv-mongodb --lib a_late_stopped_observation
cargo test -p flyenv-application --test mongodb_dbgate -- --ignored
python3 tests/ui/verify-mongodb-dbgate.py --mongod /opt/homebrew/opt/mongodb-community@8.2/bin/mongod --node /opt/homebrew/opt/node@22/bin/node
```

真实路由两轮分别用时 58.26 秒和 45.20 秒，后一轮含权限修订。AppKit 独立复验使用临时数据库端口 64238。真实数据库请求与宿主 UI 入口各自覆盖，默认浏览器实际转交、Linux/Windows、后续 MySQL/MariaDB Cluster 的多消费者共享、完整上游工作台人工操作仍待相应平台及子段实测。
