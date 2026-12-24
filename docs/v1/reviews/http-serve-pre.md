# Http Serve macOS 独立前置审查

macOS arm64。源是只读的相邻 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，确认工作区干净。新版调查起点 564dce458c1c4ac39bbc7024c90cc77f24b89cc0，已有工作区改动。reviewer 为 `http_serve_pre`，先从原版独立提取并核实，再与主清单交换核对。

## 正常用户入口与行为

| ID | 原版固定证据 | 前置验收 |
| --- | --- | --- |
| HTTP-NAV | `render/core/AppModules.ts:5–22` glob 和排序，`router/index.ts:21–25` 按 typeFlag 构造；`HttpServe/Module.ts:4–11` webServer，label Http Serve，asideIndex 16；`HttpServe/aside.vue:1–24` http.svg，28×28、4.5 内边距，选中/显隐；`core/ASide.ts` 通用 showItem 和导航。 | 正常 Web Server 组路由，设置显隐生效；页可直接用，无安装/版本、组启停或托盘专属动作。aside 的 `serviceRunning` 读取通用已安装版本，并不从 `httpServeService` 聚合。 |
| HTTP-ADD | `HttpServe/Index.vue:2–28` 单项选中 Add radio 点击实际调用 list.choosePath；`List.vue:3–8,109–121,177–203` 空区整体点击亦发同一选择器，只传 `openDirectory`、取第一路径；取消/空选择无操作，不存在静默，非目录本地化报错，精确路径去重。成功将路径 unshift、调用 saveConfig、下一 Vue tick 自动启动，已存路径遇启动失败仍作为停止配置。 | 顶部和空区都打开单目录选择；取消、重复、缺失、普通文件不新增/不启动；同目录一次成功即保存选择并自动启动。选择带空格、Unicode 的私人目录。 |
| HTTP-DROP | `List.vue:123–176` 监听整个 ul，非空也可 drop；目录识别通过 webkitGetAsEntry，仅传目录，索引取 DataTransfer.files；Electron `static/preload/preload.js:6–8` 使用 webUtils.getPathForFile。dragenter 记录目标并改空态虚线，dragleave 同目标还原，drop 还原，多目录独立异步 add。 | 空态高亮/复位、普通文件忽略、混合目录去重、多目录后列表仍允许添加；至少两个独立目录同时运行。真实 Finder 拖入与探针模拟分别登记。 |
| HTTP-PERSIST | `render/store/app.ts:139–146,191–193,248–250,270–312`：持久化是 `httpServe: string[]`，默认空，运行状态在独立内存记录；原版数据读取 `app.getConfig`，保存由 `application:save-preference`→`main/core/IPCHandler.ts:1030`→`Application.ts:917–927`→`ConfigManager.setConfig`。 `List.vue:69–101` immediate/deep watcher 初始化新条目为 run=false, port=0, host=[]；移除精确路径时 stop 和删除。 | 切走返页同进程仍运行；重启重建停止条目，保留配置路径，禁止隐式自动启动。初始停止 host=[] 是 truthy，Links 右边不渲染 None；手工 stop 后 host='' 才渲染字典 None。这是可确认的原版分支差异。 |
| HTTP-ROW | `List.vue:13–46,204–248` 依路径稳定身份，左 Path/link to Finder、Links 下每个 URL，右 play/stop 与 × 删除。URL 点击走 shell.openExternal，路径点击走 shell.openPath。只有路径匹配的 run/stop 回包能更新当前对象。 | 路径、URL 打开走合适的本机外部目标。原版内存列表是遍历 service 对象的插入顺序，后添加附到末尾；持久化数组以 unshift 放最新，因此重启按新到旧重建。切页不重新排序内存表。 |
| HTTP-QR | 每条 URL 独立用 `Host/Qrcode/Index.vue:1–17,30–73`，hover 1000ms 后开 264 宽 popover，240×240 real QR canvas；右上 15px 下载按钮，生成 300px PNG、margin 1，系统 Save Dialog 支持建目录/覆盖确认，默认名是完整 URL+.png，写成功 Finder reveal，取消不写，错误消息。 | 验证任一 URL 的可扫描二维码映射及保存 PNG/取消/失败，普通 URL 点击仍外开。同态复拍 popover。 |
| HTTP-REMOVE | `List.vue:225–241` 调用 `$baseConfirm` 警告，通用 `render/core/Base.ts:94–115` title=base.delAlertTitle，文案 base.areYouSure，Confirm/Cancel，本地化、无背景点击关闭。取消无副作用，确认先发 stop、splice 并 save，watcher 还会发第二次幂等 stop。只移除配置，目录属于用户。 | 取消运行保持且无写；确认使真实 listener 退出，卡消失并持久化，目录与内容保留，删除最后一项回空态。单次可靠 stop 足以替代双 IPC 副作用。 |
| HTTP-RUNTIME | `main/core/IPCHandler.ts:648–653,1068–1086` 两命令 `app-http-serve-run` / `app-http-serve-stop`。run lazy-load 并回 {path,port,host}；stop 在未加载时以 {path} 完成且保持冷；`main/core/HttpServer.ts:8–71` 主进程服务以路径键，start 同路径先关闭旧监听，HTTP 监听 port 0 绑定系统默认未指定地址，3 个 Access-Control-Allow-* 均为 *，`serve-handler@6.1.7` 默认选项仅 public 为目录。 | 两目录内容隔离、并发不同路径、真实动态端口、保留 localhost 和局域网 URL 能力。默认库行为覆盖目录索引、静态 MIME/路径编码、静态 HTML 页面去扩展名、HTTP Range、缺失；PHP 等属于静态文件。路径权限与符号链接只按选中的服务根验证。 |
| HTTP-NET | `shared/network.ts:10–137` 排除内部地址和非 IPv4，按网卡名字识别虚拟设备，先所有物理网卡按 IP 优先级，若无只显示一个最高优先级的虚拟候选；`HttpServer.ts:27–41` localhost 在首位，结尾保留 /。 | 用确定性网卡样本验证多物理、仅虚拟、无候选，按原优先级排序。系统测试只发私有 loopback。 |
| HTTP-CLEANUP | `Application.ts:1280–1296` 退出 drain 后加载过才 stopAll，独立于 MCP/其他服务清理；`HttpServer.ts:56–71` idle stop 即成功，按已登记路径逐个停止。 | 不用时不初始化 socket/加载工作者；停止、移除、宿主退出后端口释放。适配应防止同路径并发启动留下 orphan、退出或移除后迟到启动发布端口；停止结果明确对应监听代次。 |

