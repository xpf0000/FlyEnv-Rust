# macOS Homebrew 升级与清理前审

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。独立 reviewer upgrade_pre 先从原版盲提，再对照[主清单 BU1–8](../modules/homebrew-upgrade.md)。补正后复核共享部分可开工。独立原版实拍 upgrade_visual 的[尺寸与 16 个状态](../evidence/macos/original/homebrew-upgrade/measurements.md)已经主审核对。未执行真实软件变更。

- BU1 原先遗漏 PHP/Extension/Homebrew/index.vue:69–73、setup.ts:67–73 的清理。已修正。清理后重读不复制，扩展独立联验。
- BU2、BU3、BU7、BU8 接纳独立清单的单配方失败、序号、影响闭包、全局任务、未知结果与刷新保留。避免缺失依赖时将影响范围默认为空。
- BU4、BU5、BU6 复核 main/core/HomebrewOperationCoordinator.ts:82–190、ForkManager.ts:184–188,270–286、fork/module/Php/index.ts:283–302。手动清理用基础指纹和单个 rack。允许 Homebrew 自动清理时挡住整个 Cellar 内的新启动，额外服务必须手动停。可以自动停的仍只限影响范围内、确认过的具体 PHP 实例。取消不得在执行复核中解除守卫。已采纳。
- 真实服务停启和权限边界需隔离测试。目录查询、命令录制与系统实际变更分别记录。原版回归命令与适配选择见主清单。
