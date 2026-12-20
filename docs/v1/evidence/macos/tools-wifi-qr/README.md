# tool.wifi-qr-code-generator · macOS 15.0.1 arm64

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。新版 a953e286，布局修正 c168a9f3。NSH 0.8.1 AppKit 开发宿主 SHA256 305bba3df4060412565e8aa8d5c1608be69ca2714a0a24a7c489164f2982a0af，禁止 rebuilt App.tsx，隔离 HOME、应用数据和导出目录。沿用入场工作区 Tools 外框、控件、主题改动，实测 Module.tsx / lang.ts SHA256 前缀 42d73b87b263 / cf1a2611d870。未验干净检出、发行包、其他系统架构。仅使用虚构凭证，PNG 可还原明文。

## 复拍与依据

仓库根，PATH 首位 ~/.cargo/bin，RUSTUP_TOOLCHAIN=1.100.1，CARGO_TARGET_DIR=$PWD/target。原版 python3 tests/parity/original-renderer/tools-qr-probe.py --wifi --screenshots-dir /tmp/wifi-orig2，git archive + Electron，原 Tools/Index、ElConfigProvider，工具子集、主侧栏留白，不测原 IPC。首次选择器误中外层搜索，限定 .host-edit 后成功。[度量](layout.txt)。新版 python3 -B tests/ui/verify-tools-qr.py --wifi --screenshots-dir /tmp/wqfinal --stages 后接分组，正式 App.tsx 侧栏 → 工具箱 → 稳定 ID 搜索点卡片。解码用 Swift Vision。断言等级见清单，截图同目录。

