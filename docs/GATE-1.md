# Gate 1 · 桌面框架

界面以 FlyEnv 的 `src/render/style/index.scss`、`light.scss`、`dark.scss` 和 `components/Aside/Index.vue` 为基准。宽窗口的侧栏宽 280 pt，折叠后 45 pt，条目高 45 pt。主栏按 14 pt 左右内边距、4 pt 标签内边距、28 pt 标签高度和 20 pt 区间间距布局。原项目模块图标保留为静态导入的 SVG，应用图标来自 FlyEnv/build/icons。

## 动效与交互

侧栏行和按钮在指针经过时显示悬浮色，按下时降低不透明度。选择标签更新高亮，开关的滑块在两端之间移动。危险操作使用确认框。服务开关的最终状态取自 Rust 的检测结果。整个过程使用 Native Shell 原生控件。服务列表、编辑器、日志和终端各自拥有滚动区。
