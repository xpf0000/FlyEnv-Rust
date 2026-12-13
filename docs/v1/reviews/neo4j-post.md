# Neo4j macOS 独立后审

`rust_projects` 独立核对固定原版 Vue、Java 策略、进程历史修复及正式改动。`dotnet_review` 从正常 AppKit 页运行官方 Community 5.26.35，并归档 32 张基线图与两张配置回归图。两个复核者使用独立程序段和临时资料，外部真实数据库、JDK 和应用偏好仅作扫描或读取。[产品实测](../evidence/macos/neo4j.md) · [原版窗口](../evidence/macos/original/neo4j/README.md)

| 独立发现 | 修正与验证 |
| --- | --- |
| 官方启动器忽略原版传入的 `NEO4J_PID_FILE` | 以 `server.directories.run` 设置真正的私有 PID 位置。PID 候选、实际 JDK、Community 主类、两个完整路径参数和已拥有的进程组一起确认，两代官方主类都支持。正式服务读写私有 PID，应用与发行根分开。 |
| 无法判断归属时，早退路径可能强制结束需要落盘的 JVM | 使用私有进程组与 macOS 进程参数定位真正 JVM，再发 TERM，继续观察已登记的进程组。JVM 在信号前自行退出时回到原组回收，超过原版预算保留停止状态。真实旧版、新版和 AppKit 均观察过超过十秒的正常停机。精确 TERM 竞态仍只完成代码路径复审。 |
| Java 查找嵌套占用全局扫描预算 | Neo4j 在自己的扫描许可内辨认 launcher 与发行 JAR，Java 查询由原有注册器独立执行。真正运行前复用版本缓存验证 launcher 与实际 JDK。手动刷新候选通过共享刷新入口。Java 临时无法发现保留曾保存的绑定，已受管删除时按包身份回收关联。外部同路径重挂和双冷扫压力尚待专项复跑。 |
| 冒号、空白、转义和续行会让旧预检与官方配置解释不同 | 应用读取 Java Properties 语法并采用明确 UTF-8。用同状态 AppKit 编辑实例外 PID 覆盖后启动被拒绝。冒号禁用 HTTP 后只有 Bolt 监听，实际查询原值成功。拒绝冲突的私有 PID 设置。 |
| 只有 IPv4 检查会误解部分通配或 IPv6 绑定 | 读取真实配置端点及默认监听主机，检查归属到匹配地址的 TCP 连接。自定义地址发布的浏览器入口按实际运行快照确认。 |
| 旧版官方路径解析会将非 ASCII 目录改写为另外的目录 | 5.26.35 及 2026.10.1 的官方解析仍存在，真实旧版错误目录导致找不到配置。启动前明确拒绝会被改写的目录，2026.11.0 的官方修复保留普通 UTF-8 路径。独立验证新版两条中文完整进程参数、真实私有监听、HTTP、Cypher 和 11.23 秒停止。 [旧版官方解析](https://github.com/neo4j/neo4j/blob/2026.10.1/community/configuration/src/main/java/org/neo4j/configuration/SettingValueParsers.java) · [新版官方解析](https://github.com/neo4j/neo4j/blob/2026.11.0/community/configuration/src/main/java/org/neo4j/configuration/SettingValueParsers.java) |

## 组件与窗口复核

按英 1200 点浅色和中 900 点深色核对四个主标签、八列表、Java 列、运行入口、配置单文件、四种日志及移除。中文较窄窗口的 Alias 和右边固定列与原版同状态对齐。真实路径使候选弹层更宽，原生箭头打开时未翻转且弹层无三角，服务表的原生等待 glyph、冻结列阴影和编辑器当前行属公共 UI 差异。缺 Java 导向按钮的新版原生配对画面、快速成功时的 Browser 等待画面、横滚后固定列命中仍待补。已从浏览器只读核实两次真实点击均打开 `Neo4j Browser`。原版的独立 prompt 使用可控状态显示这些枝节。

受管卸载两语言使用实际数据库，复查配置、日志和索引留存。外部包管理器安装、历史用户目录迁入、真实托盘和 Intel Mac 仍待联验。原版 Neo4j 没有 MCP 生命周期注册。
