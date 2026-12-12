# macOS arm64 集成包预检 4109eaa

2026-12-12 从干净的 Git 归档 `4109eaa7464343168a394a26ab3d1abde13f657b` 构建。`326333e` 与该归档的应用源码、Rust workspace 及三份依赖锁内容相同，之后的差异为打包脚本、原版夹具和文档。环境为 macOS 15.0.1（24A348）arm64、NSH 0.8.1（98b97b1）、Rust 1.100.1。

| 项目 | 实际结果 |
| --- | --- |
| 当时的归档 | `dist/v1-preflight-macos-4109eaa/FlyEnv-Native-PoC-macOS-arm64.zip`，21,738,139 字节。SHA-256 `195045911fed56e0064e4d0629e9de0dd9fdaa5a41a799e0ba711e749342e366`。后来由 `fd793df` 预检包替换并清理。 |
| 应用元数据 | `com.flyenv.native.poc`，`0.1.0` build 1。解包后 `codesign --verify --deep --strict` 退出 0，本地 ad hoc 签名。`lipo -archs` 返回 `arm64`。 |
| 发行声明 | `Licenses/` 中共 621 个文件。FlyEnv 声明与仓库保留的原版文本逐字相同，索引覆盖当前 runner 的 372 项 Rust 依赖。 |
| 解包启动 | 用独立用户、临时及旧资料路径启动三次，按各次子 PID 观察到原生首窗。样本为 992.1、285.4、209.1 ms，仅用于启动冒烟。测试辅助程序随后回收子进程。 |
| 包内 Nginx | macOS 仍处于锁屏。标准原生控件脚本在 `nav-nginx` 等待超时，外部辅助功能工具退出 5，Python 返回 1。该次没有到达服务启动，测试应用 PID 39618 已回收。上一预检的真实 Nginx、配置重开与正常退出证据另行保留。 |

在同一锁屏会话下重新解包此前通过完整流程的 `0a0ffb2`，重复标准命令也在 `nav-nginx` 超时。两次锁屏尝试都未达到服务启动，`0a0ffb2` 在可访问桌面会话中的已记录结果仍保留。

构建使用 `CARGO_BUILD_JOBS=1`、`CARGO_INCREMENTAL=0` 及已安装的锁定依赖离线完成。扩展、TSX 和 runner 分别成功，NSH 记录三个 `@font-face` 跳过警告。`Cargo.lock`、`.nsh/rust/Cargo.lock` 和 `nsh.lock` 与 Git 源码中的字节一致。清理编译与解包副本时，三个保留预检包的哈希均已核对。上一 macOS 归档及其实际工作流见[0a0ffb2](release-preflight-0a0ffb2.md)。

```sh
nsh package --target macos --arch arm64 -o /path/to/private/release
python3 scripts/archive-macos.py --dist /path/to/private/release
unzip -tq /path/to/private/release/FlyEnv-Native-PoC-macOS-arm64.zip
swiftc scripts/measure-launch.swift -o /path/to/private/measure-launch
/path/to/private/measure-launch "UNPACKED_APP/Contents/MacOS/FlyEnvNativePoC"
python3 tests/ui/verify-packaged-nginx.py --app UNPACKED_APP --nginx NGINX_BIN
```

完整包内 Nginx 工作流、正常退出、多模块验收及签名发行仍由[候选清单](../../RELEASE-CHECKLIST.md)跟踪。
