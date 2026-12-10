# MongoDB 正常入口首段独立后审

审查 6bab664、a55d871 的 MongoDB provider、受管数据和 PID、原生模块页面，按 9ce887e 前审对照 c39c72d 的源码、原版两版实库参数和修复记录。macOS arm64 的已安装版本、原文配置、日志、服务和数据持久化通过。

- 冻结源码，私有 FLYENV_POC_HOME，运行 `cargo test --locked -p flyenv-application --test mongodb -- --ignored --test-threads=1`，3/3，10.99 秒。用实际 7.0.34 与 8.2.9 的 mongod、mongosh 2.8.3 和 MacPorts Node 22.14.0。覆盖配置选定与实际启动绑定、文件及 PID 归属、占用端口、数据分离、默认/日志和失效目标。运行中写入无效配置再重启保留原服务；停止阶段改变版本选择会使迟到重启失效。该轮结束后自有服务全部退出。
- 独立从两个正常 App.tsx 窗口运行 `python3 tests/ui/verify-mongodb-service.py --mongod /opt/homebrew/opt/mongodb-community@7.0/bin/mongod --mongod /opt/homebrew/opt/mongodb-community@8.2/bin/mongod --node /opt/local/bin/node --mongosh /opt/homebrew/bin/mongosh --screenshots-dir /tmp/flyenv-mongo-independent-screens`，退出 0。公共配置编辑器保存不同端口 59304/59305，两次真实协议写入/重开查回同键不同记录，日志视图按磁盘首屏事件核验。查看 `/tmp/flyenv-mongodb-production` 内两张交付图并比对仓库 PNG，7.0.34 和 8.2.9 当次运行高亮行与唯一可停止的行均正确。
- 结论限 macOS 和实际覆盖的受管回环 YAML 子集。Windows 停止、Linux 真机、其他配置选项、版本渠道和 DbGate 有各自单独的验证范围。[产品证据和图片](../evidence/macos/mongodb-owner.md) · [前审](mongodb-pre.md)

追踪条目 `mongodb.installed-and-service`。本次独立审查人 ui_pre。
