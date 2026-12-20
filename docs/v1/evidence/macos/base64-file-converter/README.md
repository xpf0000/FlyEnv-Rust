# Base64 文件转换器 · macOS 15.0.1 arm64

NSH 0.8.1，Rust 1.100.1。根目录 export PATH="$HOME/.cargo/bin:$PATH" RUSTC="$HOME/.cargo/bin/rustc"。使用隔离 FLYENV_POC_HOME、App.tsx 正式入口和 AppKit 开发宿主，每个端口一个固定实例，拒绝热重载。代码 047a2ef8。保留入场工作树中工具外框、主题等差异，Module.tsx 与 lang.ts 实测 SHA256 分别为 d75a316c73870f7ab70dc73bcca7c7942708122019a6155b4beafe7764ff01fe、63acb74f9cbef10e76c6e79a71d766820d6c86620d0324ed13ae4ad8e588ec0a。非发行包。

## B64F1–3

原版 python3 tests/parity/original-renderer/tools-small-probe.py --scenario base64-file --screenshots-dir /tmp/b64orig 退出 0。git archive c39c72df，Electron 真实 Tools/Index.vue、目标 Module、ElConfigProvider、两套主题。仅列目标，45/280 占位全局侧栏，文件和 IPC 替身，不主张验证原版 OS。原生 python3 -B tests/ui/verify-tools-base64-file.py /tmp/b64app layout 1440 800 1200 退出 0，依次 52185、52196、52208，宿主 SHA256 cde2d0783f3c1c9c8aa7349786f0228f8cb1755d1d028f832ce1b0115ac94999。[原测量](original/renderer.log)。

| 同为 800 高 | 原空态 | 现空态 | 原 AB== 预览 | 现 AB== 预览 | 位置与宽度 |
|---|---|---|---|---|---|
| 中暗 | [800](original/original-tools-base64-file-800-empty.png) | [800](800-empty.png) | [800](original/original-tools-base64-file-800-invalid.png) | [800](800-invalid.png) | x88 宽669 |
| 英亮 | [1200](original/original-tools-base64-file-1200-empty.png) | [1200](1200-empty.png) | [1200](original/original-tools-base64-file-1200-invalid.png) | [1200](1200-invalid.png) | x563 宽594 |
| 英亮 | [1440](original/original-tools-base64-file-1440-empty.png) | [1440](1440-empty.png) | [1440](original/original-tools-base64-file-1440-invalid.png) | [1440](1440-invalid.png) | x563/986 宽411 |

对照一致，y140 高265，错误预览高302，第二卡高428，间隔12。窗口 1280 切换等宽两列。五行高115，虚线区149。原生保留固定文本框、系统字体和焦点框，工具栏搜索框左右间距、按钮字重、阴影及虚线节距沿用 NSH。原版坏串仍可保存，现禁用以免覆盖。首轮 52132 发现文本框底色和阴影差异，改用卡片底色并加阴影后再采集 1200。前两项全新宽度首次采集。

node tests/ui/base64-file.mjs 与 cargo test -p flyenv-native --lib base64_file 均退出 0。前者覆盖规范化、尾位、URI、取消、失败、最新请求及退出后迟到结果。后者 1/1 通过，非 UTF-8、空 PNG、大写后缀、未知扩展、目录、缺失和非标准编码。校验对齐 util/Base64.ts 的重编码结果，去除 data 前缀及 JS 空白。仅把本地图片 data URL 交给 NSH，避免输入触发网络访问。

## B64F1–3、5 实际交互

python3 -B tests/ui/verify-tools-base64-file.py /tmp/b64app flow 1200，52247 退出 0。[拖放及滚动](1200-drop.png)。52218 首次无法用 press 驱动只读框，1px 样本也无法区分初始占位。改为粘贴尝试和 32px PNG，加载后高度 32，滚到 Copy，输出不变。读错改用 backendError 解包后实测 No such file or directory，保留上次字节，重新拖空 txt 成功。文件名含中文、空格和 #，两文件只取第一项，校验源文件不变。键盘全选、贴中文、禁用保存、隐藏预览、收藏返回重开清空通过。未用硬件输入法录制组合态。NSH dropFiles 投递真实路径，未模拟物理 Finder 鼠标轨迹。扩展名使用 mime_guess，与 Chromium 的小众类型表可能不同。文件需整体驻留内存，无超大文件压力承诺。

## 实现与回归范围

047a2ef8 增加 FlyEnv.importBase64File(path?) 和 exportBase64File(payload) 两个 NSH 原生方法。ec40b12da2715a12be4e4b0e0dfaad7071b78974 对应 52247 错误解包和 52274 剪贴板空值。16927b2a5f19a569d63e2ce2caa245e7081f6f19 调整暗色虚线对比度和测试隔离，未改变亮色、读取、验证或保存。正向依赖沿用 Tools 定义列表（含历史偏好导入的 builtInIds）、Client.copyValue、file_dialog、export_media_snapshot 和 reveal_path。未改共享生产方法、路由 JSON 或已有消费者。新增 mime_guess 2.0.5 直接依赖，两份锁仅根包引用变动。

