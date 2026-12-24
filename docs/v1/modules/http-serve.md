# Http Serve

**module.httpserver · VERIFIED**　macOS arm64。起点 `ff5dfd4f65c6987e06d2db27dbfb29f7fa0cbfef`，生产冻结 `39c7e6fb225deeb25a9531ce3a651676e60cfce2`。HTP1–5 已完成双向补验，真实 Finder 拖放、保存面板、二维码、HTTP 监听、失败恢复和退出回收均有冻结证据。前审与后审已关联，局限是未验证另一台设备访问本机物理接口。

原版固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。入口与顺序依据 HttpServe/Module.ts、aside.vue、Index.vue 与 List.vue，连接 render/store/app.ts、main/core/ConfigManager.ts、IPCHandler.ts、HttpServer.ts、shared/network.ts 与可选 Runtime。

| 行为 | 源码事实、验收与迁移边界 |
| --- | --- |
| HTP1 页面和添加 | webServer，排序 16，原版 http.svg 28 点、内 4.5，标题固定 Http Serve，无服务开关和托盘。Index.vue 的 soft-index-panel/main-right-panel 内先有 mt-3 已选 Add，接 List，不进入 VersionManager。空态点击和顶部 Add 都打开同一单目录选择器，取消无变化；仅在目录有效且此前未加时保存并启动；本次运行追加，重开按保存数组最新优先，重复静默。拖放绑定整个列表而非仅空态，接受多个目录，普通文件忽略并恢复拖入样式。原版内层 20×18、居中 70%×70% 虚线 2 点、圆角 10、100 点上传图标和 20 点间距。NSH Rust 原生 View 直接接收 macOS AppKit FileDropAt，通用桥只提供已注册目录的动作。测试代理覆盖正常 drop 分发，系统选择和真实 Finder 拖放各自实点。 |
| HTP2 条目与重开 | 120 点高、30 点下间距、8 点角、左右 40 的卡片，左 Path 和 Links 两行 15 点，第一行间隔 10，右 21 点开停和移除，动作间距 30。Folder 路径打开 Finder，链接进系统浏览器，手动停机显示 None，重新打开应用时的停止条目保持原版空 Links，运行绿色 #01cc74。删除经原版确认和 stop，撤销不影响运行，删条目保留硬盘数据。AppStore 持久化 httpServe 的有序路径，进程、端口不持久化，应用重开持久条目默认停。私有数据根路径身份、按 canonical 精确去重和失败信息纳入共有普通模块契约。悬停 del/play、双语浅深与合法内容宽度以原版实拍确认。 |
| HTP3 实际服务器 | lazy load 进入后端，显式添加/启动才分配随机可用端口。每个真实目录独立监听，多个并发互不影响。原版 listen(0) 允许局域网分享，localhost 第一，非回环 IPv4 中物理网卡优先；没有物理时按网络优先级挑一个可用接口。保留该授权由用户显式选择/拖入的目录所限定，监听只提供当前目录内容。从实际原版 HttpServer + Node serve-handler 6.1.7 已验证 / 优先 index、.html 301 到干净路径、子目录 HTML/JSON 索引、GET 206 和 Content-Range、HEAD、JSON 404 和三项通配 CORS header。交付支持流读、规范请求响应和作用域/路径安全；使用 capability 文件目录和明确符号链接处理，不暴露目录外数据。认证、任意代理、外网发布、第三方软件或额外语言配置不属于原版。 |
| HTP4 生命周期 | 原版 836be585 将实例懒加载并纳入应用退出并行清理。明确状态 owner 为 module，trusted 文件授权与持久条目采用同一 canonical identity，启动/删除/停止有 generation 或互斥保证。正常停止仅移除对应服务并真的关闭 socket，确认删除保留现有文件；失败、旧响应、目录已移走和退出均保留真实终态。无守护进程、全局服务/版本托管和托盘登记，复用 AppAdmission、模块 shutdown，孤立后台任务不依赖当前页面。用两个私有临时站点、独立前后端、退出时两连接关闭验证。 |
| HTP5 QR | 原版 Links 每一项用 Host/Qrcode/Index.vue 包裹。1000 ms hover、264 宽悬浮，240 点码和 15 点下载图标。浏览器链接点击与 QR 文件动作独立。导出同 URL PNG 300 像素、1 模块 margin，覆盖确认、取消、成功 Finder 选中。迁移 QR 码共享控件时先核对 Site 的第二消费入口。macOS 可利用 Rust QR encoder 或本机图像桥接，继续通过 NSH Image/Popover 和受信系统 SavePanel，不在 UI 建任意读写。独立数据与持久性按实际快照。 |


固定原版的顶部 Add 与懒加载历史回归已实际复跑。原版两个临时目录通过 HTTP、头、范围、目录索引和独立关闭。失效目录保留已保存行，启动时反馈错误。同进程切页保留运行，新进程按原版恢复停止行。

[独立前审](../reviews/http-serve-pre.md) · [原版实测](../evidence/macos/original/http-serve/README.md) · [新版 AppKit](../evidence/macos/http-serve/README.md) · [独立后审](../reviews/http-serve-post.md)
