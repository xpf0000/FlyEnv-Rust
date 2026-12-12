# Settings 的 UI 与 About 独立前审 · macOS

独立审查者 `ui_pre`。行为 `settings.ui-editor` 与 `settings.about-local`。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，新版基点 870c311。本次批准分别实现字体/编辑器设置，以及本地关于信息及固定链接。更新查询、反馈投递与开发者诊断各有独立的外部接口或宿主能力，须各自验收。当前签名包的入口差异已由 [87d8c9a 后审](signed-onboarding-9fcd5da-post.md) 实拍。

## UI 页签

原版 `Setup/Index.vue` 在通用、模块之后插入标识为 `editor`、标签为 `UI` 的第三项。UIConfig 是可滚动布局，顶部并排设置 AppFont 与 CodeFont，下方为 EditorConfig 与高 240 的编辑器预览。应用外观、通用语言和自动检查更新属于通用设置；服务模块没有独立的 UI 字体设置。

| 项目 | 固定原版的值、持久化与消费者 | 新版适用的验收 |
| --- | --- | --- |
| 界面与代码字体 | 两个可筛选、可清空的选择器，Default 对应空串；列表的字族名、AaBbCc、本地化 Name 以该字体预览。进入本页时 `Font.init()` 调用 Chromium 的 queryLocalFonts，按 family 去重并排序；缺 API 保留现状，拒绝时无成功刷新或本地错误 UI。AppFont/CodeFont 写入 `user.json` 对应的 `setup.appFont/codeFont`。界面默认系统 sans，代码默认 Menlo/Monaco/Courier New/monospace。 | macOS 仅读本机字族名，允许 Default、筛选、清空；实际控件和重开状态分别验证。原版 Electron 默认 session 明确允许 local-fonts，并且其通用回调也返回允许；NSH 可用系统字体枚举，形成本地只读列表。无需安装字体、联网、提升权限或沿用 Electron 的其他权限策略。 |
| 字体消费者的差别 | AppUI 两个即时 watcher 更新 `--app-font` 及 `--app-code-font`。界面字体变化、代码字体为空时，CSS 的代码变量随界面字体；显式代码字体优先。EditorConfigMake 和新建 XTerm 使用显式代码字体或自身等宽 fallback。XTerm 独立使用字号 14、行高 1.2，原版未订阅 editorConfig 的字号/行高。各 editor 多在创建时读取，预览另有 live watcher。 | 设置预览、正常壳层文字、可编辑 Conf、只读日志和一个真实 Terminal 应分别验证；记录打开中与重新挂载时的实际行为。终端使用代码字体时保持已有 PTY 会话。对实际使用同一工厂的站点、JSON、Diff、Markdown、编程沙盒等按各自已迁移状态落实，不能从预览截图推断已覆盖全部工具。 |
| 编辑器主题 | 界面可选 vs-dark、vs-light、hc-black、hc-light、auto。持久化 `setup.editorConfig`。主进程 ConfigManager 首次默认 vs-dark；renderer 的 EditorConfig 构造器默认 auto，INIT_CONFIG 再覆盖持久值。TS 枚举写 hc-dark，原版真实按钮和保存值为 hc-black。auto 先看应用 theme；应用设 system 或缺值才读 macOS 当前暗色。预览订阅系统主题变化并在卸载时注销。 | 以实际有效值及旧数据兼容为准，编辑器可独立于应用深浅与 accent；覆盖显式浅/深、两个高对比、auto 及系统变化。切到应用主题时不可覆盖显式编辑器设置。 |
| 字号、行高、预览 | 真实首次字号 16，行高保存为 2.0。两个 number 输入分别更新；预览以 INI/Apache 样文打开，可编辑，普通业务文件、样文编辑内容均无保存动作。预览深度监听选项并保存设置。原版 Monaco 对 0 使用平台默认倍率（macOS 1.5），小于 8 的正值作字号倍率，其余作像素，取整后下限 8。 | NSH Editor 的 lineHeight 是点数，默认 16×2 对应 32；直接传 2 会破坏排版。保存有限的有效数字，输入暂空或不完整时保留编辑草稿。覆盖字号和倍率/绝对行高、恢复默认、切页与进程重开。既有 Conf/Log 的搜索、保存、只读和选区应继续工作。 |

新版 `Setup/Module.ts` 和 `Setup/Index.tsx` 的 selectSection 与 tablist 目前仅允许 base/module/licenses/plugins。`store/Preferences.ts`、Rust 的 `application/src/settings.rs` 和对应 wire 已有 locale/theme/accent/trayStyle 及确认保存后发布设置；没有字体或 editorConfig。Conf、系统 Hosts 和 Log 已使用 `components/UI/styles.ts::editorLook` 的 16/32；Log 在展开后显式覆盖 fontFamily=system-ui。Terminal 为 14/17。该静态外观并未提供两个字体选择器、高对比编辑器主题或可保存的数值。实现时复用现有设置所有者，兼容缺字段、旧写入者与失败重试，只在确认后发布到相关消费者。原生编辑器已提供 fontFamily/fontSize/lineHeight 与样式部件；字族枚举及高对比的实际 AppKit 效果仍需验证。

