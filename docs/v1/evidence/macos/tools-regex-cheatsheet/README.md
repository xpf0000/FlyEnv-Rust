# 正则备忘录 macOS 验收证据

2026-12-19 至 2026-12-20，macOS 15.0.1 (24A348) arm64，AppKit 2×，NSH 0.8.1 (98b97b1)，Rust 1.100.1。开发宿主使用独立数据根，按一次启动一个构建运行。固定原版为 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。另在原版已打开的 FlyEnv 4.21.2 窗口核对了中文标题、英文正文、目录和参考链接。

## 同状态对照

| 窗口 | 原版 Electron | 新版 AppKit |
| --- | --- | --- |
| 1200×800 英文浅色，目录展开 | [首屏](../original/reference-tools/original-reference-regex-1200-en-light-initial.png) · [参考链接](../original/reference-tools/original-reference-regex-1200-en-light-references.png) | [首屏](regex-1200-en-light-initial.png) · [参考链接](regex-1200-en-light-references.png) |
| 800×600 中文深色，目录折叠 | [首屏](../original/reference-tools/original-reference-regex-800-zh-dark-initial.png) · [参考链接](../original/reference-tools/original-reference-regex-800-zh-dark-references.png) | [首屏](regex-800-zh-dark-initial.png) · [参考链接](regex-800-zh-dark-references.png) |
| 1519×800 英文浅色 | 原版 prose 65ch 上限 | [正文宽度止于 655 点](regex-1519-en-light-initial.png) |

新版首屏滚动区在 1200 点为 x575、y152、570×619，在 800 点为 x100、y152、645×419，与[原版布局记录](../original/reference-tools/layout.jsonl)一致。首表列独立排版，1200 点第二列从 x772.5 开始，原版 x771.5。新版原生表格分隔线、列表圆点和行距有所差异，行内代码由等宽字与颜色标识。原版 CSS 装饰性反引号无需复制到剪贴板。正文选择范围至 References and tools 标题，末尾两个链接为独立可聚焦控件，因此与原版整个 article 的选区范围有差异。800 点首表右列约右移 14 点，表头和首行较原版低 4–6 点。新版参考链接截图在验证收藏后取得，标题栏星标为已收藏态。正文拖选和键盘焦点见[选择](regex-1200-en-light-selection.png)与[链接焦点](regex-1200-en-light-link-focus.png)。

## 实测记录

| 断言 | 等级与实际结果 |
| --- | --- |
| REGEX-NAV | 800/1200 点 AppKit。正常侧栏进入 Tools，按当前语言搜索到唯一卡片，从首页进入，在工具目录找到当前条目。宽窗目录展开，窄窗通过目录开关查看选中条目。 |
| REGEX-FAVORITE | 800/1200 点 AppKit。标题收藏后回首页，从收藏入口打开同一页，目录选中态同步。 |
| REGEX-PERSIST | 800/1200 点 AppKit 与隔离磁盘。关闭宿主后读取 `tools/app.tools.json` 的 `like`，得到 `["regex-cheatsheet"]`。同根重启后打开并取消收藏，首页条目消失，文件读回 `[]`。 |
| REGEX-ROWS | NSH 静态文档表结构断言及 AppKit 两档窗口。9 张表各有两列、50 条数据行，保留单一空格、`|`、`foo|bar` 与反向引用。实窗首表连续两条数据行同列，间距 41 点。 |
| REGEX-DOCUMENT | 正文源字节 SHA-256 `6e27280ad2a5d0c56a963f81fe117238138ac91a156c7e371ab95ccbbdd15b6c`。原版 Markdown 与当前 JSON 解码后相同，断言 11 个标题、8 个列表节点和两个固定 URI。实窗中文标题保留英文正文。 |
| REGEX-SCROLL | 800/1200 点 AppKit。滚动在详情内发生，固定标题持续可见。两个链接位于滚动区内，从首页重进恢复顶部。1519 点另测正文最大宽度。 |
| REGEX-SELECT-COPY | 1200×800 前景 AppKit 拖选长描述并 Cmd+C，Swift 通过 NSPasteboard 读取实际系统数据，变更计数改变且纯文本含 carriage，退出码 0。恢复原剪贴板所有 item/type 表示。截图可见选择高亮。 |
| REGEX-LINK-ROLE | 800/1200 点 AppKit。MDN、RegExplained 各有唯一的原生 `link` 角色。1200 点通过 Tab 看到焦点环，并用 Return 激活 RegExplained。 |
| REGEX-NONLINK | 2026-12-20 AppKit fixture，正文 x0 拖动后 URL 列表为空。从搜索框焦点 Tab 至 RegExplained 后 Return，再鼠标点击 MDN，采集到依次匹配的两个完整原版 URI，1/1 通过，退出码 0。 |
| REGEX-OPEN-OS | 从 1200 点正式 AppKit 页面点击 MDN 和 RegExplained，分别产生 Chrome 新标签。MDN 到达配置的英文文档 URL。RegExplained 从原版 URL `https://leaverou.github.io/regexplained/` 发起，Chrome 显示重定向终点 `https://projects.verou.me/regexplained/`。Return 再次产生 RegExplained 标签。 |

