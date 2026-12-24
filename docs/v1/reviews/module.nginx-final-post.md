# Nginx 最终增量独立后审 · macOS arm64

post-nginx-independent。核对 c39c72df 的 Nginx、VersionManager、ModuleInstalledItem 和 fork 启动路径，复核 def1b833 起的分卷记录及 cf94fedd 后工作区。final.md 所列六个生产文件的 SHA-256 与当前工作区逐一相符。复算十份探针摘要，命令均返回 0。此前已核验的场景沿用分卷所述执行边界。

## 新增七项

- nginx.goal.tabs 与 nginx.goal.aside。原版 Index.vue 和 aside.vue 的顺序、checkVersion 与开关阻止导航分别对照实际控件。逐档查看原版与 NSH 的 800、1200、1500 图。空访问日志有 No Logs、深色编辑区与底部操作，窄窗仅图标，宽窗展开显示开关。原版夹具只有一个侧栏项，NSH 保留完整分类和系统窗钮，字体与边距有差异。折叠与忙时禁用在 nav10 实窗确认，禁用原因的分支按 Module.tsx 核对。点开关后仍为日志页，隐藏主窗的 28296 返回 nav-ok，托盘停后 52023 拒绝连接。
- nginx.goal.catalog 与 nginx.goal.brew。原版和 VersionProvider 网址均为 https://nginx.org/en/download.html。catalog-10 的 openedUrls 超时，官网跳转采用主审在 Chrome 的独立观察。catalog11 仅断言链接标签，另验切回 MacPorts、查询失败隔离、显式刷新恢复、取消和私有 PTY 退出 23。确认项只运行一次完整配方，无 tap。真实系统包未修改。
- nginx.goal.flight。比对原版单实例的 startSingleFlight、stopAfterStart 和 360 秒预算，重跑 node --experimental-transform-types tests/ui/nginx-lifecycle.mjs。前序停止不返回、失败、重入、失效、超时后旧响应及定时器回收均通过。guard 阻止迟到响应更新状态，后端进程仍按实际状态轮询。持连接切换及启动失败重试另由实窗覆盖。
- nginx.goal.spawn 与 nginx.goal.verify。核对受管参数、监督器与本次日志偏移。保留重启预检、已有 PID 保护和 8 秒回执等待。macOS 启动后满 2 秒再以 500 ms 间隔核对进程。读表失败十次仍需监督器和回执匹配，第三次有效、首次易主、写 PID 后退出及替换 PID 均有反例。ngxt8、ngwf8、pty10、mcp11 覆盖实际服务与隔离故障。按用户日志决定，权限失败保留日志且报告原因。start-message.png 中单个顶部消息含 access.log，服务页无重复状态栏。

## 历史项影响与边界

复核旧签章涉及的 Store、服务 provider、页面与后端启动改动。行选择、组、侧栏、配置重启与 MCP 仍各自绑定原目标。提示去重按同代退出判断，未更改版本身份、默认模板、站点、日志读写或安装收据。对照原有配置、静态表与下载证据，最终实测补充同版双行、服务、托盘、包来源及协议。version.static-table 消费边界保持。wire9 核对 82 个类型与 606 个方法，ar9 拒绝负例，nsh10 和 clippy9 通过，a5 仍有 212 个警告。未外推其他平台。

## 场景复核

core.entry nginx.goal.tabs.forward catalog11 无偏好首开，未点行已处于 Version 和 Static。

core.failure nginx.goal.spawn.reverse 权限恢复前原 inode 及内容不变，恢复后同一行可启停。

core.scope nginx.goal.verify.forward 实窗禁止热重载，真实服务与私有管理器、故障进程和模拟时钟分别取证。

ui.frame nginx.goal.tabs.forward 三档空访问日志同状态，宽窄图标和开关符合布局，保留原生侧栏差异。

ui.controls nginx.goal.aside.reverse 设置往返仍在日志页，开关事件不触发导航，启动时不可重复点击。

ui.extras nginx.goal.tabs.forward 按横坐标检查五项且逐一点击，服务页去掉多余 PID 栏。

