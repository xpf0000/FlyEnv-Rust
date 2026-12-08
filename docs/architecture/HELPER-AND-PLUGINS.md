# Helper 与插件的迁移边界

原版 Helper 的权威接口在 FlyEnv 的 `src/helper-go/contract/helper-contract.json` 和相邻 README，原版调用方在 `src/fork/Helper.ts`。未来的 Rust client 应为已审计的方法建模参数、授权条件和返回码，并在 Helper 授权后重新验证目标身份、路径、符号链接及进程归属。特权操作的取消应返回可查询的终态。未授权、版本不匹配、Helper 不可达都应作为独立错误留给发起模块。当前工程中的回环端口、用户态文件和所拥有的子进程无需 Helper。

原版 Kafka、llamacpp 插件、共享插件协议、PluginLoader、PluginWorkerRegistry 和 PluginManager 分别提供 UI 描述、后台执行者及主应用协调的参考。未来插件 manifest 需要稳定模块 ID、版本、宿主 API 范围、声明能力及受控文件域。安装时应先验证来源、签名和权限，再通过宿主授予文件/服务/任务句柄。撤销或卸载时须停止对应任务、解除订阅并回收进程。现有静态 ModuleRegistry 可承担 manifest 冲突检查，开放第三方装载仍需实现隔离、签名、升级和崩溃回收。原 Vue/Node 插件执行、系统服务注册、公证及多平台授权均保留为后续验证。