- WQ1.1 / WQ3.1 default。1200×800 英浅与 800×800 中深。默认 WPA、无结果，Lab / sample123 生成 WIFI:S:Lab;T:WPA;P:sample123;;。原版 [空](original-tools-wifi-empty-1200.png) / [有效](original-tools-wifi-valid-1200.png) / [EAP](original-tools-wifi-eap-1200.png)，新版 [空](empty-1200.png) / [有效](valid-1200.png)。a953e286 端口 50005 初测卡片 x563 y140 宽594，当前工作区 Tools 未提供原表单 p-3 pb-0，c168a9f3 局部补齐后 50051 复测 x575 y152 宽570。空高462，有效698，预览192。沿用共享目录译名、原生字体、菜单和焦点样式。
- WQ2.1–2 node --test tests/ui/wifi-payload.test.mjs，Node 24.14，2/2。保留边缘空格、中文、五种转义、隐藏末尾分号、无密码最短格式、17 方法、两种第二阶段取值、匿名优先和所有缺项。非 PEAP 未选不写 undefined。
- WQ4.1–2 export。50051 首次取消参数传了 QR-Export，Swift 安全校验拒绝退出 2，改传其临时父目录，未放宽校验。50078 取消无产物，随后选择应用数据根[拒写](failure.png)，没有文件，重试系统默认名 [qr-code.png](qr-code.png)，1024² 解码与预览相同。
- WQ4.3 复用[普通 QR 的 QR4.4–5](../tools-qr/README.md)，85beec63 原生面板覆盖取消保留原字节、Replace 与 New Folder 成功解码。f85533bf 此后只改错误解析和格式，本目标未改 saveToolQr、Rust 文件路径或面板。没有另测磁盘耗尽或系统提权。
- WQ1.2 navigation，50078。标题收藏 → 首页收藏卡 → 再从目录重开。app.tools.json 只新增目标收藏，重开 SSID/密码空，预览与下载消失。私有数据根文件及宿主输出未检出测试密码，仅限明文检查，不包括系统缓存或进程内存。
- WQ2.3 personal，50170。菜单 Escape 保持 WPA。[显密](revealed.png)后勾选隐藏，切到[无密码](open.png)解码 WIFI:S:Lab;;，切回 [WEP](wep.png) 重建后仍掩码，密码保留，解码结尾 ;H:true;。
- WQ2.4 eap，50131。800×800 [原版](original-tools-wifi-eap-800.png) / [新版](eap-800.png)，卡片 x100 y152 宽645。[空表单](empty-800.png)与[有效](valid-800.png)对照同目录 original-tools-wifi-empty-800.png 与 original-tools-wifi-valid-800.png。原版切换后仍展示滚动区下方的旧码，见 layout.txt，现验证无结果。筛 pea 选 PEAP，填 guest 仍缺第二阶段，滚动筛 ms 选 MSCHAPV2 后 [Vision 身份](peap.png) 和 [匿名](anon.png) 均逐字匹配。原版同尺寸控件位置一致，原生掩码圆点较大。另有 a953e286 50005 英浅 EAP 两种解码通过，布局以修正后的 800 为准。
- WQ3.2 colors，50078。[实时前景与透明度](alpha.png)、Escape、清空、[背景确认](color.png)、[恢复](reset.png)解码。复用 QR3.4 未变 Rust 调色板、静区与纠错测试，WQ3 使用 medium。按内容验收，编码器掩模允许不同。
- WQ4.2 系统 Finder AX 以唯一目录见证和选中项确认定位成功。实际分组 50078 export colors navigation、50131 --width 800 --stages default eap、50170 personal，退出均 0。50051 的 default 已独立通过，后续面板探针失败与布局无关。
- WQ3.3 input，50158 业务通过但写清单期间出现 rebuilt App.tsx，退出 1，冻结证据失效。暂停工作区写入，50261 仅复测 input，退出 0。清空 SSID、NSH compose fei 与取消期间无预览和下载（未手动使用第三方输入法）。3000 个 a [超容禁存](overflow.png)，改为[飞;行](unicode.png)恢复并解出带反斜线转义的分号。
- WQ3.4 L2。共享 Colors / Result 与 queryTool 调用抽取影响普通 QR。a953e286 执行 nsh test tests/ui/Qr.test.tsx --target macos 2/2，通过迟到请求与未绑定实时回调的 picker。c168a9f3 后 50232 运行 python3 -B tests/ui/verify-tools-qr.py --screenshots-dir /tmp/wqordinary --stages default controls，退出 0，原默认网址解码、尺寸、纠错切换、颜色和短窗滚动均通过。共享控制器未再改动。

工程检查均退出 0。nsh check 在初版和补布局后执行，python3 scripts/check-architecture.py、另加 --runtime 与 --self-test，python3 scripts/check-migration.py。窗口探针最终版本 850cd9cf。无新 wire、Rust、权限、模块 manifest 或发行资源，不跑全工作区。复用限对应代码、依赖、探针和环境未改变时。

## WQ3.5 连续调色 · db7d5cf6

用户报告滚动闪烁。原 WQ3.2 只检查调色结束后的画面，不能证明连续拖动时的位置。原 Vue watch 在 await 完成后换图，546aa953 每次 active change 先清 preview，WiFi 连带卸载整个结果区。正式入口滚到底部，运行 python3 -B tests/ui/verify-tools-qr.py --wifi --screenshots-dir /tmp/wqfinal --stages drag。50409 首次前景拖动后 y 从 73 跳到 152，采样高度已回到 698，退出 1。

db7d5cf6 同一开发宿主，50456 drag 退出 0。前景、背景各拖 x=90、-80、110，六次拖后卡高均 698、y 均 73，预览高 192 且 y 不变，[清除后截图](drag.png) Vision 解码通过。未逐帧采集。50467 单独 --stages input 退出 0，复核缺项、超容与恢复。nsh test tests/ui/Qr.test.tsx --target macos 3/3，延迟响应期间保图、禁存和完成后导出新色，迟到请求和旧 picker 语义通过。nsh check、架构和迁移检查通过。仅更新预览和保存可用条件，未改原生文件链。
