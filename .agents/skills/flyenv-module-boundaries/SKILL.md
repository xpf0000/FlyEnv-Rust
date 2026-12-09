---
name: flyenv-module-boundaries
description: Use when adding or changing a FlyEnv-Rust module, capability, service lifecycle, installation, document, cross-page operation, terminal session, or bridge contract. Covers NSH and Rust state ownership, failure handling, integration and verification.
---

# FlyEnv 模块边界

先沿用户操作追踪一个现有模块，找到产生磁盘、网络或进程效果的位置。原版 `../FlyEnv` 的 Module、Fork/Base 与对应软件实现是行为依据。用同一层之外的一个原版模块核对差异，再决定哪些逻辑可以共享。[接入手册](../../../docs/architecture/ADDING-A-MODULE.md) · [原版映射](../../../docs/architecture/LEGACY-MAPPING.md)

## 确定所有者

| 生命周期 | 所有者与职责 |
|---|---|
| 页面挂载 | TSX 组件持有对话框、筛选与输入。页面订阅展示状态，在卸载时释放自己的监听。 |
| 模块与应用 | 模块定义、选择、版本备注、私有类型、扫描策略和文案放在模块目录。应用拥有设置、导航、通知。 |
| 跨页任务与文档 | 安装项、下载 Controller、包管理 Controller、DocumentController 或终端 session 持有真实任务身份、草稿修订和清理责任。 |
| 系统资源 | Rust 模块的运行实例持有子进程、下载与数据目录所有权。PTY 由会话管理器回收。UI 根据实际快照和退出码显示结果。 |

开始长任务前列出 owner、前置条件、不可变请求、任务或会话标识、进度来源、成功条件、取消、重复请求、部分成功、失败重试、离开重进、应用退出、资源回收和测试入口。互斥应覆盖同一资源的并发动作。结束监听、隐藏面板、取消下载与结束 PTY 分别触发各自的生命周期方法。

## 选择扩展点

- 读 `src/core/AppModules.ts` 和 `crates/module-api/src/module.rs`。新模块在自身目录声明 manifest、页面、API 与 provider，通过 TSX/Rust 组合根注册实际支持的 capability。
- AppShell、路由和侧栏读取注册信息。页面首先组合 ServiceManager、VersionManager、Conf、Log、Terminal 及公共领域对象。软件专属配置项、停止策略与安装源留给模块 provider；新增抽象要有第二种实际情形或可执行的用例。
- 共用进程监督、文件修订与日志游标、HTTP 下载、归档完整性检查及 PTY。通用层只依赖公共契约。系统差异由 platform 或归属模块处理，NSH 扩展转换宿主调用和错误，Rust 业务接口使用类型明确的参数与结果。
- 让模块核验命令、参数、下载来源、签名或摘要、选定的可执行文件和路径归属。测试使用独立数据根和回环端口。需要特权时先确认现有受控 Helper 能力及授权边界。

## 失败与验证

保存文件、完成安装、停止进程各有明确终态。必要步骤失败时向调用者返回对应错误。独立项目逐项给出结果。已成功安装后的列表刷新失败应保留安装结果，并提供刷新诊断；重试只重做失败步骤。保留原始程序输出，并在模块词典中补充可本地化提示。

运行架构检查、涉及的 NSH 测试、Rust 回归和 ohmyrust 检查。记录平台、命令、真实副作用、跳过及受阻项；比较历史基线时标出新增回归和已知限制。[开发验证表](../../../docs/DEVELOPMENT.md#按改动选择验证)
