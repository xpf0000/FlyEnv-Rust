# Gate A2 · 公共业务组件

起点 `4e47611`，终点为本报告所在提交 `Gate A2: share native business views through module providers`。

- [ServiceManager](../../src/components/ServiceManager/) 使用 provider 绑定版本选择、目录、备注和可选的服务操作。Nginx 注册自己的详情路径。第二个只读 provider 能显示独立的版本列表，测试验证选择、刷新及服务 PID 互相隔离。
- [VersionManager](../../src/components/VersionManager/) 接收 static、brew 和主页来源。[ModulePage](../../src/components/ModulePage/) 按模块传入的标签页装配，保留原业务页面的 testID。包来源和确认文案由模块配置。
- [Conf](../../src/components/Conf/) 接收文档、语言、检查命令和可选表单，Nginx 的 http 指令解析留在模块。[Log](../../src/components/Log/) 接收读取、清空与无障碍标签，保留 64 KiB 服务端读取和 192 KiB 前端文本上限。文档测试用两个 provider 验证换行、并行保存、重载取消和冲突时保留草稿。
- [Terminal](../../src/components/Terminal/) 独立处理输入、resize、输出和订阅释放。模块提供请求与标题。两个测试源共用数值句柄仍能独立隐藏、恢复并接收一次退出通知。真实 Homebrew 7.0.17 查询和 PTY 原生测试通过。
- [基础控件](../../src/components/UI/)、[主题](../../src/theme/) 和[词典](../../src/lang/) 拆开。通用空列表和服务开关使用模块名插值，中英文仍支持原 Nginx 文案。

macOS arm64 实际执行 NSH check、TypeScript 检查、Document、独立业务及终端 provider、Localization、Appearance、EditorCommands、Terminal 与完整 E2E。集成期间首次启动读到尚未接好的会话生命周期方法；接入后全链路两次通过，含独立 HTTP、原生编辑、日志及重启偏好。具体命令、首次失败、成功原始输出、配置和 Homebrew 截图保存在[本门证据](evidence/A2/)。

结论 **PASS**。本门通过可注入的视图隔离业务，后续 A3 将安装、下载和包操作的所有权从现有模块适配器继续下移。Windows 和 Linux GUI 仍待实机。
