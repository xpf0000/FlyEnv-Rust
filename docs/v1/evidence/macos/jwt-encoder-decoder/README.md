# JWT · macOS arm64 15.0.1

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，首次验收代码 0a535e28deeb13e1ac437b414012386703da5686。继承入场时未提交的 Tools 目录、图标和主题工作树。NSH 0.8.1 AppKit 开发宿主，Rust 1.100.1，独立临时数据根，仅显示 Tools，拒绝重载及第二次构建。未打包。

- J1.1–4、J2.1 实跑 python3 -B tests/ui/verify-jwt.py narrow wide 和 session 分例，退出 0。端口 57697 为宽窗、57715 为会话。拖动 Header 由 115 增至 148.5。收藏写入，搜索重开保留密钥，临时标记未见于数据根或宿主日志。
- J2.2–4、J3.1 同脚本 encode，57725 退出 0。Python hmac 和 base64 独立算四组完整字符串，含中文🙂、空密钥、尾点和键序，选项点击后校验输入及输出。无效输入仍可传递旧值和现密钥。
- J3.2–4 同脚本 decode，57761 退出 0。带空白的 HS384、exp=1、缺 alg 的 none、签错和解析失败分别验证。J3.5 用 node tests/architecture/jwt-state.mjs，Node 24.14.0 模拟乱序返回，退出 0。
- 原版 python3 tests/parity/original-renderer/tools-jwt-probe.py 退出 0。固定源隔离 Electron Tools，不含外层全应用和其他工具。见 [尺寸](original/renderer.log)。正式窗口通过侧栏进入。窄窗 x88/y140/w669，第二卡 y916。宽窗 x563/906 y140 w331 h809，输入 y329，按钮 y851。滚到底右侧 Payload y554。初测输入底色和手柄不同，改用卡片色、拖动手柄和原字号后仅重拍受影响布局。保留 AppKit 字体折行、滚动条、提示符号、输入焦点和原生 JSON 错误措辞差异。

|状态|原版|AppKit|
|---|---|---|
|800×800 中文深色|[默认](original/original-tools-jwt-800-zh-dark-default.png)|[默认](app-800-default.png) · [滚底](app-800-bottom.png)|
|1280×800 英文浅色|[默认](original/original-tools-jwt-1280-en-light-default.png) · [滚底](original/original-tools-jwt-1280-en-light-bottom.png) · [bad](original/original-tools-jwt-1280-en-light-bad.png)|[默认](app-1280-default.png) · [滚底](app-1280-bottom.png) · [bad](app-1280-bad.png)|

## 工程检查

Rustfmt jwt.rs、cargo test --locked -p flyenv-tools --lib jwt（2/2）、nsh check、python3 scripts/check-wire.py --write --self-test（81 DTO/enum、562 方法）、python3 scripts/check-architecture.py（普通、--runtime、--self-test）、ohmyrust doctor/deps 均退出 0。新增私有操作 jwtRead/jwtSign，复用 Conversion，未改公共业务协议。cargo clippy -p flyenv-tools --locked --all-targets -- -D warnings 退出 101，既有 json_converter.rs 105/680/1114/1362/364、converters.rs 342。ohmyrust audit 退出 2，388 项与入场前 RSA 记录相同，无 jwt.rs 命中。无全工作区回归。

## 冻结增量和复测

- J1.1 原版 AppTool 排序从 0 开始，初版 0a535e28 误置于 TokenGenerator 前。b9775220 仅挪动 JWT，python3 -B tests/ui/verify-jwt.py order，57833 退出 0，TokenGenerator y367、JWT y397，菜单 Escape 保持示例。宽窗默认图已替换。宽窗滚底和 bad 沿用 0a535e28，仅证明卡片，不用于目录排序。窄窗隐藏目录。
- J3.4 后审指出 atob 去空白后可接收无填充段。313e95b60b31d9032f9050d0351d94caf3638ea2 仅补无等号的缺失填充，部分等号仍拒绝。Node atob 对照 e30 后接空格得到 {}，YQ= 后接空格报 InvalidCharacterError。cargo test -p flyenv-tools --locked --lib jwt_read_matches_text_decoder 退出 0。
- 最终 python3 -B tests/ui/verify-jwt.py padding 首次 57860 操作通过，但并行写记录期间出现 rebuilt App.tsx，冻结检查退出 1，弃用。暂停工作区写入仅重测 padding，57881 退出 0。正式入口默认验签、空白段解析、选择 none、部分填充拒绝清空、恢复默认验签通过。其他已验输入和布局不受此改动影响。
