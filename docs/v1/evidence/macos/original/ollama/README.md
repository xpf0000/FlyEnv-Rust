# Ollama 原版 macOS 界面取证

取证开始时本仓库为 a9ed4e2，原版固定在 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。对照[前审](../../../../reviews/ollama-pre.md)与[模块清单](../../../../modules/ollama.md)。ui-reference 中未找到以 Ollama 命名的截图。

从 src/render/components/Ollama 加载 Index、aside、models、Config 和 Logs。使用原版 ServiceManager、VersionManager、Conf、Log、Monaco、XTerm、Element Plus 和样式，侧栏只放置 Ollama。复用 tests/parity/original-renderer 的离屏 Electron 宿主与隔离环境。截图按 2 倍像素保存。

| 状态 | 英文浅色 1200×800 | 中文深色 900×800 |
| --- | --- | --- |
| 两个版本，均停止 | [图](shots/original-en-1200-light-ollama-service-stopped.png) | [图](shots/original-zh-900-dark-ollama-service-stopped.png) |
| 首行启动 | [图](shots/original-en-1200-light-ollama-service-running.png) | [图](shots/original-zh-900-dark-ollama-service-running.png) |
| Static | [图](shots/original-en-1200-light-ollama-version-static.png) | [图](shots/original-zh-900-dark-ollama-version-static.png) |
| Homebrew | [图](shots/original-en-1200-light-ollama-version-brew.png) | [图](shots/original-zh-900-dark-ollama-version-brew.png) |
| 模型本地列表 | [图](shots/original-en-1200-light-ollama-models-local.png) | [图](shots/original-zh-900-dark-ollama-models-local.png) |
| 模型库初始折叠 | [图](shots/original-en-1200-light-ollama-models-library.png) | [图](shots/original-zh-900-dark-ollama-models-library.png) |
| 展开首组与三色大小标签 | [图](shots/original-en-1200-light-ollama-models-expanded.png) | [图](shots/original-zh-900-dark-ollama-models-expanded.png) |
| 搜索子项并自动展开 | [图](shots/original-en-1200-light-ollama-models-search.png) | [图](shots/original-zh-900-dark-ollama-models-search.png) |
| 搜索无匹配 | [图](shots/original-en-1200-light-ollama-models-no-match.png) | [图](shots/original-zh-900-dark-ollama-models-no-match.png) |
| 删除任务，随后取消 | [图](shots/original-en-1200-light-ollama-models-remove.png) | [图](shots/original-zh-900-dark-ollama-models-remove.png) |
| 下载任务执行中 | [图](shots/original-en-1200-light-ollama-models-pull.png) | [图](shots/original-zh-900-dark-ollama-models-pull.png) |
| 任务结束等待确认 | [图](shots/original-en-1200-light-ollama-models-complete.png) | [图](shots/original-zh-900-dark-ollama-models-complete.png) |
| 确认后刷新本地列表 | [图](shots/original-en-1200-light-ollama-models-refreshed.png) | [图](shots/original-zh-900-dark-ollama-models-refreshed.png) |
| 配置原文 | [图](shots/original-en-1200-light-ollama-config.png) | [图](shots/original-zh-900-dark-ollama-config.png) |
| 常用设置 | [图](shots/original-en-1200-light-ollama-config-common.png) | [图](shots/original-zh-900-dark-ollama-config-common.png) |
| 启动错误日志 | [图](shots/original-en-1200-light-ollama-log.png) | [图](shots/original-zh-900-dark-ollama-log.png) |
| 无安装时首次进入 | [图](shots/original-en-1200-light-ollama-no-installation-default.png) | [图](shots/original-zh-900-dark-ollama-no-installation-default.png) |
| 无安装时服务空表 | [图](shots/original-en-1200-light-ollama-no-installation-service.png) | [图](shots/original-zh-900-dark-ollama-no-installation-service.png) |
| 首次生成的空配置 | [图](shots/original-en-1200-light-ollama-no-installation-config.png) | [图](shots/original-zh-900-dark-ollama-no-installation-config.png) |
| 无安装时日志 | [图](shots/original-en-1200-light-ollama-no-installation-log.png) | [图](shots/original-zh-900-dark-ollama-no-installation-log.png) |
| 无安装时本地模型 | [图](shots/original-en-1200-light-ollama-no-installation-models.png) | [图](shots/original-zh-900-dark-ollama-no-installation-models.png) |
| 未启动服务时尝试下载 | [图](shots/original-en-1200-light-ollama-models-service-required.png) | [图](shots/original-zh-900-dark-ollama-models-service-required.png) |

## 交互与边界

- 页签按服务、版本、模型、配置、日志排列。无选中版本时 checkVersion 打开版本管理。服务没有 Web 按钮。版本页与模型页的链接分别记录 https://ollama.com/download 和 https://ollama.com/search 。
- 本地页只展示名称和大小，按当前版本读取 allModel。库页使用父子模型字典，沿用原版一小时非空缓存。已有列表时点击库刷新会短路。搜索 ` 4B ` 经过 trim 和大小写归一后会匹配 qwen3:4b、qwen3:14b 与 gemma3:4b，两个父项自动展开。
- 使用 16 GiB 内存且无显存报告的模拟数据，沿用 cb110816 的 ModelSize.ts。523 MB、2.5 GB、9.3 GB 分别展示绿色、黄色和红色标签。
- 点击已安装和未安装子项名称分别复制 rm 和 pull 命令，操作按钮进入终端。探针将原版 XTerm.ts 的 IPC 接到内存适配器。删除任务点取消后，实测搜索词保留，树重新折叠。探针按需重新展开。下载任务收到模拟完成回执后点确认，复核本地列表从两行变成三行。无服务时点击下载出现原版错误提示，不创建终端。
- 已有配置使用两行示例值，常用设置展示 14 张卡片，隐藏 OLLAMA_HOST。无文件时 initConfig 生成空的 ollama.conf 和 ollama.conf.default。日志按当前版本读取 ollama-0.13.4-start-error.log。
- 软件版本、模型、硬件报告、配置和日志均为测试数据。服务、包管理器、文件、系统剪贴板及外链均由内存适配器隔离。未启动服务、执行终端命令、访问网络或下载模型。公共 AI 浮钮、真实系统行为及 Rust 实现另验。

[布局和样式](shots/layout.jsonl)记录控件位置、字号、颜色与禁用状态。[运行结果](shots/renderer.log)与[截图校验和](shots/sha256.txt)同目录保存。

离屏宿主禁用 GPU，本次录制输出四次 WebGL 上下文创建失败。原版 XTerm 捕获该异常后沿用普通渲染，已目视检查中文完成态的命令、输出和确认按钮。本组证据不覆盖 GPU 加速。

## 复拍

在 macOS 仓库根目录执行，需要相邻 ../FlyEnv 已有对应 Electron 依赖。原版源码归档、依赖副本和离屏用户目录随临时目录清理。

```sh
D=docs/v1/evidence/macos/original/ollama
LC_ALL=en_US.UTF-8 python3 -B "$D/ollama-probe.py" --screenshots-dir "$D/shots"
(cd "$D/shots" && shasum -a 256 -c sha256.txt)
```
