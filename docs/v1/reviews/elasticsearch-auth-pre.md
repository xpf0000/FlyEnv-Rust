# Elasticsearch 认证与 TLS 基线

固定原版 `c39c72d` 通过 `ES_PATH_CONF` 启动用户所选发行的实际配置，保留 Elasticsearch 自己的证书、认证和首次启动行为。当前 Rust 的首段只允许用户显式启用私有回环开发配置。受保护模式需保留这个边界，独立验证证书信任、身份、健康状态、退出和密钥生命周期。[服务前审](elasticsearch-service-pre.md)

macOS arm64 实测 9.4.4。仅复制发行的代码和附带 JDK，隔离生成短时 CA、带回环 SAN 的节点证书和文件域测试账户。真实 `elasticsearch-users` 从标准输入接收一次性口令，口令未出现在参数、账户文件明文或应用日志。外部安装的配置、数据、日志、插件和证书未复制。HTTPS 端口 51776，transport TLS 51777。两个启动器与真实 JVM 分别为 93419/93449、94658/94673。显式受信的 HTTPS 能核对 `X-Elastic-Product`、JVM PID 与集群健康。系统信任上下文拒绝该私有 CA，匿名和错误口令各返回 401，transport 端口完成经证书验证的 TLS 握手。写入的索引在重开后可读，两次退出均回收两个 TCP 端口。[Elastic 的 TLS 配置项](https://www.elastic.co/docs/reference/elasticsearch/configuration-reference/security-settings) · [文件域账户命令](https://www.elastic.co/docs/reference/elasticsearch/command-line-tools/users-command)

```sh
python3 tests/parity/verify-original-elasticsearch-auth.py \
  --distribution ELASTICSEARCH_8_19_19 ELASTICSEARCH_9_4_4
```

早期夹具缺少文件域空注册文件，真实 CLI 返回配置错误。加入私有 `users` 和 `users_roles` 后才能生成哈希记录。显式 X.509 CA 约束、密钥用途及签发者标识修正了严格客户端的证书拒绝，随后单版与两版实跑均通过。

8.19.19 的 Darwin aarch64 官方归档为 514,624,067 字节。断续传输中校验了每个实际字节区间，合并后的 SHA512 为 `f78d2ed61d50a5013636572ff9725a82cbeb954e763cb82d424fb6a2a3d6ba05bf3c872c7b5786531f9de5d6f0a303049c2d98e4e388170e55e7d1ccfae7a8e0`，与 Elastic 文件一致，通过核对后才解包。[Elastic 发布摘要](https://artifacts.elastic.co/downloads/elasticsearch/elasticsearch-8.19.19-darwin-aarch64.tar.gz.sha512)

| 本轮实际发行 | HTTPS / transport TLS | 两次启动的 launcher / JVM PID |
| --- | --- | --- |
| 8.19.19 | 62018 / 62019 | 14801 / 14864，16528 / 16545 |
| 9.4.4 | 62377 / 62378 | 16590 / 16604，16637 / 16651 |

双版测试退出 0。两个发行均拒绝未知 CA、匿名和错误密码，HTTPS 和 transport 均通过信任及实际 PID 核对，写入的认证索引在同版重开后可读。四个监听均已回收。为此次测试取得的 8.19.19 归档与解包目录已清理。Rust 受保护模式和输入界面继续按独立评审准入。
