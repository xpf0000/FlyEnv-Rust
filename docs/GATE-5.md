# Gate 5 · 主题与语言

## 实现与对照

`src/theme.json` 取色于原版 `style/theme/light-tokens.scss`、`style/theme/base-tokens.scss`、`style/dark.scss`。主题包含应用背景、侧栏、卡片、边框、前景与弱化文本、主色及悬浮色、选中背景、开关、成功、警告、危险与禁用状态。字号、控件密度和圆角在 `src/ui.tsx` 中集中定义；业务侧优先复用公共组件与语义类。Native Shell 的主题同时作用于 Editor、弹窗、菜单和终端所在的视图树。

`src/preferences.ts` 使用 `setTheme`、`setColorScheme` 和 `setLocale`。Rust `ext/flyenv-native/src/settings.rs` 验证并原子写入独立的 `settings.json`。并行发生的用户设置修改按操作顺序写入。语言为英文和简体中文，缺省英文。原版设置可选择亮色、暗色或跟随系统，本版另外提供四个强调色。服务运行统一保留原版绿色开关。

`src/i18n.ts` 管理业务文案、回退及花括号参数，导航数据亦含两种语言。第三方二进制的诊断、日志、路径、终端输出保留原文。系统确认框使用两种语言的操作标题，平台标准按钮顺序遵循当前系统约定。

## 验证方法

1. 在 Settings → General 切换语言、主题与颜色，返回 Nginx。核对标签、开关、搜索框、日志、终端标题和操作按钮。
2. 切换回跟随系统，在 macOS 外观设置中改变系统外观，观察原生 Editor 和工作区。
3. 退出并再次运行同一个数据目录，核对语言、强调色、主题和所选版本；确认原 FlyEnv 的偏好文件不受影响。

运行证据由 Gate 6 的桌面检查补充。TSX 类型检查与 Rust 保存测试不覆盖中文输入法、辅助技术朗读或真实操作系统切换，因此这些项目另需人工检查。

## 已执行的控件测试

在独立 Native Shell 0.8.1 测试入口挂载生产使用的 `Toggle`、`Segments`、`ChoiceField`、`Action`、词典和 `theme.json`。依次操作服务开关、Configuration 标签、语言选择与暗色按钮，断言已选标签和开关在语言变化后保持、简体中文参数插值正确、暗色背景为 `#1d2033ff`。Headless 和 macOS AppKit 各执行 1 项，通过。仓库中的可重跑入口为 `nsh test tests/ui/Appearance.test.tsx` 及其 `--target macos` 形式。首次检查误将实际八位 RGBA 期望为六位 RGB，修正测试断言后重跑。两次原始结果见 [Headless](evidence/ui-controls-headless.txt) 与 [AppKit](evidence/ui-controls-appkit.txt)。

该测试使用真实 UI 控件；外观持久化和实际应用重启需要结合 Gate 6 的独立数据目录工作流验收。AppKit 发出底层 Tokens 平台通知忽略和字体规则跳过的警告，受测颜色值、文案与选中状态均按预期变化。终端 ANSI 颜色与原版终端主题仍需并排人工检查。