service.direct nginx.goal.spawn.forward 权限恢复后按 ps 复核所选 bin 与 common，停止回收 PID。

service.transition nginx.goal.flight.reverse 旧代理连接跨轮询保留，换版启动失败后修复重试，计时边界另测。

service.consumers nginx.goal.aside.forward group-10 依次为 27784、27846、27899，另核侧栏托盘及 MCP 停错版。

messages.error nginx.goal.spawn.reverse 1200 窗顶部单条权限提示，通用错误栏及旧通知无重复。

messages.lifetime nginx.goal.spawn.reverse 手动关闭后未重现，重试自动消失，同代意外退出只提示一次。

versions.catalog nginx.goal.catalog.forward 真实静态两版与两种包来源分验，受控错误后显式刷新恢复。

packages.partial nginx.goal.brew.reverse 单配方失败不出现误安装，Port 可读，多结果场景限共享测试。

packages.trust nginx.goal.brew.forward 取消零调用，确认后私有 PTY 完整参数只执行一次，未添加 tap。

upgrade.preview nginx.goal.brew.forward 真实预览 1.27.5 至 1.31.11 未执行，up9 的 42 例覆盖 revision 和链接冲突。

tasks.owner nginx.goal.flight.forward 旧停止等待计入启动预算，过期响应无效，下载和终端由独立所有者回收。

tasks.partial nginx.goal.brew.reverse 安装失败重读仍未安装，保留已完成升级步骤的观察沿用共享用例。

terminal.session nginx.goal.brew.forward pty10 两个模块使用同一 interactive 键，关 Nginx 不影响 Redis 原进程。

wire.contract nginx.goal.verify.forward wire9 拒绝字段漂移，另核实际版本 MCP 和带身份的卸载请求。

## 排除理由

tool N/A Web Server 独立入口，不属于工具目录
interaction N/A 常用设置和编辑器由配置组覆盖，没有结果态嵌套编辑
dynamic N/A 没有由输入结果高度驱动的动态预览
batch N/A 版本安装与配置交换均为单项操作
database N/A HTTP 服务器没有数据库接管
sql N/A 无 SQL 连接和导入导出
project N/A 消费站点配置，不提供项目运行时选择器
dependency N/A 没有独立依赖页，PHP 站点联动单列核验
drawer N/A 没有数据库连接详情抽屉，配置对话框由配置组覆盖

PARITY module.nginx nginx.goal.aside post-nginx-independent APPROVED 3401b196e351328f0d2024951360681da633e9289882a506e878449af4b752ca

PARITY module.nginx nginx.goal.brew post-nginx-independent APPROVED 296045f8f6fde01f18fa60101f8129a3740df9006a83708c89e065c36de2fce5

PARITY module.nginx nginx.goal.catalog post-nginx-independent APPROVED 26c400a7fce65e292605aeb4bfa4d1e1240ab9dfebb41722a343db2ba360b8ec

PARITY module.nginx nginx.goal.flight post-nginx-independent APPROVED 28028ea2d41387b0f0ca54aa04d729e8b8f3ccac7006b28c7c320811734af207

PARITY module.nginx nginx.goal.spawn post-nginx-independent APPROVED 37798f72dea72c5d46e6ea3697ac2383ed9cf95a1c46c940ec4b7cb7c7f5039c

PARITY module.nginx nginx.goal.tabs post-nginx-independent APPROVED ec0c979c05feb238ec458143e01d5c9fecf7b8840321b225e11e229f1c530e30

PARITY module.nginx nginx.goal.verify post-nginx-independent APPROVED 9093b2d292b80c9ab930618e10c71223079c87ac2317512da668080379181bdf

## 旧版数据目录增量

post-nginx-independent。沿用原有双向计划。依照[增量前审](nginx-config-log-delta.md)核对 8ef31049 至 32d035eb、用户确认与[实窗记录](../evidence/macos/module.nginx/alignment.md)。下列结论更新前述私有前缀、缺主文件、全局站点及安装目录的适用范围。其他行为继续按原实测边界判断。

