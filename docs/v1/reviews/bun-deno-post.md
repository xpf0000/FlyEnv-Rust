# Bun 和 Deno 的 macOS 独立后审

**APPROVED**。审查人 `/root/rnacos_post`。仅批准 macOS arm64 的 BD1–BD4 已测路径。两项初审问题经修订复验。公共能力、视觉差异和下列未测流程仍在主清单中。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，对照 [BD1–BD5 前审](bun-deno-pre.md)和[主清单](../modules/bun-deno.md)。独立工作树起点 `1e24edc8379a02a107ac3297f991b6b4fc190720`。核对 `fd70713` 起的已提交差异、主线未提交文件及 `41a01f8` 的原版截图。旧版脚本只读。窗口由主线操作，我核对脚本、截图、断言及输出，另用独立临时目录复跑部分 Rust 测试产物。

## 初审 CHANGES_REQUESTED 与修订

- **BD2、BD4 同一路径换版**。原版 LanguageProjects/index.vue 从所选安装行取版本。原生 JsRuntimeModule::verify 会在重扫后拒绝旧绑定。初版 save_project 却只在 binBin 改变时重取版本。同一文件路径改装其他版本，编辑器以路径匹配，表面已经显示新版本，实际重新保存时仍写入旧版本。主线按此输入补回归，js-before-projects.log 中 3/4 通过，Bun 断言实际仍为 1.3.14，期望 1.1.45。
- **复验通过**。核对共享 language_projects/mod.rs（Git 对象 eb5cf98）、ProjectEditor.tsx（a5a03c8）和 RuntimeSelection.ts（94b90cc）。选择器保留旧标签，用户可明确选取新版本。保存时同路径改选要与当前已验证版本相符。只改备注不改变绑定。js-projects.log 中 `cargo test -p flyenv-js-runtime --test projects -- --include-ignored --nocapture` 四项通过，10.53 秒。两种运行时替换后均拒绝自动启动，备注保存后仍拒绝，显式重选原路径后回环 HTTP 返回新选定版本。Bun 的 62776 端口恢复为 PID 27141，Deno 的 62838 恢复为 PID 27308。此项实测覆盖 Rust 调用，GUI 改绑仍需单独区分。

- **BD3 Homebrew 详情变更来源**。初版仅对 search 严格匹配裸名。info 可用第三方 tap 的同名公式代替精确结果，随后进入命令准备。新增精确查询测试，js-gates-before.log 记录 core 27/28，独立复跑同样在 other/tap/sample 失败。
- **复验通过**。brew.rs（7c79e67）只对 ExactSearch 收紧 full_name，返回具体 tap 时要求 homebrew/core，旧的缺 tap 夹具仍可用。tests.rs（693bd33）拒绝第三方全名、裸名带其他 tap、错误名称。js-gates.log 中 core 28/28。另查[窗口记录](../evidence/macos/bun-deno-window.md)，主线真实 Homebrew 首次读取超时，临时 API 缓存下只读查询得到 deno、homebrew/core 和 2.9.9。未调用真实包变更。

## 业务与所有权

- **BD1**。原版 36e08db5 和 Bun、Deno 的 Module.ts、Index.vue 对应原生 Composition、两个模块词典及共用 LanguageProjects/Module.tsx。均为语言类、序号 19，默认项目，服务页只列安装，版本页由模块提供。中英文项目标题匹配原版。侧栏用服务项目聚合，组操作只按主端口去重，逐项记录失败。两个运行时均无单独的服务 provider 或 Node 专属脚本。
- **BD2**。核对原版 fork/module/{Bun,Deno}/index.ts 和 `043533fa:scripts/bin-version-cache-test.ts`，原生 discovery.rs（6536581）在程序父目录探测，成功身份缓存区分模块，复用目录批次。同版不合并不同程序。Deno 不误用 V8 或 TypeScript 版本。探测失败保留诊断，未验证程序不能绑定。安装表选择与项目保存的路径相互独立。
- **BD3**。核对原版 6431b2da 和 `043533fa:scripts/version-manager-online-cache-test.ts`、主线 [Static 记录](../evidence/macos/bun-deno-static.md)、github_release.rs、managed_zip.rs、releases.rs 和 static_packages.rs。原版 mac/arm 目录有 Bun 五行、Deno 十行。非空缓存一小时，命中重查磁盘。核对发布元数据，Bun 1.3.14 为 bun-v 标签和 bun-darwin-aarch64.zip，Deno 2.9.9 为 v 标签和 deno-aarch64-apple-darwin.zip。Bun 提升子目录，Deno 取归档根。暂存新建普通文件，不转移扩展属性。赋可执行位并执行 --version，失败或版本不符均拒绝。Bun 补全失败保留安装并告警，临时 HOME 销毁时也丢弃补全文件，用户 shell 没有获得持久补全。
- **BD3 资源回收**。每模块的 Transfer 持有下载、取消、暂存和发布。引用记录中两次损坏缓存重取各收到 4,113 与 17,755 字节后取消，不能推定整包已下载。确认移除验证版本、目录、程序及收据并拒绝未知文件。with_runtime_idle 与项目启动使用同一准入锁，按启动时显式绑定的路径检查项目操作及受管子进程，保留不同版本的可用性。系统 PATH 或自定义命令自行调用运行时不属于此显式绑定。删除受管版本不会改写项目记录。
- **BD4**。核对原版 Project.ts、ProjectItem.ts、fork/module/LanguageProject/index.ts 和现存 language-project-ports-test.ts。每模块独立登记。用项目 ID、修订、目录和程序路径约束操作，删除和改绑在停止后提交。备注单改直接保存，其余修改的重启失败由服务状态报告。共享进程组和项目文件拥有者跨页存活。核对[项目记录](../evidence/macos/bun-deno-backend.md)与实际项目测试，覆盖三项上限、非服务项、端口重复、环境文件和指定变量、配置保存、标准输出及错误和具名日志、过期修订、停止与重开、改绑及系统模式。Node 的共享回归 js-node_running.log 另验两个项目在 62915、62916 退出。
- **BD5**。groupProjects 只列服务项目。组控按 ID 和期望路径重读登记，与前审和 `043533fa:scripts/startup-group-test.ts` 的移动及缺失情形一致。核对原版 mcpToolMetadata.ts、c9264299 和 Code/index.ts。模块级查询和安装、代码工具中 JS 与 TS 的 Node → Bun → Deno 顺序仍需实测。项目文件不能代替原版空的运行时配置和日志列表。

