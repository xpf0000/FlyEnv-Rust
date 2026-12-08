# Gate A3 · 领域状态与跨页任务

起点 `86a045a`。终点为本报告所在提交 `Gate A3: give operations and preferences explicit owners`。

| 操作及所有者 | 命令、状态、终态与释放 |
|---|---|
| 已安装版本与服务 · 模块的 InstalledController | 按已扫描的 bin 标识操作，合并并发扫描，阻止重叠启停。状态/PID 来自 Rust。启停前发出的旧状态回包不覆盖新状态。失败返回 false，恢复按钮并重新查询。[控制器](../../src/core/Module/ModuleInstalledItem.ts) |
| 静态版本与下载安装 · 模块的 StaticController | 注册进度监听，视图离开时保留活动任务，终态后释放；以真实安装状态刷新目录与列表。独立处理取消、重复请求、迟到事件、失败后重试、安装成功后刷新失败。[操作与测试契约](evidence/A3/static-operations.md) |
| Homebrew · 模块的 HomebrewController | 安装/卸载先确认，重复请求复用或拒绝；保存会话身份，隐藏后仍等待真实退出码。退出为 0 但刷新失败显示部分成功，非零退出保持失败。未创建 PTY 或关闭期间失效的确认不能启动后台任务。[原生测试](evidence/A3/homebrew-controller.log) |
| 文档草稿 · 配置模块的 DocumentController | 按文件 revision 保存，保持正在输入的草稿；文件冲突和失败保留未保存内容。页签持有搜索词，模块持有文档，退出确认读取 dirty。[测试](evidence/A3/document.log) |
| PTY · TerminalSessions 与 Rust session | 视图卸载解除轮询，后台会话留给所有者；恢复使用同一身份和游标；应用退出要求关闭持有的会话。 |
| 偏好 · 应用或模块 | 外观存放于 store/Preferences。Nginx 自持选中路径、扫描目录、备注和串行写队列；读回旧偏好前校验本地 revision，目录改变后等待旧扫描再重扫。持久化文件格式与 PoC 一致。 |

在 macOS arm64 实际运行 NSH check、TS 类型检查、Installed/Static/Homebrew/Document/通知/退出测试与完整 AppKit 工作流。真实 HTTP、编辑保存、日志、只读 brew、重启语言与外观通过。真实 Homebrew 安装/卸载仍未执行。[命令、原始结果、截图](evidence/A3/)

结论 **PASS**。
