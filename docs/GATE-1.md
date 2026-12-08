# Gate 1 · 桌面框架

界面以 FlyEnv 的 `src/render/style/index.scss`、`light.scss`、`dark.scss` 和 `components/Aside/Index.vue` 为基准。宽窗口的侧栏宽 280 pt，折叠后 45 pt，条目高 45 pt。主栏按 14 pt 左右内边距、4 pt 标签内边距、28 pt 标签高度和 20 pt 区间间距布局。原项目模块图标保留为静态导入的 SVG，应用图标来自 FlyEnv/build/icons。

## 动效与交互

侧栏行和按钮在指针经过时显示悬浮色，按下时降低不透明度。选择标签更新高亮，开关的滑块在两端之间移动。危险操作使用确认框。服务开关的最终状态取自 Rust 的检测结果。整个过程使用 Native Shell 原生控件。服务列表、编辑器、日志和终端各自拥有滚动区。

## 源码和实测

- Native Shell 0.8.1 的窗口由 `App.tsx` 创建；隐藏标题栏顶部保留 18 pt 原生 `desktop.windowDrag` 区域。标签和按钮位于拖动区之外。使用同样 18 pt 拖动区的独立 AppKit 窗口实测，系统鼠标拖动将窗口从 (660, 156) 移到 (680, 164)，宽高保持 600 × 400 pt。[拖动实测记录](evidence/ui-titlebar-appkit.txt)
- `src/navigation.ts` 静态映射原项目 71 个内置模块、17 个分类。实际窗口以 `platform.os` 过滤，仅渲染当前滚动范围内的导航项。其他模块的入口可打开并显示具体的未迁移模块名。导航按钮、表格及文件操作使用原生文本、按钮、列表、菜单、确认框、开关和可选择文本。
- `src/NginxService.tsx` 以真实扫描结果绘制版本、路径、备注、环境变量、别名、服务、操作列。窗口变窄时，辅助列转入详情。环境/别名反映已有发现结果，本 PoC 不提供修改用户 shell 配置的入口。
- 检查原版同机实际窗口，参考 [Nginx 服务页](screenshots/flyenv-nginx-service.png) 与 [错误日志页](screenshots/flyenv-nginx-error-log.png)。其窗口保留真实用户的模块筛选与插件；PoC 展示自己的内置实例和受管理状态，因此列表内容、当前版本、终端按钮会有差别。
- 真实共享控件的状态和键鼠交互由 [AppKit 验证输出](evidence/ui-controls-appkit.txt) 和 [Headless 验证输出](evidence/ui-controls-headless.txt) 记录。`tests/ui/Appearance.test.tsx` 通过标签点击、开关切换、语言下拉、暗色切换检查控件可操作性。业务页面的启动及整窗比对以 Gate 6 截图与实测记录为准。

原应用的浮动截图工具、完整设置面板、应用日志聚合以及第三方插件自定义条目未迁移。右下角提供可恢复的终端入口，左上角活动记录展示本次会话的受管理操作。窗口缩放、辅助功能和双语文本的逐项像素验收仍需人工复核。

## 同尺寸窗口比对

同机以 1519 × 934 pt 比对[原版服务页](screenshots/flyenv-nginx-service.png)与[原生服务页](screenshots/poc-nginx-service.png)。侧栏右缘均在窗口 x=280 pt，顶部标签和服务卡片起始位置一致。根据原版 `ServiceManager/index.vue` 将版本、备注、环境、别名、服务、操作列对齐为 140、140、100、120、110、100 pt，路径占剩余宽度，选中版本及其路径使用强调色。原版当前用户精简了导航，本次验证按要求保留完整内置模块导航。服务页底部有受管理进程的状态和 PID，右下角按钮可恢复真实终端。对比截图中的错误日志内容取决于各自的数据目录。独立数据目录尚未生成错误日志时，窗口明确显示文件状态。[原版错误日志](screenshots/flyenv-nginx-error-log.png) · [原生错误日志](screenshots/poc-nginx-error-log.png)
