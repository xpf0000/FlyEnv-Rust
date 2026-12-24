# MariaDB 独立后审 · macOS arm64

Reviewer /root/post。依据单模块 Goal §5.6 和[前审](mariadb-pre.md)，比对相邻 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、9cab0963 至 6ff8c94b 的生产差异、修订 d712da1d0d05abea328713f0654d379d588f4487 和随目标提交的测试。独立复核源码、断言、[工程命令及结果](../evidence/macos/mariadb.md)、[实机 SQL](../evidence/macos/mariadb-management.md)、[实窗记录和截图](../evidence/macos/mariadb-ui/README.md)。本 reviewer 未另启服务或窗口。仅审此次 MariaDB 与受影响的共用路径。

## 发现和复核

- 高优先级，6ff8c94b 复用管理抽屉后停服、保存说明、改密确认写死 MySQL。对照原版 Mysql/Manage/index.vue 和 setPassword.vue 的 typeFlag，d712da1d 改为按 family 传 engine。57252 的停服抽屉显示 MariaDB，57265 的中文深色 800×700 断言检查说明、确认里的 MariaDB 和目标 root，取消后 PID 不变且无记录，确认后换 PID 并恢复查询。旧 toast 图只证明错误层级和关闭。PHP 的 503 提示也已改为中性名称，旧完整模板仍可识别，手改内容不被覆盖。关闭。
- 首版删除了运行 socket 信息，选中行和运行实例不同时无法核对连接。修订按服务代次挂载、卸载时丢弃迟到结果，documentTarget 指定运行 bin 取活动端点。复核 11.8 运行、12.3 选中的截图和 C3 实测，外部改文件后无 bin 查询返回下一次启动地址。关闭。
- MacPorts 缺 share 时，原版 Mysql/MacPortsResources.ts 复制资源。修订在私有初始化目录临时链接 bin、share 和可用的 lib，直接使用系统资源，避免复制未完成即启动。缺目录时报错，初始化失败不发布数据目录，临时视图随 staging 清除。P5 仅覆盖目录夹具，未在 MacPorts 服务器上验证初始化。按该限度接受。
- 原版 Electron 只读夹具和新版 AppKit 1200×800 英文浅色均为 12.3.2 运行、11.8.8 停止。抽查 service、manage、add 三组图。右侧五页、工具顺序、85% 抽屉、空表、600 点建库表单、空用户名和默认选项对应。原版左侧留白不用于评价侧栏。新版保留真实 PATH 勾选和运行地址，公共表单较矮，有首项焦点框，无必填星号，确认文案为 Confirm，校验仍在。接受这些适配。原版别名错误、热重载窗口及旧日志探针失败均保留在证据中，以修复后无重载场次为准。

## 七项结论

