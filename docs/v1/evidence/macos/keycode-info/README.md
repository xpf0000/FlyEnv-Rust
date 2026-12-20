# tools.keycode-info · macOS 15.0.1 arm64

起点 93fba980173f7ae2e76f8df1565a761d48e112cc，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。NSH 0.8.1，rustc 1.100.1，Node 24.14。以下从根目录执行，export RUSTC="$HOME/.cargo/bin/rustc"。保留入场时的 Tools 外框、主题和图标工作树差异。截图反映共同工作区。仅改工具和 Tools 注册、按键转发，不改 Rust、桥、存储或权限。

## 原版

python3 tests/parity/original-renderer/tools-small-probe.py --scenario keycode --screenshots-dir /tmp/key-original，退出 0。git archive 后挂载真实 Tools/Index.vue、语言、ElConfigProvider、样式及目标 Module/页面，从首页点入。隔离架只列目标，用 45/280 点占位全局侧栏，复制与成功提示用替身。窗口与原生同为 800×800 中深、1200×800 英浅。[原始测量](original/renderer.log)。原版和本机观察均非发行验收。

- K.B1 空态卡高 159。[中原](original/original-tools-keycode-800-empty.png) / [中现](800-empty.png)，[英原](original/original-tools-keycode-1200-empty.png) / [英现](1200-empty.png)。
- K.B2 Shift+A，高 203，行起点 375，步长 36，前缀 96，复制 20×20。800 点卡 x100 宽645，1200 点 x575 宽570，均 y152。[中原](original/original-tools-keycode-800-shift.png) / [中现](800-shift.png)，[英原](original/original-tools-keycode-1200-shift.png) / [英现](1200-shift.png)。原生保留键盘焦点框、系统字体与主题色，原版提示两种语言均为英文。

## 断言与边界

- K.C1–2 nsh test tests/ui/KeycodeInfo.test.tsx，退出 0，headless 2/2。重复事件、修饰顺序、大小写、空格、数字、标点、左右键、小键盘、未知物理码。另在相邻仓库 Electron 的空白隔离窗口给 document.onkeydown 记录 [key,keyCode,code,location]，CGEvent.postToPid 发送虚拟键 54/55/60/56/82/71/76/81/65/10/93/94/95/114。右 Command 93，Clear 12/NumLock/0，ISO § 192，未识别 JIS 三键 0。由此修正通用映射后新增 C2。NSH 不提供 Chromium 的 keyCode、合成态或布局表，按物理 code 推导，保留实际逻辑字符，未覆盖所有布局、IME 229 或系统保留快捷键。
- K.D3 node tests/ui/keycode-copy-failure.mjs，退出 0。隔离调用现有 Client.copyValue，模拟 failed 和拒绝，两者均无成功通知。首次 Node 加载缺少 ModuleClient 运行时依赖，补夹具。未人为破坏系统剪贴板。
- 工程检查：首次 nsh check 提示 handler 为 unknown，显式声明可选类型后通过。python3 scripts/check-architecture.py --self-test 通过；--runtime 首次拾取旧 rustc 1.86，指定上述 RUSTC 后退出 0。

## 冻结实例及复测

生产代码 f7ed60c1fc3c8b10625c764f02cf251f702dfb4a，首提交 0cb5fdc1。以下是同一 TSX 内容（后续只修测试定位和资料），开发宿主独立 FLYENV_POC_HOME，期间无热重载。工作区 Module.tsx SHA256 98c1026b362affdf6f7e6c7ed01a3fb39704e4e4715c8de04de61a56e0b7ea8b，lang.ts 5f37498b21fc2971e3c9cc38940c0f0add262dd91fcca2b05d6646b301a225e8。宿主重建后二进制分别标识如下。

- K.A1、B1–2 英浅 50828，宿主 305bba3d，搜索 Keycode 后从首页打开，按 Shift+A，布局与值通过。后台 app.clipboard() 等待超时，保留 UI 证据。K.D1–2 改用 swift tests/ui/keycode-clipboard.swift（51079，宿主 a14c5d32，退出 0），前台窗口逐个点击，pbpaste 依次 A、65、KeyA、0、Shift，Success，继续 ArrowLeft 得 37、None，复制为空，恢复所有原剪贴板表示。
- 最终宿主 SHA256 907aaf90bf2ffa80210d0beed85f3e0e54525adfda1059b53777d7fbe2ceac52。K.A1、B1–2 中深 51248 仅布局与此前按键通过，该轮整体退出 1。K.C3 测试用 press 操作无按钮语义的文本失败，51493 因脚本编辑错误仍跑了旧定位，结果相同。改为实际拖选，python3 tests/ui/verify-tools-keycode.py --width 800 --screenshots-dir /tmp/keyretry2（51532，退出 0）。K.A2、C3 点击卡片、收藏后继续按键、[选中 KeyC](800-selection.png)后按 D、折叠后按 F，首页收藏与分类重开均清空，Enter、Space、Tab 生效，文件 like 仅 keycode-info。搜索和首页仍可操作，未改变其他工具页、弹窗或编辑器的键盘策略。
- K.C4 python3 tests/ui/verify-tools-keycode.py --hardware（51446，退出 0），仅向本次 AppKit 子进程 postToPid 发送 CGEvent。ShiftRight/16/2、Numpad0/96/3、NumLock/Clear/12/0、NumpadEnter/13/3。模拟硬件事件，不宣称外接实体键盘实测。
- 最终 nsh check 退出 0。NSH 既有 @font-face 警告。普通键盘工具无软件版本、服务、文件任务、日志或按键历史；仅共享收藏落盘，显式操作写剪贴板。原版独立抽屉、非 macOS 平台及发行包不在此入口的测试内。
