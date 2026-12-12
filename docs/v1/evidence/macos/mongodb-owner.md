# MongoDB 正常后端的服务与文件

macOS arm64，已安装的 Homebrew mongod 7.0.34 和 8.2.9。从新的临时数据根运行正式 AppContext。安装列表和明确偏好之外，本次覆盖 mongodb.start/status/check/restart/stop、configRead/configSave/configDefault、logs/logClear 与文件定位所用的受管身份；AppKit 展示与 DbGate 另验。[原版前审](../../reviews/mongodb-pre.md)

| 实际验证 | 结果 |
| --- | --- |
| 安装目录、初次选择、应用重开 | 强制安装查询发现两个未放在 PATH 首位的实际 mongod，持久化明确选择。单元夹具保留相同版本的两个 bin，排除仅能输出 shell 版本的候选。 |
| 原版模板与真实文档写读 | 按 major.minor 生成 mongodb-X.Y.conf、mongodb-X.Y.log、data-X.Y，模块 PID 为 mongodb.pid。两套版本均使用新回环端口，真实 mongosh 执行 ping、向同名集合写入不同文档；每个版本退出并重开，分别读回 7.0 与 8.2。一个版本另经 restart 和再次读取，最后一个活动服务由 App shutdown 关停。 |
| 生命周期及损坏输入 | 私有 Unix socket 的内核 peer PID、监管子进程收据、mongodb.pid 和 MongoDB OP_MSG ping 均须确认。外部占用端口时保留原监听者。共享 PID 文件出现其他活进程的编号时，start 报 inUse 并保留标记和进程。运行中有效配置若被外部改成越界路径，restart 在停止前报错且保留同一 PID。另暂停本次受管 7.0 进程，在 restart 的 stopping 阶段换选 8.2 并恢复旧进程；迟到启动返回 superseded，旧进程正常退出，没有新 PID。 |
| 文件身份 | 旧版本 revision 无法覆盖新选择，旧日志 kind 无法清空新日志。数据库目录需要受管标记，现有未知目录、软链接及硬链接均保留原始字节并报错。未支持的 YAML 选项报告配置的行号。 |

运行 `cargo test --locked -p flyenv-application --test mongodb -- --ignored --test-threads=1`，3/3。环境变量 `FLYENV_TEST_MONGODB_7`、`FLYENV_TEST_MONGODB_8` 指向两个真实二进制，`FLYENV_TEST_MONGOSH=/opt/homebrew/bin/mongosh`、`FLYENV_TEST_MONGOSH_NODE=/opt/local/bin/node`。本机 mongosh 2.8.3 的包脚本引用了当前不存在的 Homebrew Node；显式使用已安装的 MacPorts Node 22.14.0 执行原版 mongosh 脚本。仓库测试单独为客户端设置私有 HOME/XDG，并关闭遥测。未安装软件或改动现有数据库、服务和包管理器全局配置。

启动使用选中且重新确认过的 mongod，以固定模块日志/PID、受管数据路径和解析过的私有配置前台运行。首段接受 storage.dbPath、systemLog.destination/logAppend、net.port/bindIp/ipv6；限制到实际受管文件与回环。YAML 用户文档保留原始字节和评论，运行快照独立生成。Linux/Windows 的实际运行、认证、复制集及其他 MongoDB 配置选项、Brew tap / 静态来源与 DbGate 面板单列。完整应用 Rust 测试、Wire 正反例、所改 crate 的 Clippy、MongoDB crate 的 ohmyrust audit 均已运行，叶 crate audit 100/100。

正常 App.tsx 两次启动也已通过。执行 `python3 tests/ui/verify-mongodb-service.py --mongod /opt/homebrew/opt/mongodb-community@7.0/bin/mongod --mongod /opt/homebrew/opt/mongodb-community@8.2/bin/mongod --node /opt/local/bin/node --mongosh /opt/homebrew/bin/mongosh --screenshots-dir /tmp/flyenv-mongodb-production`，在公共原文编辑器写入两个非特权端口（58625、58626），检查落盘字节，从服务表启停。两版分别经 mongosh 写入同一集合及键，项目重开后均恢复各自的值。实际日志文件含 Waiting for connections，NSH 阅读器含对应文件首屏的事件编号。[7.0 服务](mongodb-7.0-service.png) · [8.2 服务](mongodb-8.2-service.png)

## 签名包中的原生配置导入与双版本数据

2026-12-12，macOS arm64 签名预检 `eae1a62`。从 MongoDB 页面选择现有 Homebrew 7.0.34 和 8.2.9，分别通过实际 AppKit Open 面板导入各自的私有 YAML。导入后原配置逐字一致；明确按 Save 后才以导入的字节保存，导入源保持。两个版本使用独立的回环端口和数据目录。对应 MongoDB 日志出现 `Waiting for connections`，原生日志页可定位该版本的日志。

真实 mongosh 在同一连接上核对服务器 PID、完整版本、配置端口、回环地址及数据目录，然后才向同名集合写入各自的值。首次通过的回环端口为 60389、60390。重开保留 8.2.9 选择并读回其数据，运行时另一版本不能启动。停止 8.2.9 后启动 7.0.34，读回它的值。正常退出后所有受测 PID、PID 文件及监听均回收。[签名包记录](release-preflight-eae1a62.md)

7.0.34 运行期间，从原生 Open 面板导入改指向夹具内另一空目录的草稿并尝试保存。窗口报告 MongoDB 需要其分配的数据和日志文件，有效配置逐字一致，PID 60417 继续返回原数据。通过原生确认重新载入磁盘配置后，导入并保存合法的新端口。应用把服务从 60884 迁至 60886，新 PID 60452 读取原数据，旧 PID 和旧监听均回收。8.2.9 首次运行 PID 60477，端口 60885。换版及应用重开后分别从各自端口读回独立记录。最终脚本退出 0。

```sh
python3 tests/ui/verify-packaged-mongodb.py --app "$app" \
  --mongod /opt/homebrew/opt/mongodb-community@7.0/bin/mongod /opt/homebrew/opt/mongodb-community@8.2/bin/mongod \
  --mongosh /opt/homebrew/bin/mongosh --node /opt/local/bin/node
```

首轮的接入、配置、启动及协议写入通过，阅读器断言等待首屏以外的日志行而超时。按实际磁盘与虚拟渲染内容分别断言后，完整命令退出 0。尚未运行系统默认浏览器、特权安装、Linux 或 Windows。
