# Ollama · macOS arm64

[原版五页及模型交互](original/ollama/README.md) · [后审](../../reviews/ollama-post.md)。2026-12-16。临时 HOME、OLLAMA_MODELS、回环随机端口，禁用云功能。系统已装 Homebrew 0.31.1，应用先显示服务页。只选取受管 0.35.1 实例执行测试。未操作用户模型。

- 官方 GitHub 0.35.1 ollama-darwin.tgz 159625239 字节，SHA256 3137dbf28948ee844e0fb3e584d9b5de6879d73d9f0cb7eff3ad64930601d307。one-env 查到 3 个软件版本含 rc。ollama_models 初次 258 组 7610 个子项。
- `FLYENV_OLLAMA_ARCHIVE=ARCHIVE cargo test --offline --locked -p flyenv-ollama --lib -- --include-ignored` 12 项通过，含在线模型库、缓存、官方包和辅助库。offline 限 Cargo 依赖。Clippy -D warnings 覆盖本模块、Numa 和 core，无依赖检查。TypeScript、架构 runtime 与自测、桥接 63 类型和 331 方法通过。原版 043533fa 的边界、四组单调性和树搜索用 `node --experimental-strip-types tests/parity/ollama-models.mjs` 通过。
- `python3 -B tests/ui/verify-ollama.py --archive ARCHIVE --screenshots-dir OUTPUT` 真实冷拉取失败。上游拒绝本机网络解析到非公网地址的重定向，[终端显示退出 1](ollama/en-cold-failed.png)。未更改解析或客户端策略。
- 加 `--model-cache CACHE` 复测。CACHE 包含 registry.ollama.ai/v2/library/all-minilm/manifests/22m 的 manifest.json 及其四个官方 blobs，文件名为 sha256-摘要，测试逐个核验。只向临时目录复制 blobs，未写入已安装清单。英语先断言 /api/tags 无此项，经点击模型库、搜索、PTY pull 再查存在。中文重开确认存在，经真实 rm 再查不存在。lsof、ps、/api/version 确认目标和进程，正常停止及运行中卸载后检查 PID、端口、配置和数据留存。中文常用页打开验证了此前选择持久化，测试显式切回源码。

| 状态 | 英文 1200 | 中文 900 |
| --- | --- | --- |
| 安装与移除 | [Static](ollama/en-static.png) | [运行中卸载](ollama/zh-uninstall.png) |
| 服务 | [图](ollama/en-running.png) | [图](ollama/zh-running.png) |
| 本地 | [图](ollama/en-local.png) | [图](ollama/zh-local.png) |
| 模型库 | [图](ollama/en-library.png) | [图](ollama/zh-library.png) |
| 搜索 | [图](ollama/en-search.png) | [图](ollama/zh-search.png) |
| 终态 | [pull](ollama/en-complete.png) | [rm](ollama/zh-complete.png) |
| 刷新 | [图](ollama/en-refreshed.png) | [图](ollama/zh-refreshed.png) |
| 原文 | [图](ollama/en-config.png) | [图](ollama/zh-config.png) |
| 常用 | [图](ollama/en-common.png) | [图](ollama/zh-common.png) |
| 日志 | [图](ollama/en-logs.png) | [图](ollama/zh-logs.png) |
