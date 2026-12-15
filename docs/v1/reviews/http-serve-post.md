# Http Serve 独立后置审查

http_post 核对 HTP1–HTP5 的 Rust diff、桥、回执和真实 HTTP，http_visual 核对固定原版 Vue 与最后三轮 AppKit。macOS 15.0.1 arm64，原版固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。原版 Index.vue、List.vue 和 Host/Qrcode/Index.vue 分别对应普通页面、目录列表和通用 UrlQr。

| 项目 | 独立发现、处置及核验 |
| --- | --- |
| HTP1 授权与空态 | 初版通过通用桥接收任意 URI。已从桥移除注册，AppKit FileDropAt 由只接收子树的 Rust native component 获得，系统选择也直接进入同一个 AppAdmission 受信接口。桥回归验证无法调用旧 route。AppKit 测试代理沿 macOS FileDropAt 分发，双目录、重复和普通文件实证。原版拖入虚线与宽形上传图同为 #fdab1f，静态 #ccc。修正 NSH 图片 contain，静态同形、纵向仅差约 0.5 点。实际 Finder 拖动经过的高亮时序和两个 Add 按钮的系统选择仍需独立实点。 |
| HTP2 行、重开、确认 | 原版的 Path 和 Links 固定，路径值单行省略。二轮已恢复长路径时标签完整。最终回环两目录和一个切页前新增目录、当前进程与重开顺序、手动停止的 None、失效根恢复、取消与文件保留均实测。英文遮罩原版 RGB 122/124/126，最终 121/123/126，蓝钮可见宽度实照一致。中文蓝钮宽约 60 点，上缘差约 2 点，背景实照仍略暗。新 profile 重开与 W9 读旧 ConfigManager 的 httpServe 数组分开。 |
| HTP3 HTTP 静态阅读 | 两根真实动态监听，HEAD、Range 206/416、CORS、干净路径、索引、读取 CJK 文件和目录权限边界通过。Rust 以打开的根目录 fd 逐段 NOFOLLOW，逐个只读普通文件或目录。复验普通文件尾斜线 404、干净 HTML 尾斜线可读。Mac 常见有线、无线、隧道和网桥分类经过确定性样本，较少见的原版前缀分类有边角差异，未验证局域网另一台客户端。 |
| HTP4 后台所有权 | 独立真实 TCP 重现已经完成 GET 的持久连接在 Stop 后回收，另一目录继续服务。并发 start/remove 后不留监听，偏好写失败保留停止行和数据，恢复后可重试。后台注册开始后可独立完成，页面重挂的列表观察通过同一 read generation 读新快照。正式窗口切页、重开和退出复跑通过。 |
| HTP5 二维码 | 原版 1000 ms、264 点浮层、240 点码、15 点下载图标、定位尖角，最终实拍已观察。直接把 AppKit 截图交给 Apple Vision 读到实际 URL。后端核验调用只属于当前活跃 URL，并分别确认 240/300 PNG。默认名采用合法的 host-port.png。系统另存覆盖、取消、成功 Finder 选中及浏览器打开分开复验。 |

第一轮 AppKit 在读取 Dialog 整窗宽度的断言处结束，之后两轮均在内容视图复测，最终 20 个脚本阶段通过。中英文真实截图仅保留安全局部与停机状态。 [运行与图片](../evidence/macos/http-serve/README.md) · [原版证据](../evidence/macos/original/http-serve/README.md)
