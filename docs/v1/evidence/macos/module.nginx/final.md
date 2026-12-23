# Nginx 最终增量验收 · macOS arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 def1b833c7ae00cd2cd6a108125ec22c2a5e0468。revision cf94fedd66947dd281569eb8402f7bfb32d4f098 指本批测试父提交，叠加以下生产文件。各独立签章另绑定实际字节。App.tsx 正式入口、独立临时数据根、非特权回环端口。无系统包变更。以下命令未特别注明均返回 0。

- c31c571ac05ebf301e7124e31933a2377cc61329f547e42cea54e9caace2a84e crates/modules/nginx/src/service.rs
- ff1119913ea552703f16655fa1214805e7438fc3cc40b41e6077fdefa3b6418e src/modules/Nginx/Index.tsx
- 2b54baeec9f610936f37b2fb354067a75b6d5325dde90a5938c177d0a90d5f11 src/modules/Nginx/ServiceProvider.ts
- 05dd32bceea369729cb5a23ebbd1eb78570eae6cffed90e03832e9c55935cc01 src/modules/Nginx/Store.ts
- 355b36d21b3102c68aefe47ef97642383e43a59b32da94b276b238e4f71dc8db src/modules/Nginx/Lifecycle.ts
- d43e7ac10ba70048045cdf933f8b00151f531369ed710e9914959f99f1caa51c src/modules/Nginx/lang.ts

## 复现记录

- python3 -B tests/parity/verify-original-renderer.py --views nginx-window --screenshots-dir OUTPUT 使用固定源树的 Index、aside、ServiceManager 和日志，适配器提供本机版本与隔离文件。原版仅装载当前侧栏项。python3 -B tests/ui/verify-nginx-nav.py OUTPUT 使用完整侧栏并在三个宽度往返设置。第一次误用 fold，改用 sidebar-fold。800 强制折叠，拉宽后需显式展开。对照每档英文浅色、空访问日志、深色编辑器。原版图标与开关在独立行，NSH 在完整分类中，原生窗口按钮、字体和编辑器边距有平台差异。侧栏启动不离开日志页，关闭主窗后请求得到 nav-ok。Swift 只操作本次宿主的托盘。
- python3 -B tests/ui/verify-nginx-permission.py OUTPUT.png 旧实窗错误重复且有状态底栏。改为顶部消息后复测，覆盖首次及再试，权限恢复后实际启动。仅对本次私有 PID 经 ps 核路径后发 TERM，观察退出，再启停。命名组 python3 -B tests/ui/verify-nginx-group.py 初次因侧栏虚拟化不可见，改用库存隐藏其他项。并行运行窗口触发重载的一次作废，串行重测。两项启用热重载拒绝。
- python3 -B tests/ui/verify-nginx-switch.py 及 --failure start 实测持有代理请求跨轮询，启动失败选中 B，修复配置后重试。[先前超时和缓存](switch-cache.md)。node --experimental-transform-types tests/ui/nginx-lifecycle.mjs 使用可控时钟，360 秒预算包含等待旧 stop。超时不表示已经杀死后端，后续状态仍通过实际 PID 轮询。
- cargo test --locked -p flyenv-nginx 包括 startup.rs、进程表十次不可读、第三次有效和首次易主测试。真实服务 cargo test --locked -p flyenv-application --test workflow --test config_restart -- --include-ignored --skip services_and_terminal --test-threads=1，FLYENV_TEST_NGINX 指向 Homebrew nginx，11+1 通过。保留既有重启先检查再停止、拒绝外部 PID、8 秒 PID 回执等待，避免配置错误中断现有服务或误杀。换版本时仍先等旧服务停止。[用户日志决定](../../../approvals/module.nginx-log.json)优先。
- FLYENV_TEST_NGINX_BINS 依次指向 1.28.0、1.27.4，cargo test --locked -p flyenv-application --test nginx_mcp -- --ignored --nocapture，真实两版本均启动，停错版本保留 1.27.4，随后重启更换 PID。[其他消费](lifecycle.md)。
- python3 -B tests/ui/verify-nginx-catalog.py 使用正式页面与临时可执行管理器。实窗点击官网时附加会话的 openedUrls 没有记录系统浏览器跳转，等待超时。独立读取 Chrome 标签确认标题 nginx: download 及完整地址 https://nginx.org/en/download.html。自动脚本只校验按钮标签，避免后续测试重复打开浏览器。真实两源和私有 PTY 成功路径见[索引](../module.nginx.md)及[MacPorts](port.md)。cargo test --locked -p flyenv-core package_manager::catalog 42 通过，覆盖直接链接冲突、同版和 revision、部分成功。Nginx 只查直接配方，没有 tap 信任按钮或内嵌升级安装。混合授权边界由共享测试覆盖。[升级预览](../homebrew-upgrade.md)的消费者与受管程序检查沿用，未执行系统升级。
- 维护复核见 [ohmyrust](../ohmyrust.md)。后续 JSON --export-only 在 Finder 驱动延长等待后，通过 Saved、文件内容、Finder 及 720 pt 重开。nsh check、cargo clippy --locked -p flyenv-nginx --all-targets -- -D warnings、python3 scripts/check-wire.py --self-test、python3 scripts/check-architecture.py --runtime --self-test 通过，82 个 DTO/枚举、606 个方法。十个共享探针摘要未变。

