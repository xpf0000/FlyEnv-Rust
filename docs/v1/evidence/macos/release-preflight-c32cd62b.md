# macOS arm64 版本偏好预检包

从干净检出的 `c32cd62b1e24d5fa3a4d5e2254877454e9afc7f4` 使用锁定 Rust 依赖构建。版本偏好、原版 Electron 备注导出工具和原生插件 worker 包含在同一归档。

- ZIP `dist/v1-preflight-macos-c32cd62b/FlyEnv-Native-PoC-macOS-arm64.zip`
- 大小 35,538,607 字节
- SHA-256 `694978b8a1a5865a7da4bdab2cdb9e3cbcf51f8c485916d61e1d389bc39fcc3e`

独立 reviewer `packed_version_preferences` 用 `unzip -tqq` 检查完整性，以 `codesign --verify --deep --strict` 校验解包应用和 worker 的 ad hoc 签名，并用 `lipo -archs` 核对两个可执行文件都为 arm64。随包的 `Migration Tools/llama.cpp` 四个文件与构建提交逐字节一致。

独立审查实际执行了随包 `export.py`。用原版 c39c72d 和 Electron 39.8.10 写入四组原版资料，正常、缺失、过期及损坏均通过，原始资料和副本字节不变。正常分支同时检查输出权限 0600、拒绝覆盖和拒绝把输出写回资料目录。可从解包目录把 `tests/parity/version-notes/run.py` 的 `EXPORTER` 指向随包脚本后执行 `original_storage()` 复跑四组。

解包后的应用通过 LaunchServices 在隔离的数据目录启动，进程在观察期内存活并已回收。此时桌面重新锁定，仍需在签名包内复测 AppKit 文件选择及整个导入交互。[开发宿主的真实 AppKit 实测](legacy-versions/README.md)单列四次系统文件选择、预览取消、确认和重开，以及九张窗口截图的独立视觉审查结论。
