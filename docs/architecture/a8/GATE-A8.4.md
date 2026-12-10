# A8.4 扫描预算与集成

原版 versionLocalFetch 的 Windows where 查找限时 60 秒，Nginx/Redis 调用 versionBinVersion 时没有传单候选超时参数。原版 UI 查询超时只说明请求方可以重试。A7 在两个许可前设置 30 秒扫描预算，但 Nginx brew 查询及两个模块的版本命令分别获得新的 8 秒、5 秒期限。A8.4 保留 A7 上限并让它们服从调用方的剩余预算。

## 从版本列表到实际子进程

- application.installed 从整批分配一个绝对期限，两路 worker 继承相同期限和应用退出取消。旧客户端的单模块 scan 从自己的查询取得 30 秒期限。L1 的合并、等待旧 owner 释放、许可排队、目录遍历、L2 相同指纹等待、具体命令及发布前检查均使用该期限。已有只读命中继续零扫描。
- 单个 L1 flight 的撤销令牌独立于全应用准入。输入或安装状态变化使旧 flight 失效时，正在运行的候选命令收到撤销，后继扫描可在清理后使用同一模块。成功发布前检查请求身份与预算。非协作的模块代码和处于内核阻塞的文件访问只能在重新获得执行权后观察撤销。
- 版本命令在二进制目录运行，按模块解析。Unix 查询仍由原有短命令监督器建立私有进程组，保留原有收取退出码、超限或超时终止、最多两秒回收和待回收 owner。计算时间预算时采用剩余扫描期限与单命令上限中的较小值。清理时间、系统调用和调度延迟可超出预算。Windows 短命令沿用 A7 直接子进程回收，后代树无实机结论。
- 成功返回无关 banner、已消失的文件均按无匹配处理。若所有可用探测均因 OS、命令退出或超时失败，向 L1 返回错误并保留上次行。单候选失败且仍有有效独立项时返回已验证项。整批/模块预算耗尽时该模块返回失败。所有版本查询、列表失效及缓存 flush 均保留现有服务状态机和终端清理顺序。

## 证据

- 对照相同的真实短命令测试。在隔离源码中将 permit 的命令实现接回 A7 定长 command_output 后，带排队的 1.2 秒测试用了 5.48 秒，撤销的 --cellar 测试用了 8 秒，返回 TimedOut，两个断言均失败。完整修复后两例通过，独立 ps 查询核验两个短命令后代都已消失。[原始结果](evidence/A8.4/budget-tests.log)
- AppContext 的 application.installed 并行走真实 Nginx 与 Redis opt-in provider，测试专用 3 秒预算缩短生产 30 秒等待。两个实际 fixture 探测均运行并写下后代 PID，查询在预算后返回两项失败，两个 PID 都从系统消失。第二次 nginx.scan 在第一条慢命令运行期间更换目录，检查旧查询返回 superseded、后代回收，新查询返回 88.4.1。[产品入口测试](evidence/A8.4/integration.log)
- 模块 API 断言区分真正空、失败未知及独立成功。架构、格式、目标 Clippy 与回归命令见 [门禁](evidence/A8.4/checks.log)。A8.2 的真实查询入口区分只读、按需、刷新与失败。A8.3 的跨进程证据验证正常退出落盘与重启命中。[查询契约](VERSION-DISCOVERY-CONTRACT.md)


## Homebrew 目录查询成本

A8.3 的目录对齐在每轮真实刷新中查询了 --cellar 和 --prefix。本机标准 Homebrew 的 Library/Homebrew/cmd/shellenv.sh 同时输出两个已计算的根。A8.4 识别实际 bin/brew 和安装脚本布局后查询一次 shellenv bash，仅解析两个完整、无变量和转义的绝对路径字符串。结果不全时回到原有双查询。非标准管理器直接执行原查询。保留内建 fallback、环境来源、命令位置推导，以及 Cellar 与 prefix/Cellar 可指向两个不同根的语义。隔离替代管理器测试覆盖两种根与动态值降级，macOS 真实两个模块各调用一次 shellenv，保持与 A8.1 相同的安装行。[实机命令与行](evidence/A8.4/homebrew.log)

L1 快照共享只读安装行数组，序列化仍产生相同的 JSON 数组。ohmyrust audit 退出 0，手写代码告警为零，42 条来自生成的 NSH runners。[审计结果](evidence/A8.4/audit.json)

单独从默认 shell 抢先运行 check-wire.py 时，PATH 使用 rustc 1.86.0，依赖要求至少 1.89，cargo 退出 101。门禁的复跑加载项目 rustup stable 环境。
