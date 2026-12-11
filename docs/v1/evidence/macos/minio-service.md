# MinIO 已安装对象存储服务

固定原版 c39c72d 的 [行为与历史前审](../../reviews/minio-service-pre.md) 涵盖原版的目录选择、共用配置、完整 release、每版日志与可选控制台。

## 所有权与数据

普通用户选择已扫描的可执行文件。版本由该文件的完整 RELEASE banner 确认，启动前重新核对文件身份。每个 bin 的目录选择写进私有 storage.json，目录收据绑定设备、inode 和 release。初始默认值为模块的 data，替换为相对名称时写到 volumes 的独立子目录。启动前拒绝接管未登记的非空目录、换过身份的目录、已有对象的其他 release、链接与覆盖现有存储的嵌套目录。选择另一行或停止程序后原盘与对象仍在。

首次创建 0700 模块根及 0600 配置文件。配置编辑、导入和另存界面遮盖 root 账号与口令。保留标记沿用已有值，明确写入新值才轮换相应凭证。支持 S3/Console 地址、浏览器开关、site 名称/注释以及 us-east-1。两版 S3 同时监听 IPv4 与 IPv6 回环，显式 Console 仅监听 IPv4。启用 Console 时，服务核对真实 PID 的套接字归属、健康检查、签名 ListBuckets 和 HTML 后发布运行状态及 URL；停机或关闭浏览器模式后 URL 为空。停止向已确权的进程发送 SIGINT。端口冲突在停止原进程前回报。候选程序早退后，旧运行计划和对象目录用于恢复并回报新 PID。

两条启动日志按 release 存储，过滤器在有界完整行上匹配配置中的账号、密码与已知字段。超长行和匹配行以固定说明代替。应用配置文件实际包含凭据，打开文件时由操作系统的用户权限控制。日志清空需核对读取时文件身份，外部轮转后拒绝旧确认。

## macOS arm64 正式后端

```sh
python3 tests/parity/verify-minio-service.py --server "$HOME"/Library/PhpWebStudy/app/minio-*/minio
python3 scripts/check-wire.py --write --self-test
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
python3 scripts/check-migration.py --original ../FlyEnv --self-test
cargo clippy --locked --offline -p flyenv-core -p flyenv-minio -p flyenv-meilisearch --all-targets -- -D warnings
cargo test --locked -p flyenv-core --test log_rotation --test config_exchange
cargo test --locked -p flyenv-core -p flyenv-minio --lib
```

以上检查退出 0。原版目录中仅读取两个程序文件。Rust 用例把两个自己的 S3 数据目录和凭据放入一次性稀疏卷，使用系统 sandbox-exec 限制网络为回环。两版分别为 RELEASE.2026-04-17T00-00-00Z (f48dbe77)、RELEASE.2026-06-18T00-00-00Z (3e61b1d3)。以正式 AppContext 路由启动的两版均完成签名建桶/PUT/GET；无签名及错签名返回 403。启用 Console、禁用 Console、三个候选回环端口冲突、具名组在另一版已运行时的拒绝、普通选行向其他非空数据版本切换的拒绝、候选启动实际 exit 41 后恢复并读取原对象、应用重开后独立读回两套同名桶对象均已验证。一轮 API 58796、Console 58797，首版 PID 7120，晚失败后恢复至 7175，另一版为 7230，重新切回首版为 7363。终止后两端口均回收。

候选测试进程向 stderr 输出合成口令并以 41 退出。正式日志只保留固定省略提示。替换同名日志后携旧 cursor 清空返回 conflict，新内容逐字节保持。独立 writer 用例还覆盖轮转后续写新文件、拒绝经符号链接写到另一文件，以及横跨缓冲的超长未终止敏感行。既有 Meilisearch 的两个真实版本 1.51.0/1.24.0 使用同一输出过滤器，实际索引及凭证回归 1/1 通过。Wire 覆盖 39 个 DTO/枚举及 72 条模块操作。

本段覆盖原文配置及私有目录的单机已安装服务。29 个常用字段的分组编辑器、静态下载/卸载和 Homebrew、已有外部存储的授权、任意第三方环境变量、证书、复制/集群、生产库跨版本、Windows 与 Linux 原生运行均需独立验证。
