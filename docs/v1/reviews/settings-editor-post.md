# macOS 设置 → UI 独立后审

**通过修订版 `bf21c00` 在 macOS 开发窗口范围内的后审与视觉复核。** 两项 P2、两项 P3 均已处理。

审查者 `editor_post`，2026-12-12，macOS 15.0.1 arm64。行为 `settings.ui-editor`。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，首轮差异 `eb1947f..38c287e`。按[前审](settings-ui-about-pre.md)、[原版行为 F1–F5](../evidence/macos/original/settings-ui.md)和[原生开发窗口记录](../evidence/macos/settings-ui.md)逐项核对。

## 首次审查发现

- **P2，配置语法。** 原版 `Conf/setup.ts` 将指定语言传给 `EditorConfigMake`。原生 Tomcat、MongoDB、MeiliSearch 分别传入 XML、YAML、TOML。首版 `components/Conf/index.tsx` 关闭所有内置高亮，再套用日志 INI 规则。在 Node 中用首版 `logDecorations` 覆盖整行，XML 的 `<Server port="8080">` 只剩字符串着色，YAML 的 `[a,b]` 被当成 INI 节名。
- **P2，合法配置被标红。** 首版 `settings-ui-config.png` 的 Nginx 配置第 2 行打开 events 块，第 4 行闭括号为红色。按这三行调用同一函数，得到 `text-log-unmatched`。日志规则逐行重置括号栈，无法用于判断多行配置是否配对。
- **P3，字体占位。** 首版英文浅色图的 UI 字体提示截到 Roboto 中间并紧挨下拉箭头。原版在箭头前显示省略号。
- **P3，文本转换工具。** 原版 Base64 与 URL 编解码用普通 textarea，随界面字体。首版 `Tools/Converter.tsx` 的两个 NSH Editor 未指定字族，NSH 0.8.1 的 `editor/controller.rs::font_family` 会取默认等宽，界面字体不生效。此处只适用界面字体。

## 修订版复验

- **配置语法。** 独立运行 `Conf/Highlight.ts`。XML、YAML、TOML 在两种应用外观和五种编辑器主题下的 30 组分支均符合预期。同色系保留 NSH 高亮。反色时，XML 示例识别标签、属性和值，YAML 数组未标为节名，TOML 字符串里的 # 与行尾注释可区分。该适配用可见行正则保证反色时的可读性，跨行注释、多行字符串及其他扩展名无法保证与完整语法解析一致。
- **括号。** 把可见范围缩到上述三行的最后一行，配置返回 `text-log-bracket`，单行日志仍返回 `text-log-unmatched`。[修订版 Nginx 配置](../evidence/macos/settings-ui-config.png)第 4 行恢复为蓝色。[只读日志](../evidence/macos/settings-ui-log.png)保持分节、括号和数字配色。复核 LogReader 新日志 3/3 通过。
- **字体。** [修订版浅色图](../evidence/macos/settings-ui-light.png)的界面字体提示在 Segoe UI 后显示省略号，与箭头之间留有间距。源码确认两个转换工具的输入和结果均只取 appFont 或 system-ui。ToolsQueryCopy 的 1/1 验证 URL 参数复制，转换框字形尚无实拍。

## 设置与消费者

