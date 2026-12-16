# Numa 独立盲前审 · macOS

numa_pre 从相邻 FlyEnv master `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 调查。原版工作树前后干净。FlyEnv-Rust 调查时 main `38737a22d6f50a9ca5c9d844b63e415aa53a8203` 有并行改动，未查新版 Numa 主清单及实现。以下路径除模板、脚本和测试外均相对原版 src。ui-reference 按名称未找到 Numa 截图，需补原版与新界面的同状态对照。

## 入口和视图

- NUP01　`render/components/Numa/{Module.ts,aside.vue}`、`render/core/{AppModules,ASide}.ts`。内置 `/numa`，dnsServer 组序 1，早于 DNS Server 的 15。Numa 原图标 28×28、内距 0。showItem 未显式 false 时显示，当前页 active。isService 和 isTray 均为真。侧栏开关点击不导航，未初始化、操作中、未选择和无可用版本分别禁用并提示。以当前 path 加 version 匹配运行态。保留托盘、一键组及 StartupGroupRuntime.ts 124–142 的按具体 bin 选择服务版本。MCP 元数据 `main/core/mcpToolMetadata.ts` 27、68、131 纳入生命周期、查询与安装，数据库工具不适用。验证隐藏、重开、失效选择、切换版本、退出和并发请求。
- NUP02　`Numa/Index.vue`、`render/core/Module.ts` 9–38。soft-index-panel main-right-panel → mt-3 单选组 → main-block。依次为服务、版本管理、配置文件、日志，沿用 AppModuleTab。76efe62c 加入 checkVersion，初始化时若当前版本为空，强制页签 1。已有选择时默认服务，已有同会话选择页签则保留。分别检查全新、选中、切页返回。按原版最小有效宽度以上的英浅、中深实测，保留键盘、输入法、焦点和长路径提示。
- NUP03　`ServiceManager/index.vue` 的自定义目录、tool-left、刷新及公共版本表照原顺序。版本和备注各 140，路径可打开或显示探测错误，双击备注最长 200，失焦或 Enter 保存，Esc 取消。保留共享环境、别名、启停重启和右侧 100 宽动作列的原显示条件。38347f3f 的 tool-left 仅在任一安装行 run 为真时显示，距左 10、绿色 #01cc74、http.svg 20×20，点击阻止冒泡。每次重读 `numa/numa.toml`，取 api_port，缺省 5380，只打开 `http://127.0.0.1:<端口>`。原正则能误取注释或其他节，建议按实际 [server] 解析并拒绝非法端口。验证运行行与选中行不同、停后隐藏、修改后再点击。

## 版本来源与缓存

- NUP04　`fork/{BaseManager.ts, module/Version/index.ts}` 分别延迟加载 Numa 与 allInstalledVersions。见 `fork/module/Numa/index.ts` 200–237 和 `fork/util/Version.ts`。扫描 /、/opt、/opt/local、/usr、自定义 setup.numa.dirs、which 的真实父目录、AppDir 两层及匹配 numa 的 Homebrew Cellar。检查根、bin、sbin 下 numa，真实路径去重。TaskQueue 调用可执行文件 --version，取小写 numa 后的 2–5 段数字，前两段拼成 num，按版本倒序。失败行保留错误且不可启动。覆盖同版本不同目录、链接别名、路径含空格和引号、失败后重试、同路径替换与原缓存失效。保留已有批量扫描与并发合并。
- NUP05　`Numa/Index.vue` 18–29、`VersionManager/{index.vue,setup.ts,static/setup.ts}`。仅 Static 与 Homebrew，记住当前来源，首次 Static，链接 GitHub razvandimescu/numa/releases。根据 `fork/module/Numa/index.ts` 260–275 先查询 brew tap，缺少时原版会添加 razvandimescu/tap，再查 numa。验证已配置、不存在、拒绝或失败、重试及包管理器安装卸载刷新。不要在测试中默改真实 tap。没有 MacPorts、SDKMAN、源码构建或内置 DNS 的自定义解析表。
- NUP06　`render/util/Brew.ts` 50–96、`render/core/Module/Module.ts` 381 起、`fork/module/Base/index.ts` 715 起、`fork/module/Numa/index.ts` 170–198、277–282。原静态目录 POST `https://api.one-env.com/api/version/fetch`，app numa、os mac、arch x86 或 arm，代理、30 秒。非空结果 fetchVerion-numa 缓存 1 小时，命中仍核对下载包和安装文件。按 url、version、bin 保持进行中对象，版本倒序。Numa-版本，Cache/numa-版本.tgz，AppDir/numa/版本/numa。416f6c7b 补充 macOS 解包后针对该二进制的 binXattrFix。验收冷网、缓存损坏、取消、失败重试、切页不丢状态、安装验证、运行时卸载保护。仅处理受管并已验证的成品，禁止修改外部安装或全局系统设置。元数据失败需明确可重试。

