# Http Serve 正常 macOS 窗口

macOS 15.0.1 arm64，NSH 0.8.1。普通 App.tsx 的私有应用目录，英文浅色 1200/960/800 点、中文暗色 960 点。固定原版 Vue 的同态布局和实际 HTTP 可分别重放。 [原版实拍](../original/http-serve/README.md) · [独立后审](../../../reviews/http-serve-post.md)

| 路径 | 实际结果 |
| --- | --- |
| 空态、AppKit 目录拖放 | 三种合法宽度的工具栏、空框、运行卡通过位置断言。测试代理沿 AppKit 文件事件进入 Rust View，两目录分别注册，重复项和普通文件不入库。 [英文宽窗](1200-en-empty.png) · [英文展开 960](960-en-expanded-empty.png) · [英文折叠 800](800-en-folded-empty.png) |
| 系统结果 | 同一真实应用 PID 80695 各持有端口 59748 和 59749，分别返回该目录内容及 HEAD 元信息、通配 CORS。第三个新目录在离页前提交，回页查看真正的 HTTP 监听，前两个端口继续服务。 |
| 二维码 | 约 1000 ms 悬停显示 240 点 PNG，悬停下载图标时仍在。实际 AppKit 截图由 Apple Vision 解码，结果与当前回环 URL 完全相同。 |
| 确认、关闭与持久化 | 原生确认框取消保持服务。独立停掉首根后邻根继续运行。应用退出关闭两个监听，重开按保存顺序恢复为停机，空地址不显示 None。失效目录启动失败后仍保留，复位后可启动。确认移除保留文件，释放该端口，其余目录独立。 [英文确认局部](1200-en-remove-confirm-detail.png) · [中文确认局部](960-zh-remove-confirm-detail.png) · [中文重开](960-zh-restored-stopped.png) · [中文移除](960-zh-removed.png) |

最终正常窗口 20 次脚本阶段均通过，主验收退出 0，14 张实拍原件留在私有验收输出，仓库保留空态、停机及确认框局部。首轮 AppKit 的测试 ID 命中确认框全窗宿主，尺寸断言提前退出，修正为测量 420 点内容层后两轮通过。前审的上传图裁切、标签压缩及二维码箭头均已按原版源修正并独立实照复核。最终中文确认框在 AppKit 采样为 RGB 44/47/65，原版为 50/54/74，布局与中文动作仍已复测。

[解包应用](../release-preflight-8017d89.md)的空态和顶部 Add 两处系统 NSOpenPanel 均已验证选择与取消。真实 Finder 拖放和路径按钮、浏览器标签、二维码 SavePanel 的取消与覆盖继续分别核验。旧版配置数组导入由 W9 数据兼容跟踪。网络连接实证在回环，局域网其他客户端继续验收。

```sh
python3 -B tests/ui/verify-http-serve.py --screenshots-dir OUTPUT
cargo test --offline --locked -p flyenv-http-serve --all-targets
python3 -B tests/parity/original-renderer/http-serve-probe.py --runtime
```
