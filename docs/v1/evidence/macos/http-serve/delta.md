# Http Serve 单目标补验

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 ff5dfd4f65c6987e06d2db27dbfb29f7fa0cbfef。macOS 15.0.1 (24A348) arm64，NSH 0.8.1 (98b97b1)，Rust 1.100.1。以 39c7e6fb225deeb25a9531ce3a651676e60cfce2 冻结生产代码。使用临时 FLYENV_POC_HOME，开发宿主和历史预检包分列。

## 适用性与历史证据

- HTP1 [8017d89f316e47205c2589a4809e951e8e290aa1 预检包](../release-preflight-8017d89.md) PID 88297 的空区和顶部 Add 各选一个目录、两次取消，62786/62792 均返回目录内容。新旧 choose_http_serve_directory、TSX choose、Index 与 AppKit 授权入口一致，新增逻辑位于监听产生链接及二维码导出之后。沿用选择与取消，未将旧助手的 QR 定位失败判为通过。
- HTP1/2 [8017d89f 实窗](README.md) 与 [原版](../original/http-serve/README.md) 的 800 折叠、960 展开、1200 展开空态，选中 Add、进入和返回、双语确认及停机文案。按 2× 全图量取英文浅色 1200 侧栏槽，原版 [54,0,76,90] 和历史实窗 [54,414,76,90] 墨迹均 15×15 点。公共居中使图心右移 5 点，标题仍在 x65。两侧使用同一 SVG。原版夹具只有本模块侧栏行，绝对行高位置不作排序依据。未改变公共侧栏。
- HTP2/4 [原后审](../../../reviews/http-serve-post.md) 保留切页时第三目录添加、重开顺序、移走后恢复、移除不删文件和真实持久连接检查。原版缺失根启动仍监听并回 404，新版按既有目录授权先拒绝，恢复后重试。保留写配置失败不启动、移除失败保留停止行。原版确认删除的 watch 重复 stop 合并成一次幂等关闭。重复添加无替换，正常按钮没有对正在运行行再 start 的入口。底层直接重复 start 保留已有先绑定再替换顺序。
- HTP3 [原版 HTTP](../original/http-serve/runtime.json) 及 [历史回归](../original/http-serve/history.log) 覆盖 0add4ad5、836be585。新增网卡反例先在起点分类器失败，Hyper-V 和 uTun1extra 混入且物理 IP 只余一条。首次命令误用了 MacPorts rustc 1.86，按 README 将 $HOME/.cargo/bin 放在 PATH 首位。修改仅向 Http Serve 注入附加虚拟接口判定。DNS、FTP、Pure-FTPd 保留默认 addresses 路径。
- HTP5 原版 Host/Qrcode 用 URL 拼出默认名，原生面板沿用合法 host-port.png。保存前后两次内部调用沿用 qr(export) 类型，第一次生成，第二次校验路径和 URL 后复用当前 Server 已生成的 PNG，停止即随监听释放。生成不写临时图片，取消不落盘。保留公共导出器的数据保护。未修改 Tomcat、公共 UrlQr 或其他二维码入口。旧桥先打开面板再生成，旧 fail 覆盖通知并保持 12 秒。复核 util/Element.ts 和 Element Plus 默认设置后，仅本入口导出错误改用独立可关闭的 3 秒消息。

## 增量验证

`cargo test --locked --offline -p flyenv-http-serve --all-targets` 退出 0，2 个单元和 4 个集成用例。真实本机 TCP 读写和临时路径，不是另一台设备。HTP3 新增分类反例由红转绿，默认 order 保留原来顺序。静态页面、中文和空格、Range 206/416、HEAD、CORS、301、HTML/JSON 索引、PHP 原文、定制错误页和符号链接 404 通过。HTP2/4 临时配置目标改为目录，删除写入失败保留已停行及邻根，恢复文件再删成功。重复别名保持全行相同，停止后 keep-alive 读回 EOF，二次 stop 幂等，恢复启动后 shutdown 拒绝再连。HTP5 原 URL 停机后拒绝再次导出，不代表不同监听复用同端口的情形。L2 仅验证共享分类器默认路径，未重跑其他服务。