- 原版 c39c72df 的 RunPath.ts、ServerPath.ts 优先取非空覆盖路径，其次取已有 PhpWebStudy，最后取 FlyEnv。正式配置和双日志位于所选目录的 server/nginx/common。公共发现和静态安装使用 app，原版缓存位于 server/cache。Rust 偏好、锁、私有目录清扫继续留在自己的数据根。指定 FLYENV_POC_HOME 隔离工作文件，若要隔离发现还需另设 FLYENV_DATA_ROOT。测试只用临时 HOME 或专用目录，不推断两端可同时写入。
- oldroot 中已有旧错误日志，窗口却显示 No Logs。d-legacy 的三张实窗图分别可见 151、原文 legacy-error-visible 与同一 flyenv-missing-779 请求的 404 和打开失败。读取副本后 147 草稿跨页保留，确认重载回到 143，外部改写后重进为 151。d-log-errors 验只读清空失败、重试和切页隔离。dfinalunit 在中文及空格覆盖根按身份清空并保留未选目录。d-common 首轮仍按单空格查找，实窗已有原版双空格 144，更新精确字节期望后 d-common2 通过。
- 首轮审查发现活 PID 检查晚于配置准备。现无自有子进程时先核对 PID，只有 ESRCH 表示该进程不存在，启动前再核一次。dwork2 的十例含外部 PID 占用时配置与 PID 不变且无访问日志、拒绝重定向日志、MIME、生效路径和真实监听。drestart 核对重启时停止失败及关闭边界，d-permission 保留拒绝原因且未备份。启动与切换仍沿用原生命周期，未重测跨 Redis 终端。
- 复核 MCP 服务 PID 从 errorLog 派生，站点 include 与两日志按同一服务器根生成。dmcp 七例通过。卸载目录由后端 packageRoot 返回，未按前缀字尾猜测。dwire 为 82 个 DTO 或枚举、607 个方法。darch、darchself、dnsh 和 dclippy2 通过，审计仍有 212 个警告。直接配方、MacPorts 与终端控制流程不变，未重做系统包安装或在线下载。
- 原有缓存重试及卸载后保留策略仍适用。检查发布前和解包后对 app 的目录身份复核，server 外链在创建缓存前拒绝。dfinalunit 在共享 app 从 server/cache 离线安装并保留归档，替换目录和缺程序的归档均遭拒绝。未授权给旧版程序补发卸载收据。

## 清空日志提示增量

post-nginx-independent。核对 d10b40da 至 a478082f 和[日志提示证据](../evidence/macos/module.nginx/toast.md)。原版 c39c72df 的 Log/setup.ts 在写入成功后清空正文并调用 MessageSuccess(base.success)，macOS 失败由 MessageError 展示。util/Element.ts 两者均可关闭。中英文词条对应“操作成功”和 Success。

- nginx.goal.clear-log。LogView 在确认后提交原游标，写入成功且仍挂载才执行回调。Nginx 的 notify("success") 不带详情，命中公共顶部绿色提示分支。实窗截图与 green 的输出一致，1200 点窗口的顶部只有一条 Success，无右下角 Log cleared，随后自动消失。red 在等待顶部错误时超时，green 复测只读文件显示单条居中权限错误，保留原文、权限和 inode，恢复权限后重试成功。
- logs 与 logs2 在切页等待超时。顶部成功提示覆盖日志页签，logs3 关闭提示后切页通过。取消不显示成功或错误，错误日志清空后访问日志保留。打包脚本同步更新了断言，本轮未重打发行包。
- nginx.goal.read-log。Nginx 日志页统一使用 serviceFailure 调用 messageError，读取、定位和清空异常沿用已有分类及原因。轮询去重与卸载失效条件未改。其余 LogView 调用者未传 onCleared，继续使用原成功通知和各自错误处理。另核 PostgreSQL 临时资料目录实窗，取消后原文不变，确认后仅一条 Log cleared，未出现 Success。其他模块按调用点检查。
- Store.ts 只导出既有错误处理函数。Files.tsx 的改动限日志组件，配置、选择、路径、别名、启动组、服务切换与命令执行逻辑不变。其余受影响签章沿用原实测范围。

