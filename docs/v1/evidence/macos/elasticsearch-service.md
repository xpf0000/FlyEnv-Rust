# Elasticsearch 本地开发服务

macOS arm64。两份已安装的正式 Elasticsearch 8.19.19 和 9.4.4 均带自己的 JDK。固定原版的入口、安装来源、配置和日志名称、历史修复及两次重开见[前置审查](../../reviews/elasticsearch-service-pre.md)。

## 私有运行和数据

新根的服务表显示两份真实安装。选择某一行并确认「启用本地开发模式」才为该安装创建工作目录。此模式允许本机其他应用匿名读写，HTTP 和 transport 均绑定 IPv4 回环，使用两个不同的非特权端口。配置、日志和索引按精确安装路径与完整版本隔开。登记记录绑定数据目录的设备和 inode。替换数据目录或将配置改为受保护状态会拒绝启动。其他安装尚未保存的草稿无法写入当前配置。

生产 AppContext 交替运行 8.19.19、9.4.4、8.19.19、9.4.4，验证返回的产品、真实版本、节点 process.id 与同一受管组内 JVM 的两个监听。两版各自写入、刷新并搜索一条带版本号的记录，停止后重开仍读回原值。另在第二版私有数据中放置错误的 _state 文件，真实新引擎退出。前一版本按已启动的工作快照恢复，原有索引可查。将目标 transport 端口占住时，保存后重启明确返回 listen，原 PID 仍在运行。所有测试结束后四个端口均关闭。

引擎读取私有工作快照、独立 HOME 与临时目录，使用发行的启动脚本、JDK、lib 和 modules。elasticsearch.yml 允许经过校验的单节点配置。jvm.options 可设置堆大小与处理器数，log4j2.properties 可修改私有文件 appender 的日志级别。未支持的配置在保存和启动预检时给出错误。常规日志显示真实 elasticsearch.log，另外三个固定日志名称在后端可分别返回缺失状态。私有配置关闭 GeoIP 下载与 ML。测试将磁盘余量保护明确设为 256、192、128 MiB，应用模板沿用引擎的默认阈值。

```sh
FLYENV_TEST_ELASTICSEARCH_BINS=/path/to/8.19.19/bin/elasticsearch:/path/to/9.4.4/bin/elasticsearch \
cargo test -p flyenv-application --test elasticsearch_service -- --ignored --nocapture
cargo test -p flyenv-elasticsearch --lib
cargo clippy -p flyenv-elasticsearch --all-targets -- -D warnings
```

真实双版 AppContext 用例通过，耗时 108.49 秒。独立文件身份回归替换启动脚本、附带的 Java、引擎主 JAR 和可选原生启动器，旧探测全部失效。静态版本库下载/卸载、TLS 与初次凭据登记、受保护集群管理、外部索引导入和跨平台实机验证仍待后续。原版未选版本时转到版本库，本段新根从可实际选择版本的服务表进入。
