# macOS arm64 预检包 0e9e0c92

从干净的 detached worktree 以锁定源码构建。NSH 打包生成的应用经归档脚本加入原生插件 worker、许可清单及 llama.cpp 迁移工具。解压后应用和 worker 的本地 ad hoc 签名均通过严格 `codesign` 校验，应用二进制为 arm64。

- 路径 `dist/v1-preflight-macos-0e9e0c92/FlyEnv-Native-PoC-macOS-arm64.zip`
- 大小 35,485,375 字节
- SHA-256 `1e3675efb1ca0631a4afd1a5146ac88193e8061e33a6e5ee15a6eab22469a7b9`

使用固定原版 Electron 实际生成隔离 `user.json`。解包应用经 LaunchServices 启动后，系统前台仍为 `com.apple.loginwindow`，AppKit 辅助功能无法取得主窗口。普通引导既有按钮的对照也失败，未进入签名包的偏好导入。独立 reviewer 已回收测试进程。该次诊断、校验和与复跑入口保存在同目录 `legacy-preferences/RESULT.md`。

仓库内[应用偏好实窗记录](legacy-preferences/README.md)来自开发宿主。这个 ZIP 用于逐项发行预检。
