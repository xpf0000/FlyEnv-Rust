# Flutter SDK 实窗复核

2026-12-29，macOS 15.0.1 arm64，官方 Flutter 3.50.4。脚本将 SDK 克隆到独立 APFS 目录。各会话使用临时 HOME、PUB_CACHE、ANDROID_HOME、ADB_SERVER_SOCKET，隔离宿主的设备和 Shell 配置。`FLUTTER` 指向包含 `bin/flutter` 的完整目录。`OUT` 为新的截图输出目录。

## FLT5 诊断与复制

```sh
python3 -B tests/ui/verify-flutter.py --sdk "$FLUTTER" --screenshots-dir "$OUT/doctor"
node --experimental-transform-types tests/architecture/flutter-android.mjs
node --experimental-transform-types tests/architecture/flutter-general.mjs
cargo test --locked -p flyenv-application --test flutter_commands
```

首轮在等待 SDK 版号时超过旧脚本的 20 秒等待窗口。只调整测试连接的等待策略，将冷启动等待分段。实际界面的超时仍由各自请求负责。复测退出 0，两个语言各读取一次系统剪贴板。脚本要求多行且包含 Flutter，再把完整字符串与诊断只读编辑器的 `app.value` 比较。两次都得到 `Clipboard matches the full doctor report 2107`。字符数用于描述这台主机本次的结果，不是跨环境固定值。出于隐私考虑不记录原始诊断。

General 和 Android 分别用可控的时间和延迟响应核对超时及点击重试。超时后不自动发起请求。显式重试获取新报告，旧任务结束不能清掉新任务，也不能覆盖后到的有效状态。真实 SDK 的正常报告用于核对复制，超时顺序由受控测试覆盖。独立命令记录程序核对 16 项常用命令与 9 组快捷命令，测试没有安装 APK、启动模拟器或连接真机。

## 绑定 SDK 的项目

```sh
python3 -B tests/ui/verify-runtime-services.py --flutter "$FLUTTER" --screenshots-dir "$OUT/run"
```

从项目页创建带空格工作目录的服务，选定 SDK 和独立环境文件。首次启动、改环境后重启、重开应用再启动各执行一次 `flutter --version --machine > flutter.json && exec dart service.dart`。每次启动前删除上次生成的测试报告。实测退出 0，三次报告均与选中 SDK 缓存中的版本和修订一致。监听仅在 127.0.0.1 的随机端口。响应同时核对实际 Dart 可执行文件、工作目录、项目私有 import 和环境标志。首次离页返回仍是相同 PID，重启后旧 PID 消失，停止后不保留运行进程。

| 操作 | 版号 | 环境标志 | 结果 |
| --- | --- | --- | --- |
| 首次运行 | 3.50.4 | initial | 通过 |
| 重启 | 3.50.4 | updated | 通过 |
| 重开 | 3.50.4 | reopen | 通过 |

[原版与 Native 断言](parity.md) · [模块验收](checks.md) · [实窗脚本](../../../../../../tests/ui/verify-flutter.py) · [项目运行脚本](../../../../../../tests/ui/verify-runtime-services.py)
