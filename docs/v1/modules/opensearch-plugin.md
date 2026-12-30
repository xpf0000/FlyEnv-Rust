# OpenSearch 0.1.1 的 macOS 迁移清单

macOS Homebrew 发行脚本会拆分带空格的 JVM 临时路径。探测与运行时仅为受影响的临时目录分配独立私有空间，沿用选中版本的实际配置、数据、PID 和日志。见[启动和失败提示](../evidence/macos/search-startup.md)。

以 FlyEnv c39c72d 的 plugins/opensearch 为准。13fd3ec0、e828d49d、d6feaa21、89f834c4 跟踪插件及历史更改。保留原版 Homebrew 边界、当前监管与版本缓存，测试限定临时配置、隔离数据、本地测试 CA 和回环网络。禁止触碰系统信任与已有进程。

| 原版入口 | 需保留的操作与验收 |
| --- | --- |
| plugin.json、render/{Module.ts,aside.vue,Index.vue} | 官方包校验后才激活 searchEngine 第 4 位的服务、版本检查、侧栏开关、托盘注册。保留四页顺序与页签记忆。macOS 只用 Homebrew，遗留 Static 选择切回 Brew。 |
| fork/OpenSearch/{version,homebrew,index}.ts | 自定义目录及宿主扫描，bin/opensearch --version 匹配 Version，去重、排序、诊断。安装后可见，保留新版并发和缓存。Homebrew 以外层 wrapper 启动，libexec/bin/opensearch 存在才取内层 home，正确处理配置目录链接。 |
| fork/OpenSearch/{index,startup}.ts | 管理 -p 独立 PID、工作目录与 OPENSEARCH_HOME、OPENSEARCH_PATH_CONF。三份日志按文件身份和偏移读本轮新增，轮换截断重置，保留 64 KiB，失败尾读。120 秒内须监督树、PID、JVM 路径与 Node started 全部成立。启动失败回收自己的进程。主服务和面板皆尝试停止，失败保留各自结果，全部完成才报成功。 |
| render/{Config.vue,store.ts,LocalTLS.ts,Logs.vue} | 卡片内三文件 opensearch.yml、jvm.options、log4j2.properties。仅首项有常用配置，无载入默认。开发模式提示、路径级忙碌和切换，切换成功且服务运行或忙时确认重启。CA 证书及私钥路径、TLS 仅停服时可直接提交、停服限制和成功后的备份及打开目录。日志只显示按 path.logs 和 cluster.name 推导的主文件。接口另列 server、deprecation JSON 和 gc.log。 |
| fork/OpenSearch/{security,tls}.ts | 识别顶层安全设置，开关维护 flyenv-dev-mode 标记和 disabled 行。防同配置并发颁发或与启动、开发模式互撞。用户选择 CA，私钥留本机。生成节点与管理证书，独立目录 0700、五文件 0600。配置备份、保留权限、比对原文再替换。失败仅清理本次新目录、暂存，保留备份，报告清理失败。 |
| render/DashboardsPanel.ts、Index.vue | 仅完整的非忙运行行显示按钮。单次请求分 prepare 和 open，携带代次。进度、2 分钟无活动和 16 分钟准备、6.5 分钟打开上限，忽略迟到回复并释放监听。仅打开受验回环 HTTP。 |
| fork/OpenSearch/{dashboards,coordination}.ts | 复核 YAML 嵌套与点号、端口范围、TLS、鉴权、版本。原后端只核对回环和响应，额外核对受监管主服务归属为 ADAPT，面板另查监听 PID。复用精确同版 Homebrew Dashboards，缺失仅通过原版 brew 流程，优先内置 Node，bin/use_node 指向的外部 Node 要求 v22，复核 CLI。私有回环配置、5601 起选端口、进程及监听归属和 /api/status。同一 Dashboards runtime 队列串行、合并请求、代次、跨进程生命周期锁和按版本安装锁。可单停面板，主服务停止、插件停用和退出时撤销在途任务并回收。 |
| tests/{startup,tls}.test.ts 及 885e2c2b 删除前 043533fa 的 scripts/opensearch-dashboards-*-test.ts | 逐条核对 backend、coordination、lifecycle、process、renderer、runtime 断言。本机 macOS 已有 Homebrew 两个 3.9.0 包和 Node 22，验证在独立临时目录进行。 |

逐项细节采用[独立前审 OSP01–27](../reviews/opensearch-plugin-pre.md)，含 817241a3 版本缓存回归。[原版双语窗口 58 图](../evidence/macos/original/opensearch-plugin/README.md)已核验。[已接入与实测](../evidence/macos/opensearch-plugin.md)，公共 Homebrew 缺失页与未测场景保留。

原版窗口观察到 Config.vue 开发模式重启提示取消后有未接收的 Promise 拒绝。迁移时保留已保存内容，取消不重启，显式处理取消。

原版 TLS 配置成功后源码仍旧，切换文件后才更新。新实现仅在无用户草稿时显式重载，保留编辑冲突检测。

本轮按搜索引擎整组复验。配置逐文件优先使用存在的 libexec/config 文件，日志跟随所选 YML 的位置，启动仍按可执行文件定位。仅有原版 instance.json 时不接管记录中的 PID。保留官方插件的启用条件、Homebrew 单源、四个顶级标签和独立 Dashboards 生命周期。补齐开发模式警告与成功提示并存、错误的自动与手动关闭、单版配置文件导入与另存、共享服务表及日志操作，区分 Node 版本检测失败与未安装面板。原版设置中的插件目录、启动器及按版本记录的备注会随显式导入保留。

探测失败行保留原版错误提示、备注和更多操作。显式启动组可按路径保留没有版本号的候选。已保存的路径仍在时，启动失败按组内的继续策略处理。未验证的程序不能启动、抢占当前服务或改写环境。配置保存后如需重启，按每次成功写入等 800 毫秒，手动操作与换代会取消旧请求。

[本轮范围和复现](../evidence/macos/search-engines/README.md) · [窗口与系统结果](../evidence/macos/search-engines/opensearch/checks.md) · [逐项反查](../evidence/macos/search-engines/opensearch/parity.md)
