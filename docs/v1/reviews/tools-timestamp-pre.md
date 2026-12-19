# Unix Timestamp 独立迁移前审

- 行为 ID：`tools.unix-timestamp`
- 独立审查者：`/root/timestamp_pre2`
- 原版基准：`c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`
- 当前仓库：`a8e5721527c68458d686e8b98d61518f8c6f942a`（审查开始时）
- 当前复核：**代码差异已关闭，macOS UI 验证待完成**。两个前审行为差异均已在最新代码中修正；日期解析也通过对照 Element Plus Day.js 逻辑的本地时区定向比较。新应用正常入口、日历交互和同态截图仍在主代理当前的窗口验证中，因此本记录不作为 OS 验收或迁移完成凭据。

## 独立建立的原版基线

审查从固定提交的 `src/render/components/Tools/Timestamp/Module.ts` 与 `Index.vue` 开始，核对 `src/render/core/AppTool.ts` 的 `index` 排序、`src/render/components/Tools/Index.vue` 的正常导航和收藏入口、`src/render/style/index.scss` 中 `.tool-timestamp` 共享样式、英文和中文 `util.json` 与 `base.json`，并查看 `src/main/configs/page.ts` 及 `src/main/ui/PageOptions.ts` 的 800 宽最小窗口和缩放规则。共享 SCSS 将时间戳工具区域保持可滚动，当前时间使用 success 色并允许选中文本；三行左右内容各自最大宽度 345px，两条箭头朝右，日期输入放左侧、单位选择器放右侧。桌面窄窗取仓库记录的有效最小宽度及以上，本审查使用 800px，不测试低于有效最小宽度的窗口。

原版 Converter 分类先展示 index 0 的时间戳项，英文名称为 `Timestamp Conversion`，中文名称为 `时间戳`，当前秒标题固定为 `Current Unix Timestamp`，三个输入占位符固定为英文。秒和毫秒选项复用原版语言字典的单数名称。两组转换单位彼此独立且默认秒。时间戳解析用无 radix 的 `parseInt`，空串、非数字得到空结果，数字前缀允许附带文本，秒乘 1000 后用主机本地 `toLocaleString()` 输出；超出 JS Date 范围显示 `Invalid Date`。当前值挂载即更新并每秒四舍五入，双击才复制并发送原版 `base.copySuccess` 通知，离开页面清理计时器。日期转秒用 `Math.floor(ms / 1000)`，故负 1 毫秒输出 -1，毫秒模式保留整数毫秒。日期支持手输、日历选择、Enter 或 blur 提交、无效输入保留旧结果和当前输入、Escape 关闭后恢复提交前输入，清空后结果为空。

历史检查 `git show 94291e9d -- src/render/components/Tools/Timestamp/Index.vue` 确认原版曾修复窄布局溢出：两行都必须保留响应式列布局、两侧各 345px 上限和明确的 gap，箭头不附加固定左右 margin。历史提交说明该修复与 Tools 的滚动问题相关。固定原版中未发现专用 Timestamp 单元测试。

## 原版执行记录

以下基线命令均退出码 0，真实挂载固定提交中的 Vue `Index.vue` setup，并驱动计时器与剪贴板夹具：

```sh
LANG=en_US.UTF-8 TZ=UTC node tests/parity/verify-original-timestamp.cjs ../FlyEnv
LANG=en_US.UTF-8 TZ=America/New_York node tests/parity/verify-original-timestamp.cjs ../FlyEnv
python3 -B tests/parity/verify-original-renderer.py --views tools --screenshots-dir /tmp/flyenv-timestamp-original-20261219
```

另一个只读 macOS Electron 夹具覆盖了 1200×800 英文浅色及 800×600 中文深色，确认日期输入格式、手工输入的 blur 和 Enter 提交、Escape 回退、清空、非法值保留、零点、带十六进制前缀的时间戳以及 DST 边界。纽约春季不存在时间 2024-03-10 02:30 被规范为 03:30 且结果为 `1710055800`；秋季重复时间 2024-11-03 01:30 选择较早的那次，纽约结果为 `1730611800`、UTC 为 `1730597400`。截图位于 `/tmp/flyenv-timestamp-original-20261219/original-tools-timestamp-1200-en-light.png` 与 `/tmp/flyenv-timestamp-original-20261219/original-tools-timestamp-800-zh-dark.png`。随后在 `TZ=America/New_York` 下以 Node 对比 Element Plus Day.js 格式解析和最新 `canonicalLocalDate`：春季跳时、秋季重复时间、2 月 30 日以及超范围时分秒四组输入的规范化字符串和 epoch 毫秒均相同。

## 对当前工作区实现的差异与验收

