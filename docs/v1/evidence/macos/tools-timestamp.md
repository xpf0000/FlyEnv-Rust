# 工具箱时间戳转换

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。原版 Electron 隔离夹具通过日期输入、Enter、失焦、Escape、清空、夏令时、零值月日归一化与带 `Z` 的格式优先解析。1200×800 英文浅色在纽约时区复拍空值与 `2024-11-03 01:30:00` 日历状态。

```sh
python3 tests/parity/verify-original-renderer.py --views tools --screenshots-dir /tmp/flyenv-timestamp-original-final
```

macOS arm64 普通窗口通过 1200 点 UTC、1200 点 America/New_York、800 点 UTC 三组转换回归。覆盖定时刷新、两种单位、溢出、日期文本输入、清除、收藏和重开。此组三次运行在修正带时区后缀的原版兼容行为和复制事件前完成。修订星期标签后的第一次补跑遇到 TSX 热重载返回默认模块，窗口回归提前退出。

```sh
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable
python3 tests/ui/verify-tools-timestamp.py --width 1200 --timezone America/New_York --screenshots-dir /tmp/flyenv-timestamp-current
```

修订后 1200 点纽约时区全程退出 0，带 `Z` 的日期按原版保留本地钟面时间。

macOS arm64 在 1200×800、英文浅色、America/New_York 下复跑退出 0。普通窗口选中 11 月 4 日后立即更新换算值并保留 `01:30:00`，弹层保持打开。顶栏手输 `2024-11-05` 和 `12:34:56` 后立即更新结果，OK 保留已提交时间，Now 换算本地当前时间，Escape 关闭。首次运行用测试驱动的 `press` 定位文本输入而退出。改用输入控件支持的 `clear` 后，整套回归通过。

```sh
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 1200 --timezone America/New_York --screenshots-dir /tmp/flyenv-timestamp-header-native
```

随后一次英文浅色 UTC 测试增加了 OK／Now 关闭弹层和空值下 OK 提交当前整秒的断言。命令请求 800 点，后续发现正常入口的默认窗口大小会覆盖夹具的 CLI 参数。该次结果用于功能回归，未作窗口尺寸验收。

```sh
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 800 --timezone UTC --screenshots-dir /tmp/flyenv-timestamp-header-native
```

## 年月导航与嵌套时间选择

1200×800 英文浅色、America/New_York 下的 AppKit 回归在实现六周日期网格、年月浏览与时间点选后退出 0。验证了独立翻月和翻年、翻十年后选年转入月份、选月提交首日、次月溢出日、键盘选日和确认、时间点选立即提交、取消恢复和内层确认保持当前日历。原版与新版同选值对照由独立 reviewer 复核，弹层约 322×424 点，与整段输入框的位置关系及网格顺序一致。原版的指示三角、细边框和更软的阴影仍有差异。

```sh
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 1200 --timezone America/New_York --screenshots-dir /tmp/flyenv-timestamp-native-calendar
```

同一入口的后续滚动断言失败，AppKit 实际将 32 点测试滚动从 34 分移到了 39 分。定向探针确认日期、小时和秒均保持原值，Escape 关闭两层面板，也确认 `app.setViewport(800,600)` 把 AppKit 内容区由 1200×800 改为 800×600。脚本现在先调整并断言窗口尺寸，再检查滚动结果。原版依据与待验项见[独立后审](../../reviews/tools-timestamp-post.md)。系统剪贴板仍待验。迁移保持 `IN_PROGRESS`。

修正窗口尺寸后的 800×600 中文深色 AppKit 测试退出 0，周标签、空值确认和工具目录自动收起均通过。原版工具箱夹具加载实际深色 CSS 变量后补拍同状态截图并退出 0。

```sh
python3 -B tests/parity/verify-original-renderer.py --views tools --screenshots-dir /tmp/flyenv-timestamp-original-clock
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 800 --zh-dark --timezone UTC --screenshots-dir /tmp/flyenv-timestamp-native-zh-dark
```

两张 800 点图均为 1600×1200 像素。独立视觉审查确认中文六周网格、尺寸及按钮完整；新版距窗口底约 12 点，原版贴底，主题色、三角指针和字体仍有差异。1200 点两版内层时钟均为 `2024-11-05 12:34:56`，尺寸、32 点行高、三列数字和选中线一致，原版左缘和底栏按钮略有位移。

实机夏令时检查曾在纽约浏览 2024 年 3 月后点选分钟 31 时得到错误的 04:31:56。原生 JS 探针确认 `new Date(2024,2,10,3,30,56)` 得到 04:30:56，而 V8 为正确的 03:30:56。采用目标钟面时间前后时区偏移确定真实瞬间后，1200 点完整纽约实机测试退出 0，包括滚轮、空值取消、夏令时浏览后选分钟和内层确认。继续用真实毫秒模型与历史时区秒级偏移补充边界验证。

最新实现按原版 `value-format="x"` 保存真实毫秒，避免秋季重复小时和 Now 丢失真实瞬间。新增纽约跳时后直接手输 `2024-03-10 03:30:56` 的实机断言通过。随后在当前源码与 Clock 资源下复跑历史钟面 `1880-01-01 12:34:56`，纽约 1200 点完整回归退出 0，历史秒级结果与 `zoneinfo` 预期一致。UTC 1200 点完整回归退出 0，800×600 中文深色弹层回归退出 0。系统剪贴板和同状态视觉对照仍未完成，迁移保持 `IN_PROGRESS`。

NSH 0.8.1 的测试协议只有单击、长按、按位置和剪贴板读取，没有双击注入动作。当前代码仍按原版 `dblclick.stop` 只接受 `clickCount === 2`，因此未用键盘按压或单击替代双击证据。

```sh
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 1200 --timezone America/New_York --screenshots-dir /tmp/flyenv-timestamp-current
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 1200 --timezone UTC --screenshots-dir /tmp/flyenv-timestamp-current-utc
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 800 --zh-dark --timezone UTC --screenshots-dir /tmp/flyenv-timestamp-current-zh-dark
```

固定原版同状态截图已重新生成到 [tools-timestamp-original](tools-timestamp-original/)，包括 1200×800 英文浅色空状态、日历、时钟和提交状态，以及 800×600 中文深色空状态和日历状态。原版截图与新版截图可用于结构级对照。当前仍保留边框、阴影、指示三角、字体和位置差异，不能称为像素级一致。

## Clock 资源更新后的同状态复拍

2026-12-19 在当前源码和 `Clock.svg` 资源下重新运行固定原版截图和 macOS 1200×800 UTC 测试。原版 renderer 与新版脚本均退出 0。新版保存了空状态、日历、时钟和换算截图，文件名为 `timestamp-current-1200-empty.png`、`timestamp-current-1200-calendar.png`、`timestamp-current-1200-clock.png` 和 `timestamp-current-1200-converted.png`。这批图只确认当前资源与当前行为一致，视觉后审仍需对原版同状态图逐项记录差异。
