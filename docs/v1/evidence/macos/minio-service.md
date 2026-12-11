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

## 凭证取用和独立复跑

冻结的 `32057de` 在同两份发行版独立复跑通过，4.66 秒。端口 58142/58143 归同一私有实例，PID 34497 在候选失败后恢复为 34546，切到第二发行版为 34575，切回为 34647。两套对象均保留。

服务表在 Console 就绪后提供「复制用户名」和「复制密码」。原生宿主核对当前运行代次，并将一个值直接交给系统剪贴板。配置文档、普通模块请求、日志和通知均保持遮盖。复制读取已运行的配置快照。端口冲突使已保存的新密码暂未启用时，刷新后的运行代次仍提供可用于现有实例的旧密码。过期代次、停止与禁用 Console 都拒绝复制。

继续使用两套真实发行进行后端复验，端口 59700/59701，PID 36341、36463、36514、36588，正式测试 1/1 通过，5.44 秒。断言当前凭据与实际签名请求使用的值相同，失败重启后该值继续有效，旧代次和关闭 Console 请求失败。MinIO 和原生宿主的 Clippy 通过。

## 正常窗口和长路径回归

两套真实发行在同一私有应用根分别重开。窗口经过选择、编辑各自存储目录、保存原文配置、认证写入、版本日志、停止与重启。在 API 62825 和可选 Console 62826 读取两份持久对象。四次启动 PID 分别为 43041、43113、43239、43276。开启 Console 的页面能操作两个复制按钮，关闭 Console 的页面隐藏这两个按钮。两端口在结束后均回收。

首轮截图复现了私有路径过长时编辑按钮越出窗口。追加 AppKit 边界断言后在旧界面收到失败。收缩一行路径、保留两端并在悬浮时展示完整路径后，同两轮业务和编辑按钮边界均通过。故障中的测试磁盘一度等待进程释放，已卸载。夹具对临时卷繁忙改为短暂重试。系统剪贴板的实际写入及默认浏览器登录待验。

[运行页](minio-native-service.png) · [原文配置](minio-native-config.png) · [真实启动日志](minio-native-log.png)

## 原版服务页对照

在隔离 Electron 窗口渲染固定原版的 `Minio/Index.vue`、共用服务表和原版样式。使用两个实际二进制读取的发行身份，夹具选择 4 月版为运行项，配置同一 Console 端口。原版四个标签、版本选中标记、带编辑按钮的数据目录和运行时 Web 控件均通过断言。Web 控件读取夹具文件后发出 `http://127.0.0.1:62826/`，停机态保留目录并移除该控件。执行路径使用合成目录，覆盖服务内容区，旁栏由正常原生窗口另验。[原版窗口](original/minio/original-minio-service.png) · [原生正常窗口](minio-native-service.png)

两张图对应 1200×800 点。原版数据目录在表头行内，原生长路径使用独立行以保留按钮与悬浮提示。原版版本列在末尾省略，修正后的原生版本列从开头省略，保留此次两个发行号的区分字符。悬浮提示和辅助功能标签保留完整发行号与路径。原版还有版本库标签，该能力仍在清单。复制凭据是原生服务就绪后的操作。配置、日志同状态和独立视觉复核继续验收。

修正前，AppKit 夹具中 `RELEASE.2026-04-17T00-00-00Z` 的文字高度为 60 点。公共版本列修正后，宽窗和窄窗都低于 24 点，完整发行号仍可通过辅助功能读取。正常 MinIO 窗口用原有两版再跑，分别完成选版、存储目录、原文编辑、启动日志、签名对象写入与重启读回。这轮 API 59850、Console 59851，PID 8242 与 8305 属于 4 月版，PID 8436 与 8472 属于 6 月版。结束后两个端口已回收。服务图已替换为该轮实际窗口。配置与日志图沿用此前同版本实测。

```sh
python3 tests/parity/verify-original-renderer.py --views minio --minio-binaries MINIO_APRIL MINIO_JUNE --screenshots-dir OUTPUT
nsh test --target macos tests/ui/ServiceTable.test.tsx
python3 tests/ui/verify-minio.py --server MINIO_APRIL MINIO_JUNE --screenshots-dir OUTPUT
```

本段覆盖原文配置及私有目录的单机已安装服务。29 个常用字段的分组编辑器、静态下载/卸载和 Homebrew、已有外部存储的授权、任意第三方环境变量、证书、复制/集群、生产库跨版本、Windows 与 Linux 原生运行均需独立验证。