独立基线形成后检查了 `src/modules/Tools/Timestamp.tsx`、`src/modules/Tools/Module.tsx`、`src/modules/Tools/lang.ts`、NSH DatePicker/View API 与时间戳页面回归夹具。当前实现通过可编辑日期文本框和日历按钮保留两种日期输入方式，日期按本地时区解析。当前值颜色、朝右箭头、单位本地化及计时器 cleanup 与原版相符。

1. **代码差异已关闭：日期 Enter / blur 语义分流。** 最新代码由 `submitDate()` 处理 Enter，由 `blurDate()` 处理 blur。有效日期 Enter/blur 规范化并提交，空值 Enter 清除，无效值 Enter 保留 draft，invalid blur 恢复已提交日期，Escape 显式恢复已提交日期。原版夹具现覆盖无效 Enter 保留文本及 blur 回退，macOS App.tsx 脚本也覆盖输入、Enter 和 Escape；该新原版夹具最近增加的断言尚待再跑一次。
2. **代码差异已关闭：页面状态和计时器生命周期。** `TimestampPage` 作为拥有 signals/effect 的 TSX 组件，状态按 NSH 组件实例创建。Tools 子组件卸载时 effect cleanup，重新进入时重建空输入、秒单位与当前秒。`tests/ui/verify-tools-timestamp.py` 包含选择毫秒、离页重进及状态重置断言，运行结果待主代理窗口验证。
3. **布局和日期选择器待同状态视觉核验。** 两行采用原版 345px 列宽上限和 responsive gap。原版 Element Plus 的可编辑日期选择器被拆成日期文本框和 NSH 日期按钮，功能入口保留，但按钮和弹层样式不同。应在新应用正常入口的 1200px 和最小宽度 800px、亮暗主题检查三行尺寸、日期文本框、时分秒选择、日历清除按钮、单位控制和滚动边界。
4. **复制行为的可访问性增量待后审确认。** 当前值视图对 `clickCount === 0` 的键盘/辅助技术默认操作及双击都复制，原版只绑定双击。确认 Enter/Space 有焦点可操作、复制成功通知正常，且普通单击不触发复制。

独立后审仍需检查实际 diff，并复核新应用原生窗口、交互和截图。上述代码差异的修复不代表组件 UI 已完成实测。新应用窗口验证完成后，把命令、退出码、主题/语言/宽度、截图及未验证项补入证据；在此之前不要将该行为标记为 macOS 已验收。

## 原版日期弹层补充核对

`/root/timestamp_pre2` 从锁定的 Element Plus 2.14.4 `date-picker-panel/src/date-picker-com/panel-date-pick.vue_vue_type_script_setup_true_lang.mjs` 与 `time-picker/src/common/picker.vue_vue_type_script_setup_true_lang.mjs` 逐项核对。选日当场更新 epoch 毫秒并保持日历打开，第一次选日使用午夜，已有值时保留时分秒。头部两个文本框在空值时显示占位符，改动有效时立即提交。日期视图底部的 Now 读取当前本地时间，OK 沿用已选值，空值时采用当前本地日期和时间。两者关闭日历，外部点击和 Escape 保留已提交选择。

双箭头在日期、月份视图按年翻页，在年份视图按十年翻页。单箭头在日期视图按月翻页。翻页只更新浏览位置。年份网格选择提交该年并进入月份网格，月份网格选择提交当月首日并回到日期视图。原版英文与简中均以星期日为首列，界面标签由 Element Plus 的语言表提供。`/root/timestamp_visual` 核对 NSH 0.8.1 `DatePicker` 与 `Calendar` 实现，确认现有控件可复用头尾插槽和日网格，但浏览年月、年份分页和固定六周仍需要单独对齐。原版时间输入聚焦后另有三列选择面板和 Cancel／OK。

独立 reviewer 使用可聚焦的 macOS Electron 隔离窗口补跑，退出 0。实测空值首次聚焦打开和 OK 提交当前整秒、选日保留时分秒、外部点击和 Escape 保留结果、翻月后 OK 保留结果、年份网格翻十年与选年、选月时取当月首日、日期与时间分别提交、内层时间 24／60／60 个选项、Now 及 800×600 简中深色周日起始。离屏窗口没有交付首次聚焦事件，改用可见窗口才完成断言。内层 Cancel 回滚仍是源码结论。夹具与四张图保留在 `/tmp/flyenv-timestamp-popup-review.0Gqk4K`。

固定依赖的 `basic-date-table.vue` 始终渲染六周。月份从星期日开始时，首行展示完整的上一周。相邻月日期可点击。按方向键进入日期网格时，原版在当前浏览月份没有日期选中时选取该月首日。原版 `basic-time-spinner.vue` 的滚轮以 32 px 行高取整并在停止后重新居中，`panel-date-pick.vue` 把浏览日期中的完整时分秒合并到已选日期。可用时间项即使与当前值相同也会提交并清除草稿。嵌入时钟的 Escape 交给外层日历处理。