- L1 私有读写、TSX 和共用注册入口，L2 原生扩展新增方法、两个锁和现有 wire 分派。python3 scripts/check-architecture.py 分别无参数、--runtime、--self-test，python3 scripts/check-wire.py --write --self-test 全部通过，81 类型、557 模块方法，未生成协议变化。未执行全工作区、发行包或系统软件操作。
- nsh check 首次发现 If fallback 和 resizeMode 不属于 NSH，改用 else 与 object-contain 后通过。Clippy 首次拾取 1.86，显式前置 ~/.cargo/bin 后 cargo clippy --locked -p flyenv-native --lib --tests --no-deps -- -D warnings 成功。cargo fmt -p flyenv-native -- --check 非零，lib.rs 既有 ImageCompress 等格式不同，按 490c8b01 与当前 rustfmt 差异比对无新增，新增文件 rustfmt --edition 2024 --check 通过。
- ohmyrust doctor --json 和 deps --json 成功，audit --cwd "$PWD" --json 退出 2，仓库 387 errors。首次发现 lib.rs 克隆密度提示，改让 worker 返回原路径，二次报告此文件仅既有三个 bool 参数，无 base64_file.rs 告警。
- 复制失败沿用 docs/v1/evidence/macos/keycode-info/README.md K.D3，f7ed60c1 的 Client.copyValue 与当前一致，专测 failed 和 reject 两个分支。未更改系统剪贴板权限或人为制造 Finder 服务故障。保存实现先等待写入成功，失败直接返回，后续定位出错单独提示已保存。

## B64F5–6 原生面板和剪贴板

测试命令 swift tests/ui/base64-file-clipboard.swift。52274（ec40b12d）空结果按 Copy 成功通知并 pbpaste 读回空文本。随后测试助手拒绝非 /tmp 的路径，退出 2，剪贴板已恢复。52423 同样的样本根在进入面板前停止。改为 TemporaryDirectory(dir="/tmp")，继续严格校验测试根、文件名和进程。后审加固 Swift 恢复条件，拒绝非文本、非预期结果及清空前检测到的变更。

export FLYENV_PANEL_HOME="$(mktemp -d /tmp/flyenv-b64-user-XXXXXXXX)"。SKIP_EMPTY_COPY=1 swift tests/ui/base64-file-clipboard.swift 退出 0。16927b2a 的 52457，宿主 243d19a6c46b01d64f4d2764778f628ddf88c7c335e6c7de7f4c700df97b44aa，真实 Open 选 FlyEnv-Input.bin，结果 data:application/octet-stream;base64,AP/+gA==，再次取消未改。Copy 后 Success 且 pbpaste 一致，恢复用户剪贴板。Swift 驱动 AppKit 需要本机已具备辅助功能访问。

## B64F4 写入及 B64F2–3 定向复拍

冻结生产代码 16927b2a，宿主 SHA256 ec1d6de1beef28352ee966d471c7053d6bfda776229652a2443922fc887e212b。以下脚本为 python3 -B tests/ui/verify-tools-base64-file.py /tmp/b64app，保留上述 FLYENV_PANEL_HOME。各段单独认定，未声称整套单进程成功。

- 52634 panels 1440，取消 Save 仅有见证文件，提交 data URL 后磁盘读回 00 ff fe 80，Finder AX 确认准确选中。随后取消覆盖仍回到 Save，旧探针等面板自动关闭超时，进程退出 1。
- 52761 B64_OVERWRITE_ONLY=1 配合 panels 1440，预置相同旧字节。取消替换，再取消 Save，先后两次断言旧字节不变。重新保存确认替换，含空白和换行的 Y Q== 实际写出 61。随后 Finder 在受管路径测试启动时抢前台，助手退出 18，进程退出 1。
- 52806 B64_PROTECTED_ONLY=1 配合 panels 1440，独立实例只跑受管目录拒写，退出 0。选中 data/base64.bin 确认 Replace，错误含 Save managed documents，按钮恢复，原文件仍是 protected。脚本最后的通用成功行仅指所选阶段，已改为明确的受管路径结论。写失败不会走到 reveal，按 Rust 控制流核实，未监听全局 Finder 事件。
- 52746 layout 800，退出 0。后审发现 52196 上传虚线在暗色下过暗。只更新暗色边框再拍两图替代旧图，检查高度、列间距和虚线，增加 data:image/png;base64,YQ==，有效载荷不是图片，能保存并独立显示预览错误。亮色几何由前述实测值和原始图对照。脚本补入同一组布局断言供复现。

[分段测量和事件](checks.txt)。真实面板为系统 NSOpenPanel / NSSavePanel，建议名 base64.bin，路径由面板选定。原版 saveFile 异步回调读取当前表单，现取点击快照。字节先严格解码再进入同目录临时文件、同步和原子发布，不对受管目录、符号链接和非普通目标提权。未新增用户数据迁移。

## 大图预览高度回归 B64F3.5–6

用户反馈后从 54900a8b 重开预览布局。原 B64F3.3 仅测 32px，未证明宽图收缩。以仓库内 2880×1600 空态截图作相同输入，不保存用户图片。修复后 Base64FileConverter.tsx Git blob 02c268b7add246b57033c22a12e2eb73d01b11d6，其他行为沿用前次证据。

- python3 tests/parity/original-renderer/tools-small-probe.py --scenario base64-file --preview --screenshots-dir /tmp/b64origpreview 通过。[原版 1440×800](original/original-tools-base64-file-1440-preview.png) 图片 369×205，按钮 y573。
- python3 -B tests/ui/verify-tools-base64-file.py /tmp/b64after preview 1440，旧版端口 53474 断言失败，369×1600、按钮 y1968。修复后 53528 通过，[新版同状态](1440-preview.png) 图片与按钮坐标一致。折叠侧栏后 489×271.5，切换 800 宽为 627×348.5，按钮距图 16 点。换小图 32×32，单列滚动可到 Copy。
- python3 -B tests/ui/verify-tools-base64-file.py /tmp/b64after portrait 1440，53560 通过。540×870 竖图显示为 369×594.5，标题固定、滚动可到 Save，编辑后卡片恢复 265 点。nsh check 通过。均为隔离 AppKit，未改变文件、剪贴板或 Rust 接口。