## 样式与历史

- `Main.vue:1–19` 下 ElConfigProvider、#container 与 aside 直接兄弟；`style/index.scss:126–238,244–293` 侧边 280/45，主区 padding 8/14/0，Add 一个分段，outer 4 px 内边距 1 px 描边，按钮内高 28。HttpServe 的 .mt-3 与通用 panel 上下文必须保留。
- `style/index.scss:1539–1672` 主列表 flex 填剩余，padding 20/18；空态居中 70%×70% 内框、2px 虚线、圆角 10、100px upload 图、图文相距 20，drag 边框 #fdab1f；卡高 120，间距 30，左右 padding 40，圆角 8，左 Path/Links 两行中间 10，label 与每 URL 的间隔 20，原版单行溢出省略。动作图标 21×21，删和播放相距 30，stop 绿 #01cc74，hover 黄 #fdab1f；运行/停止可见图标互斥。列表溢出使用 ElScrollbar。
- `style/{light.scss:274–310,dark.scss:468–502}` 卡片 theme background + blur 5，浅色 URL primary、深色 #409eff、停止 None 对应前景，Path hover 浅 primary/深黄。二维码样式 `index.scss:2456–2474`。原版英文空态确实写 upload，而行为是选择要 serve 的目录。
- `0add4ad5601854d96dff3ad2c74a21d2ec26acc9` 恢复 Add，新增 `scripts/http-serve-add-button-test.ts` 三个源码断言（绑定 click、列表 typed ref、choosePath），`885e2c2b` 删除脚本，最后含用例的提交 `043533fa41973ca81e9bb3863a99314fb637bbe3`。该历史用例和同样由 885e2c2b 删除的 LazyRuntime 契约测试均以 043533fa 的脚本对固定 c39c72d 的生产文件实跑，退出 0。LazyRuntime 契约覆盖任务共享首次 Promise、peek 不触发加载且只暴露已完成实例、失败后重试成功。
- `252c05bdc62c910d6779f5f59c8a93a3adc009f9` 从 neoip 单地址改为多物理网卡显示和虚拟 fallback。 `836be585` 归入 LazyRuntime，IPC start 错误回传、冷 stop 和冷退出不触发加载。 `f84aed13` 当前并行关闭独立动作。MCP 用 `shared/httpServerStop.ts` 的测试与本功能为不同 server。 `15da3b12` 引入 Electron webUtils 路径获取取代直接 File.path。原始 2022 特性提交声明不需要安装软件、静态预览且不解析 PHP。

