# FileInfo · macOS 15.0.1 arm64

生产代码 ab818ab7。测试脚本、清单和截图随本文同提交。使用当前工作树中的共享 Tools 外框（Module.tsx SHA256 39bf4a3b0722f9295bc6017b02ad342121c8c0fb89283116202eb495f467b4da、lang.ts 1063c5553cb6146988440eef146aa1d6ed435fdba215b258a818fe8f594e83c1），未将既有修改并入本次提交。每组均为独立临时 HOME 和 FLYENV_POC_HOME，App.tsx 正式入口，NSH macOS 开发宿主，拒绝 build 2 / reload。不是发行包。未测 Windows、Linux。

## 复拍与有效断言

从仓库根运行。用新临时目录生成同路径对照，source.txt 只记录该次样本位置，不指向用户文件。按需选单个 case。下列宿主断言退出 0 的摘录在 [checks.txt](checks.txt)。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
D=docs/v1/evidence/macos/file-info
F=$(mktemp -d /tmp/flyenv-fi.XXXXXX)
printf abc > "$F/文件 info.txt"
echo "/private$F/文件 info.txt" > "$D/original/source.txt"
python3 -B tests/parity/original-renderer/tools-small-probe.py --scenario file-info --screenshots-dir "$D/original"
python3 -B tests/ui/verify-file-info.py wide narrow errors race
```

- [原版](original/renderer.log) 为固定提交的 Electron/Vue Tools、ElConfigProvider 和 FileInfo 真实组件。单工具注册、外侧栏占位、dialog 与 fs 是适配器，输入取自同一临时文件的 Node stat 与 crypto。只作布局对照。首次读取可能改变后续 access time。
- FI01.1–2、FI02.3、FI03.1、FI04.1、FI05.1。wide 经正式目录，narrow 从搜索卡片进入。两项投放先取 abc 中文空格路径，验证路径、大小、本地时间、五个完整值及源字节。中英提示与主题、图标、标题和选择区见 empty；滚底见 result；回滚见 top。原版与新版的滚区同为 1200×800 下 (563,140) 594×631、800×800 下 (88,140) 669×631。选择按钮为 416×442、468×442，图标 100，间距 20，虚线圆角 10。NSH 使用主题边色、原生字体和滚动条。原版表格按内容撑宽并裁切右端，新版两列均分，长值换行，底部保留 40 间距。选择区在结果上方。时间原值按文件系统毫秒读数核对，ISO 根据本地偏移显示。
- FI02.3–4、FI03.2–3、FI04.1–2。errors 在结果区重复投放。缺失后同名创建恢复、空文件成功后改写再投仍显示 0 Bytes、目录仅显示属性和错误、带 # % 的 262400 字节文件显示 256.25 KB。与 hashlib、base64 独立核对五项并逐字节回读输入。app.dropFiles 为投放事件驱动，未手拖 Finder。
- FI01.3、FI05.2。race 在 128 MiB 属性出现后重选空文件，确认空摘要；收藏并再次开始慢读，回首页从收藏重开为空。未量化读线程回收延迟。

## 工程及影响验证

- FI04.3、FI05.3。cargo test -p flyenv-tools --locked file_info 通过 2 项，覆盖链接、替换、删除、FIFO、取消、过期和 shutdown。favorites_keep 过滤通过 1 项。cargo clippy --locked -p flyenv-tools --all-targets --no-deps -- -D warnings 发现测试权限字面量和原有 converters.rs、json_converter.rs 告警。改用 0o000 后仅重测 file_info_denied 通过。常规同范围 Clippy 退出 0，仍有 6 条既有告警。严格模式未宣称通过。
- check-wire.py --write --self-test 首先因 MacPorts rustc 1.86 失败，单设 RUSTUP_TOOLCHAIN 仍解析到同一程序。将 rustup 放到命令 PATH 首位后 rustc 1.100.1 暴露 digest 返回值没有 LowerHex，实现改按字节编码。复测退出 0，81 DTO/枚举、570 方法。真实 AppContext 覆盖三个新增操作、空文件与未知字段拒绝。未改共用桥、Cargo 依赖或锁。nsh check、python3 scripts/check-architecture.py --runtime 和 --self-test 均退出 0。
- ohmyrust doctor --json、deps --cwd "$PWD" --json 退出 0。audit --cwd "$PWD" --json 退出 2，仓库 388 errors / 218 warnings，新增文件无命中，Tools lib.rs 命中既有自定义工具 expect。按单目标范围不运行工作区 gate 或修改无关实现。

## 冻结补验

固定 ab818ab7，宿主 SHA256 f2bc66e44f8e4533a630d95af029639ac10ce04a95a89cfccec60d4282bcc66d。与前述 wide、narrow、errors、race 相同的生产逻辑。前述四组发生在代码提交前，之后仅修改测试、测试权限字面量和文档。Swift 环境曾触发开发宿主重编译，各独立实例启动后均未热更新。每项仅补缺口，已通过的组不重跑。

```sh
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
python3 -B tests/ui/verify-file-info.py permission panels
swiftc tests/ui/verify-tools-regex-clipboard.swift -o "$F/clip"
FLYENV_EXPECTED_CLIPBOARD="$(printf abc | shasum -a 512 | cut -d' ' -f1)" "$F/clip" python3 -B tests/ui/verify-file-info.py copy
```

- FI02.1–2。真实单选框最初无法激活（18），定位聚焦输入失败（11），等面板稳定后 AX 遍历超时。改用隔离宿主 PID 前台校验和键盘操作后，Swift 将 /private/tmp 规范化为 /tmp，触发测试目录保护（4）。改用同一 URL 规范化校验。panel5 端口 61672，真实按钮打开、键入受控路径确认、断言确切路径和五值，滚回再打开，Esc 后按钮恢复、原值保留。
- FI04.3。permission 将临时文件设为 000 并断言当前进程不可读，显示 [3 Bytes 及空摘要](permission-denied.png)。恢复 0600 后同路径重试五值正确。
- FI04.4。首次向 PID 发送单次拖动未选中文字，剪贴板未变，外层校验返回 2。改为校验前台后逐步鼠标拖选，见 [两行选区](copy-selection.png)。copy2 端口 61589，Cmd+C 后独立 Swift 进程验证系统剪贴板完整等于 shasum 的 128 个字符，并恢复原表示，退出 0。
- 迁移记录自检 10 项通过。复测输入均为测试文件，不修改真实配置或用户源文件。
