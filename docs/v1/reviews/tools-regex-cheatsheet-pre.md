# 正则备忘录独立前审

独立 reviewer `/root/regex_pre` 从 `FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的注册、Vue、Markdown、共享 Tools 父级和历史独立调查，随后核对主线程的实窗差异与处置。结论 APPROVED。

| 行为 | 原版依据与处置 |
| --- | --- |
| tools.regex-cheatsheet | `RegexCheatsheet/Module.ts` 无平台分支，Development 索引 2，正常目录、首页卡片、搜索与标题收藏由 Tools 提供。SVG 与现有共享图标逐字一致。沿用现有正式入口、相邻顺序、收藏数据文件和标题插槽，复验目标操作。 |
| tools.regex-cheatsheet.document | `index.vue` 在固定标题下以 `p-3 pb-0` 留出 12 点边距，独立滚动。委托给 Markdown-it 的英文原文与现有 JSON 解码后一致，正文复用。AppKit 基线发现 NSH 0.8.1 只读成表头，表身变成段落。准许目标内适配表界，核对九张表、59 行、内联代码、空格、管道字符、标题及两层列表。 |
| tools.regex-cheatsheet.links | `ade8411f` 将外链从 Electron remote 迁移到 NodeFn 的 `shell_openExternal` IPC，`68962eea` 加入空 href 判断。正文点击无导航，末尾两条链接交给系统浏览器。复验目标 URL、键鼠及实际系统交接。 |

历史 `e3a3d0ff` 引入正文，`3e7b8558` 迁移 i18n 键，正文始终为英文。原版仓库未发现本工具的专门测试。已有[固定原版隔离实拍](../evidence/macos/original/reference-tools/)两档窗口和 URL 委托回执，本轮另读已运行的 FlyEnv 4.21.2 全窗口，确认目录、标题、首表和参考链接。原版 1200 点详情 x563 y85，正文 x575 y152，表宽 570；800 点分别为 x88 y85、x100 y152、645。首表高 442，列由每张表独立定宽。原版在更宽窗的 prose 上限为 65ch，首表不随整个工具面板无限拉伸。

共享搜索的原版自动完成、新版首页筛选，以及原版浮动 Tools 抽屉属于共同入口差异。当前目标通过主窗口进入，现有抽屉差异留在共享 Tools 范围。原版正文没有独立文件、页签、服务、进程、查询、编辑或异步任务，关闭详情即释放页面滚动和选择。收藏由共享 Tools 拥有。