## About 页签

原版 tab 标识 `about`，位于许可证与插件之间。`Setup/About/index.vue` 直接挂载 `components/About/index.vue`，后者也供 `application:about` 的 665 宽无页脚弹窗使用。macOS 的 darwin.json 没有单独列出自定义 About 项，此处只确认原版消息路由和页签的共享组件。

| 动作 | 原版实际效果 | 可单独验收的边界 |
| --- | --- | --- |
| 打开、识别版本、三个固定链接 | 打开后异步读取 `app.getVersion()`，呈现图标、FlyEnv、Version、感谢与支持文案。用户点击后才由系统在外部打开主页 `https://flyenv.com`、仓库 `https://github.com/xpf0000/FlyEnv` 或支持页 `https://flyenv.com/license.html`。 | 本地关于卡片、语言及链接可先交付。显示正在运行的签名包版本，对照 Info.plist；`nsh.json` 此基点为 0.1.0。现有通用页只有应用 logo 与文字。链接以测试适配器核对目标即可，不必打开个人浏览器。 |
| 检查更新 | 按钮调用 checkUpdate(false)。fork 按架构通过配置的代理读取原版 master 中 latest-mac-arm64.yml 或 latest-mac.yml，并比较 manifest 版本与当前 APPVersion。新版本弹出取消/更新日志/下载新版；动作分别留在页面、打开固定 releases 或打开按版本拼出的 arm64 或 x64 DMG 链接。没有更新时手动反馈；失败时手动显示错误。自动检查单独由 Base 的 autoCheck 控制（默认 true），只有发现更新才提示。实际交互用 message box，仓库内同名 update.vue 并未承接这一按钮。 | 新版原生包目前无对应产品更新 route。发布渠道需明确目标应用、架构及版本；原版 manifest 和 DMG 属于 Electron 发行线。切勿用它们把原生包误报为可更新。在确定来源后，分别验证新版/相等/本地更高、失败、取消、日志/下载目标，没有安装动作。打开 About 本身仅请求本地版本。 |
| 反馈 | 用户点击“发送消息”才显示表单。邮箱和国家可空；国家可过滤清空，固定列表 248 项；正文长度按 JS 字符串单位 5 至 1024。未提交的正文保存在当次模块内存。确认后附版本，fork 加入 machineId，再按代理 POST 到 `https://api.one-env.com/api/app/feedback_app`。请求期间阻止重复发送；成功关闭并缓存邮箱、国家、sendTime，跨窗口重开按时间恢复 30 秒冷却；正文未写入该缓存。失败保留输入并复原可操作状态。 | 新版没有同功能投递接口，许可/GitHub 登录为另一业务。可以先用隔离传输验证草稿、取消、边界长度、重复、成功/失败和冷却；后续正式投递须明确服务授权及设备标识边界，不应在进入页签或取消时发送。原版 fork 会直接 console.log 数据，原生诊断应避免记录邮箱、正文及标识。 |
| 图标隐藏动作 | 五次点击触发，每次点击重置 800ms 计时。主进程实际打开 Electron DevTools 并在 Finder 定位系统临时目录的 flyenv-debug.log。 | 属于开发者诊断能力；可独立决定原生等价动作并验收。普通点击或打开信息页无此副作用，不能用应用日志页或任意文件选择视为已覆盖。 |

历史 4d7db707/c4cb598a 建立字体选项、实际枚举与预览；94291e9d 处理设置区域滚动。afe9faff 变更用户检查更新的交互；62d2e247 将 About 的感谢/仓库/支持文本切换为语言资源及回退；660efb6a 亦修正过官网链接。固定树未找到这两页的完整专属签名包回归。迁移正常窗口须验英文浅色与中文深色、宽窄可滚动、字体/主题真正生效、写入失败及重开。更新发布、真实外部反馈以及开发工具入口不能由静态 About 视图代替。

## 本轮原版执行证据

```sh
node tests/parity/verify-original-settings-ui-about.cjs /path/to/FlyEnv
```

macOS 15.0.1 arm64，本机 Node 与既有 esbuild/Vue，退出 0。脚本逐个读取固定 Git blob，执行原版 Font、EditorConfigMake、About SFC setup、App.checkAppVersionUpdate/feedback 及 FeedbackStore。验证了字体去重排序/拒绝、auto 及显式高对比、默认与自选代码字体；挂载只读本地版本、手动按钮、主页和五击/超时；两种 macOS manifest 及 DMG、三个版本比较结果、离线异常；反馈载荷、长度拒绝、失败重试、重复抑制、成功字段与重新载入的冷却。网络、机器标识、浏览器、定时器和存储接缝以合成夹具替代。此为固定代码的行为回归，真实字体渲染、实际签名版本显示、外部发布及反馈服务继续单独验收。
