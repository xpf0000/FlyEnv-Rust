# Meilisearch 服务首段独立前审

审查者 visual。固定原版 c39c72d，调查正式 renderer、fork、公共启动和来源实现。macOS arm64 实测了本机已有 1.51.0 及从官方发行按摘要校验的私有 1.24.0。首段可实施。以下是真实引擎和原版实现的准入依据，原生 provider 和窗口仍待交付。

| 原版入口 | 应保留的行为及产品验收 |
| --- | --- |
| MeiliSearch/Module.ts、Index.vue、aside.vue | 搜索引擎组中的服务模块，注册侧栏与托盘。依次为服务、版本库、配置、日志。每次挂载执行 checkVersion，无明确当前版本进入版本库。页面行、侧栏开关、启动组、退出共享一个实际服务 owner。HTTP 图标只在某行运行时出现。原页面按 TOML 中含 http_addr 的首行拼回环地址，新版应使用已解析且确实属于运行实例的端点。 |
| MeiliSearch/setup.ts、aside.vue、fork/module/MeiliSearch/index.ts | 已安装扫描使用配置的 dirs 和公共搜索逻辑，按真实 bin 的 `--version`、去重、排队及排序返回。默认工作目录为 BaseDir/meilisearch/主.次，按精确 bin 的自选目录存于 localForage 的 flyenv-meilisearch-storage-dir。服务目录工具可选、打开，传入实际启动 cwd。选中项、正在运行的 bin/PID、已安装列表应分别有身份。两个补丁版可共享默认主.次目录；跨主.次不自动共用。 |
| fork/initConfig、Config.vue | 全模块共享 meilisearch.toml 和 meilisearch.default.toml。工作配置缺失时从平台模板初始化两份；已有工作配置不会因切版本再次生成。三平台固定模板逐字相同，设置 db_path="./data.ms"、env="development"、http_addr="localhost:7700"，master_key、no_analytics 均注释。共用 Conf 的原文和常用编辑器包含 28 项，涵盖数据库、网络、环境、主密钥、遥测、资源、dump/snapshot、TLS 和实验项。首段若仅支持部分项，须明确告知哪些不能实际启动或修改。验证带引号、注释、相对目录和未知选项的处理；保存后重启绑定实际运行实例。 |
| fork/_startServer、util/ServiceStart.ts、Base/_stopServer、Logs.vue | 固定单 PID 文件 meilisearch/meilisearch.pid。精确 bin 以所选 cwd 执行 `--config-file-path`，完整版本号分别用于 start-out.log 和 start-error.log。renderer 日志页默认显示选中版本的 stderr，fork 的文件清单另提供 stdout。公共启动会清旧 pid、同步环境、准备日志、追加并仅报告本次启动的 stderr，默认等待约 2 秒。新版应验证真子进程及其监听者，处理旧 PID、端口被占、退出/停止失败；单独的公开 /health 不能确认 owner 或主密钥。 |
| VersionManager/index.vue、setup.ts、fork/fetchAllOnlineVersion、_installSoftHandle、brewinfo | 没有已选来源时默认 Static。macOS 和 Linux 提供 Static 与 Homebrew，Windows 为 Static；无 MacPorts 或 SDKMAN 入口。Homebrew 公式为 meilisearch，官网指向 GitHub Releases。原目录经 FlyEnv 的 OS、架构清单获取；Unix 在 app/meilisearch-版本/meilisearch 安装原始可执行文件，Windows 在 app/meilisearch/版本/meilisearch.exe，缓存与安装分别判定。校验、显式安装/卸载和受管收据属于来源包；安装扫描发现的外部 bin 没有因此获得可删除身份。 |

**环境、口令与数据。** 原版模块没有自动创建、保存或恢复管理密码。公共 EnvSync 为启动进程提供环境。1.51.0 实测 MEILI_HTTP_ADDR、MEILI_MASTER_KEY 的值覆盖配置文件，故受管端点与用户显式配置需有清晰优先级。固定模板的开发模式可匿名列索引。生产模式缺少或使用过短主密钥时进程退出 1；有效测试密钥下，公开健康端点 200、匿名索引 401、认证版本和搜索均 200。开发及上述两种失败的真实 stderr 都曾打印引擎生成的建议密钥，它未成为有效配置。验收界面、启动诊断和应用日志的保密性，尤其不能通过无差别复制 stderr 披露该值。测试始终关闭遥测，内核沙盒只允许回环出站。[官方认证文档](https://www.meilisearch.com/docs/resources/self_hosting/security/master_api_keys) · [配置优先级与环境](https://www.meilisearch.com/docs/resources/self_hosting/configuration/reference)

**真实回放。** 1.51.0 的可执行文件在当前用户既有的 `Library/PhpWebStudy/app/meilisearch-1.51.0/meilisearch`，仅执行引擎。1.24.0 采用官方 Community macOS Apple Silicon 文件，SHA-256 为 `03ff31c9622db92fb524bbe303ea7a984bb06b8b3b7ababafe5a58bb6a17436b`。两个版本各建私有索引，等待写入任务成功，搜索命中同一文档，经停止和重新启动仍可搜索。lsof 将各次监听端口与实际派生的 PID 对上后才发送合成密钥。1.51.0 默认打开 1.24.0 数据目录的独立克隆时报不兼容并退出 1，两边 VERSION 都保持 1.24.0，原测试库随后以 1.24.0 重开并读到原文档。正常启动须避免改写不兼容旧库；导出/导入 dump 和显式版本升级另行验收。[1.24.0 官方发行](https://github.com/meilisearch/meilisearch/releases/tag/v1.24.0) · [官方迁移指南](https://www.meilisearch.com/docs/resources/migration/updating)

**历史与回归。** b99b0417 添加模块，fdcd071f 将 Windows 改为结构化参数启动，c9264299 增加两份配置及按完整版本的日志枚举，c1e56ebc 将公共启动诊断限定到本次 stderr。实际执行原版 scripts/service-start-diagnostics-test.ts，8/8 通过，涵盖先前错误、信号终止、失败创建和存活子进程。此段尚未实测 Windows/Linux、托盘/组的原生窗口、包管理器变更或用户选择既有目录的授权。未读取已有引擎的数据库、用户配置或账号。

复跑以下命令只需固定原版 checkout 与两份只读可执行文件。测试自行创建并释放全部索引和服务，不发出外部请求。[回放脚本](../../../tests/parity/verify-original-meilisearch.py)

```sh
python3 tests/parity/verify-original-meilisearch.py --original-checkout /path/to/FlyEnv \
  --current /path/to/meilisearch-1.51.0/meilisearch --older /path/to/meilisearch-1.24.0/meilisearch
```
