# Bun 与 Deno 已安装程序和服务项目 · macOS

[独立前审 BD1、BD2、BD4](../../reviews/bun-deno-pre.md)。原版 c39c72d，Rust 基线 9445ff6，发现与项目提供者 7b82f4e。此记录覆盖已安装运行时和普通前台项目。静态包、Homebrew 查询和操作、应用注册、页面、托盘及公共入口另验。

## 采用的行为

- `src/fork/module/{Bun,Deno}/index.ts` 的两个 `--version` 探测都在程序父目录执行，读取 stdout 和 stderr。Bun 取首个 2 至 5 段版本号，Deno 只接受 deno 版本行，排除 V8 与 TypeScript 行。沿用 DiscoveryLayout、目录批次、ScanControl 和成功指纹缓存，两个模块独立缓存规则。选择和启动复核真实路径与程序指纹。运行时缺失不擅自替换已绑定项目的程序。
- 对照 `src/render/components/LanguageProjects/{Project.ts,ASide.vue}`、`src/fork/module/LanguageProject/index.ts`、现存 `scripts/language-project-ports-test.ts` 及历史 043533fa 的缓存和启动组断言。两模块分开保存项目与偏好，只有服务项目进入组候选。不提供单独的运行时启停、Node 包脚本或 GVM 操作。项目指令由用户提供。普通命令复用共享的 zsh 和受监管进程组，已绑定程序加入项目专用 PATH，系统模式遵循项目环境。具名配置、日志、项目 PID 与删除沿用公共项目注册和文件权限。
- 只有 Deno 声明 Homebrew 单公式 deno，MacPorts 禁用。原版精确搜索 `/^deno$/` 后查询详情的命令顺序须由公共管理器集成验证。测试未调用安装、编译、补全、系统链接或提权命令。

## 隔离验证

独立 HOME、FLYENV_DATA_ROOT、XDG_CACHE_HOME、DENO_DIR、BUN_INSTALL 和临时 Cargo 目录，设置 DENO_NO_UPDATE_CHECK 与 DO_NOT_TRACK。FLYENV_JS_TEST_ROOT 下准备已安装 macOS arm64 程序的私有副本 `bun/{1.1.45,1.3.14}/bun` 和 `deno/{2.4.5,2.9.9}/deno`，其中 Deno 2.9.9 来自已安装的 Homebrew Cellar。运行 `cargo test --locked -p flyenv-js-runtime --test projects -- --include-ignored --nocapture`。四项测试通过，耗时 12.64 秒。

| 运行时 | HTTP 回环端口 | 首次 | 运行时改绑 | 重开后 PID | 移走新版、显式改绑旧版后 PID | 系统模式私有 PATH |
| --- | --- | --- | --- | --- | --- | --- |
| Bun | 61199 | 1.1.45，21357 | 1.3.14，21401 | 21432 | 21475 | 1.3.14 |
| Deno | 61323 | 2.4.5，21581 | 2.9.9，21588 | 21602 | 21613 | 2.9.9 |

两种项目以带空格和单引号的临时路径运行无依赖脚本，服务通过 HTTP 返回实际运行时版本。Bun 使用指定环境，Deno 使用项目环境文件，仅允许读取测试变量和访问指定回环端口。测试核对重复启动保持 PID、过期路径或修订被拒、重复端口拒绝、标准输出及错误流、具名日志与配置保存、自动重启、关机回收、重开持久化。移走已绑定程序后，重新扫描仍返回可用旧版，原绑定启动失败且端口空闲。显式重绑后恢复，再切系统模式，确认清除版本与路径绑定。移除运行项目后端口关闭且项目配置文件保留。

独立夹具另核对两模块各自三项免费上限、非服务项不进入启动组及不能启动、同版异路径、数字降序、两进程共用成功缓存、失败重试与换包失效。模块 fmt、Clippy 全目标禁止警告、ohmyrust audit 100/100 和迁移检查含七项自测通过。独立树的架构检查只识别单 MANIFEST，未识别 BUN_MANIFEST 和 DENO_MANIFEST，需主线接入后复验。

## 尚待公共路径核对

此基线的 LanguageProjects 对后台 sudo、外部 PID 文件或交互终端启动返回 unsupported_config。备注单改仍会触发共享注册流程的停止和重启，与原版免重启有差异。未修改共享运行器。未验证 .flyenv 标记与授权目录同步、shell 初始化、交互终端、批量主端口去重、界面选择回退或可视化工作流，不能由本次普通项目结果推定其通过。
