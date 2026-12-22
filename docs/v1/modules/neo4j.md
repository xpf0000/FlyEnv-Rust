# Neo4j

## NOW · COMPLETE — Neo4j macOS V1

2026-12-22，macOS 15.0.1 arm64，起点 92518ba5，最终生产 2111be14。固定 AppKit 开发宿主 SHA-256 以 3caffc79 开头，完整标识和复现命令见[本轮报告](../evidence/macos/neo4j/delta/README.md)。保留工作区原有未提交内容。

NEO1–6 全部 VERIFIED。6 个既有行为均有 DELTA，无整项 NEW 或整项 CLOSED。34 条断言通过，其中 33 条本轮核验，1 条卸载断言 CLOSED 沿用 2914ef44。10 类不适用。无活动工作包、目标阻塞或下一动作。未验 Intel、其他平台、签名发行版与真实包管理器安装。旧 localForage 绑定不自动导入。默认图目录身份保护限模块生命周期，外部自定义数据路径保留原义。

[行为和所有者](../migration/neo4j.json) · [断言索引](../acceptance/module.neo4j.json) · [独立后审](../reviews/neo4j-post.md) · [外部安装与旧库](../evidence/macos/neo4j-consumers.md) · [Java 绑定](../evidence/macos/neo4j-bindings.md)

## 原版范围

依据固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 macOS 实现。入口从 `src/render/components/Neo4j/{Module.ts,aside.vue,Index.vue,store.ts,controller.ts,Config.vue,Logs.vue}` 追至 `src/fork/module/Neo4j/{index,contract,start-command,startup}.ts`、`src/shared/neo4j-policy.ts` 和 Java 安装扫描。

| 编号 | 迁移行为与验收 |
| --- | --- |
| NEO1 | 数据库组、顺序 52。按 Vue 层级迁移 Service、Version、Configuration、Log，无安装进入 Static。服务表 Java 专栏位于备注之后、Env 之前，160 点宽，选择框名义 140 点、实测 134×24 点。停止时可选，启动/运行时锁定。版本不支持以原文提示，缺候选按钮跳到现有 Java 模块。运行后左工具槽出现 Browser，等待禁用。英 1200×800 浅色、中 900×800 深色对照。 |
| NEO2 | 原版只提供 Static 面板和官网 Deployment Center。发现自定义、现有 Homebrew/MacPorts 和 PATH。原版 FlyEnv 版本 API 对应官方 Community `neo4j-community-<version>-unix.tar.gz`。精确资产和同发布地址的 `.sha256`，受管解包保留 bin、lib、conf、附带许可。最低 5.23.0，先验证包内版本标识和脚本，再以对应 JDK 从正常入口运行。受管卸载和用户数据区独立。 |
| NEO3 | 原版 Java 策略为 5.23+ 的 5.x 使用 17/21，2025.01–09 使用 21，2025.10 及此后使用 21/25，默认推荐 21。展示列表按版本降序，自动推荐顺序与展示不同。绑定以 Neo4j 可执行身份持久化，候选来自共用 Java 发现。保存前验证当前候选，已运行版本不切换 JDK，处理安装删除、重新扫描、并发、重挂及恢复。 |
| NEO4 | 数据根按安装目录规范化路径 SHA-256 的前 16 位分开。初始化复制并保留上游 `neo4j.conf`，补原版目录设置，已有值保留，再读版本和端口。配置编辑器使用 ini，无内层卡头和共用命令，文档入口保留。固定版本默认目标通常未实际创建。日志真实顺序为 start-out、start-error、neo4j.log、debug.log，选中文件路径更换后重装组件。 |
| NEO5 | macOS 从绝对 `bin/neo4j console` 启动。明确 `JAVA_HOME`、`NEO4J_HOME`、`NEO4J_CONF`，Java bin、Neo4j bin、已同步 PATH 与系统目录依序去重。以私有监督进程与实际 Bolt/HTTP 验 READY，区分 shell、真实 JVM 及数据库文件。退出等待持久化，旧状态/端口属于其他安装时不误停。真实 Bolt 写读、独立目录和不同可执行版本、停止重开、占用和回收。 |
| NEO6 | Browser 根据当前运行实例的 HTTP 端口外开 `127.0.0.1`。首登录和改密码由 Neo4j 自带 Browser 处理。卸载使用官方目录的公用二次确认，回收确切 PID 并保留实例文件。固定原版未加入 Neo4j MCP 元数据，托盘及公共服务状态仍继承对应能力。 |

前审核对后纳入以下边界。暂时扫描失败、JDK 消失和无兼容候选时保留已持久化绑定。每次启动复验 JDK，停止已拥有实例不依赖 Java 安装仍可用。日志列表收到稳定路径后，若选中的 neo4j.log 仍存在则保持选中。停止按原版最长等待 120 秒并观察迟退子树，超时保留实际身份以重试。受管卸载前后复验目录身份并保留实例数据。浏览器仅指向实际归属的当前实例。

官方目录 mac/arm 与 mac/x86 实查各 74 条，范围 5.23.0 至 2026.11.0。使用发布地址附带的 64 位十六进制 `.sha256`，近期大归档 257,335,950 字节。macOS arm64 已使用官方 5.26.35 和本机 JDK 21 实验真实 Bolt、HTTP 和 TERM 迟退。 [原版双语四页](../evidence/macos/original/neo4j/README.md) · [独立前审](../reviews/neo4j-pre.md) · [官方程序复跑](../evidence/macos/neo4j-upstream.md)
