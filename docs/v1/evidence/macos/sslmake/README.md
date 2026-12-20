# SSLMake · 2026-12-20

macOS 15.0.1 arm64，NSH 0.8.1，Rust 1.100.1，/usr/bin/openssl LibreSSL 3.3.6。测试脚本随本地提交保存。下列结果有效，退出码 0，例外见末段。使用临时 HOME、FLYENV_POC_HOME、legacy 和输出副本，未导入钥匙串。生产代码 fde13b0a → 4246bd4f0d22bf24e5bc1e266e80f0df4a8b24d4，仅末次修改 SSLMake.tsx 的颜色、行高和重试通知。每个 App.tsx 实例仅 build 1，拒绝重载。使用起点工作树共享外观，未将其归入 SSL 提交。冻结时 SHA256 前 16 位为 Tools/Module.tsx 5305c95ca9093510、lang.ts 7a1d73acd9ea8890、theme/tokens.json 28fe7ec122351bcf、UI/icons.ts e39648d3548ad34e。

## 入口和系统证据

- SSL1.1–3、SSL2.1–2。原版 `python3 tests/parity/original-renderer/tools-ssl-probe.py` 使用固定提交隔离 Tools renderer，只加载此工具，未执行签发。见 [布局及输入](original/renderer.log) 和同目录六图。新版 `python3 -B tests/ui/verify-ssl.py wide narrow` 从应用 Tools 导航进入，正式树、收藏重开、搜索卡片，组合输入取消及两行粘贴。1200×800 英浅、800×600 中深正文 x 563/88，宽 594/669。两端三行 y 168/332/392，高 136/32/32，追加按钮宽 46。生成宽 91.5/60，原版 92.77/60.56。主题底色、焦点与字重按原生控件。另请求 800×360 后滚动，保存行可见。未把此尺寸视为主窗下限。
- SSL2.3、SSL4.1、SSL5.2。fde13b0a 的 panels 路径在脚本定稿前执行，相关断言与定稿一致。运行 `python3 -B tests/ui/verify-ssl.py panels`。两个真实 AppKit 面板分别取消及选择，目录支持创建由 NSH file_requests.rs 的 setCanCreateDirectories 核对，未单独点击新建。手填 Development CA.crt 后在含空格目录签发，再用选择器复用，第二目录 4 个叶文件，通过验链及密钥核对，原目录仅 .srl 字节变化。确认后 Swift AX 验证 Finder 窗口和外部根选中。定位失败分支仅核代码。
- SSL2.4。结案测试 `nsh test tests/ui/SSLMake.test.tsx --target macos` 1/1，延迟 bridge fixture，验证跨重挂禁用、trim 快照、新草稿保留和复位。未模拟进程崩溃。
- SSL3.1–3、SSL4.2、SSL5.1。4246bd4f 的 `python3 -B tests/ui/verify-ssl.py issue`。不存在输出目录失败，无文件，重试自动新建根和叶，9 文件，公钥配对、0600、RSA 2048、SHA256、3650 天、根 critical CA 和用途、标识、叶用途与通配符和裸域顺序、IP 127.0.0.1、verify 均通过。成功时旧 Fail 消失，[提示](issue-prompt.png) 关闭。无自动安装。实际执行的输出摘要见 [results.log](results.log)。
- SSL4.3。签发源码 `cargo test --locked -p flyenv-tools --lib ssl::` 2/2。危险域名、冲突、外部缺根、缺失/错配 key、key 与 srl 链接、锁冲突、重试。保留 710cf43e 空格路径、94291e9d 滚动、9c39a143 扩展、8e825927 指定序列。限制域名为 ASCII DNS 字符加前置通配符，国际域名用 ASCII 形式。外部缺根提前拒绝。同目录缺根可创建。无 shell 拼接，平台隔离环境并关闭 stdin，单命令超时 20 秒，私钥不进桥。临时目录 0700，核验后按文件硬链接发布，crt 最后。需要支持硬链接和协作锁的文件系统。晚期写入错误可能留下已完成根、部分新文件或序列空号，不保证整组原子。加密 key 非交互和宿主退出仅核代码。

| AppKit | 初始 | 必填 | 填写 |
|---|---|---|---|
| 英浅 | [初始](wide-default.png) | [错误](wide-required.png) | [两行](wide-filled.png) |
| 中深 | [初始](narrow-default.png) | [错误](narrow-required.png) | [两行](narrow-filled.png) |

## 影响和重测

L1 仅 SSL，L2 为 Tools 注册、桥和文件面板。原有 crt/key 分支不变，rootCA 仅 crt。新增 tools.ext.sslMake 严格三字符串入参和根路径返回，revealSslRoot 仅定位。沿用 Tools 收藏和平台进程监管，没有新模块、持久化格式或旧客户端参数变化。未运行 L3。

- `python3 scripts/check-wire.py --write --self-test` 首次及仅指定 rustup 版本时仍命中 MacPorts 1.86，改当前 shell 的 `export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"` 后实际 AppContext 样本与负例通过，81 DTO/枚举和 567 方法。后续仅增同名文件预检和测试，不改变协议。架构脚本 --runtime 和 --self-test 通过。nsh check 通过。
- SSL1 首轮 wide/narrow 旧导航 fixture 看不到 nav-tools，改隔离可见项后通过。SSL2 初拍悬停覆盖蓝色、错误色偏亮，SSL5 快速重试残留失败通知。4246bd4f 改用主按钮悬停色、form-error 和表单底色，只清本工具错误。复拍 wide/narrow 与 issue 通过，旧图失效。面板、文件签发及 Finder 无变化，复用原结果。
- `cargo clippy --locked -p flyenv-tools --all-targets --no-deps` 通过。附加 -D warnings 退出 101，6 处位于未改动的 converters.rs 和 json_converter.rs。ohmyrust doctor --json 和 deps --cwd "$PWD" --json 通过，audit --cwd "$PWD" --json 退出 2，仓库 388 个 error，未命中 SSL 新增行。未改其他工具或降低门禁。