- **F1、F2 字族。** 核对原版 `4d7db707`、`c4cb598a` 和固定树的 AppFont、CodeFont、Font、AppUI、XTerm。首版进入 UI 时才查询 Core Text，UTF-16 排序、去重后发布，卸载后忽略迟到结果。拒绝时通知，其他字段仍可用。Rust 测试日志显示 180 个字族含 Menlo，多余路径参数遭拒，查询没有生成设置文件。原生窗口通过筛选选择 Arial 和 Monaco，选 Default 只清空代码字体。终端保留 14/17 和独立等宽回退。npm 任务改字体前后两次记录同一 PID 74465，启动记录计数为一，中间运行另一项目。该结果验证 PTY 连续性，未直接量取终端字形。
- **F3 主题与数值。** 新目录读到 vs-dark、16、2，已有旧文件缺少对象时使用 auto。原版真实值 hc-black 与旧拼写 hc-dark 兼容。另用 Node 的 registerHooks 记录 NSH 的 setColorScheme、setTheme 调用，实际运行首版 `applyAppearance` 的三种应用外观与五种编辑器选项。显式方案在两套主题中保持编辑器底色，auto 保留深浅两套，界面字体为 Arial。另核对界面、代码字体各为空或指定时的四组 `editorFamily` 与 `terminalFamily` 回退。调度脚本覆盖 0、倍率、8 点分界、负值和上下限。未切换宿主系统外观。
- **F4 预览与写入。** 样文由页签持有。窗口脚本编辑样文后检查设置值不变，重开恢复样文。无效数字没有落盘。把隔离的 settings.json 换成目录后，主题保存失败、显示通知并保留原选中项，恢复后重试成功。调度用例中先改主题，再拒绝字号写入，随后行高修改只合并成功值。Rust 测试覆盖旧客户端写入、非法字族与枚举、显式清空和重开。
- **F5 业务操作。** 正常窗口打开 Nginx 配置与错误日志，应用深色时，两者使用独立的浅色编辑器。对日志粘贴后页面与文件均未出现粘贴内容。核对单独运行的 LogReader、ConfigActionsReview、EditorCommands、TerminalProviders 四份日志，共五项通过，包括选区缩进、撤销重做、查找替换、过时导入回调及多终端隔离。最初一次将多个文件同时传给 nsh test 只得到命令用法错误。

## 同状态视觉复核

原版截图为两倍尺寸的设置面板，原生为两倍尺寸的完整窗口。下列位置按完整窗口左上角换算为点。首版与修订版各六张原生 PNG 均用 cmp 确认与当次 AppKit 产物逐字节相同。

| 窗口和操作 | 观察 |
| --- | --- |
| 1200×800 英文浅色，[原版](../evidence/macos/original/original-settings-ui-light.png) | 两个选择框从 x=314、771 开始，约 387×32。原版预览 y=531，原生约 532，均高 240，行距 32。原版异步首帧浅底与选中 vs-dark 不一致，原生直接呈现所选深底。 |
| 860×640 中文深色，[展开选项](../evidence/macos/original/original-settings-ui-options.png) | 两栏继续并排。Default、字族、AaBbCc 和名称可识别。[原生列表](../evidence/macos/settings-ui-options.png)宽度贴合触发器，本机字族数量与原版三字族夹具不同。 |
| 同窗 [Arial、Monaco、hc-light、18、1.5](../evidence/macos/original/original-settings-ui-dark.png) 和 [向下滚动](../evidence/macos/original/original-settings-ui-preview.png) | [原生字段和选中状态](../evidence/macos/settings-ui-dark.png)一致。[原生滚动图](../evidence/macos/settings-ui-preview.png)中页签固定，滚动后预览起点均约 (59,380)，行距 27，六行、行号和缩略图可见。窄窗长行水平超出可见区。字重、活动行、缩略图和滚动条绘制存在差异。 |

圆角、列对齐和组间距在两种窗口均保持稳定。分段与数字输入可见选中值，脚本核对了选中语义、筛选和回车。没有独立实测悬停、按下帧、减少动态效果、纯键盘全程、输入法或 VoiceOver。系统 Hosts、AppLog、独立 Monaco 工具、签名发行包及其他平台仍需各自验证。

## 独立复验

在独立工作树执行以下命令，原版路径由 ORIGINAL 指向固定提交的只读检出，均退出 0。AppKit、PTY、Rust、NSH 的结果来自核对脚本与对应实跑日志，未重新占用前台或编译项目。

```sh
git diff --check eb1947f..38c287e
git diff --check eb1947f..bf21c00
node tests/parity/verify-original-settings-ui-about.cjs "$ORIGINAL"
node --experimental-transform-types tests/architecture/scheduling.mjs
python3 scripts/check-migration.py --original "$ORIGINAL"
```
