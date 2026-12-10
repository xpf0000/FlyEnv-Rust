# MongoDB 的 DbGate 面板

macOS arm64，DbGate 7.3.7、mongod 8.2.9、mongosh 2.8.3 与明确选定的 Node 22.14.0。正常 AppContext 和 App.tsx 均使用新数据根。原版对照覆盖 MongoDB、DbGate 与两个 cluster 插件的共享入口。[原版前审](../../reviews/dbgate-pre.md)

| 正常操作 | 实测 |
| --- | --- |
| 启动及首次安装 | 无运行 MongoDB 或无明确 Node 均获可恢复错误。选定后以配套 npm 将 760 个上游包安装于私有暂存区，保留清单原字段及两个 dumper 的版本覆盖。依赖可执行其安装步骤；私有根自设的 preinstall 没有执行，发布后仍保留原文。 |
| 进程及登录 | 并发打开返回同一受管子进程。端口 3000 已占用时选中 3001。用 lsof 核对唯一监听地址 127.0.0.1；实际连接到该子进程后才发送 Basic 认证。无凭据 HTTP 401，正确凭据 HTTP 200。私有根 0700、登录文件及新 stdout/stderr 日志 0600。 |
| 用户连接数据库 | 测试用户用 mongosh 写入新库，再向实际 DbGate MongoDB 插件明确提交自己的回环服务器信息。插件列出该库。生产页面只传打开请求，数据库地址及账号由用户在面板内填写。 |
| 重试及退出 | 3000–3019 均不可用时返回 inUse，原 mongod PID 未变，释放后成功重开。独立停 DbGate 保留 MongoDB，暖启复用安装、workspace 与凭据，停 MongoDB 回收面板、端口与 PID 文件。旧的数据库停止观察在文件锁内核对代次，不能清理新代的 PID 或私有运行目录。 |
| 正常窗口 | 后台 App.tsx 从服务表选取 MongoDB、保存真实端口 63443、启动。无明确 Node 时按钮禁用，选择真实 Node 后启用。测试插入属于验收脚本自身的 PID，点击真实按钮后看到所有权错误并可重试。切换三个 DbGate 日志，读到隔离文件内容；停库后入口消失，外部 PID 未受影响。[正常窗口](mongodb-dbgate.png) |

原版使用 latest。本次锁定经过实测的 dbgate-serve 7.3.7、dbgate-pg-dumper 1.0.0 与 dbgate-mysql-dumper 0.1.3。该 npm 版本 HTTP 默认未指定监听接口，原生启动在进程内将 HTTP server 固定到受控 IPv4 回环与选定端口。dbgate-api 的 platformInfo.js 把字符串“0”视为真，原生子进程省略 SHELL_CONNECTION、SHELL_SCRIPTING。真实认证的 /config/get 返回两项均为 false。直接打开系统浏览器未实测；应用输出及检查不记录登录 URL。Linux、Windows 及两个尚未接入的 cluster 消费者单列。

验证命令如下，在新私有根运行，Rust 真实用例的本地 npm 缓存也来自本轮公开 registry 安装。FLYENV_TEST_MONGODB_8 指向 8.2.9 的 mongod，FLYENV_TEST_NODE 为 /opt/local/bin/node，FLYENV_TEST_MONGOSH 为 /opt/homebrew/bin/mongosh，可通过 FLYENV_TEST_DBGATE_CACHE 指定此轮私有缓存。

- `cargo test --locked -p flyenv-application --test mongodb_dbgate -- --ignored --nocapture`。首轮安装、登录和关停 39.40 秒。另一轮手动连接实际查库 71.17 秒。其后验证受限配置、全部端口占用、保留根脚本及重开，66.24 秒，Mongo 62703、DbGate 3001、PID 55144。独立复跑最终权限及全流程 45.20 秒，均退出 0。
- `python3 tests/ui/verify-mongodb-dbgate.py --mongod /opt/homebrew/opt/mongodb-community@8.2/bin/mongod --node /opt/local/bin/node --screenshots-dir OUTPUT`，退出 0。第一次使用了系统旧 Rust，第二轮排队编译超过窗口等待时间，另一次未等异步扫描出现。修正测试环境的 PATH 和等待后正常窗口通过。
- `cargo test --locked -p flyenv-core -p flyenv-redis -p flyenv-mongodb --lib`、`nsh test tests/ui/RedisCommander.test.tsx --target macos`、项目 TypeScript 检查、wire 正反例、运行时架构检查、所改 crate 的 Clippy 均退出 0。
