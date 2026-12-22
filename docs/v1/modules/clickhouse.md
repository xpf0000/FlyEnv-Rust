# ClickHouse

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，目标为 macOS。入口从 `src/render/components/ClickHouse/{Module.ts,aside.vue,Index.vue,Config.vue,Logs.vue,ChUiPanel.ts}` 追到 `src/fork/module/ClickHouse/{index.ts,chUI.ts,lifecycle.ts}`、`src/main/utils/ServerPath.ts` 和 MCP 消费者。

| 编号 | 继承行为及验收 |
| --- | --- |
| CH1 | 数据库组、排序 24、30 点图标与 5 点内边距。服务、版本、配置、日志按 Vue 的顺序转写，初次无选中版本时进入版本页。侧栏和托盘继承公共启停。服务表依次有版本、路径、备注、Env、Alias、服务、操作七列，只有运行时才出现 20 点 CH-UI 按钮，加载中禁用并替换图标。同一应用进程中重挂页保留任务。两种语言、两种主题、运行和停止均验收。 |
| CH2 | 仅 Static 及 ClickHouse Releases 官网，Homebrew 和 MacPorts 可发现已装软件。原版版本 API 以 stable 和 lts 标签提供 macOS 官方裸二进制。发布前核对标签、架构、SHA-256 及 `clickhouse --version`，使用私有缓存与原子落位。验证缓存损坏、断点取消、受管卸载、用户自定义目录、运行中与第三方安装保护。 |
| CH3 | 初始化 `config.xml`、`users.xml` 及各自 `.default`，配置页默认选择 `config.xml`。编辑器语法为 XML、隐藏共用命令区域、按路径切换。精确匹配旧 users 模板时修复缺 profiles 和 quotas，保留改过的内容。日志固定顺序 server、error、start-out、start-error、ch-ui-start-out、ch-ui-start-error，复用公共选中、打开、刷新、清空行为。 |
| CH4 | 正确的 `clickhouse server --config-file=…` 前台监管，默认 HTTP 8123、原生 TCP 9000、绑定回环。配置和数据延续模块范围，切版本核对进程和私有路径。真实 `/ping`、HTTP/原生 SQL、认证、重开、端口占用预检与失败清理。原版切换先停止旧版再启动新版，采用现有监管进程组。候选晚期失败后手动修正再启，验证读回原数据。独立旧库副本验证移走、替换、恢复。 |
| CH5 | 原版按需下载 CH-UI 官方预编译，同一 SQLite、YAML、连接名和动态 ClickHouse HTTP 端口，默认面板 3488。验证已运行时按进程和监听身份复用、进度与失败、跨页、外开及独立认证。先停 CH-UI 再切换数据库，停不掉时保留身份并阻断切换。上游 v2.35.0 的 `server` 绑定全部接口，验证 `desktop --host 127.0.0.1 --no-browser` 保留工作流及真实回环监听。发布件独立按需取得，并核对许可证。 |
| CH6 | 原版 MCP 通用版本、网络服务及配置和日志能力。原版没有 ClickHouse 凭据解析专用分支，也没有独立的 ClickHouse SQL MCP 页面。已联验其元数据、实际调度及失败。 |

历史包含 `37781ee9`、`5a950451`、`c56699c4`、`28d067b7`、`4040a7a1`、`7292e3a1`、`dc0a5996`、`e583eb43`、`bf931f98` 和 `559fdd56`。原版已删除的三个回归从 `885e2c2b^` 读取。

安装由模块传输持有至成功、失败或取消。ClickHouse 主进程和 CH-UI 各持有确切进程身份，辅助进程随模块关闭。文件变更的资源是私有配置和日志，预编译包删除与用户数据互不影响。进程未确认退出时保留原身份供重试。

## 单目标增量 · module.clickhouse

起点 a6cf9b53，生产冻结 873289da，探针 00e65e8c。macOS arm64。六项均有原实现，按 DELTA 处理，无新增模块。CLOSED 子项沿用 [c4f48a2a 实测](../evidence/macos/clickhouse.md) 的双语四页、真实面板认证与浏览器、缓存发布。核对变更后，只沿用未涉及的渲染、登录和受管发布逻辑。CH1/5 旧通知位置由顶部消息取代。CH2 发现沿用共享目录扫描，一律按退出码和品牌横幅判定。CH3/4 启动要求受管数据子目录、静态 XML 与受管用户源，拒绝不受检查的合并覆盖。保留两次启动之间更改受管路径的能力。CH6 已接真实 MCP，旧 W8 留项见新证据。

[增量证据](../evidence/macos/clickhouse/delta/README.md) · [行为](../migration/clickhouse.json) · [独立后审](../reviews/clickhouse-post.md)

## NOW

COMPLETE — ClickHouse macOS V1。CH1–CH6 全部 VERIFIED，[目标断言](../acceptance/module.clickhouse.json) 33/33，11 组不适用。生产冻结 873289da，最后专项测试 65ba3fa6。仅 macOS arm64 开发宿主。范围外的 Intel、其他平台、发行包和系统包实装均未验。到此停止。