## 持久化和真实进程

- NUP07　`Numa/Config.vue`、`Conf/{index.vue,setup.ts}`、`fork/module/Numa/index.ts` 72–94。配置页或启动时若缺文件，依据语言读 static/tmpl/numa.zh.toml 或 numa.toml，二者在基准内容相同。将 #FLYENV_DATA_DIR# 换成 BaseDir/numa/data，生成 numa.toml 与 numa.default.toml，已有当前文件不得覆盖。配置页用 toml 扩展、ini 高亮，不显示常用设置，底栏为打开、保存带改动标记、载入默认、载入自定义、另存与 numa.rs。原版默认文本读取静态模板，Conf/setup.ts 301 直接回填，可能残留占位符，建议恢复时同样展开并正确转义 TOML 路径。检查修订冲突、默认和导入只改草稿、Cmd+S 保存、重开保留、无权限及链接越界。
- NUP08　`fork/module/Base/index.ts` 466–505、`fork/module/Numa/index.ts` 102–168、`fork/util/ServiceStart.ts` 464 起。验证所选执行文件和版本后先清理本模块旧实例，准备 PID 目录和配置。macOS 用普通用户，cwd 为执行文件父目录，同步环境，唯一参数为绝对配置路径，直接 spawn，500 毫秒内退出按失败处理，使用真实 PID。AppWithRoot 虽列出 numa，基准无调用者。fdcd071f 后 macOS 仍直接取启动结果；548e4c52、8e757254 的低端口策略及其他宿主包装不适用于本次。禁止把配置里的代理、屏蔽、DoT、移动服务、DNS 上游功能或网卡选择重新实现为 FlyEnv 内部服务。
- NUP09　`fork/module/Base/index.ts` 108、512–660，ba2e0d70、fdcd071f、7c23438a、f84aed13。原版记录 numa/numa.pid 和 pid/numa.pid。停止按模块、应用、版本 PID 和进程名取候选，先核归属及进程树，TERM，最长 10 秒，复查退出后才清相应登记。保留既有监管架构，拒绝误停同名外部实例、另一配置、重用 PID 或未知根。快照失败、读取错误、停止超时均应可重试，不能先报成功再清理。启动前清理失败阻止新启动。覆盖同一目标并发、重启、退出中启动回执迟到、可执行文件替换、日志有效但 PID 写入失败时仍能回收实际进程。
- NUP10　`Numa/Logs.vue`、`Log/{index.vue,tool.vue}`、`fork/util/ServiceStart.ts`、c9264299。stdout 和 stderr 分别追加到 numa/numa-版本-start-out.log 与 -start-error.log，版本移除空格。启动失败只附本次新增 stderr。日志页取选中版本的 start-error，单卡片加底栏打开、刷新、清空，未选择和文件缺失按共享状态。公共文件枚举另列出所有 numa-*.log，去后缀后按名称排序；配置枚举同时提供 numa 和 numa.default。验证版本切换、日志增长、清空后恢复、旧记录不重复和早退日志隔离。

## 历史断言和验证边界

通过 git log -- 路径、git log --all -S 和 git show 追踪上述改动。885e2c2b 删除前的最后快照为 043533fa。其 scripts/service-spawn-smoke.ts 118–123、244–末尾含 Numa 0.14.3，分阶段启动和停止，3 秒后仍活、没有新增 start-*.sh、停止后最多约 10 秒确认消失。scripts/stop-process-list-cache-test.ts 230 防止 Numa 自行重复走停止快照。还应继承该快照的 bin-version-cache-test.ts 与 module-lifecycle-single-flight-test.ts 中适用的缓存和并发断言。

现存 scripts/service-start-diagnostics-test.ts 126–159 与 c1e56ebc 覆盖旧日志与本次多字节错误隔离、本次错误恰好一次、信号、退出码、缺可执行文件。scripts/numa-stop-test.ts 第 15 行在 macOS 直接退出，不能把退出码当实测。可借用 d6feaa21、7e45abc5 的失败输入，尤其带引号和中文路径、坏配置无假 PID、不同配置并存与失败重试。隔离测试按脚本 119–142 仅回环高端口、独立 data_dir，并禁用 blocking、proxy、dot、mobile，避免原模板的公网订阅及低端口冲突。

仅完成静态前审，未启动应用、编译、联网、改系统设置或执行上述脚本。主清单对账、原版复拍及真实运行结果需另行记录。
