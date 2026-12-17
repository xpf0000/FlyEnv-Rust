# llama.cpp 运行时冷装与切版 · macOS arm64

固定产品基准为原版 FlyEnv c39c72d。2026-12-18 的官方稳定发布 v1.2.0 仅含 7 字节的 nightly-tag.txt。上游提供的 SHA-256 为 751931f6bc040682f10b60f0878e94fb5b0d5d2f410098e70b830c18191aa755，内容指向 b13368。独立查询第 1–10 页没有直接含 macOS arm64 归档的稳定发布，第 11 页返回 HTTP 422。原版 fork/release.ts 和修改前的 Rust 路径会遇到同一限制。[官方稳定发布](https://github.com/ggml-org/llama.cpp/releases/tag/v1.2.0)

生产目录仍识别原版直接带归档的稳定发布。对于官方指针，先验证精确 HTTPS 地址、完整字节及摘要，再查该构建的官方元数据。版本页展示稳定标签和底层构建，缓存、安装目录、卸载和服务选择沿用单一构建 ID。在线失败仍显示已验证本地行及诊断。达到 GitHub 的分页范围后，改用官方最新稳定接口。[目录实现](../../../../../plugins/llama-cpp/fork/src/runtime/github.rs)

## 正常窗口

隔离的 macOS AppKit 主窗口从没有运行时和归档的新根开始。英文 1200×800。通过稳定版表格安装 b13368，在它运行时通过预发布表格另装 b13418。归档的实际长度、SHA-256、落盘 manifest 和二进制签名均通过。第一次在 16 秒后等待 Stop 控件超时。[保留首次日志](first-window.log)

- b13368 稳定发布，17,629,551 字节，SHA-256 615d610946ca893197d29d6fe4fced29db4a65aafc06c6883617902cdf8b066c。[官方归档](https://github.com/ggml-org/llama.cpp/releases/tag/b13368)
- b13418 预发布，17,756,043 字节，SHA-256 b6e79526234c31dc9f464cc192ef40458c392471823652b1ad437bde417f2b8f。独立核验发现 18 项 sibling dylib 别名，归档内可执行和 dylib 均通过签名工具检查。[官方归档](https://github.com/ggml-org/llama.cpp/releases/tag/b13418)
- 小 GGUF 在 b13368 经 HTTP 实际生成文本。安装第二版时首版 PID 保持。选择第二版后通过新 PID 和原端口验证切换。取消卸载保留运行实例。确认卸载释放了端口，第一版归档目录、模型和设置保留。[实窗日志](window.log) · [截图](shots/)

- 另一窗口屏蔽出站访问。稳定目录显示独立错误及 Retry，本地运行时仍可确认卸载。卸载后行消失、模型文件保留。[离线窗口日志](offline-window.log) · [离线目录](shots/en-1200-light-offline-local-catalog.png)
- 最新定向 Rust 回归 47 项通过，包含真实小模型和联机场景。协议校验覆盖现在的目录项目、稳定标签及诊断。[Rust 日志](backend.log) · [独立后审](../../../reviews/llamacpp-runtime-post.md)

复现需要 Node 24、rustup stable、NSH、原版仓库对应的官方 0.2.11 插件包和 SHA 已知的小 GGUF。运行时通过生产版本页访问官方 HTTPS。

~~~sh
python3 -B tests/ui/verify-llama-plugin.py \
  --official-runtime b13368 --stable-release v1.2.0 \
  --publisher-sha256 615d610946ca893197d29d6fe4fced29db4a65aafc06c6883617902cdf8b066c \
  --second-runtime b13418 b6e79526234c31dc9f464cc192ef40458c392471823652b1ad437bde417f2b8f \
  --model /path/to/stories260K.gguf --screenshots-dir "$(mktemp -d)"
~~~

线上渠道会移动。若预发布名单变化，使用当前窗口仍显示的版本及官方 publisher SHA，并保留实际记录。应用自身的不同插件包版本更新属于另一个入口。本轮仍使用同一个 0.2.11 插件包。

## 旧数据探针

只复制由固定原版程序写入的隔离 IndexedDB。独立 Electron 会话成功读回三键及 V2 选中模型。[探针日志](original-storage.log) · [独立前审](../../../reviews/llamacpp-legacy-pre.md) · [原生导入](../llama-legacy/README.md)