## 双方清单交叉核实

盲审完成并保留后，与 [主清单](../modules/http-serve.md) 比对。HTP1 和 HTP2 对应页面、添加和条目。HTP3 对应真实 HTTP 与网卡分组。HTP4 对应懒加载和退出。HTP5 对应二维码预览和保存。以下差异形成处置，可逐项复核。

| 项目 | 主清单与独立处置 |
| --- | --- |
| 顺序与停止链接 | HTP1 的“置顶”适用持久化数组，内存 service 对象新增项继续附加末尾，重启按数组顺序重建。HTP2 的 None 限定为手动停止后的空字符串分支，持久化重开初次停机的空数组分支保持 Links 后空白。 |
| 路径授权与已失效路径 | 原版由 Vue 检查选择路径和 exact 字符串去重，启动命令接受路径，缺失根仍分配端口并返回 404。采用可信选择/拖放、后端 canonical 目录身份与权限检查作为安全边界。已经保存但移动/消失的行仍加载；用户点启动显示真实错误并保持该停机行；再次可用时用户可重试。已有上层路径/层级能力优先复用，兼容有合法授权的静态根。 |
| 停止与移除 | 删除原版双发幂等 stop，确认时真正关闭相同身份的监听并持久移除；并发/迟到按代次协调，已完成的独立目录保留运行。不要让路由卸载、配置页切换或取消确认终止应用级服务。 |
| 目录 HTTP | 独立实测加入 PHP 原文、不执行、direct symlink 禁用 404、Range 416、Unicode 文件及响应类型、缺根启动现象。主清单的权限隔离仍必须维持；原版默认目录 HTML/JSON 索引、HEAD、Range、CORS、干净 URL 及 localhost/LAN 保持在原任务范围。这里只对独立真实服务探针生效的 loopback 保证临时数据隔离，应用自身必须保留局域网监听和链接顺序。 |
| 导航和 QR 复用 | 真正最小主窗可 800，但 `Aside/Index.vue:893–898` 小于 960 强制折叠。800 折叠仍保留 45 点侧栏。原版 Site 通用 `Host/ListTable.vue:38–50,219` 和 Tomcat `Host/Tomcat/ListTable.vue:38–50,139` 两种列表都在非 quick edit 单元包裹 `siteName(scope.row)`，点击仍调用各自 openSite，功能引入见 `db638132`；Http Serve 用已有共用封装，按 URL 共享生成/导出能力。 |
| 网卡、冷加载及清理 | 同意保留所有非虚拟候选，失败时单虚拟候选；补上无候选 localhost-only、冷 stop/退出不触发加载或监听、同进程页面卸载/重开保持运行。所有新状态按 module ownership 生命周期维护。 |

## 真实静态服务证据

`http-serve-probe.py --runtime` 从 Git archive 提取固定 HttpServer.ts 与 network.ts，esbuild 搭配原版已锁 `serve-handler@6.1.7`，实际请求走真实 TCP Node HTTP。只将原版监听调用 `listen(0,callback)` 拦截为 loopback 临时监听，避免任何外网或局域网发布；网卡输入注入确定性记录。退出 0。 [HTTP 实测结果](../evidence/macos/original/http-serve/runtime.json)

- 同时运行两个独立根且动态端口不同，分别响应自有目录文件，另一个根的文件 404。根选 index，HTML 内容给 `text/html`，`.html` 为 301 且扩展名省略路径正常 200，CSS MIME，Unicode/空格文件，PHP 静态内容，不处理脚本。
- HEAD 200、零响应体并保留长度，bytes 1–3/11 为 206、给出 `ell` 和正确 `Content-Range`，超界 416。子目录提供 HTML 索引，`Accept: application/json` 返回 JSON 索引且隐藏 `.DS_Store`。三个 CORS 都为通配符。普通直接符号链接返回 404。
- 只 stop 一个端口立即拒绝连接，另一个继续服务；顺序重启换真实端口；stopAll 关闭余下三个。对缺目录直接 start 的 404 复现见上表适配。跨进程关闭、真实网卡流量和正常原版 Electron IPC 未在此探针联跑，源码调用链有记录。[历史断言结果](../evidence/macos/original/http-serve/history.log)

## Electron 证据

