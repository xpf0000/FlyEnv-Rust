# 首启技术栈选择独立后审

行为编号 `startup.module-onboarding`。Reviewer visual。原版固定 c39c72d。**macOS arm64 首启行为与同状态视觉通过。** 独立审查 Rust 事务、AppShell/Bootstrap 的业务初始化门槛、模块选择代次、平台过滤与 Reactivity；复验 [四张原版组件截图、尺寸和动作](../evidence/macos/original/settings.md) 与 [AppKit 正常入口](../evidence/macos/module-onboarding.md)。

- 在独立临时根运行正常 App.tsx 九个窗口。全新未完成、重复启动、真实写锁拒绝后保留卡片/可重试、保存 Node.js 后首次初始化且下次能恢复。自定义保留原未知键与隐藏项、直达 Settings→Module。只存在旧 settings.json 时接续；明确版本 0 一律重走首启。弹窗中无 sidebar、terminal-open 或服务数据根。八种预设、平台公开成员、竞态和迟到回调另用 production TS 模块验收。
- 首轮后审在 Rust 重复运行时发现 busy 偶发覆盖预期的 conflict。显式解锁的修订后，cargo test -p flyenv-application --test onboarding 连续 30 次、每次 2/2，通过。后审还在真实窗口复现坏文件 → 修复为版本 0 → 首启 Apply 后错误滞留 Settings。修订后独立正常窗口逐项验证同路径 Apply 和 All 到 nginx-tabs，自定义到 visible-hosts。保存失败和坏文件的原数据均保持。
- 终版截图宽窗英文、窄窗中文深色均为 PHP 单选，显示 11 项；八张卡片两列，滚动正文和底部三个按钮可见。原版实际宽窄对话框 780×600/480，顶部 15vh；最终原生图已复核 16 点横向内距及 368×91 卡。系统字体、按钮边缘、局部文字换行仍有差别。Settings 显隐功能的独立后审和其他平台、插件、启动组业务仍单独追踪。

实际执行 python3 tests/ui/verify-onboarding.py --screenshots-dir <独立临时目录>、node --experimental-transform-types tests/architecture/scheduling.mjs、cargo test -p flyenv-application --test onboarding。原版视图按附录命令复跑。所有截图、配置和锁均来自隔离测试根。
