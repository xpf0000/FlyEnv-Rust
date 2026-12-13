# Neo4j macOS 实机验证

[NEO1–6 行为与验收](../../modules/neo4j.md) · [原版 Vue 和 32 张界面对照](original/neo4j/README.md) · [上游独立运行](neo4j-upstream.md)

macOS 15.0.1（24A348）arm64。两次 AppKit 命令均退出 0，留存英文浅色 1200×800 和中文深色 900×800 的八张空态截图，以及二十四张已安装态截图。归档仅保留选取后的诊断结果和实拍。[命令结果摘要](neo4j/appkit-results.txt)

## 官方安装、配置与实际查询

- 已装 Java 21.0.12.1 和 25.0.4.1 均通过 `java -version`。Neo4j Community 5.26.35 通过正常 Static 安装入口消费本地官方归档，并实际读取官方 `.sha256`。测试核对归档 139,818,853 字节、摘要 `974b2233bcfe9e7527dbe9aa2e4e5bb648f84156af55d8e986b946dcbb07822b`、受管安装收据里的 URL 与摘要，以及包内启动脚本、Cypher Shell 和许可证。该轮的归档传输使用缓存。[官方摘要](https://dist.neo4j.org/neo4j-community-5.26.35-unix.tar.gz.sha256) · [已安装 Static](neo4j/en-neo4j-version-static-installed.png)
- 两种窗口的无安装边界均进入 Static，只出现这一版本来源。服务表有八列，Java 在备注和环境变量之间，中文 900 点下固定右列遮住 Alias，文本树仍有该列。已安装时单配置页和四路日志按原版进入，日志默认选中 `neo4j.log`。Java 25 先于两个 Java 21 候选，兼容列表自动推荐 Java 21。测试用只报版本的 2025.10.0 行选中 Java 25，重开后恢复选择，5.22 行显示不支持。正式 5.26.35 的列表未提供 Java 25，启动、运行时点击正式行的 Java 选择器均未打开列表。所有服务与数据库断言均以官方 5.26.35 运行。[英文 Java 选择](neo4j/en-neo4j-java-dropdown.png) · [中文 Java 选择](neo4j/zh-neo4j-java-dropdown.png)
- 配置由程序从发行件初次生成并留用实例目录。上游模板已有 `server.directories.import=import`，初次读取仍保留这个值。测试经编辑器把所有使用的路径与端口限于私有夹具和 IPv4 回环，逐字核对保存结果。初次没有 `.default`，恢复默认按钮禁用。探针在同一私有配置目录临时提供 `.default`，经真实窗口编辑一行、保存、恢复编辑草稿、再保存，复读确认完整内容一致。开启服务前注入一次 Bolt 占用，正常 Service 入口返回错误，释放该端口后实际启动。[初始配置](neo4j/en-neo4j-config-initial.png) · [真实恢复后的配置](neo4j/en-neo4j-config.png)
- 从正常 Service 行启动，英文 JVM 54844 同时拥有 HTTP `127.0.0.1:49244` 与 Bolt `127.0.0.1:49245`，JVM 启动参数包含真发行目录、所选 Java 和私有配置目录。Bolt 写入值 `52635`，Bolt 与认证 HTTP 均读回同一值，未认证的 HTTP 事务请求返回 401。HTTP 根和 `/browser/` 可用。两种语言均实际点击 Browser；独立 CUA 浏览器读到两个新标签 `Neo4j Browser`，地址均为 `http://127.0.0.1:49244/browser/`。[英文运行](neo4j/en-neo4j-service-running.png) · [中文运行](neo4j/zh-neo4j-service-running.png)
- 英文窗口通过正常停止动作等待 JVM 退出并释放两个端口，Neo4j 自己的关闭日志耗时 11.410 秒。中文窗口在同一实例根重开为 JVM 55345，Bolt 和认证 HTTP 均再次读到 `52635`。通过中文 Static 的二次确认删除仍在运行的受管包，包目录确实消失，私有配置内容、已存在的非空图存储文件与日志均保留。宿主再次确认两个 JVM 和两个监听均已退出。[停止后](neo4j/en-neo4j-service-shutdown.png) · [运行中卸载](neo4j/zh-neo4j-uninstall-running.png)

## 界面实拍

| 状态 | 英文 | 中文 |
| --- | --- | --- |
| 无安装四页 | [Static](neo4j/en-neo4j-no-installation-default.png) · [服务](neo4j/en-neo4j-no-installation-service.png) · [配置](neo4j/en-neo4j-no-installation-config.png) · [日志](neo4j/en-neo4j-no-installation-log.png) | [Static](neo4j/zh-neo4j-no-installation-default.png) · [服务](neo4j/zh-neo4j-no-installation-service.png) · [配置](neo4j/zh-neo4j-no-installation-config.png) · [日志](neo4j/zh-neo4j-no-installation-log.png) |
| 服务和 Java | [停止](neo4j/en-neo4j-service-stopped.png) · [启动](neo4j/en-neo4j-service-starting.png) · [运行](neo4j/en-neo4j-service-running.png) · [Java](neo4j/en-neo4j-java-dropdown.png) | [停止](neo4j/zh-neo4j-service-stopped.png) · [启动](neo4j/zh-neo4j-service-starting.png) · [运行](neo4j/zh-neo4j-service-running.png) · [Java](neo4j/zh-neo4j-java-dropdown.png) |
| Static 与配置 | [Static](neo4j/en-neo4j-version-static.png) · [配置](neo4j/en-neo4j-config.png) | [Static](neo4j/zh-neo4j-version-static.png) · [配置](neo4j/zh-neo4j-config.png) |
| 四路日志 | [start-out](neo4j/en-neo4j-log-start-out.png) · [start-error](neo4j/en-neo4j-log-start-error.png) · [neo4j.log](neo4j/en-neo4j-log-neo4j.png) · [debug.log](neo4j/en-neo4j-log-debug.png) | [start-out](neo4j/zh-neo4j-log-start-out.png) · [start-error](neo4j/zh-neo4j-log-start-error.png) · [neo4j.log](neo4j/zh-neo4j-log-neo4j.png) · [debug.log](neo4j/zh-neo4j-log-debug.png) |

英文空日志、中文空服务和英文 Java 下拉与原版同尺寸对照。卡片边界、Java 列和 134×24 选择框位置接近原版。实际 JDK 路径长于原版夹具，原生弹层按路径加宽并受窗口边界约束。原版弹层有小三角并将箭头朝上，当前原生弹层使用向下箭头。首次运行中检查 `app.enabled()` 对 Select 外层 `testID` 仍为真，18 秒时该断言失败，当时 JVM 已监听两个私有端口。改用实际点击验证启动和运行中无法打开列表。原生 Select 外层的可达性状态需独立核对。Browser 请求过快，实拍只记录入口的实际运行态和外开结果，等待帧保留原版记录。

## 复跑命令

```sh
CARGO_TARGET_DIR=SHARED_TARGET CARGO_INCREMENTAL=0 \
  python3 -B tests/ui/verify-neo4j.py --empty-only --screenshots-dir EMPTY_OUTPUT
CARGO_TARGET_DIR=SHARED_TARGET CARGO_INCREMENTAL=0 \
  python3 -B tests/ui/verify-neo4j.py --skip-empty --archive NEO4J_ARCHIVE \
  --jdk JDK21_HOME --jdk25 JDK25_HOME --screenshots-dir OUTPUT
```

复跑所用的官方 5.26.35 归档、SHA-256 和直接运行命令见[上游验证](neo4j-upstream.md)。上表图和首次结果对应修补前的第三次完整 AppKit 运行。缺少兼容 Java 的跳转已由原版前置探针覆盖，本机存在 Java 21，真实新版入口的该状态留待无兼容 Java 的受控环境。Intel Mac、包冷传输和旧数据副本另留实机证据。

## Java properties 与私有 PID 回归

在已安装流程命令中加入 `--properties-regression`，修补后的双语 AppKit 整套验证退出 0。英文以 JVM 59739 同时运行 HTTP 50450 与 Bolt 50451，真实写读值 `52635`。经 Service 正常停止耗时 11.046 秒，并释放两个端口。

- 在编辑器保存 `internal.server.directories.pid_file : …`，指向临时测试根内、实例目录之外的位置。正常启动被拒绝，目标文件没有生成，HTTP 和 Bolt 均未监听。随后通过同一编辑器把 `server.directories.run` 改写为冒号语法，仍指向私有实例的 run 目录，并保存 `server.http.enabled : false`。[PID 路径拒绝](neo4j/en-neo4j-foreign-pid-rejected.png)
- 独立查询实际 JVM 的监听，仅有回环 Bolt 50451。Cypher 读回 `52635`，HTTP 50450 始终关闭。正常停止耗时 10.695 秒并回收该监听。经窗口恢复 HTTP/Bolt 配置后，中文以 JVM 60483 重开两个端口，两个协议均读回同一值。中文受管活卸载再次删除安装目录，保留私有配置、非空图存储文件与日志。宿主复查 JVM 和端口回收。[Bolt-only 停止终态](neo4j/en-properties-neo4j-service-shutdown.png) · [命令结果摘要](neo4j/appkit-properties-results.txt)

## 两代真实后端与监听

使用同一个正式 Rust provider 分别从官方缓存安装 5.26.35 和 2026.11.0。旧版由 Java 21 在含空格的私有目录运行。Calendar 由已验证的 Java 25 在含中文的私有目录运行，摘要为 `ad9ba8daaa74258e7d7d41e0dc82e388e90f802829ee1c7121bff370914188fb`。Calendar 夹具显式关闭其额外的 Fleet Discovery、Fleet Manager 和遥测。5.26.35 和仍使用旧路径解析的后续版本会改写非 ASCII 路径，启动前返回路径错误，防止找不到私有配置后使用默认监听。 [Calendar 官方摘要](https://dist.neo4j.org/neo4j-community-2026.11.0-unix.tar.gz.sha256) · [独立后审](../../reviews/neo4j-post.md)

两套 provider 首次拒绝转义键写入实例外 PID，然后启动实际 IPv4 HTTP 和通配 Bolt。正常 TERM 分别约为 11.69 和 11.36 秒。重开前将 HTTP 用冒号关闭、Bolt 改为仅 IPv6 回环，实际 Cypher 仍读回 `52635`。两代受管卸载均保留私有数据和新配置，IPv4 与 IPv6 监听全部释放，命令分别用时 130.43 和 181.81 秒，退出 0。另有 6 个配置、路径和 Java 版本策略单元用例通过。Calendar 的中英界面切换、冷归档传输和启动期确切 TERM 竞态仍没有原生运行证据。

```sh
FLYENV_TEST_NEO4J_ARCHIVE=NEO4J_5_ARCHIVE FLYENV_TEST_NEO4J_JDK=JDK21_HOME \
  cargo +stable test --offline --locked -p flyenv-neo4j --test live -- --ignored --nocapture
FLYENV_TEST_NEO4J_RELEASE=2026.11.0 FLYENV_TEST_NEO4J_ARCHIVE=CALENDAR_ARCHIVE \
  FLYENV_TEST_NEO4J_JDK=JDK25_HOME \
  cargo +stable test --offline --locked -p flyenv-neo4j --test live -- --ignored --nocapture
```
