# 原版 macOS 设置 → UI 实测与独立前审

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，新版对照 `758da2d`。独立审查者 `fonts_review` 先从原版提取 F1–F5，再核对[已有前审](../../../reviews/settings-ui-about-pre.md)。`settings.ui-editor` 的 macOS 前审通过，以下补充实际绘制与消费范围。原生实现、实盘写入和后审需分别验收。

## 两组视觉基准

截图仅裁出设置面板。以下坐标均相对完整内容区，单位为 CSS 像素，PNG 为两倍尺寸。[控件、保存值、Monaco 容器与文字样式读数](settings-ui-renderer.log)

| 窗口及操作 | 实测结果 |
| --- | --- |
| [1200×800 英文浅色，首次进入](original-settings-ui-light.png) | 面板从 x=280 开始。字体选择框位于 (314,178) 和 (771,178)，均为 387×32。字号、行高为 16、2，输入区域从 x=455 起，y=382、432。预览 (294,531) 884×240，行距 32。初始化未写设置。 |
| [860×640 中文深色，选 Arial 再展开代码字体](original-settings-ui-options.png) | 面板从 x=45 开始。两个选择框保持并排，位于 (79,178) 和 (484,178)，均为 335×32。下拉首项 Default，随后为 Arial、Menlo、Monaco。每行有字族、AaBbCc 和“名称”。 |
| [同窗选择 Monaco、hc-light、18 和 1.5](original-settings-ui-dark.png) | 加上界面字体共 5 次设置提交。按钮和预览均为 hc-light，文字为 Monaco，行距 27。预览 (59,531) 779×240，底部超出首屏。 |
| [同窗滚动查看完整示例](original-settings-ui-preview.png) | 标签固定在顶部，预览移动到 (59,380)，可见六行示例、行号与右侧缩略图。滚动未新增提交。随后选 Default 清空代码字体，保留 Arial 和三项编辑器设置。 |

## 与原版源码的差异核实

- **F1 字体入口**　`src/render/components/Setup/Index.vue` 的第三个页签是 `editor`，显示 UI。进入 `UIConfig` 时 `util/Font.ts` 查询字族，去重后按名称排序。两个选择器有问号提示、过滤和清空。初始闭合时显示各自默认字体列表，窄处截断。原版缺查询 API 时保留列表，查询失败不会提供新的有效列表。原生枚举失败仍应允许改主题、字号和行高。
- **F2 字形**　`App.vue → util/UI.ts → style/index.scss` 即时修改界面和 Monaco 子元素的字体。探针分别测量了行容器和实际文字。初始容器以 Menlo 开头，文字的 CSS 回退为系统无衬线。只设 Arial 时，容器仍为 Menlo，文字为 Arial。选 Monaco 后二者均以 Monaco 开头，清空后分别回到 Menlo 和 Arial。与此独立，`util/XTerm.ts` 在新建时使用代码字体或默认等宽，字号 14，行高 1.2，外观随应用。切换设置时应保留既有 PTY。
- **F3 主题与数值**　`src/main/core/ConfigManager.ts` 首次默认 vs-dark、16、2。缺少编辑器对象时 `store/module/EditorConfig.ts` 构造值为 auto、16、2。实际按钮使用 hc-black，类型里写作 hc-dark。自动主题优先应用，system 才跟随原生主题。Monaco 0.55.1 的 `esm/vs/editor/common/config/{editorOptions,fontInfo}.js` 把字号 0 映射到 macOS 默认 12，其他有效数值限在 6–100。行高先限在 0–150，0 取字号的 1.5 倍，正数小于 8 乘字号，其余取绝对值，再四舍五入到至少 8。没有独立的全局 UI 字号。
- **F4 预览与保存**　`Setup/EditorConfig/index.vue` 的 Apache INI 样文可编辑，样文修改不写文件。首次挂载时实测按钮选中 vs-dark，预览的 Monaco 类却为浅色 vs。源码以异步计算主题创建编辑器，没有单独监听首次主题计算完成。原生建议首次就应用选中主题。原版通过 `store/app.ts → application:save-preference → src/main/Application.ts → ConfigManager.setConfig` 保存。新版应沿用 `src/store/Preferences.ts` 的串行队列，基于最新成功值合并修改，验证连续修改后拒写、旧值恢复和重开。
- **F5 消费范围**　共享 `util/Editor.ts` 的创建参数供 Conf、Log、AppLog、Host 的 Hosts、Vhost、nginxRewrite，以及 Antigravity、CopilotCli、Hermes 的 SkillView、DiffCompare、PhpObfuscator、SystenEnv 使用。Json、CodePlayground、MarkdownPreview 有自己的同名工厂，只显式传主题、字号、行高。Rust 侧应核对 Conf、系统 Hosts、Log 和 AppLog 的编辑、只读、滚动和选区，尤其是 Log 的 system-ui 覆盖及 Ini、Overview 的独立颜色。已经迁移的 Base64StringConverter 和 UrlEncode 在原版使用普通 textarea，不能据此证明 Monaco 工具覆盖。brew、port 等终端只需按 F2 核对代码字体和会话。

## 证据及复验

历史检索 `git log -S codeFont --all -- src/render` 与路径日志表明 `93d329ce` 增加自动主题，`4d7db707` 引入字体设置，`c4cb598a` 增加 UI 页签、字族列表和动态样例。原版 test、scripts 未发现专门的字体回归断言。`885e2c2b` 删除测试之前的 `043533fa` 仅在 module-onboarding-test 放入 auto/16/2 夹具，linux-helper-migration-test 用简化编辑器测只读。

macOS 15.0.1 arm64，以下命令均退出 0。独立工作区用 `--original-checkout` 和 `--original` 指向同一原版绝对路径。

```sh
node tests/parity/verify-original-settings-ui-about.cjs ../FlyEnv
python3 tests/parity/verify-original-renderer.py --views settings-ui --original-checkout ../FlyEnv --screenshots-dir /tmp/flyenv-original-settings-ui
python3 scripts/check-migration.py --original ../FlyEnv
```

探针从固定 Git 归档加载原版 Vue、Element Plus、样式、图标、词典、Font、AppUI 和 Monaco。离屏 Electron 拒绝外网请求和系统权限。入口、首启设置、保存回调、系统主题和 queryLocalFonts 用隔离夹具提供，字族输入顺序为 Monaco、Arial、Menlo、Arial。未枚举个人字体，未改用户配置。截图和读数只验证原版渲染与内存提交，未验证 AppKit 字体枚举、系统主题通知、真实持久化、终端和其他业务页面。