## Homebrew 版本页底栏增量

post-nginx-independent。按用户要求核对 f5464dd6 至 dfe2ec11 及[底栏移除实测](../evidence/macos/module.nginx/brew-footer.md)。c39c72df 的 Nginx/Index.vue 未传 footer，VersionManager 以任务状态决定是否显示取消或确认，brew/index.vue 提供行内操作与缺失引导。移除 Nginx 固定配方的 provider 及对应 HomebrewController 实例，保留 CatalogOperations、目录刷新、受管任务和共享终端。其他模块和 Rust 入口未改。

- nginx.goal.brew、nginx.goal.catalog。footer-red 在表格行就绪后发现多余按钮。修复后 verify-nginx-catalog.py 验单行、旧四按钮均为零，查询失败后可刷新，取消不执行，私有 PTY 退出 23 后重查仍未安装。系统只读截图显示 nginx 1.31.11 可用、1.27.5 已装和行内更新、卸载，底部无固定按钮。缺失截图只保留引导安装，未执行系统安装。
- nginx.goal.port 与终端。verify-server-package-rows.py 的隔离管理器完成 Brew 安装和卸载，MacPorts 存在性检查通过。bterm 的 Nginx 同名 shell 从测试宿主进入，三路会话的输出及退出回调仍隔离。正式页终端操作由包行实测覆盖。本轮未执行独立剪贴板流程，未打包。
- 所有 Nginx 签章都绑定正式模块入口。共同入口变动限上述注册和生命周期，组控、配置、日志、服务、选择与静态下载并未改写。历史断言和此前实测边界保留。

## 9b6fae8d · 原版静态安装复核

post-nginx-independent 对照 c39c72df 和 acbbfddc 至 9b6fae8d 的 19 个文件。核实[原版安装兼容性](../evidence/macos/module.nginx/original-installations.md)。静态目录按原版 AppDir 的 nginx-版本/sbin/nginx 判断安装，标准安装无需补写收据。私有根、无效收据、外部程序不能按此例外卸载。静态产品列表和下载地址未改，变化限于本地状态及对应动作。

核实 mrust2 五个库 178 项通过，三项在线用例按既有设置跳过。含原版无收据、缺程序仅可清理、缓存缺程序不发布、共享缓存安装及拒绝重定向。归档下载、缓存命中、重试和保留逻辑未动，沿用对应真实传输和文件证据。静态表及卸载见同次 window 分卷。

七份探针记录逐份核对，每份仅 StaticVersions 摘要变更。mprobe-nginx 两例通过，独立计算 probe_digest 一致。38 条中 catalog、install、cache-hit、cache-retry、cache-retain、static-ui、uninstall 与 version.static-table 复核代码及记录，其余 30 条仅受公共探针绑定影响，原有业务实测继续适用。本次未重测发行包或其他平台。

## 43d6a12a 截止的复盘探针

post-nginx-independent 复核 NginxUpgrade。本次仅追加 Nginx 专属探针及门禁反例。对照 43d6a12a，src、crates 无差异，module.nginx-probes.json 原有十条回执未变。核实新增命令、依赖摘要及零退出码。门禁自测覆盖缺失、过期、错命令和失败回执。38 条复签仅因共享回执文件变化，保留原结论，未重验其余历史场景。

- verify-nginx-legacy.py --upgrade 使用临时 HOME 与版本输出夹具，不启动服务、不查在线目录。bad 在访问日志中混入错误标记，页面排他断言如期失败。该反例只检验断言。good、probe、official 通过，核实根选择、143 主文件和 147 草稿分离、保存及外改 151、两日志独立、清空只影响访问日志，保存及清空均显示居中成功提示。
- --catalog 为另行补验。live 首次在删除后刷新期间读取按钮状态失败，改为等待另一行重新可用后 live2 通过。核对配置、两份真实请求日志及静态表截图。两行使用同一本机程序的副本，验证取消和确认删除的目录隔离，不据此推断两种程序版本都已启动。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。
