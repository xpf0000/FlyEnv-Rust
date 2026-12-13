# Neo4j Community 5.26.35 macOS 原版启动行为复跑

官方归档 139,818,853 字节，SHA-256 为 `974b2233bcfe9e7527dbe9aa2e4e5bb648f84156af55d8e986b946dcbb07822b`。macOS 15.0.1 arm64 使用本机已有 OpenJDK 21.0.12.1，官方 `bin/neo4j version` 报 `neo4j 5.26.35`。 [官方归档](https://dist.neo4j.org/neo4j-community-5.26.35-unix.tar.gz) · [官方摘要](https://dist.neo4j.org/neo4j-community-5.26.35-unix.tar.gz.sha256)

```sh
python3 -B tests/ui/verify-neo4j-upstream.py --archive ARCHIVE --jdk JAVA_HOME --output OUTPUT
```

两次从原版 macOS 启动入口的实际命令 `bin/neo4j console` 使用同一私有数据根。launcher 和实际 JVM 身份分开，进程表和本机监听证实 HTTP 和 Bolt 端口属于对应 JVM。HTTP 可达，未认证事务返回 401。通过发行件的 Cypher Shell 写入值 52635，重启后在相同数据库读回。两次向已确认 JVM 发送 TERM 后分别约 10.9 秒及 10.8 秒才停止，两个端口均释放。这验证了旧十秒等待不足的情况。

测试账号由上游工具初始化在临时数据库，配置、认证、日志和数据始终在探针目录。实际运行未通过 FlyEnv-Rust 窗口，当前用于建立上游工作流依据。