## 独立复查实测

- 在独立 HOME、TMPDIR、FLYENV_DATA_ROOT 和 XDG_CACHE_HOME 下使用 `--nocapture --test-threads=1` 运行主线已编译的 flyenv_js_runtime-f30f78bf9324eb6f、projects-a7a2395a175dbf36、flyenv_core-edd6f5053a8dbe51。首批来源单测 2 项、项目常规测试 3 项、按 exact_formula_lookup 和 removal_serializes_with_launch 筛选的公共测试 2 项全通过。项目真实 HTTP 测试默认忽略，其结果另查主线日志。临时目录已回收。未改用户 shell、全局包、真实项目或原版检出。
- 主线 js-wire.log 中 43 个 DTO 或枚举、122 个模块操作及反例通过。核对语言项目八个专属调用。js-nsh.log 初次缺 tag_prefix，js-integrate.log 补齐后应用检查、构建、架构正反例及当时的 26 项 core 测试通过。原有包查询的 Direct 和 Versioned 分别沿用原有单公式及版本族行为。
- 核对 `tests/ui/verify-bun-deno.py`、Yd21fn9W 的四窗口、32 组通过步骤及 13 张图。每模块两个回环项目，核对命令、路径、版本、环境、监听 PID、日志、备注免重启、跨页保留、独立停止、重开后再启动和端口释放。Bun 1.3.14、1.2.23 分别用 61830、61831，PID 25512、25543，首项重开 25842。Deno 2.9.9、2.4.5 分别用 62408、62409，PID 26134、26149，首项重开 26329。两个 Archive 均为 False。Deno 的隔离管理器先 search -q --formula /^deno$/ 再 info --json --formula deno，无 MacPorts，Bun 无包管理器页。
- 对照[原版七图和 DOM](../evidence/macos/original/bun-deno/README.md)，1200 × 800 点、英文浅色。三个页签、安装表、Static 行数和来源与原版一致。原生 Deno 多一条实际 Cellar 2.9.9，外部同版路径仍可区分。原版空项目表有七个列头且末列被裁切，原生当前宽度采用纵向排列，显示独立 PID、文本按钮及刷新入口。原版合成数据未覆盖这四个运行中的 PID。图标、间距、焦点及原版全部操作的可达性另按视觉审查记录。
- 修订后再用相同临时环境复跑，来源单测 3/3，static_packages-69590b9defa220f8 常规准入 1/1，公共测试筛选 removal_serializes_with_launch、removal_tracks_the_launched、exact_formula_lookup、exact_search_rejects_info 4/4。其中受管项目用 /bin/sleep，外部改写保存的绑定后仍保护启动时路径，正常停止后解除。两个网络测试默认忽略。
- 对 Bun 1.3.14 的五个独立 ZIP 分段只读顺序拼接到内存，23,586,433 字节，SHA-256 `d8b96221828ad6f97ac7ac0ab7e95872341af763001e8803e8267652c2652620` 与该标签发布元数据一致。zipfile.testzip 无 CRC 错误，唯一文件 bun-darwin-aarch64/bun 为 63,096,576 字节，权限 0755。这里没有执行 ZIP 内程序。
- 补查原版 full 同状态回放图。Deno 服务表补齐 Cellar 后三条程序对应，原版首选 PATH 为勾选，原生为 First match。两项目的版本、端口与日志首行一致。原版运行行有停止和重启，当前原生仅提供停止，日志抽屉另带路径和关闭按钮。表头与共享操作差异见[公共行补审](project-and-service-rows-pre.md)。

## 保留项

- Sk3wcIKr 追加窗口回归在重开首次进入服务表时，自动扫描尚未完成就按下禁用的刷新按钮，尚未到达改绑。应等待按钮可用后复跑。未验同路径重选的完整 GUI 流程、Deno 隔离 Homebrew 安装和卸载及两个 ZIP 的完整发布、发现、重开、确认删除。Deno 整包本次审查截止时尚未核对。代理、真实下载跨页和 Finder 未验。
- BD1、BD2、BD4 的键盘与输入法、主题、托盘、PATH 和别名变更、项目排序及快编、单项目重启、授权与旧数据、目录登记和 .flyenv 合并、shell hook、终端和 IDE 尚未完整对齐。交互 sudo、外部 PID 和终端运行仍由普通后台监管明确拒绝。未验真实停止超时、按主端口批量操作或 BD5 的启动组、MCP 与代码工具全链。未验 Intel Mac 或发行包。本轮不对整个模块给出完成结论。
