# NTP Server 0.1.7 的 macOS 迁移清单

原版固定 c39c72d，插件由 e88ef474 引入。以下文件相对于 plugins/ntp-server。仅处理 macOS 原版行为，测试只用隔离根、回环 UDP 高端口，关闭外部授时。不修改电脑时钟、网络设置或系统服务。

| 来源 | 实现与验收 |
| --- | --- |
| plugin.json、render/Module.ts、aside.vue | 经官方安装与启用检查后注册 other 第 72 项，18 点 clock 图标、服务开关、分组操作和托盘。禁用、重装和卸载先排空请求，等待监管的全部关联进程退出。失败保留原安装身份和控制入口。卸载插件保留软件、配置和日志。没有远程 URL 时沿用市场真实反馈。 |
| render/Index.vue | 依次为 Service、Version Manager、Configuration、Log。保留 checkVersion 和公共页状态，只提供 Static 和原版发布页。运行稳定时服务页显示绿色使用说明入口，打开时重新读取磁盘，0.0.0.0、:: 转回环，显示端口和局域网提示，读取失败降级，运行项切换关闭并忽略迟到结果。 |
| fork/release.ts、fork/index.ts、OnlineVersionFetch/base.ts | 只取 xpf0000/ntp-server 已发布稳定的三段数字 tag，可带 v，禁止多余前导零。darwin-arm64 或 darwin-amd64 的同名 ZIP 要求 uploaded、下载地址逐字匹配和有效 SHA256。单行无效不连带拒绝，原版旧固定目录缓存作废。保留现有刷新、缓存、单飞、进度与取消。 |
| installSoft、installRelease、installedVersions | 只接受版本号，宿主从已校验的目录重建安装计划，检查已安装和同版本互斥。缓存先校验，损坏时重取，120 秒、32 MiB、下载不报 100%，摘要不符不得发布。隔离解压，只接受归档根下匹配的普通文件，设可执行，原子发布到版本目录，支持空残留，失败清理临时目录并解除占用。严格扫描目录、版本和二进制并降序返回，无系统 PATH 链接。 |
| config.ts、render/settings.ts、Config.vue | 复用原版解析校验、默认值和多语言字典，首次创建 0600 config.json 禁止覆盖竞态。初始化失败重试，读和初始化各自合并，观察 30 秒。沿用 Conf 的源码与常用项草稿、切换和保存重启。BOM、未知字段、显式 API 开关、IPv6、端口、日志、上下游联动及中英文逗号。真实、偏移、冻结三模式，三个快捷偏移、整数边界、本地日期时间与 UTC、非法日历、切换清理旧值、恢复真实时间、无效输入不破坏原文。 |
| _startServer、startupOutput、Logs.vue | 根据已安装路径核验，在二进制目录启动，-config 和绝对路径分参，数据目录承载配置和日志。继续使用现有监管和服务生命周期，按实例归属停止。分离 ntp.log 和 ntp-start-error.log，按 86ff55af、c1e56ebc 保留本次 stderr、退出码或信号和中文去重。stdout 仅读本次追加的前 8192 字节。首启结束后重查，切换日志、跟随和公共操作按共享组件验收。 |
| tests/config.test.ts、README.md | 回放六项原版及包契约。实际官方预编译包验证三种模式回环响应、配置切换重启、端口占用诊断、停止释放、重复操作、重开、卸载与数据保留。不得为测试构建第三方软件。 |

长任务由宿主对应安装代次持有。关闭入口后拒绝新任务，等下载终态和进程结算后才允许更换安装身份，回收不依赖当前页面。

逐项验收采用[独立清单 NTP01–18](../reviews/ntp-plugin-pre.md)，包括 renderer-operation-boundaries-test.ts 618–632。NTP05–07 要求按三段版本分组后取第一个 urlExists 的地址，异版可并行，缓存命中重算下载和安装状态。NTP11、14 默认原文，记忆模式，隐藏加载默认，未改动或写失败不重启，已成功写入且稳定运行时延迟 800 ms 重启，最多两次尝试。NTP16 使用说明保留标准 UDP 123 提示。
