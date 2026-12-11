# 工具箱正常窗口验证

2026-12-11，macOS arm64，NSH 0.8.1。应用用隔离数据目录从 App.tsx 正常侧栏进入 Tools。两次真实 AppKit 窗口均使用生产 Rust Bridge 与模块注册。

```sh
python3 tests/ui/verify-tools.py --screenshots-dir OUTPUT
node --experimental-transform-types tests/parity/verify-original-tool-converters.mjs
cargo test --locked -p flyenv-tools --lib
```

窗口脚本两步退出 0。第一窗口以完整句子匹配 Base64 工具，实际写入 Unicode 笑脸并读取标准与 URL 安全编码。输入无效 Base64 后切换 URL 安全选项恢复结果，收藏后首页出现该工具。URL Parser 保留 IPv6 括号、重复查询键的末值并解码加号；URI 编解码显示默认转义结果，解出输入 a%2Bb。首次关闭后磁盘含实际工具 ID。第二窗口显示相同收藏，移除后首页与磁盘同时更新。脚本中粘贴使用 NSH 附加测试接口，真实系统剪贴板写入留待交互验收。

Rust 测试四项通过，覆盖收藏旧字段和修订冲突、Unicode/规范编码、查询数字键次序及 URL 字段、URI 无效输入。原版夹具覆盖独立后审发现的搜索双向包含、数字键排序、NBSP/BOM/U+0085。第一次窗口验证已跑到 URL Parser，旧脚本通过按钮接口点击输入框失败，改用原生输入接口清空后完整重跑。

[Base64](tools/tools-base64.png) · [URL Parser](tools/tools-url.png) · [URI 编解码](tools/tools-uri.png)
