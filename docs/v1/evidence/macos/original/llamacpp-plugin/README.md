# llama.cpp 0.2.11 原版窗口

2026-12-16 在 macOS arm64 从 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 Git 归档复拍。取证开始时迁移仓库为 `f4ef9e5b`。英文浅色 1200×800 与中文深色 900×800 各 37 图，保留[页面度量](shots/layout.jsonl)、[调用和文件读取](shots/receipts.jsonl)、[逐图 SHA-256](shots/sha256.txt)及[独立前审](../../../../reviews/llamacpp-plugin-pre.md)。

## 范围

按原版 Main.vue 层级使用主题、ElConfigProvider、本地语言包及一个插件侧栏项，挂载原版 plugins/llamacpp/render 的 Index、aside、五个页面、controller、launchController、profiles、设置组件和样式。共享 AppModuleSetup、ServiceManager、VersionManager 静态表、Log 和 Monaco 沿用原版。Electron BrowserWindow 隐藏并离屏渲染，使用临时 HOME 和只准本地捕获资源的分区。renderer.mjs 和 adapters.mjs 代替应用壳、路由、宿主 store、服务操作、IPC、存储和文件系统。未安装运行时、调用真实 Hub、读取用户模型、启动推理或操作系统剪贴板。运行状态、内存、运行时支持的参数、命令和传输进度都是合成输入。

- 服务页选择 b10545 macOS arm64 Metal。运行时[本次 8090 和下次 8080](shots/original-en-1200-light-llama-cpp-service-endpoint.png)并列。在[选择器](shots/original-zh-900-dark-llama-cpp-service-selector.png)里，两份主模型可选，投影文件与分片排除。取消切换后服务选择保持 Q4。
- [未安装时默认版本页](shots/original-en-1200-light-llama-cpp-initial-uninstalled.png)只提供静态版本。已安装时校验稳定和预发布切换、加载与取消卸载。预发布列表末尾保留仅本机已装的 b10545。
- [本地模型](shots/original-zh-900-dark-llama-cpp-models-local.png)包含文件类型与硬件容量色标。取消删除后复测目录跳过警告。Hub 展开期间显示占位，模拟下载到 40% 时收起仓库，任务成为[首行](shots/original-en-1200-light-llama-cpp-models-pinned.png)。原控制器确认按同一操作 ID 取消，收据把合成下载 ID 统一记为 sample-download。再搜索 absent 检查空表。
- [服务草稿](shots/original-zh-900-dark-llama-cpp-settings-unsaved.png)离开时丢弃，返回后仍为 127.0.0.1。模型页检查[层数选项](shots/original-zh-900-dark-llama-cpp-settings-layers.png)、投影、性能、模板参数非法 JSON、投机解码、采样、[命令预览](shots/original-en-1200-light-llama-cpp-settings-preview.png)和无本次运行记录。按 edb77cf9、76857069 及 tests/vue.test.ts 的关键断言，编辑 Q8 保持 Q4 作为服务模型。重扫 Q4 时仅改变 mtimeMs，[文件替换提示](shots/original-zh-900-dark-llama-cpp-settings-model-replaced.png)出现，未确认时保留原指纹。
- 日志默认选择 stderr，再切换 stdout，退出后两个 watcher 均已回收。另覆盖无运行时、无本地模型及空模型设置。

## 复验

在仓库根执行。首条验证已留存的截图和收据。复拍另需相邻原版仓库的依赖与 macOS 图形会话，临时图可在检查后移除。

```sh
ref=docs/v1/evidence/macos/original/llamacpp-plugin
python3 -B "$ref/verify.py"
shots="$(mktemp -d)"
python3 -B "$ref/probe.py" --screenshots-dir "$shots"
python3 -B "$ref/verify.py" "$shots"
```
