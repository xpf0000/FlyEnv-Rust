# Http Serve 独立后置审查

http_post 核对 HTP1–HTP5 的 Rust diff、桥、回执和真实 HTTP，http_visual 核对固定原版 Vue 与最后三轮 AppKit。macOS 15.0.1 arm64，原版固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。原版 Index.vue、List.vue 和 Host/Qrcode/Index.vue 分别对应普通页面、目录列表和通用 UrlQr。

| 项目 | 独立发现、处置及核验 |
| --- | --- |
| HTP1 授权与空态 | 初版通过通用桥接收任意 URI。已从桥移除注册，AppKit FileDropAt 由只接收子树的 Rust native component 获得，系统选择也直接进入同一个 AppAdmission 受信接口。桥回归验证无法调用旧 route。AppKit 测试代理沿 macOS FileDropAt 分发，双目录、重复和普通文件实证。原版拖入虚线与宽形上传图同为 #fdab1f，静态 #ccc。修正 NSH 图片 contain，静态同形、纵向仅差约 0.5 点。最终冻结实窗已由 Finder 前台拖入真实随机目录，随后由同一宿主行和 HTTP 内容确认。 |
| HTP2 行、重开、确认 | 原版的 Path 和 Links 固定，路径值单行省略。二轮已恢复长路径时标签完整。最终回环两目录和一个切页前新增目录、当前进程与重开顺序、手动停止的 None、失效根恢复、取消与文件保留均实测。英文遮罩原版 RGB 122/124/126，最终 121/123/126，蓝钮可见宽度实照一致。中文蓝钮宽约 60 点，上缘差约 2 点，背景实照仍略暗。新 profile 重开与 W9 读旧 ConfigManager 的 httpServe 数组分开。 |
| HTP3 HTTP 静态阅读 | 两根真实动态监听，HEAD、Range 206/416、CORS、干净路径、索引、读取 CJK 文件和目录权限边界通过。Rust 以打开的根目录 fd 逐段 NOFOLLOW，逐个只读普通文件或目录。复验普通文件尾斜线 404、干净 HTML 尾斜线可读。Mac 常见有线、无线、隧道和网桥分类经过确定性样本。本轮六个监听从本机两条物理 IPv4 地址逐项 GET 返回对应内容和 CORS。未验证另一台客户端。 |
| HTP4 后台所有权 | 独立真实 TCP 重现已经完成 GET 的持久连接在 Stop 后回收，另一目录继续服务。并发 start/remove 后不留监听，偏好写失败保留停止行和数据，恢复后可重试。后台注册开始后可独立完成，页面重挂的列表观察通过同一 read generation 读新快照。正式窗口切页、重开和退出复跑通过。 |
| HTP5 二维码 | 原版 1000 ms、264 点浮层、240 点码、15 点下载图标、定位尖角，最终实拍已观察。直接把 AppKit 截图交给 Apple Vision 读到实际 URL。后端核验调用只属于当前活跃 URL，并分别确认 240/300 PNG。默认名采用合法的 host-port.png。系统另存覆盖、取消、成功 Finder 选中及浏览器打开分开复验。 |

第一轮 AppKit 在读取 Dialog 整窗宽度的断言处结束，之后两轮均在内容视图复测，最终 20 个脚本阶段通过。中英文真实截图仅保留安全局部与停机状态。 [运行与图片](../evidence/macos/http-serve/README.md) · [原版证据](../evidence/macos/original/http-serve/README.md)

## 目标门禁断言

