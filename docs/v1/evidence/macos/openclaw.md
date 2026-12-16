# OpenClaw · macOS arm64

2026-12-16，App.tsx 普通入口。对照[原版 60 帧](original/openclaw/README.md)和[原生 62 帧及 SHA256](openclaw/sha256.txt)。独立临时用户目录、模拟 CLI、安装器和 launchctl，真实应用、PTY、桥接和 JSON 落盘。没有执行实际安装、sudo、访问账号、变更真实 LaunchAgent 或启动外部网关。

- cargo test --locked --offline -p flyenv-ai-cli --lib 52 项通过。cargo clippy --offline --locked -p flyenv-ai-cli --all-targets --no-deps -- -D warnings 通过。python3 scripts/check-wire.py --write --self-test 匹配 63 个类型、465 个方法。覆盖坏版本命令、未知命令拒绝、非零 start 后 bootstrap 仍成功、stop 失败及状态失败。
- node ../FlyEnv/node_modules/typescript/bin/tsc --noEmit、python3 scripts/check-architecture.py --runtime 和 --self-test 通过。nsh test tests/ui/OpenClaw.test.tsx --target macos 7 项通过，覆盖 119 条命令、43 条预填、6 条确认刷新、双语文案、Dashboard 协议、并发和失败状态。共享控件关联的 Hermes.test.tsx 5 项、verify-hermes.py --details-only --language en --screenshots-dir OUTPUT 通过。
- python3 -B tests/ui/verify-openclaw.py --language en --screenshots-dir OUTPUT 及 zh 在英文 1200 浅色和中文 900 深色窗口完成了七对命令组截图。首次后续操作因屏幕外控件尚未布局中断。补充滚动定位后，同命令加 --workflow-only 运行全部业务步骤，两个语言均退出 0，未重复采集命令组。含双缺失、安装中切页、普通安装与专用安装的差异、预填取消、普通命令、双更新、Dashboard 显隐、3 秒复查和 6 秒失败、停止和 JSON 配置保存。模拟器断言两个更新各一次、配置保存后文件为 {}、命令组安装仅一次。入口更新使用 version-update 和 version-update-done 取代原版报错画面。
- 仍待应用代理、系统隐藏文件选择、真实安装和真实网关验证。本轮没有测试第三方构建或无关服务全流程。
