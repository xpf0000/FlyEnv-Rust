# Temporal 和 Temporal CLI

依据 macOS 原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `src/render/components/{Temporal,TemporalCli}`、`src/fork/module/{Temporal,TemporalCli}`、公共 Service、VersionManager、Conf、Log 和 MCP 元数据。[原版 40 张实拍、布局与调用顺序](../evidence/macos/original/temporal/README.md)

| 编号 | 迁移行为与验收 |
| --- | --- |
| TM1 | 服务治理组，顺序 50、51，沿用 28 点图标及 5 点内边距。按组件逐段迁移两个 `Index.vue`，保留 Service、Version、Configuration、Log 四页和 Service 七列。没有版本时进入 Static。核对侧栏、托盘、英文浅色 1200×800、中文深色 900×800 及原版空表。 |
| TM2 | 两个 VersionManager 只显示 Static 与各自 GitHub Releases 链接。复用公共发现环境、目录和版本缓存，分辨 `temporal-server` 与 `temporal`，包括自定义目录和原版的 Homebrew/MacPorts 已安装来源。原版版本 API 对应官方预编译，安装前绑定精确 tag、资产、SHA-256 及架构。原子发布前校验实际身份，复查取消、缓存、安装标记、损坏重试及卸载保护。 |
| TM3 | Temporal 配置按 Server / UI 切换版本 YAML 和独立 UI YAML，各有 default，隐藏公共命令。日志依次 server-out、server-error、ui-out、ui-error，前两项随选中版本变化，若原选项消失回到第一条。CLI 直接挂一个 conf 编辑器及一个 stdout 日志，无内层选择器，stderr 仍在通用日志能力中。初始化仅发生在缺失时，保留原文档链接、编辑/保存、重置与公共底栏。选择器按原版重新绑定文件，避免把迟到响应显示到当前文件。 |
| TM4 | CLI 用绝对二进制执行 `server start-dev`。conf 对每行按第一个等号切开、修剪、跳过空项和注释、保留原顺序和余下等号。各版本独立配置，共用 CLI 私有 `data/dev.db`。验证真实 gRPC namespace 和 workflow、SQLite 重开、自定义端口、占用时的失败和回收。运行时显示 36×26 绿色入口，按当前配置端口外开内置 Web UI，无独立安装或 Loading。 |
| TM5 | Server 绝对 `--config-file <路径> start`，保留 SQLite 双库和原版 YAML。已受管 CLI 可用时异步重试创建 default namespace，目标限定本模块当前代次及其实际回环 gRPC 监听。CLI 缺失或初始化失败保留 Server 独立状态和日志。实际启动、真实查询、工作流留存、两进程自定义端口共存及冲突后重试。 |
| TM6 | Temporal 仅运行时显示 40×32 Web UI 按钮，保留忙、失败色与重试。验证首次从官方按需下载、重复使用、独立 `-r <模块根> -c config -e temporal-ui start`、专属 stdout/stderr、监听身份确认后外开、端口失败与恢复。伴随进程先停，停止失败保留身份并阻断父停止或切换。 |
| TM7 | 原版两模块均提供 MCP 通用 lifecycle、queryable、installable 与文件枚举。按 W8 联验相同的公开调度，不新增 Temporal Cloud 和工作流管理界面。旧数据复制、Intel Mac、真实系统菜单和应用退出后的回收分别留证。 |

历史回归包括 `60aee3f9`、`88757255`、`9786e053`、`b33b8c59` 的绝对路径与 argv，`9a3c1507`、`d713dc4b`、`e583eb43` 的文件加载，`734ea8f6`、`736fedf3`、`0692031e`、`d3c26164`、`730f0e25` 的 UI 状态，及 `0dbdbe08`、`f84aed13`、`1a276797` 的回收。历史脚本从 `885e2c2b^` 追溯。

两个模块分别持有安装传输、配置与进程。取消或失败只清理本次未发布归档与本实例资源。伴随进程独立持有至实际退出。卸载保留两套各自的用户配置和 SQLite 数据。未经确认的活进程、当前代次变更及外部端口不允许被当作本实例处理。

前审核对后纳入下列断言。

- TM2 和 TM6 分别检查 `app=temporal`、`app=temporal-cli` 及 `temporalio/ui-server`。两主模块按所选版本取官方包，Temporal CLI 原版目录首项 1.10.4 和 GitHub latest 1.10.2 确有差异。独立 UI 才使用上游 latest 元数据并绑定选中资产。发行记录核对三份 MIT 许可证及上游通知。
- TM3 将原版初始化 IPC 的进度 200 与终态区分，ENOENT 走普通初始化。Temporal 首次展示 Server；无选中版本仍保留 UI 两路日志。日志验证缺失和零字节两种状态。
- TM4 和 TM5 核默认回环 gRPC 7233、HTTP 7243 及 UI 8233 的冲突。Server 的额外 RPC、成员及 pprof 监听纳入真机观察。Server namespace 最多尝试三次，已存在视为成功，每次锁定实际运行代次及 gRPC。
- TM6 对照原版逐步检查 `uiServerInfo → fetchUiLatest → installUiLatest → startUiServer`，已安装跳过下载。验收跨子页重复操作、下载与启动等待、失败后重试、缺实际 PID 或监听时不外开。
