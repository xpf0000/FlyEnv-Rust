# 帮助程序的本地 macOS 归档

2026-12-28，Apple Silicon，Rust 1.100.1，NSH 0.8.1。原版基线 c39c72df，新版从 a8715b64 和原工作区继续。本机包来自本次未提交的工作区，包含任务开始时已经存在的更改。对应的服务版本和安装策略见[帮助程序工作包](../../modules/helper.md#hlp02-macos-归档和安装)。

## 复现

在仓库根使用独立输出目录。需要本机 Go、macOS SDK、AppleScript 编译器、Rust、NSH 及项目依赖。验证过程中复用同一份 Cargo 构建缓存，编译时设置两个任务。默认的全量 LTO 两次在最后链接时使系统交换文件增长，可用空间降到 1 GiB 以下。两次都由本轮验证的空间保护中止。交付包仅在命令环境中改用 ThinLTO，保留仓库的发布配置和签名要求。下列命令检查实际 Release 应用。插件验证用临时数据，授权小程序仅检查签名、身份、资源与启动配置。

~~~sh
D="$(mktemp -d)"
export CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR="$D/target"
export CARGO_BUILD_BUILD_DIR="$PWD/target"
export CARGO_NET_OFFLINE=true GOWORK=off GOPROXY=off GOTOOLCHAIN=local
mkdir -p "$D/dist"
cargo build --locked --offline --release --manifest-path crates/plugin-worker/Cargo.toml --bin flyenv-plugin-worker
CARGO_PROFILE_RUNNER_LTO=thin nsh package --target macos --out "$D/dist" -v
python3 -B scripts/test-archive-macos.py --app "$D/dist/FlyEnv Native PoC.app" --worker "$D/target/release/flyenv-plugin-worker"
python3 -B scripts/archive-macos.py --dist "$D/dist"
zip="$D/dist/FlyEnv-Native-PoC-macOS-arm64.zip"
shasum -a 256 "$zip"
ditto -x -k "$zip" "$D/unpacked"
app="$D/unpacked/FlyEnv Native PoC.app"
codesign --verify --deep --strict --all-architectures --verbose=2 "$app"
plutil -extract FlyEnvHelperProtocolVersion raw "$app/Contents/Info.plist"
xcrun swiftc scripts/measure-launch.swift -o "$D/checklaunch"
mkdir "$D/profile" "$D/profile/data"
HOME="$D/profile" ZDOTDIR="$D/profile" FLYENV_DATA_ROOT="$D/profile/data" "$D/checklaunch" "$app/Contents/MacOS/FlyEnvNativePoC"
~~~

## 已验证的本机包

[本地 ZIP](../../../../dist/FlyEnv-Native-PoC-macOS-arm64.zip) 共 48,203,444 字节。SHA-256 为 `775e46a7033e81ecb34d564fadcee4b8b221cd284c41876f15d7888d67685d56`。这是该次归档的校验值，重新打包会受文件时间等影响。

| 解包后的文件 | 签名标识 | 核对结果 |
| --- | --- | --- |
| FlyEnv Native PoC.app | `com.flyenv.native.poc` | Mach-O arm64。应用及嵌套代码验签通过。Info.plist 的 FlyEnvHelperProtocolVersion 为 51 |
| Contents/Resources/helper/flyenv-helper | `flyenv-helper` | arm64，0755，无隔离标记，标识与签名符合本地归档要求 |
| Contents/Helpers/FlyEnv.app | `com.flyenv.native.poc.helper-prompt` | arm64，名称 FlyEnv Password Prompt，后台模式，图标与源文件逐字节一致，授权配置为 production |
| Contents/Helpers/flyenv-plugin-worker | `com.flyenv.native.poc.plugin-worker` | arm64。独立数据根的 runtimeInfo 通过 |

- 实际校验交付 ZIP 的 CRC、嵌套文件、标识和签名，另核对源码包的插件进程依赖 39 条均包含在 518 条 Rust 依赖中。Go 与 Helper 许可证均随包附带。交付包的前端 `Contents/Resources/nsh/bundle.nshc` SHA-256 为 `dfa90ba85eeacbbcbed930dadb963efec5e4cab34d002a1113fd952972379875`。
- `test-archive-macos.py` 另用同一应用测试非法工作进程输入。拒绝符号链接后，之前的测试归档未改变，临时目录已清理。打包前后两个 Cargo.lock 校验值一致。
- 在单独的本机配置和同一临时应用数据根内启动三次。每次均观察到该进程的首窗，耗时 478.7、328.0、263.5 毫秒。检查完分别结束测试进程。该观测只确认解包后能启动，不作机器之间的性能比较。

## 验证边界

本机归档用 ad hoc 签名。签名可检查包和嵌套代码在归档后是否完整，不能代替 Developer ID。正式安装仍要求原团队的签名。这里没有向系统域注册服务、替换现有服务、申请系统授权或发布安装包。对全新机器的安装、拒绝、升级及发布中断，请按[安装验证](helper.md#macos-安装资源)在获准的隔离环境复测。
