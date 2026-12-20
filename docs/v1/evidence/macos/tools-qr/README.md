# tool.qr-code-generator · macOS 15.0.1 arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。生产 85beec63，NSH 0.8.1 开发宿主 SHA256 68e849c8fc458a8f1cbf56d2b7153ea6d7c1eb6ef37cd7f09330ec9e64456a74。沿用入场时已有工作区 Tools 外框、主题、控件等修改，未纳入目标提交。实测 Module.tsx / lang.ts 的 SHA256 前缀 a8ff7d1c6d37 / cd303204004d。此处验证实际工作区，非干净检出或发行包。每次临时 HOME、数据根及测试目录。未访问用户旧库。Windows、Linux、其他架构未验。

## 操作和断言

在仓库根将 ~/.cargo/bin 放在 PATH 首位，RUSTUP_TOOLCHAIN=1.100.1，CARGO_TARGET_DIR=$PWD/target。原版用 python3 tests/parity/original-renderer/tools-qr-probe.py --screenshots-dir /tmp/qr-original，固定 archive、原 Tools/Index.vue 与语言提供器，保留子集工具及主侧栏占位，不测试 Electron 文件 IPC。新版用 python3 -B tests/ui/verify-tools-qr.py --screenshots-dir /tmp/qr-native --stages 后接下列分组。正常 App.tsx，隔离可见模块设置，侧栏进入 Tools，按 ID 搜索并点卡片。截图在本目录。有效断言仅当对应代码、依赖、环境和探针语义不变时沿用。

- QR1.1 default（另加 --width 800）。[英文浅色原版](original-tools-qr-1200.png) / [新版](default-1200.png)，[中文深色原版](original-tools-qr-800.png) / [新版](default-800.png)。[实测坐标](layout.txt) 卡、表单、预览相同，按钮宽差 0.32pt。继续使用现有 Tools 分组译名、NSH 字体、阴影、原生弹层与目录，原版 Images & Videos 在共享目录显示 Images and Videos。原版隔离渲染不含真实主侧栏，故不据此评价该外框。
- QR1.2 navigation。收藏写到私有 app.tools.json，主页收藏卡重开恢复 medium 和默认网址。仅收藏持久化。
- QR2.1–3 controls。展开[选择](levels.png)后 Escape 保持 medium，依次选 low、quartile、high。[实时](active.png)调整前景、透明度，[退出保留](escaped.png)，清空回黑，[背景确认](background.png)后清空回白。[短窗滚动](scroll.png)下载可达。QR2.4 和 QR3.5 用 nsh test tests/ui/Qr.test.tsx --target macos，2/2，注入延迟响应验证导出新值，公共 ColorPicker 未传实时回调仍保留原 RGB 和确认语义。
- QR3.1–3 default 及 input。Vision 从两张默认截图解出 https://flyenv.com。清空、组合 fei、取消组合、空格保持禁存，3000 个 a [超容提示](error.png)，恢复后两端各两空格，[截图](unicode.png)解出 飞行测试-123。组合使用 NSH macOS compose，非手工第三方输入法。QR3.4 cargo test --locked -p flyenv-tools --lib qr::tests::qr_capacity_and_invalid_inputs，L/M/Q/H 字节上限 2953/2331/1663/1273 和超一，数字 7089/7090。替换 JS 编码器后掩模和分段可能不同，以可读内容、纠错、颜色和边距验收。
- QR4.1–3 cancel、save。系统面板取消目录仅有原见证文件。默认名 [qr-code.png](qr-code.png)，检查 PNG 头、1024²、Vision 解码 飞行测试-123。Finder AX 在含唯一见证文件的目录确认选中项，允许系统隐藏 .png。
- QR4.4 overwrite。写入 original 见证内容后触发系统覆盖警告，Cancel 保留原字节，取消面板后重进选择 Replace，Vision 解码新内容通过。
- QR4.5 failure。选择私有应用数据根，检查受管路径被拒、没有 qr-code.png 且仍能保存，用系统 New Folder 建目录重试并解码通过。写错由 Rust 的 ? 在 reveal 前返回，未单独监控 Finder 的负事件。原生失败初版附带结构化 JSON，提取已有 bridge 错误解析后单测消息。

## 检查与最小复测

- f85533bf 只提取共用错误解析、调整 Rust 格式并增加测试。冻结开发宿主 SHA256 305bba3df4060412565e8aa8d5c1608be69ca2714a0a24a7c489164f2982a0af。85beec63 的成功面板、覆盖、重试、窄窗、收藏、输入和解码不受错误展示影响。最终宿主用 reject_log 拒绝验收中重建，新增错误展示及最初受宿主重载影响的英文和控件断言单独复测。
- 开始时 PATH 中的 rustc 1.86 无法编译，改用已装 rustup 1.100.1，格式和 Clippy 使用含相应组件的 stable 1.100.1。cargo test --locked -p flyenv-tools --lib qr_palette 验证 PNG 调色板、透明度、静区及尺寸。python3 scripts/check-wire.py --write --self-test 匹配 81 DTO/枚举、557 方法，含新 tools.ext.generateQr、已有客户端和错误样本。另增原生 saveToolQr，仅接收冻结参数，路径来自系统。nsh check 成功。python3 scripts/check-architecture.py 以及 --runtime、--self-test 各通过。
- L2 原 HTTP Serve 导出的解码、受控写入和定位逻辑原样提为共用函数，cargo test --locked -p flyenv-http-serve --test lifecycle 验证原 QR 两种尺寸及失效链接。真实共用写盘走本目标，未重复 HTTP Serve 全流程。公共 picker 默认行为覆盖见 QR2.4。桥错误解析原逻辑不变，正常请求及拒写在真实 Tools 入口验证。
- ohmyrust doctor / deps --cwd "$PWD" --json 返回 0，deps 32 组重复版本。ohmyrust audit --cwd "$PWD" --json 返回 2，仓库 387 项错误，新增 QR 文件无命中。cargo clippy --locked -p flyenv-tools --lib --no-deps -- -D warnings 首次含本次固定分块提示；改 as_chunks_mut 后重测只余既有 json_converter.rs 105、680、1114、1362 四项，退出 101。无豁免，未改其他工具。未跑全量 gate。
- QR1/2 初版按钮 158pt、输入底色偏灰，改为 160pt 与卡片底色后复测。首次合并宿主曾记录一次 rebuilt，改为冻结断言。QR3.2 初次误把 app.value 当成提交值，实测包含组合串，改查 fei 期间禁存和取消后空值。QR4.3 首次已写出但 Finder 选中判断失败，增加带目录见证的隐藏扩展名匹配后通过。QR4.5 初版错误含 JSON，新增不含 ownership 的可读消息断言。所有系统步骤均限临时目录，未测试系统级授权或磁盘耗尽。

实际分轮（清单的组合命令供复拍）。85beec63 端口 49229 cancel 通过，随后首次 Finder 失败；49369 save、49444 overwrite、49477 failure（含 New Folder）、49281 input navigation、49325 default --width 800 各退出 0。f85533bf 端口 49547 default controls failure error-only 退出 0，无 rebuilt，[最终失败提示](failure.png)可读且下载恢复。QR3.4 另有 f85533bf 的调色板与静区单测。审查未把保存测试扩大为其他模块面板验证。
