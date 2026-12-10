# 已安装版本查询契约

## 候选发现与安装行

Nginx 和 opt-in Redis 各自声明二进制名、配方搜索名、参数、解析器、可执行候选授权表和安装行的配置路径。Platform 的 discovery 根据一次真实扫描的环境枚举目录。源标签按 PoC 私有安装目录、FlyEnv 既有 AppDir、Homebrew、MacPorts、System、PATH、Custom 的优先级确定。同一真实文件只生成一行。PoC 标签仅供展示，卸载仍须通过模块原有的所有权与服务状态检查。

每个目录先找根、bin、sbin 中的第一个可执行文件。未命中时，自定义和 Unix 系统根最多下降一层，AppDir 和匹配的 Cellar/formula/version 最多两层。Unix 系统自动枚举排除经过全局可写目录的文件。不可读目录、坏链接、非普通文件、Unix 无执行位的文件和失败的单候选均跳过。真实刷新重新读取文件系统与环境。PATH 只将首个可执行匹配标为当前，后面的不同文件仍可在表中出现。Windows 使用 .exe 和系统 canonicalize 结果，尚缺实机验证。

Homebrew 发现同时采用已知前缀、环境指定的前缀与 Cellar、brew/nanobrew 返回的 --cellar 与 --prefix，以及命令安装位置推导的 Cellar。读取现有 FlyEnv 单二进制 alias wrapper 的参数转发形式，按规范路径显示名称，仅读取文件文本。安装根取最近 bin/sbin 祖先的上一级，其余使用二进制父目录。

Nginx 和 Redis 使用各自的 -v 输出规则。两者读取 stdout、stderr，只接受成功退出且带支持的软件标识、有效数字版本的候选。Nginx 识别 nginx、openresty、Tengine 的版本标识。Redis 识别 Redis server 的 v= 和旧版 version 字段。两个模块按 2–5 段数字降序排列。原版可返回缺少 version 的诊断行，新版可选择安装项始终有有效版本。新模块可提供自身的解析规则与排序方式。

模块完成枚举和探测并通过扫描代次检查后才发布可选的真实路径。扫描不会写用户备注、持久化选择或服务状态。现有选择由 controller 按路径保留，缺失时尝试正在运行的路径、最新有效项或空。各行仍指向模块原有配置和日志。未迁移语言工具的专属根、复合输出和管理器规则见 [原版调查](LEGACY-ALIGNMENT.md)。

## 生命周期

A8.1 使用 A7 的进程内成功探测缓存与两份扫描许可。列表查询所有者、持久化、刷新与剩余预算规则由后续阶段在此接续。

## 已安装列表的所有者和查询方式

每个 AppContext 的 ModuleRegistry 为每个已注册模块保存一个 ListCache。注册条目尚未构造 Rust 模块时也可读取状态。TSX InstallationsController 只将结果映射到 signals、选择与加载反馈。产品启动和按需激活使用 load，手动刷新、安装或卸载完成以及模块 Shell 完成后的刷新使用 refresh。全局 Shell 完成时先失效所有已知列表，再刷新已激活模块。旧的 <module>.scan 仍返回行数组，并通过同一 owner 做真实刷新。查询列表不会启动或停止服务。

跨桥 application.installed 的输入为 mode 和 targets，每个目标显式携带 module 和 dirs，最多 64 个不同模块。返回值是顺序对应的数组，模块专属目录等附加行字段仍随原始行提供。cached 不构造模块、不调用探测，load 在未扫描、失效或失败时发起请求，refresh 始终重新发现。unscanned、ready、stale、failed 是独立状态。ready 可以含零行。failed 带独立 WireError，可保留旧成功行供诊断。UI 遇到错误保留已经显示的行。用户应依据 state 判断这些行的新鲜程度。

同模块同范围共用进行中的查询。改变 dirs、发现所依赖的环境变量或模块的安装 revision 会打断旧查询的发布资格。只读请求遇到不同范围仅返回 stale 视图，不会替其他调用者改变缓存或中断其任务。新旧 provider 在同模块串行进入，排队后再核对请求身份。批量最多两条执行路径，单个模块失败独立结算，沿用请求取消信号。队列等待定期核查取消。Nginx 成功发布包后或卸载完成 rename 后推进安装 revision。更新备注/选择且 dirs 相同时保持缓存，修改扫描目录后显式刷新。外部任意文件变化由下次真实刷新重新发现。

## 二进制探测结果

AppContext 为自己的绝对数据根构造一个 VersionCache，通过惰性模块工厂交给两个 provider；首次探测才取得 version-cache 目录的排他租约并读取 probes.json。直接构造单个模块时同样绑定显式数据根。列表失效不会删除可复用的探测结果。每次真实扫描仍重新枚举、规范化路径、检查普通文件和执行权限。

键为真实路径和带修订号的解析规则（nginx/-v/1、redis/-v/1）。Windows 对有效 Unicode 路径统一分隔符和大小写，比较卷号、文件索引，Unix 比较设备、inode 和 ctime 秒/纳秒。另比较字节数和精确 mtime。泛型结果按 JSON 编解码并由模块验证类型与内容；当前两个模块显示版本字符串。相同键的并发 miss 共享探测，等待者轮询取消；命令完成后复查准入、文件和路径。只接受仍有效的成功结果。最近使用的条目保留至多 256 个，读取上限 2 MiB。显示行本身不能授权服务操作；选择须来自本次发现的集合，并在使用时再次执行模块自身的版本身份检查。

单独的写线程合并写请求，最后一次通知后 2 秒开始保存。每次接受新结果推进 revision，持锁复制快照，释放锁后在同目录创建私有临时文件、写入、sync_all、原子替换。完成后只标记该快照 revision 已保存；仍有新 revision 就继续写。读取、解码或 schema 校验失败时重新探测，持久化不可用时保留内存结果。写失败保留待保存修订，在下次写入或 flush 时重试。正常关闭沿 Admission 排空请求、按原顺序回收服务和终端，随后等待写入确认（最多 4 秒）。底层文件系统 I/O 超时时记录未知状态，线程保留租约；异常退出可丢失尚未提交的临时结果。原版 Electron Store 格式未导入。

设置 FLYENV_VERSION_CACHE_METRICS=1 可在 stderr 观察 hit、miss、invalidated 及 saved 的微秒数。invalidated 是 miss 的子集。目录枚举命令单独计数。诊断不记录缓存值、命令行或环境内容。