core.entry HTP1.core.entry 正式进入 /httpserver 后首条业务断言来自生产 Index，空态只显示 Add 和目录选择入口。
core.failure HTP3.core.failure 失效目录启动失败保持已停行，恢复原路径后重试成功，静态 HTTP 404 和目录边界可区分。
core.scope HTP1.core.scope 固定 webServer 第 16 项，原版 0add4ad5 经 ref 转发 Add，836be585 延迟加载，Rust lazyModule 不创建版本实例。
ui.frame HTP1.ui.frame 800 折叠，960 和 1200 展开。复测 1200×800 英文浅色空态整窗，原版与 AppKit 侧栏图标实绘均 15×15 点。
ui.controls HTP2.ui.controls 路径按钮打开对应私有目录，链接进入 Chrome，标题与随机站点相同。原实窗重开停机无 None，手动停机有 None，确认移除保留源。
ui.extras HTP1.ui.extras 常选工具栏仅有 Add，空区及非空列表均可添加，不附加版本、右键或服务底栏。 Index.vue 与 Index.tsx 的工具栏及菜单分支未改。
interaction.nested HTP2.interaction.nested 删除确认可用 Escape 取消，确认后只移除配置行并保留源文件，重开读回保存数组。
dynamic.reflow HTP2.dynamic.reflow 六行列表溢出后滚动到末行继续停止和移除，空态清除旧占位并恢复稳定空间。
files.write HTP5.files.write 二维码在独立导出目录与站点内各保存一份，Vision 读回 300 像素 PNG 的实际 URL，站点 HTTP 读取 PNG 与磁盘逐字节相等。
files.collision HTP5.files.collision 连续取消两次不写文件，已有同名文件取消替换后仍为 unchanged，再选 Replace 后可解码，Finder 选中准确路径。
batch.mixed HTP1.batch.mixed 五个有效目录和一个普通文件混合拖入时只新增有效目录，源普通文件保持 unchanged。
panels.native HTP5.panels.native 真实保存面板确认后 Finder 选中文件，再开两次均停留在上次站点目录，取消后原 PNG 字节不变。
service.direct HTP3.service.direct 六个目录各自监听随机端口，从本机两条物理 IPv4 地址逐项 GET 均返回对应根内容和三项通配 CORS，URL 顺序与文本一致。
service.transition HTP4.service.transition 受控 working 期间仅本行禁用启停和移除，Add 与邻行可用。重复 IP 各有链接，释放后复原。真实重复注册不更换端口。
service.consumers HTP4.service.consumers HttpServe 的 service 对象属于目录列表，路由没有组控、托盘和 MCP 操作，MCPServer.ts 的同名 HTTP 监听另属 MCP。
messages.error HTP5.messages.error 受管根保存失败只显示一个本地化错误提示，位置居中，关闭后不重复。
messages.lifetime HTP4.messages.lifetime 同一失败手动关闭和三秒自动关闭均只清理当前提示，重试产生一条新提示。
tasks.owner HTP4.tasks.owner 同根别名重复添加保持行与端口，停止后 keep-alive 读回 EOF 并拒绝原二维码，邻根仍可 GET，shutdown 后拒绝连接。
tasks.partial HTP4.tasks.partial 将 directories.json 换成目录使删除失败，已停行保留、邻根仍返回 preserved，恢复配置后重试只剩邻根。
wire.contract HTP1.wire.contract AppContext 实际序列化 list、rootPath、qr、stop、start、remove，旧 addDropped 和未授权 QR 均拒绝，删除后 index.html 仍存在。
EFFECT icon HTP1.ui.frame 实际冻结 PNG 与原版空态图均量得 15×15 点有色墨迹，保存于 delta 证据。

tool N/A HttpServe/Module.ts 注册在 webServer，未挂工具箱。
database N/A HttpServer.ts 只读静态目录，无数据库初始化或接管。
installations N/A 模块随应用提供，无安装行或版本选择。
versions N/A Index.vue 仅有添加与列表，无版本来源。
static N/A serve-handler 分发目录文件，不下载软件包。
packages N/A 启动使用内置运行时，不经包管理器。
upgrade N/A 无软件升级或配方查询。
sql N/A 没有 SQL 客户端或备份恢复入口。
project N/A 目录以静态文件响应，不绑定语言运行时。
dependency N/A 懒加载内置 HTTP 实现，无外部服务选择。
drawer N/A 删除用确认框，二维码用悬浮层，没有抽屉。
config N/A 仅持久化目录数组，没有配置编辑页。
logs N/A 页面无日志阅读或轮转操作。
terminal N/A 运行时没有 PTY 会话。
cache N/A 没有版本查询缓存。导出图仅随当前监听存活。

PARITY module.httpserver HTP1 post APPROVED 048ceb1ef52f8fc88f0bf74e17671ec4b8339ea672c63563effb41f4e53d7d7e
PARITY module.httpserver HTP2 post APPROVED d5e5b1c4030e0a0d220268704ccdf959546b8154ceb1d19d954fed44d1c4da67
PARITY module.httpserver HTP3 post APPROVED 84d3f102a894f1643bd36d7881b5e71fc5fa5b58f5122ccdc71ee4c660d36cdd
PARITY module.httpserver HTP4 post APPROVED ed1c95b75bf78179c7ac611d938ae886e3078dddd23f2dfcd8f14d398ff1a4cb
PARITY module.httpserver HTP5 post APPROVED 375eb6bff9f3cfcfc284c09405ed30261077e262a553b00c259995bde6234903