| 行为 | 可能误判与核验 | 结论 |
| --- | --- | --- |
| mariadb.entry | 仅有版本行不能证明操作目标。正式侧栏、五页、行菜单、切换和日志经 family 57293、57347 核对 SQL 版本、目录、端口和 PID。占用目标端口保留旧实例和数据，释放后直接切换。56889 验证抽屉与服务页的单条顶层错误及关闭。 | 通过 |
| mariadb.packages | 对照 Mariadb/index.ts 的 brewinfo、portinfo。P1 实查版本和已安装状态，10.5 下限仅限 port。P2 私有 port 校验未确认拒绝、成对 clean/install 与失败码。57074 模拟 brew，真实 PTY 离页重挂、装卸、刷新、失败、取消，运行实例 PID 保持。未改系统软件，真实本地索引有过期提醒。 | 通过 |
| mariadb.common | 13 个常用字段按 MariaDB 策略启用。检查双节、注释和带空格路径，非法路径拒绝。两个系列的实际配置、SQL 读回与运行中修改 max_connections 后换 PID 生效均有证据。普通默认 /tmp/mysql.sock 和维护时私有端点分开。 | 通过 |
| mariadb.accounts | 7e39c2da 的 10.10.1 校对边界按引擎分开。实窗选择 uca1400 后 SQL 回读。DB-ACCOUNT.1–4 覆盖授权范围、反斜杠、撤权清理、持久化和链接保护。记录按模块和数据系列隔离，运行请求校验 bin、代次和活动端点。 | 通过 |
| mariadb.reset | 仅保存与重置分别以真实登录、PID 和重开查询判别。DB-RESET.1–2 包括普通账户、root、旧代拒绝。维护用私有 socket、关闭网络、验证新凭据，恢复失败走单独错误路径。未实机注入维护退出超时。 | 通过 |
| mariadb.backup | 对照 694e7ef8 的分库暂存和实例选择。同安装 mariadb-dump 用运行 socket 和私有凭据文件，避开 TCP 与证书参数。DB-BACKUP.1–3 核对部分成功、错密脱敏、不覆盖、权限和清理，原件导入新实例读回中文与 emoji。 | 通过 |
| mariadb.phpmyadmin | 取消和重试经 DB-SITE 复测。57368 真实下载后检查 host.json，PHP mysqli 读取生成配置并验证端口，手改保留，停服后拒绝连接。现有外部站走提示，未改系统 hosts，未验浏览器登录。 | 通过 |

旧清单 mysql-family.database-accounts 映射至 mariadb.accounts、mariadb.reset，mysql-family.logical-backup 映射至 mariadb.backup。两项同一目标的 MariaDB 范围均通过，不另计测试或行为数。

## 公共影响与决定

复核共享 wire、两品牌 PortQuery、DB-PAIR 和 AppKit 测试，MySQLManage.test.tsx 3/3，包括 10.10.0、10.10.1、异常版本、MySQL 8.4 对照和双节往返。MCP HTTP 的 mariadb_context_and_approved_stop 1/1。工程索引保留全仓 fmt 和 ohmyrust audit 的既有失败，不作全仓通过声明。

**APPROVED**。上述 macOS arm64 增量无未解决阻塞或高优先级问题。结论不延伸到 Linux、Windows、真实系统包变更、输入法候选窗或全量环境。

## Tomcat 查询分支对 mariadb.packages 的 L2 影响

本轮独立后审 /root/post，仅核对 macOS 的配方查询和普通搜索失败隔离。上文历史验收及原前审 /root/pre 的归属保持不变。本轮 /root/review 看到 VersionedSearch 工作区草案后才审查影响范围，不将该记录追溯为编写草案前的审查。

- 原版 c39c72df 的 Mariadb/index.ts 先登记 mariadb，Version.ts 的 brewSearch 在普通失败时保留该项。Rust 的 mysql-family 仍注册 IndependentVersions，新增枚举仅由 Tomcat 选择。brew.rs 的 MariaDB 名称限制、主配方预置、编号合并和部分失败处理保持不变，操作路径未改。
- 复核[对照记录](../evidence/macos/tomcat-brew-impact.md)、mariaBefore、coreL2 和 lintL2。逐一比较 b8ab77d7 对应的 1167 个受控文件，l2before 仅在 tests.rs 增加定向夹具，l2after 仅四个记录文件有差异，均与当前工作区逐字节一致。两轮定向夹具只差排版。基线 1/1，增量 catalog 45/45，lintL2 显示完成。
- 临时命令记录均显示仅搜得 mariadb@11.8 仍同时查询主配方和编号配方，返回两行。空结果和退出 7 时仍仅查主配方，后者保留一条 managerFailed，均无写命令。仅据模拟命令及源码确认本次影响，不重复计入历史实机包管理验收。未重跑业务，未签收 Tomcat 或其他模块。

PARITY module.mariadb mariadb.packages /root/post APPROVED f7657323b09b21dc4eabf6c87af552a12dacc359bf7e088c2df9d3a33a293de0
