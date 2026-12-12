# macOS arm64 集成包预检 fd793df

2026-12-12 从干净 Git 归档 `fd793df511a9e884d051be156983b96f72194cab` 构建，包含 Unix Cron 写入结束时显式释放账户锁的修复。环境为 macOS 15.0.1 arm64、NSH 0.8.1（98b97b1）、Rust 1.100.1。扩展、TSX、发行 runner 及归档均完成。构建器记录三个 `@font-face` 跳过警告。根 Cargo 锁、NSH Cargo 锁和 `nsh.lock` 与该提交的文件逐字一致。[当前主线回归](integration-fd793df.md)

| 项目 | 实测 |
| --- | --- |
| 本地 ZIP | `dist/v1-preflight-macos-fd793df/FlyEnv-Native-PoC-macOS-arm64.zip`，21,736,708 字节，SHA-256 `a6bf7cc7bffd9dc074bc2b1edc7a6e37124e4337ce09b3361455acf31778024b`。 |
| 应用身份与签名 | `com.flyenv.native.poc`，`0.1.0` build 1。本地 ad hoc 签名通过 `codesign --verify --deep --strict`，Mach-O 为 arm64。 |
| 发行声明 | `Licenses/` 中 621 个文件，声明与原版 FlyEnv 文本逐字一致。索引涵盖实际 macOS runner 的 372 项 Rust 依赖。 |
| 解包启动 | 三个子 PID 在私有根目录均显示原生首窗，样本为 693.8、219.1、220.0 ms，仅作启动冒烟。测试辅助程序随后回收各进程。 |
| 包内 Nginx | 解锁后对同一 ZIP 重复两次完整流程，均退出 0。用原生控件选择 Homebrew Nginx 1.27.5，隔离服务实际返回 HTTP 200、测试正文并写入访问日志。应用退出后服务 PID 和监听已回收。两次均重开同一私有根，恢复确切选择和配置字节，再次正常退出。 |

```sh
nsh package --target macos --arch arm64 -o /path/to/private/release
python3 scripts/archive-macos.py --dist /path/to/private/release
unzip -tq /path/to/private/release/FlyEnv-Native-PoC-macOS-arm64.zip
swiftc scripts/measure-launch.swift -o /path/to/private/measure-launch
/path/to/private/measure-launch "UNPACKED_APP/Contents/MacOS/FlyEnvNativePoC"
python3 tests/ui/verify-packaged-nginx.py --app UNPACKED_APP --nginx NGINX_BIN
```

首次锁屏运行停在导航 `nav-nginx`，辅助功能工具退出 5，整体退出 1，受测 PID 79721 已回收。之后两次解锁运行使用同一归档，应用 PID 分别为 83638、85398，Nginx PID 分别为 83680、85423，回环端口为 57054、57675。

包内标准脚本在应用初始化后的私有文件写入测试配置，以验证它确实在同一份配置上启服和重开。额外尝试通过外部辅助功能赋值触发表单保存，原生字段赋值未触发应用写回。GUI 写后重启已在 macOS 正常开发窗口和 Linux 包内另行验证。[macOS 配置窗口](config-restart.md) · [Linux 原生预检](../linux/release-preflight-e89b50c.md)

当轮验证 ZIP 完整性和 SHA-256，并清理编译目录及被替换的 `4109eaa`、`0a0ffb2` 和 `78029b1` 本地副本。随后 `1044e6e` 通过包内复测，清理本 ZIP 与校验副本。解包应用的 `codesign --verify --deep --strict` 通过，执行文件 SHA-256 为 `442f45c0681b9664b730bc50a5090195239c8c7a505869ef6fbd803cd3f0a9c5`。重新校验 `eae1a62` ZIP 后移除了这个较早的解包副本，回收约 49 MiB。[当前 macOS 预检](release-preflight-eae1a62.md) · [同机发行窗口对照](window-fd793df/README.md)
