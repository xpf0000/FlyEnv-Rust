# RustFS macOS arm64 包内实际目录选择

从干净的本地提交 c1132ebed5a274fe3e1e013ff59a0f71d03c71df 构建。macOS 15.0.1（24A348）arm64，Rust 1.100.1，NSH 0.8.1（98b97b1）。定位仓库 README 的正常 macOS arm64 打包命令，使用本机 ad hoc 签名。包标识为 com.flyenv.native.poc，0.1.0 build 1。

| 证据 | 结果 |
| --- | --- |
| ZIP | [本地预检 ZIP](../../../../dist/v1-preflight-macos-c1132eb/FlyEnv-Native-PoC-macOS-arm64.zip)，25,370,561 字节，SHA-256 c412f512a098689dac765a574a9cd3f031a124896d423d3c4c5d2187f7980724。全部 ZIP CRC 检查通过，含 621 个许可证文件。 |
| 解包应用 | arm64 可执行 51,366,704 字节，SHA-256 f9a78b6a98895de56346e3b0fbeef04cc554892378de8403ca34dad315255f3e，与打包时二进制一致。通过系统严格深度签名验证。 |
| 文件选择面板 | 对同一官方 1.0.7 归档中两个独立解出文件身份分别选择中文、空格及单引号目录。两次正向选择直接保存在真实 storage.json。三次点击原生 Cancel，各次字节不变。重开后两条映射正确。原始测试文件未改，未创建默认数据卷。 |
| 独立复跑 | 首轮未能通过 AX 识别取消面板，原因未确定。两个后续完整运行均退出 0，PIDs 52796 / 52882 和 52996 / 53131。后一轮使用无诊断的普通系统助手。 |
| 资源 | LaunchServices 明确新建私有进程，凭实际 PID 和二进制路径仅回收测试应用。测试根、解包目录及约 292 MiB 的构建 worktree 已回收。 |

系统目录面板使用实际 AppKit 框架和原生键盘输入，容器进程使用自己的私有设置。重复验收前已分别验证 ZIP 与解包签名。测试夹具中的同版本不同 bin 仍作两个独立条目。产品目录选择点仍是原版 Service 页右侧的 Edit。 [测试脚本](../../../../tests/ui/verify-packaged-rustfs-picker.py) · [产物验证与正常重试摘录](rustfs/packaged-picker-results.txt)

```sh
nsh package --target macos --arch arm64 -o "$package_dir"
python3 scripts/archive-macos.py --dist "$package_dir"
python3 -B tests/ui/verify-packaged-rustfs-picker.py \
  --app "$unpacked_app" --archive "$official_rustfs_archive"
```