PARITY module.nginx nginx.goal.catalog nginx.goal.catalog.forward cf94fedd66947dd281569eb8402f7bfb32d4f098 无偏好进入 Static，切至 MacPorts 后离开 Version 再回仍选 MacPorts，浏览器确认官网完整地址。

PARITY module.nginx nginx.goal.catalog nginx.goal.catalog.reverse cf94fedd66947dd281569eb8402f7bfb32d4f098 Brew 查询失败不展示安装按钮，MacPorts 仍可读取，解除故障显式刷新恢复 nginx 行。

PARITY module.nginx nginx.goal.brew nginx.goal.brew.forward cf94fedd66947dd281569eb8402f7bfb32d4f098 私有管理器收到 brew info --json --formula nginx，确认后终端运行 homebrew/core/nginx。

PARITY module.nginx nginx.goal.brew nginx.goal.brew.reverse cf94fedd66947dd281569eb8402f7bfb32d4f098 取消零安装，私有 PTY 退出 23 后重读仍为 Install，无安装标记且未调用 tap。

PARITY module.nginx nginx.goal.aside nginx.goal.aside.forward cf94fedd66947dd281569eb8402f7bfb32d4f098 保留访问日志页面时侧栏启动私有 master，隐藏主窗 HTTP 仍响应，实际托盘停止后端口关闭。

PARITY module.nginx nginx.goal.aside nginx.goal.aside.reverse cf94fedd66947dd281569eb8402f7bfb32d4f098 启动等待中开关禁用，800 只保留图标导航，宽窗展开恢复开关。

PARITY module.nginx nginx.goal.tabs nginx.goal.tabs.forward cf94fedd66947dd281569eb8402f7bfb32d4f098 三档宽度按横坐标核对 Service、Version、Configuration、Error Log、Log，并逐一点击。

PARITY module.nginx nginx.goal.tabs nginx.goal.tabs.reverse cf94fedd66947dd281569eb8402f7bfb32d4f098 已有选择时从设置返回仍为访问日志，空偏好冷启实际进入 Version 和 Static。

PARITY module.nginx nginx.goal.flight nginx.goal.flight.forward cf94fedd66947dd281569eb8402f7bfb32d4f098 相同启动共享同一 Promise，旧停止未完成前不调用启动，停止失败不继续。

PARITY module.nginx nginx.goal.flight nginx.goal.flight.reverse cf94fedd66947dd281569eb8402f7bfb32d4f098 模拟前置和桥调用超时，迟到成功未覆盖重试，失效后不报告旧错误，定时器清零。

PARITY module.nginx nginx.goal.spawn nginx.goal.spawn.forward cf94fedd66947dd281569eb8402f7bfb32d4f098 真实 nginx 在 common 使用 -p、-e、-c、-g 及 daemon off，回环站点可访问，停止释放 PID。

PARITY module.nginx nginx.goal.spawn nginx.goal.spawn.reverse cf94fedd66947dd281569eb8402f7bfb32d4f098 只读 access.log 启动失败显示本次拒绝，inode 和原文不变，未产生 previous 文件。

PARITY module.nginx nginx.goal.verify nginx.goal.verify.forward cf94fedd66947dd281569eb8402f7bfb32d4f098 PID 与回执相符仍观察两秒，再间隔 500ms 复核，真实 1.28.0 和 1.27.4 通过。

PARITY module.nginx nginx.goal.verify nginx.goal.verify.reverse cf94fedd66947dd281569eb8402f7bfb32d4f098 提前写 PID 后一秒 bind 失败不报成功，PID 改为 1 被拒，诊断均不含旧日志。

## 关闭场景与来源

以下汇总本轮实测与已核对的前段结果，平台均为本机 macOS arm64。见[前段测试索引](../module.nginx.md)、[选择](selection.md)、[命令](commands.md)、[进度帧](progress.md)、[卸载](uninstall.md)、[损坏恢复](retry.md)、[文件交换](panels.md)、[出厂](factory.md)、[配置](config.md)和[同根对照](../nginx-installed-fd793df/README.md)。共享的 PTY 另执行 FLYENV_TEST_NGINX=$(which nginx) FLYENV_TEST_REDIS_8=$(which redis-server) cargo test --locked -p flyenv-application --test workflow services_and_terminal -- --ignored 通过。仅作为同 key 不同 owner 的直接回归。

