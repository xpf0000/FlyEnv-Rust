# Caddy macOS V1 独立前审

高风险。reviewer /root/review 在收到主清单前按固定原版 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c（master 干净）盲提 C1–C7，随后与主 Agent 交换范围并复核。FlyEnv-Rust 基线 1fc8ff05a1af8b2cc278f03b16012f1bffe30873，main 有既存改动。下列原版路径相对 src，模板相对仓库根。

## 独立发现及验收输入

- C1 从 render/components/Main.vue 的 locale provider、Aside、router-view 到 Caddy/{Module.ts,aside.vue,Index.vue}。webServer 顺序 3，隐藏、激活、运行图标、禁用原因，点击开关不导航，组控和托盘共享状态。checkVersion 后核空安装与已有选择，服务、版本、配置、日志依序。render/style/index.scss 右区弹性宽、内距 8/14/0，mt-3 分段容器内距 4、间距 2、按钮高 28。正式 800 和默认窗按相同语言主题、数据和滚动位置核对侧栏、表头、末行、工具栏和菜单，测焦点与键鼠。
- C2 fork/module/Version/index.ts → Caddy/index.ts。自定义目录和系统路径去重，队列执行 caddy version 提取 v 数字，错误行禁启。跨进程复用、替换单文件失效、迟到扫描不覆盖新选择。ServiceManager/index.vue 的目录、刷新、版本选择、路径、备注、环境、别名及 EXT 菜单逐项提交和取消。多版本同号不同路径，启动中行加载、其他行禁用，区分首选与运行实例。
- C3 Caddy/Index.vue 的 GitHub Releases 和静态源，fork/module/Caddy/index.ts 的 static-caddy-版本/caddy 与缓存 tar.gz、brew caddy、MacPorts ^caddy\d*$ 且 www 描述匹配并核 /opt/local/bin 实际版本。测错架构、摘要失败、解包边界、取消重进、旧缓存及卸载目标。下载由模块任务持有至终态，关闭页面不能丢任务或误删外部安装。
- C4 同一 fork 入口先修站点、初始化、准备 .caddy.log 权限，再 run --config 文件 --watch。以受管子进程及代次为准，覆盖占端口、启动早退、外部同名进程、崩溃、切换失败回滚、新停止阻止旧回滚、退出回收。检查实际 HTTP、PID、错误消息。548e4c52 的低端口探测仅 Linux，96a8f0bf 将日志准备扩至 Unix。
- C5 Caddy/Config.vue → Conf/index.vue、setup.ts。共用 Caddyfile，仅缺失时按 static/tmpl/macOS/Caddyfile 初始化文件和默认副本，保留自定义内容与 SSL、全局日志、站点 import。无 common。打开、脏标记、Cmd+S、默认和导入仅改草稿、导入超过 5 MiB 拒绝、导出当前草稿 .conf、取消不写。原导出误用 apache-custom.conf 可修。原保存后运行中延时 800ms 重启，失败重试、连续写入追赶，须测最终 HTTP 和失败恢复，已停止不得复活。
- C6 Caddy/Logs.vue → Log/tool.vue 打开、刷新、清空与禁用，核 caddy.log 和站点 ID 日志隔离、轮转和失败。c9264299 暴露配置日志路径，核 main/core/MCPContextResolver.ts 的站点端口与 ID 路径。
- C7 fork/module/Caddy/Host.ts、Host/vhostName 与启动修复。26f18f30 和 d728f6a3 的 #700 同名不同 ID、改名稳定、缺失补建、旧名清理。测静态与 PHP、别名、证书、代理和模板。render/util/Service.ts 首站优先已安装 Caddy，已运行空闲时重启，ServiceManager/setup.ts 打开站点依 Nginx、Apache、Caddy 运行态选端口。核关联消费者，区分 FrankenPHP 和独立容器配置。

git log 路径、-S caddy、-G caddy 与 git show 核对 885e2c2b 删除前最后版本 043533fa41973ca81e9bb3863a99314fb637bbe3 的 scripts/caddy-vhost-id-repair-test.ts 和 scripts/bin-version-cache-test.ts。前者仅匹配源码，后者明确同步探测用于 MacPorts。均只读，未执行。

## 对照结论

与主清单 caddy.foreground-service、journal、sites 和新增静态源对照，主 Agent 已纳入 #700 删除断言、首站策略、保存重试、.conf 和 MacPorts 反例。复核 src/modules/Caddy/Module.tsx 原有 PackageSources 静态开关关闭，需从正式版本页证明 managedArchiveSource、managed_zip 的 tar.gz 适配和 GitHub 资产摘要、安装收据闭环。保留私有目录、回环高端口、应用 CA、日志轮转与候选回滚，禁止按无主旧名删文件或按进程名停机。外部编辑安全重载与原 watch 对照。真实系统包不变更，隔离替身不能证明真实包变更。

范围前审通过，可进入实现。仅核源码、历史和清单，无实窗、系统或测试通过声明。共享证据按有效范围复用，新增及失效部分由后审核对冻结产物、同状态截图、实际交互与副作用。

## 前审行为 ID 对照

| 行为 ID | 原始独立清单 | 前审结论 |
| --- | --- | --- |
| `caddy.foreground-service` | C1、C2、C4、C5、C6 | 正式窗口、发现与选择、进程监管、配置和日志的范围前审通过。 |
| `caddy.static` | C3 | 静态安装、缓存、取消与卸载，以及区分 Homebrew 和 MacPorts 来源的范围前审通过。 |
| `caddy.consumers` | C7 | 站点 ID 修复、首站启动、运行中重启和打开站点选端口的范围前审通过。 |

以上对照仅覆盖原始 C1–C7 前审，未复核后续实现或运行结果。
