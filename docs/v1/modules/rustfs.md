# RustFS

**VERIFIED · module.rustfs · macOS arm64**。起点 c4e5cba7，生产代码 a1e579b2，冻结测试 8f4bc1c9。6 个 DELTA 行为全部关闭，30 个门禁断言与 2 个专属断言通过。无 NEW 行为、无活动 owner 和待办。CLOSED 复用旧版两包鉴权、配置重启、TLS、IPv6 和解包取消等有效子项。其他平台未验。全仓类型检查和审计的既有问题见证据，不属于本目标。到此停止。

[本轮验证与重测原因](../evidence/macos/rustfs-delta.md) · [严格验收](../acceptance/module.rustfs.json) · [后审](../reviews/rustfs-post.md)。仅核验记录时运行 `python3 scripts/check-migration.py --target module.rustfs --self-test`。

依据固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 macOS 实现。原版入口从 RustFS 的 Module、Index、Config、Logs、aside 和 setup 至 AppModuleSetup、ServiceManager、VersionManager、Config、LocalForage、fork、MCP、上游预编译。

| 编号 | 产品行为和最小断言 |
| --- | --- |
| RFS1 | 对象存储组、排序 5、侧栏原始 30 点图标。Index.vue 逐段转 Service、Version、Configuration、Log、Error Log，五个并列标签。Service 工具从通用扫描、运行态绿色地球、Data Directory 标签与路径、Edit 按原树序；无版本文案；运行中切页时独立保留选项。双语 1200×800／900×800。 |
| RFS2 | 原版版本页只 Static，主页 GitHub。mac/arm 两条和 mac/x86 一条。tag 无 v，资产名看官方标签，严格绑定摘要、Mach-O、实际 --version 和完整预发行身份。两架构已有安装均从 A8.6 公共发现进入，包含系统包管理器中既有的安装。验证缓存、冷网络、失败恢复、取消、精确受管目录删除，按明显包内大小预算。 |
| RFS3 | 无需版本可打开模块级空种子 rustfs.conf。保留两种 Code/Common、20 个真实字段及类别/次序、原始提示/默认值/选项、应用、导入、文件/目录选择、打开位置。原版默认回退按钮隐藏。Common 和 Code 对底稿联动，修复原版 equals 内值被拆、前缀字段冲突及面板调试输出泄露，保留未知键和注释。原版文件打开和管理器同在 GitHub 项目主页。 |
| RFS4 | 真实 bin 是持久化数据盘映射主键。默认 rustfs/data。路径支持空格、单引号与中文，明确以 data 为 cwd，传原版端序末尾 '.'。文件凭据、TLS 和 KMS 目录仍相对 bin 父目录解析。目录取消/失败保留选择，停机或重启何时用新映射按原版事件顺序。保持用户数据与包目录生命周期独立，跨版本混库单独验证。 |
| RFS5 | 使用官方程序、自持进程代次和原版 server/volume 参数。除必要 CLI 兼容外以清洁环境传 RUSTFS_，禁止把访问密钥、license、vault token 带入 argv 或补充诊断。确认 loopback 自有 API 和 console，认证 S3 写读及独立真实重开；Console 在运行态可见，disabled 或地址变化用运行快照，真实失败传播。两流 version-keyed 的实际日志始终和原版一样分页。 |
| RFS6 | 共享侧栏、托盘、group、全停/退出、公开配置/日志路径、MCP 生命周期/版本目录和安装，原版没有数据库连接事实。普通 GUI 和组控 startExtParam 按 bin 提供目录，MCP 直接 fork 调用可能默认目录；新宿主统一同一真实映射和路径身份。受管包二次确认，运行中删除先确切停止且保留数据、配置、日志。 |

历史 d6feaa21 的 windows 启动回归实跑两厂版本、路径空格/中文/单引号、相对认证文件、健康接口、磁盘内容、跟踪同一 PID 与停止清理。只继承其适用的行为断言，macOS 本机用官方两版、真实 S3 权限校验及持久化。原版目录只启用 Static。两份 macOS arm64 归档及一个历史 Intel 目录项与对应官方标签和摘要已复核。Intel 归档验证到摘要及 Mach-O 架构。

[独立前审核对](../reviews/rustfs-pre.md) · [原版双语窗口](../evidence/macos/original/rustfs/README.md) · [官方归档实机证据](../evidence/macos/rustfs-upstream.md)