- core.entry · 隔离根首次显示 Version，未点击版本行前已选 Static，入口未代选安装行。
- core.failure · 模拟日志不允许写入，权限恢复后相同程序可启动、停止并清除 PID。
- core.scope · 固定原版、独立目录及真实双版本进程核验，冻结组和权限窗口拒绝热重载，模拟只用于故障和计时边界。
- ui.frame · 英文浅色 800、1200、1500 同一空访问日志整窗对照，原版加载实际 aside 和 Index，原生侧栏折叠后仍有 Nginx 图标。
- ui.controls · 800 收起开关，宽窗启动中禁用，恢复后可切换。实窗点击开关未触发导航。
- ui.extras · 原版与实际均为服务、版本、配置、错误日志、访问日志，正常启动没有附加 PID 底栏。
- files.write · 正式另存 .conf 与编辑器草稿相同，保存前受管配置原文仍在。
- files.collision · config_exchange 先写 first 再写 second，拒绝用文件或目录链接绕过受管目标保护。
- panels.native · 限定私有目录与宿主 PID，实际打开和另存取消均不写入，超限导入不污染草稿，卸载人工定位核 Finder 地址。
- service.direct · 在真实服务行上启动，ps 同时包含所选二进制和 common，运行后检查无 PID 底栏，正常停止回收。
- service.transition · 旧 master 持有代理连接跨轮询，目标配置非法不报成功，修正后重启。重复启动、失效及迟到用可控时钟另验。
- service.consumers · 侧栏启动托盘停，命名组冷启 B、直接 A、再切 B 的 PID 分别为 27784、27846、27899，MCP 错版停止保留当前版本。
- messages.error · 1200 窗口中顶部居中 y=16，只有一条本地化 Permission denied，包含 access.log，旧 notice-close 为零。
- messages.lifetime · 第一条手动关闭后不重弹，第二次自动消失。仅终止核实过身份的私有 master，意外退出只提示一次，可再次启动。
- installations.first · 失效路径自动回退首个可用项，同路径换版本更新身份，已有效偏好不重写，首次断言前未点行。
- installations.coexist · PATH、受管与自定义多来源合并去重，失败诊断独立，9.10.0 排在 9.9.0 前。
- installations.path · 私有登录 shell 逐一核对首命中与别名，外部路径切换拒绝覆盖，实际服务 PID 对应所选程序。
- installations.rows · 两个同版不同目录行各自保留备注，取消编辑不写入，重开不串行。
- versions.catalog · 静态 1.28.0 和 1.27.4、真实 Brew 与 MacPorts 均有对应操作，受控查询异常后可以重读。
- versions.change · 真实安装及卸载，取消不删；确认后目录换身份拒删，旧主进程未被误停，缓存仍可复用。
- static.initial · 受控未知总量两帧 0 B、1.0 KiB 的可见填充均为零。
- static.partial · 25% 时 326 像素轨道填充 80 像素，完成时 326 像素，真实 HTTP 传输与分块夹具分开记录。
- static.cancel · 下载中跨页取消没有发布，坏缓存校验失败后显式重试成功。
- packages.partial · 单配方查询错误时没有未知安装动作，独立 MacPorts 可读。共享测试保留部分成功及单配方授权失败。
- packages.trust · 直接查询 nginx 无 tap，取消零执行，确认后独立 PTY 使用完整配方名，退出 23 不产生安装结果。
- upgrade.preview · 复核既有真实 Nginx 预览，42 个 catalog 测试覆盖同版未链接、revision 及直接链接冲突，不执行系统升级。
- config.persist · 对比 120 和 173 草稿，重读可放弃，另存不改主文件，超限仍可显式保存，外部修改冲突不被覆盖。
- config.effective · 常用字段、检查和保存后重启均走受管配置，显式站点验证 MIME 和 HTTPS，重启预检失败保护旧实例。
- logs.rotate · 访问与错误日志独立只读，追加截断、轮转、多字节及清空失败不冒充空内容。
- tasks.owner · 同启动合并，旧停止等待期间不派发，失效和超时后迟到结果无效，下载跨页和不同终端独立。
- tasks.partial · 失败查询不影响 MacPorts，失败安装重读未装，升级刷新保留已完成步骤。
- terminal.session · Nginx 与 Redis 同 key interactive 使用不同 PTY，关前者后恢复后者仍是原 PID 且可回显。
- cache.restart · 沿用 fd793df 同根跨进程冷热测量，复核新版本身份及缓存刷新，未把目录枚举当作执行版本程序。
- wire.contract · 标准服务、版本定向 MCP 与卸载身份参数经过真实路由。82 个类型和 606 个方法匹配，漂移反例被拒。
