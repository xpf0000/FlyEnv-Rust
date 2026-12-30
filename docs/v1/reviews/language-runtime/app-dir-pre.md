# macOS 已安装版本与用户配置增量前审

2026-12-29 至 30 日。以原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 和收到截图时的工作区为起点。各目标沿用原工作包的双向清单与前审。工作区已有的改动按[本次增量的起始与结束摘要](../../evidence/macos/language-runtime/app-dir/changes.tsv)区分，原记录保留。

## 独立核对的边界

`node_review` 和 `runtime_scan_review` 分别从固定原版提取行为，和主审交叉核对。`review_shared` 另核对共享列表、配置和启动边界。适用 macOS 的 16 个语言模块，包含 Java 下的 Maven。按用户要求排除 PHP、PHP-FPM，不更改系统包、动态库或用户的环境配置。

| 入口 | 原版依据 | 本轮处置与反例 |
| --- | --- | --- |
| 服务列表 | `src/main/utils/RunPath.ts`、`ServerPath.ts`、`src/fork/util/Version.ts`、`src/render/components/ServiceManager/base.vue` | 进程只选一个安装根，保留 PATH、用户目录和各模块专用来源。区分相同程序的链接和相同版本的不同程序。用未选根的调用记录确认没有串读。Bun 在正确的临时 HOME 下原已能发现三版。 |
| Node 版本和失败行 | `src/fork/module/Node/index.ts`、`Version.ts`、历史 `dd1b66f6` | 在 bin 目录执行 `-v`，成功按 stdout、stderr 顺序匹配。失败保留命令、两流和退出信息。目录名或错误中即使带版本号也不可选。缓存旧规则、原路径恢复和项目独立复核分别检查。 |
| Node 用户配置、版本管理 | `src/render/components/Nodejs/Config.vue`、`Conf/setup.ts`、`Nodejs/default/setup.ts`、`Node/index.ts` | 默认配置读 `~/.npmrc`，不依赖服务选择。保留显式隔离时的读、写和定位限制。安装列表与 `env/node` 读取同一 RunPath。非共享根不获取共享移除权限。原版环境链接指向 bin，保留 Native 对既有版本目录链接的兼容。 |
| Rust、Flutter | `src/fork/module/Rust/index.ts`、`Flutter/index.ts` | Rust 补 `app/rust` 下真实的版本子目录，跳过目录链接与 Rustup 代理。Flutter 只在选中根追加静态包，按原版去除 FLUTTER_ROOT 外围空格。其他模块的扫描深度不变。 |
| Go、Java、Gradle、Maven | `src/fork/module/{Golang,Java,Gradle,Maven}/index.ts`、`Version.ts` | 在可用的输出中优先取 stdout。复核时发现无行尾警告会吞掉另一流的首行，按行解析时保留边界。保留 gofmt、JDK、版本格式和项目重验。 |
| Python 补审 | `src/fork/module/Python/index.ts`、`src/render/components/LanguageProjects/ProjectEdit.vue`、历史 `e3abef03` 与 `817241a3` | 12 月 30 日在改动 Python 前由 runtime_scan_review 补核。扫描与项目重验都在 bin 父目录取 `--version`。成功时优先取 stdout，保留 a/b/rc，失败不缓存。项目启动时若真实版本改变必须拒绝。 |

扫描仍由各 provider 的 ScanControl 和 ScanPermit 管理。维持已有的队列、时限、取消与回收，单项失败保留其他成功行。刷新只复用未变的有效缓存。用新规则标识隔离旧的成功结果。原有的显式隔离不放宽，日常预览不再附加调试用的临时安装根和配置根。操作和验证见[实测记录](../../evidence/macos/language-runtime/app-dir/checks.md)。

## 已有环境标记补查

2026-12-30，review_shared 从原版 c39c72df 独立复核。用户截图中的蓝色勾和 PATH 橙色勾来源不同。Tool/path.ts 第 45 至 88 行取 RunPath/env 的直接子项所指向的真实目录，另认 python/bin 下 python、python3 所指向的文件。ServiceManager/EXT/store.ts 第 66 至 89 行依次匹配可执行文件、其父目录、安装目录、bin 和 sbin。ServiceManager/base.vue 第 39、63、120 至 140 行在二者同时命中时优先显示蓝色。VersionManager/local/index.vue 和 setup.ts 的 Maven 路径高亮仍跟随 PATH。历史覆盖 9f8dd196、59f3ac08、0f40e5e6、6fe1e4df 及 885e2c2b^ 中的 tool-shell-profiles-test.ts。

按原版入口核对 16 个语言服务表以及 Maven 本地表。既有受管槽、写入确认和归属保护见 [PA1–PA8](../path-alias-pre.md)。旧版标记只读。不能由标记推导可写槽、故障修复、Node 自动选择或卸载授权。受管槽优先，同一标识解绑后可再次显示未动过的旧链接。验证普通安装、仅 python3、错误根、断链、非目录、同时命中 PATH、仅外部目录、读取不改 profile、原生更换与删除后回读。PHP、PHP-FPM、其他服务与 Windows 不变。读操作由既有 commandEnvironment 查询持有，单次查询结束退出，失败子项跳过，无新后台任务。
