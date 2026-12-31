# Temporal 和 Temporal CLI

2026-12-31 按[服务治理分组](../reviews/governance-pre.md)复核正式入口。[Temporal 实测](../evidence/macos/service-governance/temporal/checks.md) · [双向记录](../evidence/macos/service-governance/temporal/parity.md) · [Temporal CLI 实测](../evidence/macos/service-governance/temporal-cli/checks.md) · [双向记录](../evidence/macos/service-governance/temporal-cli/parity.md)。旧验收的目录、版本快照和未验项以[本轮范围](../evidence/macos/service-governance/README.md)为准。

依据 macOS 原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `src/render/components/{Temporal,TemporalCli}`、`src/fork/module/{Temporal,TemporalCli}`、公共 Service、VersionManager、Conf、Log 和 MCP 元数据。[原版 40 张实拍、布局与调用顺序](../evidence/macos/original/temporal/README.md)

| 编号 | 迁移行为与验收 |
| --- | --- |
| TM1 | 服务治理组，顺序 50、51，沿用 28 点图标及 5 点内边距。按组件逐段迁移两个 `Index.vue`，保留 Service、Version、Configuration、Log 四页和 Service 七列。没有版本时进入 Static。核对侧栏、托盘、英文浅色 1200×800、中文深色 900×800 及原版空表。 |
| TM2 | 两个 VersionManager 只显示 Static 与各自 GitHub Releases 链接。复用公共发现环境、目录和版本缓存，分辨 `temporal-server` 与 `temporal`，包括自定义目录和原版的 Homebrew/MacPorts 已安装来源。原版版本 API 对应官方预编译，安装前绑定精确 tag、资产及架构，记录本地归档摘要。原子发布前校验实际身份，复查取消、缓存、安装标记、损坏重试及卸载保护。 |
| TM3 | Temporal 配置按 Server / UI 切换版本 YAML 和独立 UI YAML，各有 default，隐藏公共命令。日志依次 server-out、server-error、ui-out、ui-error，前两项随选中版本变化，若原选项消失回到第一条。CLI 直接挂一个 conf 编辑器及一个 stdout 日志，无内层选择器，stderr 仍在通用日志能力中。初始化仅发生在缺失时，保留原文档链接、编辑/保存、重置与公共底栏。选择器按原版重新绑定文件，避免把迟到响应显示到当前文件。 |
| TM4 | CLI 用绝对二进制执行 `server start-dev`。conf 对每行按第一个等号切开、修剪、跳过空项和注释、保留原顺序和余下等号。各版本独立配置，共用 CLI 私有 `data/dev.db`。验证真实 gRPC namespace 和 workflow、SQLite 重开、自定义端口、占用时的失败和回收。原版运行时显示 36×26 绿色入口，新版沿用公共 32×32 点击框及居中 20 点图标，按当前配置端口外开内置 Web UI，无独立安装或 Loading。 |
| TM5 | Server 绝对 `--config-file <路径> start`，保留 SQLite 双库和原版 YAML。可验证的 CLI 可用时按目录名逆字典序选择，异步重试创建 default namespace，目标限定本模块当前代次及其实际回环 gRPC 监听。CLI 缺失或初始化失败保留 Server 独立状态和日志。实际启动、真实查询、工作流留存、两进程自定义端口共存及冲突后重试。 |
| TM6 | Temporal 仅运行时显示 Web UI 按钮，原版实际点击框 40×26，新版按公共面板规范使用居中图标和 32×32 点击框，保留忙、失败色与重试。验证首次从官方按需下载、重复使用、独立 `-r <模块根> -c config -e temporal-ui start`、专属 stdout/stderr、监听身份确认后外开、端口失败与恢复。伴随进程先停，停止失败保留身份并阻断父停止或切换。 |
| TM7 | 仅复用已核对程序和进程身份的独立 UI。原版 uiOnly 是内部回收操作。重新打开、停止父服务、切换版本或退出应用时按 Panel::retire 与 stop_panel 的调用关系确认回收。超时保留原 PID 供重试。两个入口的启动组、托盘、MCP 与显隐按各自消费者条目核对。 |

历史回归包括 `60aee3f9`、`88757255`、`9786e053`、`b33b8c59` 的绝对路径与 argv，`9a3c1507`、`d713dc4b`、`e583eb43` 的文件加载，`734ea8f6`、`736fedf3`、`0692031e`、`d3c26164`、`730f0e25` 的 UI 状态，及 `0dbdbe08`、`f84aed13`、`1a276797` 的回收。历史脚本从 `885e2c2b^` 追溯。

两个模块分别持有安装传输、配置与进程。取消或失败只清理本次未发布归档与本实例资源。伴随进程独立持有至实际退出。卸载保留两套各自的用户配置和 SQLite 数据。未经确认的活进程、当前代次变更及外部端口不允许被当作本实例处理。

前审核对后纳入下列断言。

- TM2 和 TM6 分别检查 `app=temporal`、`app=temporal-cli` 及 `temporalio/ui-server`。两主模块按所选版本取官方包，历史快照中 Temporal CLI 目录首项和 GitHub latest 曾不同。本轮目录记录为 1.11.0。独立 UI 才使用上游 latest 元数据并绑定选中资产。发行记录核对三份 MIT 许可证及上游通知。
- TM3 将原版初始化 IPC 的进度 200 与终态区分，ENOENT 走普通初始化。Temporal 首次展示 Server；无选中版本仍保留 UI 两路日志。日志验证缺失和零字节两种状态。
- TM4 和 TM5 核默认回环 gRPC 7233、HTTP 7243 及 UI 8233 的冲突。Server 的额外 RPC、成员及 pprof 监听纳入真机观察。Server namespace 最多尝试三次，已存在视为成功，每次锁定实际运行代次及 gRPC。
- TM6 对照原版逐步检查 `uiServerInfo → fetchUiLatest → installUiLatest → startUiServer`，已安装跳过下载。验收跨子页重复操作、下载与启动等待、失败后重试、缺实际 PID 或监听时不外开。
- [桌面根与失败提示](../evidence/macos/service-governance/legacy.md)。正式桌面先查当前运行根的 `app/temporal-ui/ui-server` 及版本信息，再查已验证的私有选择。隔离环境可发现主程序，不能借用正式安装的面板。仅缺包时的 latest 网络失败在界面显示“文件下载失败”或“Download file failed!”，原始错误保留在桥接层。归档传输、校验、端口、启动与外部浏览器错误保留各自信息。

## 工作包归属和退出

TM4 与所有 temporal-cli.* 记录显式归入 module.temporal-cli，其他 TM 项归 module.temporal。每个入口独立选择安装。旧版 app/temporal-ui 有可核实的程序时直接复用，缺失时才取 latest。Server 仅经自身地址初始化命名空间，CLI 不必显示或提前选中。

两个默认配置中的 SQLite 绝对路径不改变原版工作目录。设置相对路径时，按同一个已校验的模块数据根解析数据库和关联文件，避免写入可卸载的程序目录。[相对路径、Web 失败与解压属性实测](../evidence/macos/service-governance/README.md#后审补验)记录原工作流重开与卸载保护。

停止先回收独立 UI，超时保留父服务与 UI 登记。macOS 的暂停事件不表示已退出，Linux 以后台 shell 拉起时在前台子进程恢复 SIGINT。[退出核对](../reviews/governance-exit-pre.md)列出回收边界。
