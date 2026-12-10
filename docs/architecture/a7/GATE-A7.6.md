# A7.6 · 协议、架构门禁与基础 CI

起点 `f18afa9`。继承原版 Helper 机器契约和插件代次/授权负例，在当前受信任桥上对接实际 Serde DTO、前端生成类型和真实模块调用。[原版调查](evidence/A7.0/capabilities.md)

- contracts/bridge.json 及模块自己的 contract.json 生成 TypeScript。check-wire.py 比对 14 个 DTO/枚举、可空字段的两种样本、两项专属操作及注册表。以大于 2^53−1 的终端 ID、非法状态等六项负例验证失败。旧 null 查询和过时日志游标仍由应用兼容，跨 JS 的身份、游标和字节计数只以可精确表示的数字传输。
- 架构脚本从 Cargo 与模块清单发现 ID，对真实 workspace、相对/alias 导入、字面量动态导入及公共层反向依赖执行检查。--runtime 启动零业务实例的注册查询，确认声明、运行时 ID/能力及数据根。--self-test 有任意第三 ID 的无服务正例、私有调用/软件分支/缺失与重复声明负例。源码匹配仅覆盖当前声明形式；Rust 编译、AppKit 和 wire 测试验证实际行为。
- CI 为 push/pull_request 的只读 macOS job，固定 checkout、Node action 和 NSH 安装脚本摘要，运行锁文件、Rust、NSH、注册、确定性调度与协议测试。授权的系统软件变更、公开签名、GUI 实机和网络下载安装仍由独立验收执行。未经推送，GitHub 托管执行状态待验证。

**PASS（本地契约与门禁），远端 CI 待执行。** 类型检查首次发现泛型参数边界与测试的状态类型不匹配。修正后 TS、NSH、Clippy 和 AppKit 的真实 manifest/专属调用通过。[命令、负例与退出码](evidence/A7.6/commands.tsv) · [插件与 Helper 后续边界](../HELPER-AND-PLUGINS.md)
