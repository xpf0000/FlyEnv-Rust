# Windows 编译检查

2026-12-30，从 macOS arm64 使用已安装的目标标准库和 Zig C 工具链执行。原版基线为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，改动记录见[分阶段摘要](../../macos/desktop-storage/changes.tsv)。

```sh
cargo check --locked --offline --target x86_64-pc-windows-gnu -p flyenv-application -p flyenv-native --lib
cargo check --locked --offline --target x86_64-pc-windows-gnu -p flyenv-core --tests
```

desktop.G01 至 desktop.G05 的此平台适用代码通过编译，进程退出 0。macOS 专用部分由条件编译排除，未进行目标系统链接或实机启动。已用跨平台路径用例核对便携安装、盘符和 UNC 等表示。尚需在原生 Windows 的普通安装和便携安装下验证 Roaming、Local、卷根、私有 DACL、独占锁、路径映射及授权代理边界。