从仓库根使用 `tests/parity/original-renderer/http-serve-probe.py` 复现。 [命令和截图索引](../evidence/macos/original/http-serve/README.md)复用 `tests/parity/original-renderer/composer-probe.py` 的存档、Vite build、私有 HOME、后台 Electron window、网络约束与本地截帧；重新挂载固定 Http Serve Index/List/QR/aside、原版 SVG 组件、原版 SCSS/Tailwind、Base._Confirm、真实 Element Plus locale。侧栏上部控件与其他模块留空，右面板祖先、侧栏 280/45 与主题按原版。对话框选目录、授权路径探针、Finder/浏览器及持久化用隔离边界，系统服务用前述独立真实 TCP；只运行原版视觉和后台验证，新版 AppKit 未触碰。

macOS 15.0.1 arm64，DPR 2，34 张场景截图与 `layout.jsonl`。坐标为 `x,y,w,h`，单位是逻辑点。

| 可达窗口 | Add 外框 | 空态虚线框 | 首张运行卡 | 删除确认 |
| --- | --- | --- | --- | --- |
| 1200×800，英文浅色展开 | 294,20,56.5,38 | 440.4,183.3,599.2,491.4 | 312,78,856,120 | 390,336,420,128 |
| 960×600，中文深色展开 | 314,20,58.5,38 | 404.4,153.3,431.2,351.4 | 312,78,616,120 | 270,235,420,130 |
| 800×600，英文浅色折叠 | 79,20,56.5,38 | 180.6,153.3,483.7,351.4 | 77,78,691,120 | 190,236,420,128 |
| 1519×934，英文深色展开 | 294,20,56.5,38 | 488.2,203.4,822.5,585.2 | 312,78,1175,120 | 549.5,402,420,130 |

- 每组实拍空态、拖入样式、运行、QR、手动停止、恢复停止、删除确认和最终回空。1200 另拍同进程离开/返回仍运行与两卡并列纵排，第二卡 y=228。同一窗口样本链接显示宽度保持 154/187/165，960 展开压为 98/119/105，800 折叠为 118/143/127。窄窗 Path、Links 标签和整条 URL 仍单行省略，右侧动作完整。原版 stop2.svg 是绿色暂停双线，delete.svg 是 ×，play.svg 是三角。960 中文 Add 比 x294 多 20 来自共享 SCSS 的 `@media (max-width: 960px)`（`style/index.scss:3043–3104`）为主区直下 ElRadioGroup 加 20 左外边距，800 折叠也适用。这与 Aside JS 的严格小于 960 折叠判断各自独立。
- 实拍警告框英文 `Warning / Are you sure? / Cancel / OK`，中文 `温馨提示 / 确定执行此操作? / 取消 / 确定`。取消不发 stop；确认发两次该路径并保存空数组。
- 真 Vue 交互脚本验证空区与 Add 的原版选择器参数、取消、一处普通文件报错与缺路径静默、重复、自动启停、URL / Path 协议映射、QR hover → 240×240 canvas、调用保存面板参数及 PNG 内容回调 → Finder reveal。混合 drop 数据使普通文件忽略、重复目录合并，非空列表可继续加第二个目录，验证运行列表插入与持久化顺序的差别。停后 EN None / ZH 无，恢复停止没有该节点，卸载/重挂真实 Vue 组件复用运行对象并不新发 start。
- QR 实测 264×298，canvas 240×240，默认窗口位置 x357 y181.5（以 localhost 标签定位）。已核实 Site 通用及 Tomcat 的第二/第三处相同 QR 消费，二者仅各自计算 URL 和打开浏览器，不拥有二维码编码、保存实现。
- 探针通过直接事件操作 Vue 的文件拖入、确认与图标，实际 macOS Finder 拖放、系统目录面板和系统另存面板需在实现后从正常入口核验。后台探针中聚焦 Add radio 后模拟 Enter／空格均未观察到打开 chooser，不能作为生产键盘可用性的验收。原版窗口下键盘焦点、系统缩小工作区宽度 700、真实局域网流量及完整退出 IPC 未实测。应用范围与安全边界按主清单决策。

## 本轮双向前审

独立 reviewer `pre` 在交换主清单前从固定原版 c39c72df 的 Module、aside、Index、List、AppStore、IPCHandler、HttpServer、network、Application 与 Host/Qrcode 重建上述动作，复查 0add4ad5、252c05bd 和 836be585。原版工作区干净。Rust 起点 ff5dfd4f65c6987e06d2db27dbfb29f7fa0cbfef，已有 AGENTS.md、迁移技能、单模块及复盘任务书修改，另有未跟踪的 FlyEnv-Rust-Bidirectional-Parity-Goal.md。目标文件均干净。上文的旧起点和实测只用于历史对照。

