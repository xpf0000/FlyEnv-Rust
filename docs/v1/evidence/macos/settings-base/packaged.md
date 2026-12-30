# 通用设置的 macOS 打包验证

2026-12-29，macOS 15.0.1 arm64，NSH 0.8.1。见[通用页对照](../settings-base.md)和[行为表 SGB13、16、17](../../../modules/settings-base.md)。

## 准备测试包

以下步骤使用[精简打包脚本](../../../../../scripts/package-macos-compact.sh)中的应用构建参数，将测试 runner 的链接优化单独改为 ThinLTO，输出到临时目录。省略插件归档、Developer ID 签名、公证和分发。已有依赖缓存时可离线复测。

```sh
D="$(mktemp -d)"
mkdir -p "$D/empty" "$D/output"
export FLYENV_POC_HOME="$D/build-home" FLYENV_DATA_ROOT="$D/legacy"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/usr/bin:/bin:/usr/sbin:/sbin:$PATH"
export RUSTC="$HOME/.cargo/bin/rustc"
export CARGO_TARGET_DIR="$PWD/target" CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
export CARGO_NET_OFFLINE=true PKG_CONFIG_LIBDIR="$D/empty"
unset PKG_CONFIG_PATH LIBRARY_PATH CPATH C_INCLUDE_PATH CPLUS_INCLUDE_PATH
export CARGO_PROFILE_RUNNER_OPT_LEVEL=z CARGO_PROFILE_RUNNER_STRIP=symbols
export CARGO_PROFILE_RUNNER_LTO=thin CARGO_PROFILE_RUNNER_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_STRIP=symbols
export CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export GOFLAGS="${GOFLAGS:+$GOFLAGS }-ldflags=-s"
nsh package --target macos --out "$D/output"
APP="$D/output/FlyEnv Native PoC.app"
codesign --verify --deep --strict "$APP"
codesign -dv "$APP"
otool -L "$APP/Contents/MacOS/FlyEnvNativePoC"
```

第一次 fat LTO 链接时可用磁盘跌到约 506 MiB，本地构建保护中止了这一轮。清理本轮临时产物后，ThinLTO 构建和严格验签均返回 0。包 ID 为 `com.flyenv.native.poc`，版本 0.1.0，签名为 ad hoc。主程序 59,254,880 字节，动态库只来自系统路径。没有更改仓库的打包配置或已有发行包。

## 运行实测

在已有辅助功能和定向键盘事件权限的终端运行以下命令。依赖本机 NSH 命令和 Swift 编译器。

```sh
python3 -B tests/ui/verify-packaged-general.py --app "$APP"
codesign --verify --deep --strict "$APP"
test ! -e "$APP/Contents/Resources/nsh/assets/nsh-updater.json"
```

[测试脚本](../../../../../tests/ui/verify-packaged-general.py)复制已验签的应用到独立临时目录，核对新进程的可执行路径。[系统驱动](../../../../../tests/ui/packaged-application.swift)按包 ID 和 PID 查找菜单，附加动作限定到临时目录内的 `Private Test.app`。为避免触发服务，测试配置隐藏所有服务模块。为核对菜单折叠，前三次复用一个独立目录并显示启动组，使用不含任何服务的空组。其余各次分别创建 HOME 和数据目录。退出前逐次核对偏好字节未改变。脚本没有操作登录项、申请授权或控制已安装的 FlyEnv。

### 启动隐藏与系统托盘

测试前确认输入包不含发布源，前七次直接使用未改动的副本。通过 AppKit 的激活策略和 Core Graphics 中属于该 PID 的窗口判断主窗和面板状态。0 为 regular，1 为 accessory。14 次启动的最终脚本退出 0。

| 情形 | 实测 |
| --- | --- |
| 普通启动 | 策略 0，主窗 1200 × 800。 |
| 英文经典，共 15 个操作 | 总开关和 14 个启动组都在顶层，无 More。Show Main Window 和 Exit 排在其后。 |
| 英文经典，共 18 个操作 | 总开关和前 14 组仍在顶层。More 子菜单依次列出第 15 至 17 组，显示与退出留在顶层。分隔线不计数。 |
| 中文经典 | 策略 1，无普通窗口。按系统状态栏的 FlyEnv 图标，在原生菜单选择“显示主界面”。恢复策略 0，主窗 1200 × 800。 |
| 现代，取消 | 策略 1，打开 270 × 435 面板。Esc 只关闭面板，仍无普通窗口。 |
| 现代，显示 | 从相同面板按两次 Shift+Tab，再按空格。面板消失，策略 0，只出现一个主窗。 |
| 现代，退出 | 从相同面板按一次 Shift+Tab，再按空格。策略 0，主窗外多出 260 × 218 确认框。Esc 取消后仅保留主窗。此反例可以区分显示与退出。 |

测试先让应用初始化受管的启动组目录，再写入隔离样本。初测直接预建非空目录时，系统菜单中没有样本组。改用应用创建的目录后，按系统无障碍树核对两种边界的全部文字和顺序。