## 复现与范围

```sh
export PATH="$HOME/.cargo/bin:$PATH"
nsh check
nsh build App.tsx --out /tmp/flyenv-regex-nsh-build
nsh test tests/ui/RegexCheatsheet.test.tsx --target macos --filter "keeps"
python3 tests/ui/verify-tools-regex-cheatsheet.py --width 1200 --screenshots-dir /tmp/flyenv-regex-evidence --link-fixture-only
python3 tests/ui/verify-tools-regex-cheatsheet.py --width 1200 --screenshots-dir /tmp/flyenv-regex-evidence
python3 tests/ui/verify-tools-regex-cheatsheet.py --width 800 --screenshots-dir /tmp/flyenv-regex-evidence
swift tests/ui/verify-tools-regex-clipboard.swift python3 tests/ui/verify-tools-regex-cheatsheet.py --width 1200 --screenshots-dir /tmp/flyenv-regex-evidence --copy-only
python3 scripts/check-architecture.py
python3 scripts/check-migration.py --self-test
```

附加 `--pause-for-browser` 可在实际页面与系统默认浏览器间核对跳转。两档截图使用工作区已有 Tools 外壳变更，验证时的 `Module.tsx` blob 为 `e295d3b8b974dd9ac9b97c6befadb9ef91fcd424`，主题 tokens blob 为 `2cd111f10cc39dc41bcd98e6359179515c985345`。本次本地提交的目标源码 `Cheatsheets.tsx` blob 为 `394bcd48bf5fb93fbe4395acb8b75736a0e97431`，复用正文 blob 为 `f90b9c700f1486117cfb0dba0bbb1714133caaa1`。先前的共享外壳可用 `--previous-tools-shell` 执行工作流，布局断言使用该外壳的滚动区尺寸。

历史合并探针在 Git 工具处失败，未运行到正则。初轮新宿主发现表身坍缩后只复测正则内容和布局。早期收藏探针在已通过的 UI 操作后读错关联字段，改用实际 `like` 后补验读回。NSH 类型检查发现空 href 过滤回调无法推导链接类型，补充类型谓词后通过。背景 fixture 的 app.clipboard() 未反映 AppKit 自身的系统选区复制，改为前景宿主读取 NSPasteboard 实测通过。fixture 首次在鼠标 MDN 后按固定次数 Tab，采集到 MDN 单条 URL，改为从搜索焦点先键盘激活 RegExplained 再鼠标点击 MDN。一次隔离复测因 HOME 被清除且缺少 FLYENV_POC_HOME 在应用入口失败，补上独立数据根与 Tools 显隐后，定向链接断言 1/1 通过。两个静态文档测试在之前同代码 AppKit 测试中均独立通过。PNG 与实际跳转证据的渲染逻辑与该类型谓词修订一致。构建期间使用 PATH 中的 Rust 1.100.1，绝对路径中的其他 Rust 1.86.0 无法编译项目依赖。

目标源码在类型谓词修复后通过 nsh check。最终 2026-12-20 重新构建 App.tsx 成功，`bundle.nshc` SHA-256 为 `565c7e840711de58f0955eb7d13f3eb67ea85cd16afbf67280a9003e147bbf4a`。最终迁移门禁及架构门禁通过。Windows、Linux 本轮未运行。验证使用本地开发宿主与标准页面入口。共享 Tools 浮动抽屉、发布包和部署属于独立范围。
