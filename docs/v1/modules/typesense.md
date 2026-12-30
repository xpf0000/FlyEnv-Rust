# Typesense

macOS 换装可直接接续原版 INI 所指的同版索引。已有版本标记优先。旧目录没有标记时，先核对桌面路径、两个 RocksDB 存储和最近一次完整启动、退出记录，核实服务版本、认证和两处监听后再记录归属。缺失证明、版本不符或目录被替换时仍拒绝。见[启动与反例](../evidence/macos/search-startup.md)。

29.1 和 30.2 可能把含空格的末级目录中的 Raft 状态放在去掉空格的同级目录中。只有原启动记录和私有目录能唯一对应时才按原布局使用。运行期间保留目录身份，原路径被替换时拒绝重启并保留当前服务。停止后释放句柄。

搜索引擎 → Typesense 的原版入口适用于 macOS 和 Linux。四个标签依次为服务、版本管理、配置文件和日志。macOS 默认 Static，另有 Homebrew。没有 MacPorts、独立访问日志或网页按钮。本轮在 macOS arm64 验收。

发行目录取 `app/typesense/V/typesense-server`，缓存取 `server/cache/typesense-V.tar.gz`。原版的包裹目录和扁平包均核对目标文件。仅本模块支持从退出码 1 的版本输出识别 Typesense，实测 29.1 和 30.2。

Homebrew 基础配方为 `typesense/tap/typesense-server`，另查带 @ 的版本。首次并发查询 tap 和公式，缺少 tap 时公式仍可返回。按原版使用 brew tap typesense/homebrew-tap，配方仍以 typesense/tap 标识。保留已有系统写入确认，核对首次尝试记录和显式重试。受信、待授权和元数据失败分别呈现，无关同名配方不能进入安装或信任命令。

共享的 `typesense-server.ini` 和 `.default` 按需创建，读取先查 server 节再查根配置。新建配置保留随机 API 密钥、回环地址、禁用 CORS 和 0600 权限，原版公开默认密钥不写入新文件。配置、错误与日志保留脱敏。启动先准备日志目录，再准备数据目录，按原参数传 --config 和 --log-dir，首次创建数据目录后等待 600 ms，进程观察两秒，核实同一进程持有 API 和 peering 并通过鉴权。启动诊断使用匿名文件句柄，日志页只读 `log/typesense.log`。

已存在的发行记录与索引保留，失败仅撤销本次写入且身份未变的空目录标记。旧证据见[双版服务](../evidence/macos/typesense-service.md)及[失败恢复复核](../reviews/typesense-service-post.md)。

探测失败行保留原版错误提示、备注和更多操作。显式启动组可按路径保留没有版本号的候选。已保存的路径仍在时，启动失败按组内的继续策略处理。未验证的程序不能启动、抢占当前服务或改写环境。配置保存后如需重启，按每次成功写入等 800 毫秒，手动操作与换代会取消旧请求。

[本轮范围和复现](../evidence/macos/search-engines/README.md) · [窗口与系统结果](../evidence/macos/search-engines/typesense/checks.md) · [逐项反查](../evidence/macos/search-engines/typesense/parity.md)