初测时锁屏会话中 AXWindows 未暴露侧栏或面板按钮，系统状态栏由 AXExtrasMenuBar 提供。状态栏操作后系统确有 270 × 435 的独立窗口。按窗口坐标投递指针事件没有恢复主窗。正式实测改为按状态栏图标后只给该测试 PID 投递按键，另从窗口数量区分结果。未操作锁屏界面，未发全局按键。开发宿主已另测真实页面切换、偏好回写与重开。此处无法断言 Dock 图标像素、前台焦点、鼠标点中按钮或面板内逐字文案。

### SGB17 同一进程切换和失焦

另用开发宿主从真实通用页切换风格。在打包前的普通开发环境运行，已有系统辅助功能权限，使用仓库的 target 目录。

```sh
export CARGO_TARGET_DIR="$PWD/target" CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
nsh check -- --listFiles
python3 -B tests/ui/verify-settings-tray.py
```

单独指定 `nsh check tests/ui/TrayProbe.tsx` 时，NSH 在 tests/ui 查找 tsconfig.json，因无独立项目配置退出 1。仓库根的 `nsh check` 和上方列出文件的命令均退出 0，列表同时包含 App.tsx、General/Index.tsx 和 TrayProbe.tsx。

[测试脚本](../../../../../tests/ui/verify-settings-tray.py)沿本次子进程找到唯一的 NSH 宿主。每次操作前重新核对 PID，Swift 复核可执行路径和状态项归属。在独立的 HOME 和数据目录关闭服务模块及自动检查。最终运行退出 0。

1. `App.tsx` 的 PID 30690，现代已选。按下系统状态项，主窗失去焦点，仅新增一个已聚焦的 270 × 435 面板。
2. 在通用点经典，面板消失，主窗保留。系统菜单含 Show Main Window 和 Exit。重复点击经典，设置文件的 inode 和纳秒修改时间都不变。关闭主窗后从系统菜单选择 Show Main Window，恢复单一主窗，无额外弹窗。
3. 在同一窗口切回现代，状态项再次打开已聚焦的面板，再按一次仅余主窗。再次选经典，在通用页改用简体中文，系统菜单立即显示“显示主界面”和“退出”。核对整份偏好，只有风格和语言变化。
4. 初测时系统 AX 接口返回两个窗口，却没有主窗尺寸，也不支持 AXRaise。另开[测试窗口](../../../../../tests/ui/TrayProbe.tsx)，复用正式 `openTrayPanel`。确认面板可见、已聚焦、主窗未聚焦后，仅调用主窗的 `focus()`。AppKit 报告主窗重新聚焦，面板从窗口列表移除。未调用面板关闭方法。这个分支测到应用内失焦，未覆盖切到其他应用或前台鼠标操作。

本次实测的是主键对应的 AXPress。已有托盘实现用 NSH 的 `Tray.set`。NSH 0.8.1 在 macOS 将次键和 Control 点击留给原生菜单，未提供独立双击事件。原版 `TrayManager.addModernStyleListener` 将次键交给现代面板。双击时原版先关闭面板，再由 `Application.ts` 的 double-click 处理器显示主窗。这个既有差异和 Windows 的失焦缓冲需单独核实。

### SGB13 自动检查更新

后七次使用同一临时副本和不同的私有数据目录。用 `nsh keygen` 和 `nsh update-manifest` 生成临时签名清单。只在副本的 `nsh/assets/nsh-updater.json` 写入测试公钥和随机回环端口，再以 ad hoc 签名。原生界面字节码 `bundle.nshc` 逐字节不变。回环服务只提供清单与签名，清单以外的资源请求均拒绝。每次核对所有请求的路径与顺序，共 11 次 GET。

| 设置与清单 | 实际请求 | 窗口结果 |
| --- | --- | --- |
| 未设置，英文，arm64 1.0.0 | latest.json、latest.json.sig | 新增提示框，Esc 后只留主窗。 |
| 开启，中文，arm64 1.0.0 | 同上 | 新增提示框，Esc 后只留主窗。 |
| 关闭，arm64 1.0.0 | 无 | 只有主窗。 |
| 开启，arm64 0.1.0 | 清单和签名 | 只有主窗。 |
| 开启，arm64 0.0.0 | 清单和签名 | 只有主窗。 |
| 开启，只有 x86_64 1.0.0 | 清单和签名 | 只有主窗。 |
| 开启，清单返回 HTTP 503 | 仅 latest.json | 只有主窗。 |

原件复验签名通过，仍无更新源配置。临时副本、密钥与回环服务均已回收。未下载或安装更新。标题、描述和三键的语言键、三个操作的顺序与两处外链的分发另见[控制器测试](../../../../../tests/architecture/settings-base.mjs)。本项未读取系统提示框内文字，未打开外链。实际原生发布渠道、代理转发及 Developer ID 分发包仍待验证。
