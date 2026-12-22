# Neo4j 外部安装与启动组版本路由

macOS 15.0.1 arm64，原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。NEO2、NEO3、NEO4、NEO5、NEO6 的增量检查。测试用官方 Community 5.26.35 归档，SHA-256 见[首次实机](neo4j.md)。本次用 curl 从 dist.neo4j.org 取得 139818853 字节并校验。仅作测试输入，不计为产品冷下载。JDK 为本机 Oracle 21.0.2。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export FLYENV_TEST_NEO4J_JDK="$(/usr/libexec/java_home -v 21)"
export FLYENV_TEST_NEO4J_ARCHIVE=/path/to/neo4j-community-5.26.35-unix.tar.gz
cargo test --locked -p flyenv-application --test neo4j_consumers -- --ignored --nocapture
```

[实机测试](../../../../crates/application/tests/neo4j_consumers.rs) 以 AppContext 的正式路由连接实际进程。两个同版本安装使用带空格的不同路径。启动组持久化第一个安装，页面偏好指向第二个。读取组成员后直接请求 `startVersion` 和 `stopVersion`，对应 `src/components/ServiceManager/Installations.ts` 和 `ModuleInstalledItem.ts` 的指定版本分支。这里没有点击启动组或托盘。

按原版 `src/fork/module/Neo4j/{contract,index}.ts` 生成安装路径对应的实例键和四个目录设置。首轮由真实数据库写入标记，离线后恢复四项旧配置，保留备份并复制回原路径。第二轮在新 AppContext 先占用 Bolt 端口，再释放重试，检查既有数据、原配置、单条 run 补项和备份配置。这是同路径旧布局副本，未导入用户目录，也不证明跨目录重写、生效中的旧版安装或包管理器安装。

## 2026-12-22 实测

初版将旧布局直接置入未认领的根，`neo4j.scan` 报 `ownership`。按 ManagedDirectory 的边界把这个场景保留为负例，验证配置字节未变且无锁文件。正例先让应用扫描空根，再放入测试数据。没有伪造归属标记。

改夹具后命令退出 0，1 passed，59.74 秒。两轮均发现两套 Custom 5.26.35，均命中 community one，偏好保持 community two，错误目标停止返回 superseded。真实 JVM 40734、41233 先后占有 HTTP 58132、Bolt 58133，Web URL 与回环端口一致。Cypher Shell 在首轮创建并返回 52635，第二轮先因 Bolt 占用收到 port，再从副本读回 52635。两次 stopVersion 均 stopped，关闭后两个端口连接失败，旧配置内容保留且只追加一次 run。

## database.existing 独立建库

[外部建库测试](../../../../crates/application/tests/neo4j_existing.rs) 使用相同归档与上述环境变量。执行 `CARGO_TARGET_DIR="$PWD/target" cargo test --locked -p flyenv-application --test neo4j_existing -- --ignored --nocapture`。首次夹具在可变长的 `--nodes` 后放入库名，被官方工具解析为文件，报 File 'neo4j' doesn't exist。修正为默认库名，独立验证导入 1 节点、1 属性后重测通过，1 passed，55.20 秒。

在应用数据根尚不存在时，官方 neo4j-admin database import full 从 CSV 写入 offline-52635，另设私有初始口令，并核对数据库文件。应用只在扫描空根取得目录后才收到离线副本。测试比较整个副本的递归 SHA-256，随后仅在副本中替换四项绝对路径。通过正式 neo4j.start 和 neo4j.stop 启停，关闭并重开 AppContext，按持久化偏好再次启动。首轮观察到自动选择的服务 JVM 来自本机 OpenJDK 21.0.12.1，独立工具使用 Oracle 21.0.2。两轮认证 Cypher Shell 均只查询。每轮结束核对备份目录、文件名和内容摘要未变，端口已释放，两个 JVM 均已退出。此处不涉及产品自动导入目录或用户数据。

```text
preparedByApp=false first=true http=58690 bolt=58691 pid=45267 marker=offline-52635 readBack="offline-52635"
preparedByApp=false first=false http=58690 bolt=58691 pid=45548 marker=offline-52635 readBack="offline-52635"
```

### NEO5.database.guard 增量

原实测只验证静态副本。追加改名与替换后，f663bd2e 先失败于 `reading documents recreated the graph directory`。a22d786d 使用相同 neo4j_existing 命令，退出 0，71.69 秒。首次停止后移走 data，再调用 configRead 和 logs，未创建空目录。缺失、同名目录放置 precious、符号链接三种状态都返回 ownership，测试比较替代目录全树摘要和 Bolt 无监听。恢复原目录并重开后再次读回 offline-52635。两轮 JVM 47433、47943，HTTP 58931、Bolt 58932。识别范围是模块存活期已纳入启动计划的默认受管 data，不对自定义存储路径改写或对跨进程离线恢复永久锁定 inode。
