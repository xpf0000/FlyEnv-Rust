# 原版调查与迁移决策

原版与新版 SHA、可运行的失败场景以及原始输入见[基线](BASELINE.md)。下列调查在实施前形成；每个 Gate 报告补充采用的实现、断言和未决项。原版路径均相对于独立的 FlyEnv checkout。

| 问题 | 原版调用链、历史及测试 | 初步决策及须保留的行为 |
|---|---|---|
| 安装项发现、服务控制、配置检查 | [模块与契约](evidence/A7.0/capabilities.md) | ADAPT。版本探测独立于 daemon，语言项目的 isService 语义保留；操作可用性来自实际 provider。 |
| 专属方法与元数据 | [模块与契约](evidence/A7.0/capabilities.md) | ADAPT。业务方法与元数据由模块拥有，受信任桥只分发已声明的操作。 |
| 初始化、版本缓存、状态观察 | [启动与扫描](evidence/A7.0/scheduling.md) | ADAPT。保留并发去重、可重试失效、隐藏后仍运行的资源和按需加载；沿用 Rust registry 的惰性工厂。 |
| 同名会话与包操作 | [会话与退出](evidence/A7.0/lifecycle.md) | ADAPT。恢复由持有的会话身份决定，包操作具有独立的一次执行身份、真实退出码与刷新结果。 |
| 退出准入与进程回收 | [会话与退出](evidence/A7.0/lifecycle.md) | ADAPT。先关闭准入，再排空或报告未知；超时撤销后必须处理真实工作，所有权独立于视图。 |
| 错误、共享协议、插件与 CI | [模块与契约](evidence/A7.0/capabilities.md) | ADAPT 契约验证；DEFERRED 第三方插件、Helper 和签名发布。现有内置可信边界保持封闭。 |