与主清单 HTP1–5 交换后核对正式入口 Composition → HttpServe/Module、List → 原生桥和模块。前审认可以下范围，实测与后审另记。

- HTP1、HTP2、HTP4 沿用受信选择、规范路径去重、失效根拒绝和同根互斥。原版按字符串去重，保存发出即继续，移除会重复发停止。Rust 起点先检查配置写入结果，写失败时添加不启动，移除已经停止但保留行。重复启动时 Rust 先绑定新监听再关闭旧监听，原版先关旧监听。记录这些存量差异，保持已有数据和授权保护，验证正常重复添加不触发替换、移走根不能误启动、独立目录不受影响。
- HTP3 原版 shared/network.ts 将 Hyper-V 前缀及 tun、bridge 等后紧接数字的名称归为虚拟，eth 要求后缀全为数字。起点公共分类遗漏 Hyper-V 且全部数字规则过严，模块还按 URL 去重。本轮只修正此消费者，保留同 IP 的每条物理记录，用 URL 与序号区分控件，断言不能只看首项。
- HTP5 原版先编码再选路径。起点原生桥先弹面板，拟恢复先校验并生成，失败不弹面板，保存前保留活跃链接校验，取消不写。沿用已有合法文件名和受信写入限制，核对生成、写入、Finder 顺序，不改变 Site 或 Tomcat。

PARITY {"target":"module.httpserver","behavior":"HTP1","platform":"macos","reviewer":"pre","categories":["UI","WORKFLOW","FAILURE","PLATFORM"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/HttpServe/List.vue","expected":"顶部 Add 和空区共用单目录选择，取消无动作，整表混拖只加新目录，保存路径并自动启动。","scope":"Http Serve 正式侧栏、空态、非空列表和受信选择器，核实重复输入不再启动。","forward":"HTP1.core.entry","reverse":"HTP1.batch.mixed","start":"ff5dfd4f65c6987e06d2db27dbfb29f7fa0cbfef","dirty":{}}
PARITY {"target":"module.httpserver","behavior":"HTP2","platform":"macos","reviewer":"pre","categories":["UI","WORKFLOW","DATA","FILESYSTEM"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/HttpServe/List.vue","expected":"路径和链接各自外开，新增行本次追加、重启最新在前且不自启，初始空链接与手动停止有别，取消删除保留运行，确认删除保留源文件。","scope":"卡片滚动重排、删除确认、配置恢复和系统打开动作，检查端口状态不落盘。","forward":"HTP2.ui.controls","reverse":"HTP2.dynamic.reflow","start":"ff5dfd4f65c6987e06d2db27dbfb29f7fa0cbfef","dirty":{}}
PARITY {"target":"module.httpserver","behavior":"HTP3","platform":"macos","reviewer":"pre","categories":["NETWORK","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/main/core/HttpServer.ts","expected":"每根独立随机端口提供静态响应和三项通配 CORS，localhost 后逐项列物理 IPv4，保留重复地址，无物理时仅取首个虚拟候选。","scope":"HttpServer 和 shared/network 到每条 URL，核实虚拟名称、排序、范围请求与目录边界。","forward":"HTP3.service.direct","reverse":"HTP3.core.failure","start":"ff5dfd4f65c6987e06d2db27dbfb29f7fa0cbfef","dirty":{}}
PARITY {"target":"module.httpserver","behavior":"HTP4","platform":"macos","reviewer":"pre","categories":["PROCESS","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/main/core/HttpServer.ts","expected":"冷停止不加载，启动才监听，切页保留服务，单根停止不影响其他根，退出并行清理已加载实例。","scope":"应用持有的监听与异步回包，核实失败、重复操作及退出无遗留，无外部守护进程。","forward":"HTP4.tasks.owner","reverse":"HTP4.service.transition","start":"ff5dfd4f65c6987e06d2db27dbfb29f7fa0cbfef","dirty":{}}
PARITY {"target":"module.httpserver","behavior":"HTP5","platform":"macos","reviewer":"pre","categories":["UI","FILESYSTEM","DATA","FAILURE","PLATFORM"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Host/Qrcode/Index.vue","expected":"悬停一秒显示当前链接的 240 点二维码，下载先生成 300 像素 PNG 再选路径，取消无写入，写入成功后 Finder 选中，失败提示。","scope":"Http Serve 的共享 URL 弹层和原生保存桥，核实同名覆盖、取消、失败及链接失效时的授权边界。","forward":"HTP5.files.write","reverse":"HTP5.files.collision","start":"ff5dfd4f65c6987e06d2db27dbfb29f7fa0cbfef","dirty":{}}