`rustfmt --edition 2024 --check crates/modules/http-serve/{src/{lib,interfaces,runtime},tests/lifecycle}.rs crates/platform/src/interfaces.rs` 退出 0。

`cargo clippy --offline --locked -p flyenv-http-serve -p flyenv-platform --all-targets -- -D warnings`、`python3 scripts/check-architecture.py` 和 `nsh check` 均退出 0。ohmyrust doctor、audit、deps 使用仓库根与 JSON 输出，均退出 0。doctor 无阻断，19 个可选工具缺失。audit 全仓 0 错误、217 警告。Http Serve 中 6 项来自未改动的 index.rs 与 http.rs，文件准备已在 spawn_blocking 里。lib.rs 增加二维码缓存与返回值分开持有的字符串副本，触发 CLONE_DENSITY（10 次）。缓存上限为当前监听的链接数，停止释放，避免重复 PNG 编码。deps 报 32 组重复版本，两个锁文件无变化。未运行全仓 gate。

## 最终冻结实窗

`python3 -B tests/ui/verify-http-serve-desktop.py --screenshots-dir /tmp/htp-desktop-final` 通过全部阶段，开发宿主进程身份为 `nsh-app-flyenv-native-macos-host`，单独临时数据根，宿主日志无 App.tsx rebuild。最终冻结 SHA 为 `39c7e6fb225deeb25a9531ce3a651676e60cfce2`。

- Finder 选中唯一随机目录后前置 Finder，拖到实际宿主窗口，窗口观察到对应运行行。独立阶段再确认 PID 与 localhost HTTP 内容。第一次整轮因 Finder 后台导致 `AXPosition` 坐标被覆盖窗拦截，脚本修复前台等待后阶段单独通过，最终整轮亦通过。
- 路径按钮由 Finder 打开指定目录。链接由 Chrome 打开并确认匹配随机标题。
- 原生保存面板两次取消不写，另存后 Apple Vision 解码 300×300 PNG URL，Finder 选中准确输出。已有同名文件取消替换后字节保持不变，确认替换后重新解码。将图片保存进运行站点后通过 HTTP 逐字节读取，重开面板沿用最近站点目录。
- 受管数据根内保存明确失败，只有一个居中的本地化错误提示。手动关闭和自动三秒关闭均验证。再次失败后保持单提示，移到普通目录重试成功并解码，源 HTML 字节不变。
- `python3 -B tests/ui/verify-http-serve-delta.py --loopback-only` 单独冻结运行通过。六个普通文件夹路径、首屏外长列表停止和移除、Escape 取消删除、连续滚动、空态恢复及失效目录恢复重试均完成。真实 loopback 内容和各物理接口 URL 文本通过。用户授权后确认开发宿主已在系统防火墙允许列表中，六个监听从本机两条物理 IPv4 地址逐项 GET 均返回对应根内容和 CORS。未改变全局防火墙设置，未验另一台设备访问实际物理接口。

最终窗口全流程截图替换 `desktop-empty.png`。普通 PNG 与原版所用 SVG 颜色、透明留白相符。按 2× 窗口图取到 15×15 点有色墨迹。应用居中将实际图心较原版标题右移 5 点，此通用排版差异没有更改共享侧栏。

## 场景与方向

