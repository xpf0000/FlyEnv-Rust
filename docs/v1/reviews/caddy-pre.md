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

## caddy.foreground-service 增量前审 D1–D4

reviewer /root/review 先独立从同一原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 复查，再与主 Agent 的默认配置方案对照。以下是范围核实及待验断言。

- D1 初始化。render/components/Caddy/Config.vue 查主文件，缺失才 IPC initConfig 并 update。fork/module/Caddy/index.ts 启动先修 vhost 再初始化。BaseDir/caddy/Caddyfile 跨版本共用，已存在即保留，空文件、无效内容和副本缺失都不触发重建。主文件缺失时建 ssl，模板生成主文件与同内容 Caddyfile.default，单独残留的旧副本随之替换。服务页和扫描不创建。配置与默认并发首读要共享初始化结果，测写入部分失败及重开。
- D2 模板。configs/plugs.build.ts 展平 static/tmpl/macOS/Caddyfile。接受编译嵌入，逐字核对 37 行与末尾 LF。仅将 ##SSL_ROOT##、##LOG_FILE##、##VHOST-DIR## 替换为 BaseDir 下 caddy/ssl、caddy/caddy.log、vhost/caddy 的 Unix 路径。保留 storage、global_log（1gb、5、720h）、skip_install_trust、pki、set-log（1gb、5、4320h）、enable-php-select 和末行通配 import。a5b1d27f 改为 FlyEnv-Root-CA，0939a763 修正 unix//tmp，00ea40c8 两处改用 {args[0]}。模板本身不添加测试站或管理端指令。
- D3 恢复。render/components/Conf/{index.vue,setup.ts} 直接读主文件，无版本也能编辑。副本缺失禁用恢复，点击时读磁盘副本，仅改草稿，取消不写。原版仅监听默认路径，首建可能不刷新。getDefault 与 loadCustom 把比较基线改为草稿，直接保存可能无动作。接受刷新副本状态、按磁盘基线判断脏态的修复，验证首次打开、外部改副本和恢复后直接保存。
- D4 保存及服务。按钮或 Cmd+S，无变化不写，有变化仅写主文件。045c01f7 引入当前版运行且空闲时延后 800ms 重启、失败再试一次及追赶期间保存。原 timer 未接收句柄，须防重复重启或停止后复活。4ce79270 将 macOS 改为前台 run --config 主文件 --watch，Base 默认 INT，停止保留文件。核停机保存、外部编辑生效、运行中保存失败恢复和无站点启动。空站按本代存活子进程核 pidfile，排除旧 PID 与意外监听。

**对照结论**　D1–D4 范围前审通过。接受保留安全验证、私有 CA、旧 storage 兼容和管理端隔离。运行快照按需引用含空格路径，在 import 位置加载受管站点，须验证保留自定义导入、不重复载入、不把快照改写回磁盘模板。以上只审原版与方案，未核实现、实窗或 OS 结果。

## 静态表探针刷新后的历史消费影响复核

独立复核人 pre-static-consumer-independent。公共探针修改后，门禁按本目标验收记录识别出以下历史依赖。本节此时补记复核计划，不追溯认定为本轮实现前已审。以 acbbfddc 为本轮起点，相关文件起点无未提交修改。固定原版及原审范围不变。

tests/ui/StaticVersions.test.tsx 对无删除授权的 External 行改验不显示 Unmanaged 且卸载禁用。此次复核不授予旧目录删除权，不扩展本模块业务。正向沿用原验收的功能观察，反向核对取消、失败或其他独立边界。下列断言均取自 3cca3746 冻结的本目标 checks。引用原证据只说明原场景，不能替代新探针或作为本次重跑的声明。

PARITY {"target":"module.caddy","behavior":"caddy.foreground-service","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["PROCESS","LIFECYCLE","CONFIG","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Caddy/index.ts","expected":"正式行启动所选程序并响应 HTTP，失败配置不接管旧监听","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 caddy.foreground-service 冻结业务观察","forward":"CAD.service.direct","reverse":"CAD.core.failure","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
PARITY {"target":"module.caddy","behavior":"caddy.static","platform":"macos","reviewer":"pre-static-consumer-independent","categories":["UI","FILESYSTEM","NETWORK","CACHE","DEPENDENCY","PERMISSION"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Caddy/index.ts","expected":"静态安装后可确认删除目标包，取消传输不发布，过期身份不停止实例","scope":"公共 StaticVersions 探针回执刷新后的历史消费复核，仅沿用 caddy.static 冻结业务观察","forward":"CAD.versions.change","reverse":"CAD.static.cancel","start":"acbbfddc7f5adf67ea768338bcbfd2d37a01f99c","dirty":{}}
