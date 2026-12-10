# A7.2 模块能力、专属操作与导航

实施基线为 c058be43，原版为 c39c72df。MkCert 如何扫描、语言项目如何按项目 ID 管理进程、PHP 怎样调用所选版本的专有操作，以及对应原版断言见[调查记录](evidence/A7.0/capabilities.md)。

## 能力和接口

**ADAPT** 将版本发现移至 InstallationProvider，把配置检查移至可选的 CheckProvider。ServiceProvider 只处理状态和进程控制，在线版本管理仍属于 VersionProvider。旧 scan/status/start/restart/stop/check 的地址与成功结果兼容。缺少 provider 时返回 unsupported_capability。TSX 的 InstallationsController 独立处理安装列表、版本选择与扫描去重，服务控制器在其上处理状态和命令。ServiceManager 仅在传入服务 provider 时渲染启停控件；配置页按模块自己的检查能力提供检查按钮。

**ADAPT** 语言运行时可扫描安装项，并以项目 ID 接受项目级请求。测试中一个 runtime-a 无标准服务，两项项目查询分别返回 running 与 stopped，通用 status/start 均被拒绝。另一个 inspector fixture 不提供扫描或服务，只提供带类型的整数读取。两者只在 Rust 测试中注册。原版项目进程的 PID/启动身份和停止权限仍应由未来迁移该类型的真实模块承担。

**REDESIGN** 内置模块显式返回绑定到当前实例的 ModuleOperation。每个导出指定参数和结果类型；分派边界解析参数及序列化结果。宿主只匹配注册名。Nginx 两个只读实现返回托管前缀和指定种类的日志路径，使用模块内部相同的路径计算。专属路由为 <模块>.ext.<操作>，标准路由与专属路由各自匹配。测试中的 inspector.ext.status 返回私有结果，inspector.status 仍拒绝服务操作。非法 JSON、未知模块和方法、非法参数、未声明 provider 返回错误。Rust 单测覆盖应用关闭后调用的拒绝；关闭与长任务竞态属于 A7.5。原生窗口实际通过 nginxPaths → ModuleClient → FlyEnv.request → AppContext → NginxModule 读取并核对两条路径。没有新增插件加载器或调用授权。

## 导航和声明

**ADAPT** 从旧占位表移除已迁移的 Nginx、Redis 行。模块自己的 label、icon、group、asideIndex、platforms 等直接交给注册表。Redis 的轻量导航定义既用于未启用验证模块时的占位，又用于验证入口整合，默认应用仍不启用 Redis 业务。旧表仅提供未迁移模块。排序依据原来的分组与组内顺序，webServer 测试具体断言 apache,caddy,frankenphp,httpserver,nginx,tomcat。

Rust 注册时拒绝重复 ID、保留名字、未知和重复能力，首次创建时校验返回的 manifest、能力与具体 provider，拒绝重名或不可寻址的专属操作。前端拒绝重复和异常声明，架构检查核对两端能力集合；macOS 的真实 bridge 用 opt-in 注册的 Nginx、Redis 两端做运行时对照。terminal 的会话实例属于应用运行时，能力声明反映模块的 UI 接入。

## 验证

在 macOS arm64 用独立数据根和外置 Cargo target 执行。完整命令、耗时及退出码见[命令收据](evidence/A7.2/commands.tsv)。

- **红灯。** 改动前，新的 capability 测试编译退出 101，原因是缺少 InstallationProvider 和独立的 installations()。修改后五个 Rust 用例通过，覆盖版本发现与按项目读取、无服务工具、两条只读业务扩展、非法输入/注册及伪报 provider。
- **原生路径。** nsh check、Manifest、Registry、Installed 和 BusinessProviders 的 macOS NSH 测试均退出 0；最后一项还直接确认 scan-only 行的操作列没有服务启动按钮。Registry 覆盖不可见平台、指定 metadata、排序、非法与重复注册；Installed 覆盖并发扫描和迟到状态。
- **边界。** 本阶段没有启动真实语言项目，项目级状态仅为明确标识的 fixture。Windows 和 Linux 桌面未运行。原版 Helper、原版工作树及系统软件未改动。A7.6 负责其余 wire DTO 的协议漂移与 CI 门禁。
- **真实双服务。** verify-redis.py 退出 0。AppKit 修改 Redis 配置并重读，已安装的 Nginx 与 Redis 在隔离回环端口同时回答 HTTP 200 与 RESP PONG。Redis CONFIG GET timeout 返回 23，关闭 Nginx 后 Redis 继续响应，最后两个端口均已关闭。此次截图输出到临时目录，保留文本收据。
- **工程回归。** cargo test --workspace --locked 与架构负例检查均退出 0。Clippy 首轮报告 ModuleOperation 闭包类型过长，提取具名 OperationHandler 后严格检查退出 0，cargo fmt --all -- --check 退出 0。
