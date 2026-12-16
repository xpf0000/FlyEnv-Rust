# OpenClaw macOS 迁移基准

原仓 c39c72d 的 src/render/components/OpenClaw、src/fork/module/OpenClaw、Aside/groupService.ts 及 Aside/Index.vue。对照[独立前审 OCL1–16](../reviews/openclaw-pre.md)和[原版 60 帧](../evidence/macos/original/openclaw/README.md)。仅验隔离用户目录、模拟命令、临时文件和本地 PTY。不得改动宿主 LaunchAgent、凭据或网关。

- Module、ASide、aside、Index。ai 的 asideIndex 2，同组实际按 typeFlag 排序，图标内距 5。保留启动状态、隐藏偏好、侧栏独立开关、忙碌和未安装提示。isService 和 isTray 为 false。groupManagedTypeFlags 按 isService 过滤，独立开关参与 trayIsRunning 聚合。仅挂载服务与配置两页。
- Service 与 setup。并行探测版本与网关，区分 CLI 缺失、网关缺失和已安装三支。保留官网、运行时的 dashboard、安全的网页协议、刷新和版本行更新。按 Vue 结构复用原版命令字典与 Hermes 已有的相同控件，保留原文案、图标和多开折叠。119 条命令，43 条只预填并尾随空格，6 条和专用 CLI 安装在确认后刷新。
- XTerm 与 NodePTY。模块拥有唯一受管终端，标签切换不关闭任务。取消终止并回收，完成后确认回收，回收失败仍可重试。普通命令仅允许固定目录项。macOS 安装按原版官方脚本，专用网关安装单独执行交互式 sudo、bootstrap、深度检查，前步失败即停。普通 gateway install 不附加此链。代理跟随公共偏好集成，禁止在日志中回显凭据。
- F/index 和 status。识别 RPC 和 Connectivity probe 的 ok 与 failed，保留 Dashboard 提取及非零 start 后尝试 bootstrap，3 秒与 6 秒复查。stop 由 CLI 处理并复查，失败可见。不得靠命令子串杀进程。状态不可读不得宣告成功。启动和关闭串行，用户首次点击的预期状态不能在懒加载后反向。
- Config 与共享 Conf。仅显示 ~/.openclaw/openclaw.json，JSON、无恢复默认和命令。版本化保存、缺失、定位、刷新、冲突。内部文件清单另有 LaunchAgents plist，原版无日志和对应 MCP 白名单，不增加页面。
- 历史回归来自 043533fa 的 openclaw-service-test.ts、openclaw-command-i18n-test.mjs、stop-process-list-cache-test.ts。覆盖 ec122bef 的两类探针、更新及刷新，41722017 的 backup 五条描述和词典完整性。沿用现有登录 PATH 与版本缓存，进程枚举按 7c23438a 的共享边界处理。
