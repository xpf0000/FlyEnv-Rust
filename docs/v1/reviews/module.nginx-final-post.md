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

PARITY module.nginx nginx.goal.aside post-nginx-independent APPROVED 587710c3a93ccfd7b7f50b2936a87558fab1408305b52be192ea3de2fc4fcf16

PARITY module.nginx nginx.goal.brew post-nginx-independent APPROVED 57f71567d71f2918e8d1501372584eb1d09ac5694dc63a720a922d840d6848dc

PARITY module.nginx nginx.goal.catalog post-nginx-independent APPROVED a28aa8c26eef03bd39a55c85be34742b28d735ec9c8f7d6a7b3d8f09d4f905b2

PARITY module.nginx nginx.goal.flight post-nginx-independent APPROVED 48b99a4594a32cc2d85c26ffd343c845b9c2de52b7788cee9755b8edd57f1b21

PARITY module.nginx nginx.goal.spawn post-nginx-independent APPROVED bf9784fc06f108ba344b2e0d403e8bc81383af8b80d70a1c861e54bad78e8b36

PARITY module.nginx nginx.goal.tabs post-nginx-independent APPROVED 2d9fa44c11ccc4f5927b8db1f0fb710630e09ee6cfa4278baa54b47dfdd7d3d7

PARITY module.nginx nginx.goal.verify post-nginx-independent APPROVED 30f01822c9525bf20ea41c9c0d0997d6d98821d068f6ece4889710b02bbde671
