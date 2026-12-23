# 工具箱资料查询前置审查

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。主线程先读取各原版 Module、Vue 模板、数据、事件和提交历史。独立 reviewer `json_review` 从同一固定版本单独调查，再与主线程逐项核对。四个入口经 Tools 的全量注册、Index.vue 动态页和收藏插槽加载。六张用户参考图均对应 Nginx。本包使用[固定原版实际 Vue 截图](../evidence/macos/original/reference-tools/)验证详情页。

| 行为 | 原版事实与适配 |
| --- | --- |
| tools.http-status-codes | HTTPStatusCodes 的五组 63 项依次为 4、10、9、29、11。默认分类与英文说明保持原样，标题跟随中英文。输入搜索聚焦，五个字段小写后双向包含，空白还原分类。404 命中一项，NOT FOUND 命中 302 与 404，WebDav 命中 102、207、208 并追加来源说明，无结果保留 Search results。保留 Vue 的滚动、搜索、组标题、卡片层次。 |
| tools.mime-types | MIMETypes 的两个独立搜索选择、结果标签和共 1015 项总表使用 mime-types 3.0.2 与 mime-db 1.54.0 的导出。反查 1239 个扩展名，保留重复后缀的原版首选类型。image/jpeg 对应 jpg/jpeg/jpe，js 反查 text/javascript。Rust 在首次打开时解析并缓存固定发布资源，新版用原生可搜索 Select 与虚拟化 DataTable。原版加载失败为空，页面重新打开可重试调用。 |
| tools.git-cheatsheet | 完整英文、越南文 Markdown，各 29 标题、78 代码块、90 可复制命令行。中文和其他无对应文档的 locale 回退英文。原版 CopyDocument 单行复制 trim 后原文，注释或空行没有按钮，成功后按行显示 Check 两秒，重复点击重置计时，组件卸载清理。NSH TextView 负责 Markdown 和代码高亮，按行放置原生按钮。V1 目前暴露 en、zh-CN 两个应用语言。 |
| tools.regex-cheatsheet | 固定英文 Markdown 包含 11 个标题、9 张表、含表头 59 行。正文可选，MDN、RegExplained 经系统打开。NSH TextView 保留表格和链接行为，标题沿原版语言键。 |

MIME 在 9b23eb56 从渲染器导入改为异步主进程 IPC，73d84072 加入 LazyRuntime 与非 eager import 的打包断言。原版 `scripts/main-process-lazy-bundle-test.ts` 最后保留于 043533fa，在 885e2c2b 删除。已静态核对该测试，未执行旧打包命令。新版用嵌入数据与 Rust 首次请求缓存替代运行时 Node 依赖。Git 在 94291e9d 修复滚动，2cf0a25f 增加越南语、逐行高亮和剪贴板。独立审查已执行原版 HTTP、MIME 数据探针及 Markdown 解析。

原版 1200×800 英文浅色详情 x563 y85，800×600 中文深色详情 x88 y85。搜索框高 30，MIME 下拉高 32，Git 按钮 30×24。新版在合法主窗尺寸内复验正常入口、滚动、键鼠、选择、复制及局部布局。原文正文与系统控件适配的差异由后审具体记录。

## 共享 Markdown

`/root/regex_pre` 从同一固定提交独立核对 `tools.git-cheatsheet`、正则备忘录、Skills 与 AI Memory 的 Markdown 调用链。前置核对通过。Git 与 Regex 共用原版 Slate 正文样式。Git 高亮采用 Shiki github-dark，首块由两条配置命令组成。用户确认所有 Markdown 代码块统一复制整块，包括注释和换行。Skills 与 AI Memory 沿用各自的链接和图片策略。

Branching 列表修正的独立前审通过。原版全局重置隐藏普通列表标记，Slate 列表和条目分别贡献 26 与 6 点缩进，代码栏后的留白为 24 点。共享组件保留 Markdown 任务列表复选框。
