# Qdrant 独立前审

**APPROVED**。审查人 `/root/qdrant_pre`。原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，FlyEnv-Rust 起点 `298e0a03ba1b50e6dc7400e8e37c5ba5f3450cad`。先独立查原版和历史并发出 Q1–Q8，再读取[主清单](../modules/qdrant.md)。批准按 macOS 范围进入实现，尚未评估实现、实机或视觉结果。以下代码路径相对原版 `src/`，脚本和模板相对原版仓库根。

## 逐项对照

- **Q1 · REUSE · 主清单 1**。从 `render/components/Qdrant/{Module.ts,aside.vue,Index.vue}` 核对数据库类第 13 项、/qdrant、服务、托盘和启动组。服务、版本管理、配置文件、日志、错误日志五个顶层页签，`render/core/Module.ts` 记忆模块会话，无当前版本时进版本管理。89f834c4 与 `core/ASide.ts` 对应加载、忙、需选择和需安装四种开关提示。服务表保留目录、刷新、路径、备注、环境和别名，版本文字发出的事件没有订阅者。无独立数据目录页。
- **Q2 · REUSE · 主清单 2**。`fork/module/Version/index.ts` → `fork/module/Qdrant/index.ts` → `fork/util/Version.ts`。程序和搜索名都是 qdrant。系统、自定义、which 所在目录按深度 1，应用及匹配的 Cellar 子树按深度 2，在目录本身、bin 和 sbin 依次检查。按真实程序去重，保留同版异路径。程序父目录中运行 `--version`，合查 stdout、stderr，小写 qdrant 加空格和 2 至 5 段数字。失败行保留诊断。按版本降序，版本和路径失效回退首个有效项。复用共享目录批次和成功探测缓存，验收重开命中、替换失效、失败重试和旧扫描迟到。
- **Q3 · ADAPT · 主清单 6**。`VersionManager/{index.vue,static}` 仅启用 Static，官网 [Releases](https://github.com/qdrant/qdrant/releases)。没有 Homebrew、MacPorts、SDKMAN 来源。只处理已发布的 macOS 包。`fork/module/Base/index.ts` 按代理以 30 秒超时 POST 至 `https://api.one-env.com/api/version/fetch`，app=qdrant、os=mac、arch=arm 或 x86。行名 `Qdrant-<版本>`，复制返回的 URL，原版 `Cache/qdrant-<版本>.tar.gz`、`AppDir/qdrant/<版本>/qdrant`。安装后 binXattrFix 针对本次程序。核对 `render/util/Brew.ts` 的非空一小时缓存、命中后重核归档和实际目标、单行失败隔离、空列表重试。下载由模块持有，验证进度、跨页、取消、损坏缓存重取、终态和刷新。沿 `ModuleStaticItem.ts` → `render/util/Version.ts` → `ServiceManager/delDialog.vue`，两层删除确认、精确 Force Delete、停服及移除前身份复核。数据库和配置可能位于包内，不能直接照搬清空安装目录的失败处理。保护旧数据、非目标文件、备注及仍在运行的实例。
- **Q4 · ADAPT · 主清单 5**。3c11196e 修复仅检查 static 目录和只在安装时补资源的缺陷。在安装成功后以及每次启动前检查程序同级 static/index.html。缺失时复用 Cache/qdrant-web-ui-v0.2.13.zip 或从[原版固定资源](https://github.com/qdrant/qdrant-web-ui/releases/download/v0.2.13/dist-qdrant.zip)下载。独立临时目录检查 dist/index.html 后才将 dist 发布为 static，最后清理暂存，不覆盖未知内容。启动传入 `QDRANT__SERVICE__STATIC_CONTENT_DIR`。资源失败不撤销主程序安装或阻止启动，原版在启动时写 Web UI 不可用日志，下次可补。核对已有完整资源无下载、空目录、坏包、并发重入、迟到结果和退出回收。须实际访问页面及资源。
- **Q5 · REUSE / ADAPT · 主清单 3**。`_startServer` 调用 initConfig，按程序父目录 config/config.default.yaml 和 config/config.yaml 顺序分别补缺，来源 `static/tmpl/All/qdrant-config.yaml`。配置页本身不创建文件。`Qdrant/Config.vue` 和 `Conf/{index.vue,setup.ts}` 只显示 YAML 源码。无当前文件、文件不存在或位于 /etc、/private/etc、/opt/local 时禁用编辑，缺少默认文件禁用恢复。核对定位、⌘S、默认、导入（上限 5 MiB）、另存、[文档](https://github.com/qdrant/qdrant/blob/master/config/config.yaml)、离页草稿、重开和外部冲突。原版保存后约 800 ms 重启运行中的当前目标。区分写入成功和重启失败，过期保存不得影响另一目标。
- **Q6 · ADAPT · 主清单 4**。4ce79270 将 macOS 启动改为 `fork/util/ServiceStart.ts` 的直接 spawn，无参数，cwd 为程序父目录。模板相对路径 ./storage 和 ./snapshots 归所属安装。默认监听 0.0.0.0，HTTP 6333、gRPC 6334，集群关闭，telemetry_disabled 为 false。测试限定私有副本、显式回环及关闭遥测，检查实际监听、向量读写、切换独立性和数据重开。原版约两秒未退出登记 BaseDir/qdrant/qdrant.pid 和应用级 pid/qdrant.pid。沿用 OwnedService，普通、具名、组控、托盘和退出共享目标。核对独占启动合并、候选失败、恢复和过期意图。Base 的名称搜索表不含 qdrant，应用、模块、版本 PID 仍要核对实际归属。SIGINT 后限 10 秒，核实退出与端口释放后再清理对应登记。查询失败、归属不明或超时保留有效记录。Base 的异步 brew link 属系统变更，不隐式执行。
- **Q7 · REUSE / ADAPT · 主清单 1、4**。3fb3ea4a 在任意安装行运行时显示绿色 20 px Web 按钮。原版固定 `http://127.0.0.1:6333/dashboard`，无端口解析。自定义端口需验证实际所属服务，记录差异。`Qdrant/Logs.vue` 按当前完整版本读取 `BaseDir/qdrant/qdrant-<版本>-start-{out,error}.log`。原版追加写，缺失和空文件状态有别。核对定位、刷新、跟随、清空、轮换和离页释放，拒绝旧目标回调。
- **Q8 · REUSE · 主清单 4**。c9264299 和 Base 的 listConfigFiles、listLogFiles 返回名称、路径及存在标记。配置列 config.yaml 和 config.default.yaml，日志列 start-out.log 和 start-error.log，缺少所需程序或版本则相应为空。`main/core/{mcpToolMetadata,MCPTools}.ts` 含生命周期、查询、在线版本与指定版本安装。重查后拒绝缺失版本，成功后刷新并通知前端。MCP_DATABASE_FLAGS 不含 qdrant，不增加数据库连接工具。

## 核实及待验

主清单已纳入初次启动补配置、原版 spawn、独立仪表盘修复及文件消费者。向主审说明了配置路径限制、数据库工具范围和两套测试的不同断言。原版回归的覆盖范围如下。

- `git log -- <path>`、`git log -S QDRANT_WEB_UI_VERSION --all`、`git show` 与 `git grep` 核实 885e2c2b 删除前的 043533fa。`scripts/qdrant-test.ts` 断言固定版本、目录、环境、启动补齐调用、index.html 和缓存命名。`scripts/service-spawn-smoke.ts` 使用 1.18.2，检查启动后三秒仍活、无新增 start-*.sh、停止后约十秒内进程消失。前者未证明下载正常，后者未证明 dashboard 或数据可用。
- 043533fa 的 `scripts/{bin-version-cache-test,module-lifecycle-single-flight-test,version-manager-online-cache-test,version-manager-static-installed-sync-test}.ts` 涵盖文件指纹、独占启动、缓存重判及失败隔离。现有 `scripts/service-start-diagnostics-test.ts` 对应 86ff55af、c1e56ebc 的退出码、信号和仅本次 stderr 增量。`scripts/version-delete-test.ts` 核实确认、并发合并、身份和提交后刷新边界。
- 本次仅读取源码与断言，未运行原版脚本、安装程序或操作系统服务。后审需核对真实 macOS 工作流与失败恢复，并按相同窗口、数据、主题、语言和服务状态逐页对照截图及键鼠、焦点、剪贴板反馈。
