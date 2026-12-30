# Linux 编译检查

2026-12-30，从 macOS arm64 使用已安装的目标标准库和 Zig C 工具链执行。原版基线为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，改动记录见[分阶段摘要](../../macos/desktop-storage/changes.tsv)。

```sh
cargo check --locked --offline --target aarch64-unknown-linux-gnu -p flyenv-application -p flyenv-native --lib
cargo check --locked --offline --target aarch64-unknown-linux-gnu -p flyenv-core --tests
```

desktop.G01 至 desktop.G05 的此平台适用代码通过编译，进程退出 0。macOS 专用部分由条件编译排除，未进行目标系统链接或实机启动。已覆盖配置根的选择和独立数据根。尚需在原生 Linux 桌面分别使用 XDG_CONFIG_HOME 与默认 ~/.config，复测旧库加锁、同路径服务目录、文件权限、二次打开和用户数据不变性。
