# Unix Timestamp 独立迁移后审

当前结论：**CHANGES_REQUIRED**。功能回归和时区边界已通过，系统剪贴板与同状态视觉对照仍待完成。

审查范围为固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、当前 TSX/注册和日期控件实现、原版前审记录、原生 macOS UI 回归脚本及其三组运行报告。原版仓库在 `c39c72d`，干净，分支 `master`。本次审查没有修改实现或迁移清单。

## 确认一致的行为

- `Timestamp.tsx` 按 Converter 分类首项注册 `Timestamp`，本地时间戳默认秒，显示本地 `toLocaleString()`；支持 `parseInt` 数字前缀和秒/毫秒单位独立切换。负毫秒换算保留 `Math.floor`。当前秒挂载即更新并每秒刷新，effect 返回清理函数。当前时间可选择和聚焦，双击仍触发复制。
- 新增 `assets/icons/element-plus/Clock.svg` 的 SVG path 与原版 Element Plus `Clock` 组件 path 一致。固定原版 `@element-plus/icons-vue` 中的 Clock 是日期选择器 `datetime` 类型默认 prefix icon，故这一资源选择符合原版。
- 前审文档已追踪原版共享 345px 最大列宽、800px 有效窗口下限、时区/DST 边界和历史窄屏布局修复。主线报告真实原生 macOS 脚本分别在 1200×800/UTC、1200×800/America/New_York、800×800/UTC 退出 0，覆盖计时刷新、两向负值单位转换、十六进制前缀、溢出、普通非法时间戳、日期文本非法 Enter/Escape、弹层打开、收藏和重进清空。运行日志及截图最初生成于 Clock 图标替换之前，新的 Clock 只替换视觉资源，不改变事件和日期状态逻辑，但仍应以更新资源后的截图作为视觉证据。

## 首轮缺口的当前状态

1. **已关闭：手动日期解析。** 当前回归已覆盖斜杠日期、带 `Z` 字符串、英文月份、年份、省略字段、零值归一化、DST 跳时和 1880 年历史秒级偏移，纽约与 UTC 均通过。
2. **已关闭：清除和键盘入口。** 当前 TSX 提供有值清除按钮，输入聚焦后 ArrowDown 打开日历，回归覆盖清空、选日、Escape、年月导航和内层时间选择。
3. **待验证：同状态视觉对照。** 当前截图覆盖 1200×800 与 800×600 运行状态，原版同状态图仍未完成统一输入、语言、主题和窗口尺寸的成对复拍。源码结构和已有截图已由视觉审查核对，不能据此宣称像素级对齐。
4. **待验证：系统剪贴板。** 当前代码已恢复原版 `dblclick.stop` 语义，只接受 `clickCount === 2`。NSH 0.8.1 的公开测试协议提供单击、长按、按位置和剪贴板读取，没有双击注入动作，因此现有窗口回归无法伪造这条事件。真实双击与 `pbpaste` 仍需在可注入鼠标事件的 macOS 桌面验收入口补测。

## 验收门禁

当前 `docs/v1/migration/tools/timestamp.json` 保持 `IN_PROGRESS`，macOS 运行记录为 `OS_VERIFIED`，Windows 和 Linux 标记为 `N/A`。在系统剪贴板和同状态视觉证据补齐前，不登记为 `IMPLEMENTED` 或 `VERIFIED`。

已有审核证据可复跑：

```sh
LANG=en_US.UTF-8 TZ=UTC node tests/parity/verify-original-timestamp.cjs ../FlyEnv
LANG=en_US.UTF-8 TZ=America/New_York node tests/parity/verify-original-timestamp.cjs ../FlyEnv
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 1200 --timezone UTC --screenshots-dir /tmp/flyenv-timestamp-native
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 1200 --timezone America/New_York --screenshots-dir /tmp/flyenv-timestamp-native
PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable python3 tests/ui/verify-tools-timestamp.py --width 800 --timezone UTC --screenshots-dir /tmp/flyenv-timestamp-native
```

上述新窗口三组原生测试是在新增 Clock SVG 之前运行，运行日志分别通过；需在替换后复跑至少 1200/UTC 并生成同状态图。前审中基于原版 Element Plus Day.js 语义生成的 DST 比较可作参考，不能替代输入格式、清空控件及视觉交互测试。

## 日历头尾及交互复审

`/root/timestamp_post_review` 核对更新后的 TSX、原版事件链与 1200 点 AppKit 图。选日保留 `01:30:00` 并即时提交，通常格式的两个头部文本框更新换算值，OK 保留结果、Now 读取本地当前时间。800 点 UTC 追加验证了空值 OK 与关闭弹层。补跑命令与结果见 [macOS 证据](../evidence/macos/tools-timestamp.md)。

复审仍为 **CHANGES_REQUIRED**。接续时根据原版的 `innerDate` 单独保存弹层浏览日期，再应用头部编辑。原版先独立解析时分秒，再应用于浏览日期，因此 `24:00:00` 规范化到同日午夜。头部还接受 `12-34-56`、`12:34:56Z` 和 `2024-11-05junk`。后续实测增加这些输入、浏览后编辑、外部点击和焦点恢复。独立年月导航、六周网格、内层时间选择及原生剪贴板检查继续保留在验收范围。

## 六周网格与时间滚轮复审

独立视觉审查核对了 1200×800 英文浅色日历的同值图。原生日历与原版都使用约 322×424 点的弹层、独立年月导航和六周网格。原版弹层指示三角、阴影和输入框边框仍可见差异。两版滚轮均有三列、水平选中线、取消和确认，原版滚轮参考帧处于展开过渡。标为 800 点的新版中文深色捕获实际为 2400×1600 像素。原版对应参考夹具遗漏 Element Plus 的深色变量。两张图只用于核对中文文案与日历结构。

增量后审发现浏览月份跨越夏令时会漏用浏览中的小时，原版可点选当前值以清除输入草稿，嵌套时钟的 Escape 会关闭外层日历。再次核对确认三项代码已按原版调整。原版空值时取消会在读取 `null.hour()` 时抛异常。新版保留取消意图并恢复空值，待补实机断言。审查继续跟踪滚动、弹层外点击及新旧窗口同尺寸对照，迁移保持 `IN_PROGRESS`。

增量视觉审查的最终 800×600 图显示空白日期、中文深色与六周网格一致，日历内容无裁切。原版靠右且底部贴边，新版距底部 12 点；统一主题底色、上边框输入宽度与原版不同。1200 点滚轮同态图的三列、选中行、间距和高度一致，剩余横向位置、按钮间距与阴影差异。

独立时区算法审查覆盖纽约跳时与重复时间、Lord Howe 半小时变化、Apia 整日跳过。原生 NSH JS 对纽约跳时后首小时会错误应用旧偏移，已局部适配。审查进一步发现历史时区的秒精度和重复时段 Now 的真实瞬间需要保留，月份和年份网格方向键需沿用原版日期溢出语义。当前实现已调整，复跑结果以证据文档为准。
