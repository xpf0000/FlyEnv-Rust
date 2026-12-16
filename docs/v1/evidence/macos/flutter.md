# Flutter · macOS 15.0.1 arm64

对应 [FLT1–6](../../modules/flutter.md) 和 [原版窗口](original/flutter/VISUAL.md)。在本地独立数据根、临时 HOME 和临时 SDK 副本验证。没有改动宿主的 SDK、shell 启动文件、系统信任或设备。以下命令从仓库根运行，Rust 使用 rustup stable。SDK 是官方 arm64 stable 3.41.9，ZIP 大小 2147160009，SHA256 为 d692b030a63466c44d6b2bc88583380371ecbe328f22cc4057835f59739821a1。先对照 Google releases_macos.json 中的同渠道同版本摘要。

```sh
D="$(mktemp -d)"
ZIP="$D/flutter_macos_arm64_3.41.9-stable.zip"
curl --fail --location --output "$ZIP" "https://storage.googleapis.com/flutter_infra_release/releases/stable/macos/${ZIP##*/}"
echo "d692b030a63466c44d6b2bc88583380371ecbe328f22cc4057835f59739821a1  $ZIP" | shasum -a 256 -c -
ditto -x -k "$ZIP" "$D/sdk"
FLYENV_FLUTTER_ARCHIVE="$ZIP" cargo test --offline --locked -p flyenv-interpreters --lib flutter_release::tests -- --include-ignored --nocapture
cargo test --offline --locked -p flyenv-interpreters --lib flutter
cargo test --offline --locked -p flyenv-interpreters --lib flutter_pub -- --include-ignored
python3 -B tests/ui/verify-flutter-project.py --sdk "$D/sdk/flutter"
python3 -B tests/ui/verify-flutter.py --sdk "$D/sdk/flutter" --screenshots-dir "$D/shots"
```

- 官方索引含 arm64 stable 147 行、beta 131 行。按版本及渠道取最新后 275 项。真实 ZIP 含 17918 个常规文件、4058 个目录、15 个 framework 相对链接，展开 4118754366 字节。安装测试使用预先下载的官方缓存，查真实索引、按摘要验包、暂存解压、验证、发布、发现 3.41.9、卸载。首轮三项通过，用时 121.60 秒。没有将缓存命中计作产品冷网下载。
- Flutter 专项 17 通过，另有 3 个显式集成用例独立运行。pub.dev 实际搜索 http 并核对详情与版本列表，2 项通过。官方 SDK 在独立 HOME 创建 package 再编辑项目名，通过 49.08 秒，断言保留 flutter_test 的 sdk 映射和 flutter_lints。临时替身补充依赖下载失败、过期配置、重名目录和悬空链接、并发拒绝、outdated 解析。尚未实测全部模板和设备命令。
- 共享影响面按变更选测。flyenv-core 的 zsh_sdk_exports 通过 1 项，flyenv-shared 的 archive::tests 通过 4 项。nsh test tests/ui/StaticVersions.test.tsx --target macos 通过 2 项，宽度 800、830。python3 scripts/check-wire.py --write --self-test 验证 63 个 DTO 或枚举和 322 个模块方法，含 Flutter 实际配置读取与无网络空查询。架构 runtime 和 self-test 通过。
- 初次原生窗口暴露 SDK 冷启动锁竞争。并发 doctor -v 和 --version --machine 复现后者等锁 40.79 秒。先发版本查询，完成后再发 Doctor，Android 两个查询仍独立。冷启动单独 Doctor 实测 56.99 秒，超时改为 120 秒。修复后英文窗口 SDK 断言耗时 406 毫秒。

租约和文件修订加入后复测官方安装卸载，三项通过，127.05 秒。项目包名、模板及重试修复后，Flutter 专项 18 通过，Clippy --no-deps -D warnings 与前端 tsc --noEmit 通过。官方 ZIP 测完后删除。

初次双语五页窗口共 42 组断言，28 张图。测试以临时 HOME、隔离偏好和 APFS 克隆启动。真实调用 channel，依次验证 Stable、Beta、Stable，查看 Android SDK 缺失、目录建立、PATH 部分失败和恢复，重复修复后逐行核对隔离 .zshrc，未触碰系统设备。发现多个刷新同时启动 Doctor 后改为复用进行中的请求，保留原版 Android 面板 45 秒等待提示。

项目抽屉使用 `python3 -B tests/ui/verify-flutter.py --projects-only --sdk "$D/sdk/flutter" --screenshots-dir "$D/shots"`。后台 AppKit 策略下目录面板不能获得焦点，改用指定 PID 的前台测试窗口，只允许选取私有 Flutter 夹下的临时项目。首轮两种语言共 18 组通过，含两次真实 NSOpenPanel 选择、SDK 创建、列表注册、编辑、预览、保存后读取 pubspec。未运行目标工程构建。

最终复拍见 [50 张原生窗口截图](flutter/)。常规 48 组通过，抽屉 18 组通过。960 点展开侧栏实测 [Doctor](flutter/en-general-960.png) 在命令区域内，[Detected Value](flutter/en-android-missing-960.png) 宽度大于 64 点。第一次横向表格仅显示了表头，补齐按行数计算的高度并检查七个检测项、最后一行及设备空表。另验证滚到 [Quick Actions](flutter/zh-CN-android-quick.png) 时输出区完整可见。[英文编辑](flutter/en-edit.png)与[中文预览](flutter/zh-CN-preview.png)使用新表单宽度。