- HTP1.core.scope 固定 webServer 第 16 项，原版 0add4ad5 经 ref 转发 Add，836be585 延迟加载，Rust lazyModule 不创建版本实例。
- HTP1.ui.frame 800 折叠，960 和 1200 展开。复测 1200×800 英文浅色空态整窗，原版与 AppKit 侧栏图标实绘均 15×15 点。
- HTP1.ui.extras 常选工具栏仅有 Add，空区及非空列表均可添加，不附加版本、右键或服务底栏。
- HTP4.service.consumers HttpServe 的 service 对象属于目录列表，路由没有组控、托盘和 MCP 操作，MCPServer.ts 的同名 HTTP 监听另属 MCP。
- HTP1.wire.contract AppContext 实际序列化 list、rootPath、qr、stop、start、remove，旧 addDropped 和未授权 QR 均拒绝，删除后 index.html 仍存在。
- HTP4.tasks.partial 将 directories.json 换成目录使删除失败，已停行保留、邻根仍返回 preserved，恢复配置后重试只剩邻根。
PARITY module.httpserver HTP3 HTP3.core.failure 39c7e6fb225deeb25a9531ce3a651676e60cfce2 失效目录启动失败保持已停行，恢复原路径后重试成功，静态 HTTP 404 和目录边界可区分。

PARITY module.httpserver HTP4 HTP4.service.transition 39c7e6fb225deeb25a9531ce3a651676e60cfce2 受控 working 期间仅本行禁用启停和移除，Add 与邻行可用。重复 IP 各有链接，释放后复原。真实重复注册不更换端口。

PARITY module.httpserver HTP4 HTP4.tasks.owner 39c7e6fb225deeb25a9531ce3a651676e60cfce2 同根别名重复添加保持行与端口，停止后 keep-alive 读回 EOF 并拒绝原二维码，邻根仍可 GET，shutdown 后拒绝连接。

PARITY module.httpserver HTP2 HTP2.ui.controls 39c7e6fb225deeb25a9531ce3a651676e60cfce2 路径按钮打开对应私有目录，链接进入 Chrome，标题与随机站点相同。原实窗重开停机无 None，手动停机有 None，确认移除保留源。

PARITY module.httpserver HTP5 HTP5.files.write 39c7e6fb225deeb25a9531ce3a651676e60cfce2 二维码在独立导出目录与站点内各保存一份，Vision 读回 300 像素 PNG 的实际 URL，站点 HTTP 读取 PNG 与磁盘逐字节相等。

PARITY module.httpserver HTP5 HTP5.files.collision 39c7e6fb225deeb25a9531ce3a651676e60cfce2 连续取消两次不写文件，已有同名文件取消替换后仍为 unchanged，再选 Replace 后可解码，Finder 选中准确路径。

- HTP5.panels.native 真实保存面板确认后 Finder 选中文件，再开两次均停留在上次站点目录，取消后原 PNG 字节不变。
PARITY module.httpserver HTP1 HTP1.core.entry 39c7e6fb225deeb25a9531ce3a651676e60cfce2 正式进入 /httpserver 后首条业务断言来自生产 Index，空态只显示 Add 和目录选择入口。

- HTP2.interaction.nested 删除确认可用 Escape 取消，确认后只移除配置行并保留源文件，重开读回保存数组。
- HTP5.messages.error 受管根保存失败只显示一个本地化错误提示，位置居中，关闭后不重复。
- HTP4.messages.lifetime 同一失败手动关闭和三秒自动关闭均只清理当前提示，重试产生一条新提示。
PARITY module.httpserver HTP3 HTP3.service.direct 39c7e6fb225deeb25a9531ce3a651676e60cfce2 六个目录各自监听随机端口，从本机两条物理 IPv4 地址逐项 GET 均返回对应根内容和三项通配 CORS，URL 顺序与文本一致。

PARITY module.httpserver HTP2 HTP2.dynamic.reflow 39c7e6fb225deeb25a9531ce3a651676e60cfce2 六行列表溢出后滚动到末行继续停止和移除，空态清除旧占位并恢复稳定空间。

PARITY module.httpserver HTP1 HTP1.batch.mixed 39c7e6fb225deeb25a9531ce3a651676e60cfce2 五个有效目录和一个普通文件混合拖入时只新增有效目录，源普通文件保持 unchanged。
