# Meilisearch 已安装服务

macOS arm64，真实引擎 1.51.0 和 1.24.0。所有索引均在测试创建的临时目录，测试结束后释放。固定原版、历史修复及 1.24.0 的官方发行校验值见[前审](../../reviews/meilisearch-service-pre.md)。

## 服务与数据

通过正常 AppContext 扫描两个真实可执行文件，全新根没有已选引擎。选择并启动 1.51.0 后确认匿名索引 API 为 200，写入一条书目，等待异步任务成功，再按标题搜索命中。将同一 TOML 切到生产模式并设置合成密钥后，匿名索引返回 401，带密钥仍搜索到先前的书目。授权版本响应与所选引擎一致。每次发送认证探针前，先将私有 TCP 连接核对到受管进程。

- 同一模块共用工作和默认 TOML。活动密钥随私有 0600 配置保存在 0700 模块根，读取、保存回执和默认编辑器用保留标识替换。点击保存时可以保留或替换已有值。有语法错误时的消息不包含原文。服务读到的工作快照也使用 0600。
- 保存重启前占住新端口时，动作返回 listen，原 PID 和索引仍然可用。释放并恢复原配置后重启取得新 PID，原 generation 再次提交被拒绝。模拟另一个同版可执行文件通过版本探测但启动退出，随后先前真实引擎按保存的运行快照恢复，可搜索原索引。
- 两份真实安装独立使用 1.51/data.ms 和 1.24/data.ms。目标目录已有不同的 VERSION 时，预检先于关闭原进程。切至空的 1.24 目录后新索引列表为空，独立写入并读取另一书目。复制完整旧数据库放进新版目录，启动明确返回 dataVersion，旧版本文件保持原样，两个引擎随后各自重开并读回自己的记录。
- 日志文件名按完整版本区分 stdout 和 stderr，界面读 stderr。在任何写盘前，逐行筛除引擎建议密钥、Authorization、配置中的实际密钥和超长诊断。真实两版四个日志都检查权限与内容；片段、跨缓冲、超长无终止换行及隐私注释分别有回归。同版不同 bin 的文档令牌互不接受。选中某行不赋予其他文件启动、删除或日志清空权限。

复跑使用两份已经取得的引擎。测试自行选择回环端口和私有目录。应用只接受回环 HTTP、关闭遥测并清空派生进程的环境。

```sh
FLYENV_TEST_MEILI_NEW=/path/to/1.51.0/meilisearch \
FLYENV_TEST_MEILI_OLD=/path/to/1.24.0/meilisearch \
cargo test -p flyenv-application --test meilisearch_service -- --ignored
cargo test -p flyenv-meilisearch --lib
cargo clippy -p flyenv-meilisearch --all-targets -- -D warnings
```

工作目录限私有的主次版本目录。当前支持原文编辑与经过校验的本地选项，包括端口、环境、主密钥、数据目录和索引资源等。选择任意外部目录、28 项常用设置编辑器、TLS 文件、导入或升级数据、Static/Homebrew 版本库属于后续范围。在没有接入来源的阶段，新根从能实际选择引擎的服务表进入。Linux、Windows 和系统默认浏览器实际打开仍未实测。

## 正常 macOS 窗口

同一私有配置根先后打开两次正常 App.tsx。首次从侧栏搜索引擎组进入，选中 1.51.0，修改 TOML 的 HTTP 端口，启动后服务表和侧栏均显示运行。应用窗口显示工作目录末尾 1.51、运行行和网页操作，实际监听 127.0.0.1:62943，PID 68645。写入 Fjord 后从另一行启动 1.24.0，监听者变为 PID 68679，空索引列表随后写入 Glacier，日志编辑器可搜索同一端口。第二次窗口恢复已选 1.24.0 并搜索到 Glacier，再次切换至 1.51.0 搜索到 Fjord。最后从窗口停止，端口释放。全部截图为 1200×800 点的真实窗口，保存后编辑器视口停在 TOML 尾部。

[两版服务表及实际工作目录](meilisearch-service.png) · [配置保存后的编辑器](meilisearch-config.png) · [搜索到真实监听端口的日志](meilisearch-log.png)

```sh
python3 tests/ui/verify-meilisearch.py \
  --meilisearch /path/to/1.51.0/meilisearch /path/to/1.24.0/meilisearch \
  --screenshots-dir /tmp/flyenv-meili-product-appkit
```

首次 AppKit 链接遇到磁盘空间不足，回收旧调试产物后完整重跑成功。Rust 模块三项、两版应用集成、Clippy、NSH 与 TypeScript 检查、架构静态及 runtime 注册核对、负例均通过。wire 核对 39 个 DTO 或枚举、69 个模块方法。

独立后审发现，原编辑器对 TOML 全文替换密钥，会在数据库路径恰好包含密钥时改写数据目标。修订使用解析器的字段和注释区间，在当前 revision 的同一字段精确恢复私有原值；路径中的引号、注释及原有字节均有回归。另一处修订在保存、检查和停旧实例前验证日志级别和两种字节大小。两版引擎的 TOML 均拒绝小写 info，即使 CLI 接受小写；字节值复用引擎使用的 byte-unit 解析器。外部写入无效配置时，旧 PID 和已建立索引保持可查询。当前运行快照未变化时，带当前 generation 的保存重启保持原 PID。修订后四项模块测试、双版本真实应用集成（5.71 秒）和 Clippy 通过。
