# Gate A1 · Shell 与模块注册

起点 `da662e1`。终点为本报告所在提交 `Gate A1: render the application through registered modules`。

原版 AppModuleItem 的 typeFlag、moduleType、asideIndex、标签、可选服务开关和页面进入 [AppModules](../../src/core/AppModules.ts)。保留导航目录已有的 71 项，再单独注册设置。重复 ID 拒绝注册；不可用平台不可选择；移除活动项优先恢复配置的默认页，继而选择首个可用页面。占位项可查看未迁移说明，服务开关禁用。

[组装入口](../../src/app/Composition.ts) 负责注册 Nginx 和 Setup，并指定初始页。[布局与路由](../../src/app/) 仅使用注册能力。模块分别提供初始化、状态刷新、服务关闭和草稿检查。退出控制器合并重复请求，取消时不执行停止操作，停止失败时保留窗口。通用通知保留最多 60 条记录，模块仍负责将自身的错误翻译为对应提示。

| macOS arm64 实际验证 | 结果 |
|---|---|
| nsh check、Registry、Notification | 通过。注册测试覆盖非服务工具、未知 ID、平台限制、重复注册、排序、占位与活动项移除。最初在原生视图创建时直接运行可变状态测试，测试窗口无内容；改成先挂载、再由测试按钮触发同一组断言后通过。[命令与原始输出](evidence/A1/) |
| Lifecycle、Gate0、Appearance、EditorCommands、Shell | 通过。生命周期测试检查重复退出手势、取消后再次退出和模块停止失败。宽窄窗口包含折叠、占位和多个业务页面。[实测记录](evidence/A1/ui/results.tsv) |
| verify-workflow.py | 使用独立数据根，真实下载、保存配置、启动并访问 HTTP、检查日志、停止服务、保存设置并重启。脚本增加可选截图目录，保留历史截图。[工作流输出](evidence/A1/ui/workflow.log) |
| 10 张同窗口截图 | 对比 A0，服务、版本、占位和窄窗口的归一化 RMSE 小于 0.00031。配置与日志包括真实路径、端口和时间，比较保存了原始值。[数据](evidence/A1/ui/compare.tsv) · [截图](evidence/A1/ui/screens/) |

结论 **PASS**。业务 store 和 Rust 的既有路由仍由模块适配，后续分别在 A3 与 A5 处理。平台覆盖沿用 A0。
