# macOS 应用偏好副本导入

在 macOS 15.0.1 arm64 的正式设置与首次引导页面验证。固定原版 c39c72d 的 `ConfigManager` 在真实 Electron 中用 electron-store 写出隔离 `user.json`。1200×800 英文浅色用真实 NSOpenPanel 选择该副本，预览显示语言、主题和显隐的差异。四次系统选择及 30 段 AppKit 操作通过。取消后两份目标文件字节一致。确认后当前窗口切换简体中文与深色外观，Nginx 按源选择隐藏。已有站点显隐保留当前明确选择。两处重开保持，设置页在 800×640 再验证。源文件全程只读。[运行日志](window.log) · [首次引导预览](onboarding-en-1200-light-preview.png) · [窄窗重开](settings-zh-800-dark-reopened.png)

115 项应用 Rust 单元用例与 4 项引导和编辑器集成用例通过。8 项按各用例的外部前置条件跳过。独立 macOS 探针另验证早期启动的 DNS 只消费已提交语言、目录同步 EIO 回滚、0555 旧配置根读取及 0400 已有锁。协议、NSH 和作用域 Clippy 检查通过。[独立后审](../../../reviews/legacy-application-preferences-post.md)

~~~sh
cargo test --locked --offline -p flyenv-application --lib --test onboarding --test editor_preferences
cargo clippy --locked --offline -p flyenv-application --lib --no-deps -- -D warnings
python3 scripts/check-wire.py --write --self-test
python3 -B tests/ui/verify-legacy-preferences.py --original ../FlyEnv --screenshots-dir "$(mktemp -d)"
~~~

导入范围由当前原生消费者限定。未识别字段、运行 PID、许可证及包含凭证的代理输入独立处理。签名包内测试和其他用户数据所有者继续验收。

## 共享组件复验

首启和设置入口现从 `src/components/Settings/LegacyPreferences.tsx` 装配同一个对话框。独立后审比对对话框、两个调用点和六组语言字段。架构运行时检查与负例自检均退出 0。

```sh
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-legacy-preferences.py --original ../FlyEnv --screenshots-dir /tmp/flyenv-legacy-preferences-shared
```

2026-12-19，macOS arm64 复跑退出 0。固定原版 Electron 写入私有副本，首启与设置都通过系统文件选择器完成预览、取消、导入与重开。在两个入口取消后保留两份本地偏好与原始副本字节。重开后保留导入的简体中文、深色、模块显隐与首启状态。
