# macOS arm64 集成包预检 fd793df

2026-12-12 从干净 Git 归档 `fd793df511a9e884d051be156983b96f72194cab` 构建，包含 Unix Cron 写入结束时显式释放账户锁的修复。环境为 macOS 15.0.1 arm64、NSH 0.8.1（98b97b1）、Rust 1.100.1。扩展、TSX、发行 runner 及归档均完成。构建器记录三个 `@font-face` 跳过警告。根 Cargo 锁、NSH Cargo 锁和 `nsh.lock` 与该提交的文件逐字一致。[当前主线回归](integration-fd793df.md)

| 项目 | 实测 |
| --- | --- |
| 本地 ZIP | `dist/v1-preflight-macos-fd793df/FlyEnv-Native-PoC-macOS-arm64.zip`，21,736,708 字节，SHA-256 `a6bf7cc7bffd9dc074bc2b1edc7a6e37124e4337ce09b3361455acf31778024b`。 |
| 应用身份与签名 | `com.flyenv.native.poc`，`0.1.0` build 1。本地 ad hoc 签名通过 `codesign --verify --deep --strict`，Mach-O 为 arm64。 |
| 发行声明 | `Licenses/` 中 621 个文件，声明与原版 FlyEnv 文本逐字一致。索引涵盖实际 macOS runner 的 372 项 Rust 依赖。 |
| 解包启动 | 三个子 PID 在私有根目录均显示原生首窗，样本为 693.8、219.1、220.0 ms，仅作启动冒烟。测试辅助程序随后回收各进程。 |
| 包内 Nginx | 本机在锁屏。原生控件脚本未取得 `nav-nginx`，辅助功能工具退出 5，整体命令退出 1。没有到达服务启动。受测应用 PID 79721 已回收。 |

```sh
nsh package --target macos --arch arm64 -o /path/to/private/release
python3 scripts/archive-macos.py --dist /path/to/private/release
unzip -tq /path/to/private/release/FlyEnv-Native-PoC-macOS-arm64.zip
swiftc scripts/measure-launch.swift -o /path/to/private/measure-launch
/path/to/private/measure-launch "UNPACKED_APP/Contents/MacOS/FlyEnvNativePoC"
python3 tests/ui/verify-packaged-nginx.py --app UNPACKED_APP --nginx NGINX_BIN
```

清理了本轮生成的源码副本、编译目录、重复解包，以及已被替换的 `4109eaa` ZIP。保留本包和此前完整实测包 `0a0ffb2`。在可访问的桌面会话中后者已实测真实 Nginx、配置重开和正常退出。Linux arm64 预检另有归档和实装记录。[上一份完整 macOS 包内验收](release-preflight-0a0ffb2.md) · [Linux 原生预检](../linux/release-preflight-e89b50c.md)
