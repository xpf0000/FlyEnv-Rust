# HTTP、MIME、Git 与 Regex 参考工具 macOS 证据

固定原版 Vue/Element Plus 夹具通过数据和典型交互断言，在 1200 点英文浅色及 800 点中文深色留下截图。这些图使用真实原版组件，桌面外壳和系统端口由隔离适配器提供。[原版复跑命令和截图](original/reference-tools/README.md)

macOS arm64 普通入口两次运行以下命令。1200×800 英文浅色均通过 HTTP 全表、WebDav 102/207/208、无匹配与清空，以及 MIME 双向搜索、实际选择与结果显隐。Git 页面和逐行按钮可见，两次均在自动化定位第一个复制按钮时超时，退出码为 1。剪贴板与 Regex 后续步骤未执行，800 点新版尚未运行。[新版原生截图](tools-references/)

```sh
PATH="$HOME/.cargo/bin:$PATH" python3 -B tests/ui/verify-tools-reference.py --width 1200 --screenshots-dir /tmp/flyenv-reference-checkpoint
```

`cargo test --locked -p flyenv-tools --lib` 在 macOS arm64 通过 15 项，包含 MIME 的 1015 个类型对应列表、1239 个扩展及首选类型校验。原版包数据的两份 MIT 许可已通过 `collect_notices` 真实输出逐字节核对，最终 macOS ZIP 待重建和复验。独立后审发现 MIME 多行扩展在固定行高下裁切，以及 Git 代码对比度和行高差异。[独立后审](../../reviews/tools-references-post.md)

## 共享 Markdown 复验

原版固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Git 使用 Markdown-it、Slate prose 和 Shiki github-dark。新版由共享 `Markdown` 处理正文、表格、代码块与复制。Git 随应用携带用原版 Shiki 生成的着色数据，可运行 `node scripts/generate-git-memo-highlights.mjs ../FlyEnv` 重建。用户确认每个代码块保留一个复制按钮，复制完整正文含注释、缩进和换行。

macOS arm64 的 1200×800 英文浅色和 800×600 中文深色正式入口均通过。与原版首块同为 y244、高 64 点，复制按钮为 30×24 点，下方少量正文间距有原生排版差异。英文、越南文各 78 块的源码和着色文本通过逐块核对。正则两档窗口复验滚动、收藏重启与链接角色，隔离链接夹具验到目标 URL。[1200 点原版](original/reference-tools/original-reference-git-1200-en-light-initial.png) · [1200 点新版](tools-references/git-1200-en-light-shared-markdown.png) · [800 点原版](original/reference-tools/original-reference-git-800-zh-dark-initial.png) · [800 点新版](tools-references/git-800-zh-dark-shared-markdown.png)

```sh
python3 tests/ui/verify-tools-reference.py --width 1200 --screenshots-dir OUTPUT
python3 tests/ui/verify-tools-reference.py --width 800 --screenshots-dir OUTPUT
python3 tests/ui/verify-tools-regex-cheatsheet.py --width 1200 --screenshots-dir OUTPUT
python3 tests/ui/verify-tools-regex-cheatsheet.py --width 800 --screenshots-dir OUTPUT
python3 tests/ui/verify-tools-regex-cheatsheet.py --width 1200 --link-fixture-only --screenshots-dir OUTPUT
FLYENV_POC_HOME="$(mktemp -d)" nsh test tests/ui/Markdown.test.tsx --target macos
```

Markdown 四项测试覆盖表格、嵌套 fence、纯文本链接和图片、原始 HTML、Git 两份文档及双行和带注释三行命令复制。Skills 的三项状态测试通过。Skills 与 AI Memory 的实际预览窗口、Skills 的 VitePress 扩展以及 Windows、Linux 尚待逐项对照。独立前后审见[前置核对](../../reviews/tools-references-pre.md#共享-markdown)及[后置核对](../../reviews/tools-references-post.md#共享-markdown)。

真实系统剪贴板逐字核对了 Git 首个代码块的两条命令，并恢复测试前各剪贴板表示。首次运行的独立截图步骤在构建锁等待时超时，合并到同一次窗口驱动请求后复跑退出码为 0。[复制成功截图](tools-references/git-1200-en-light-shared-markdown-copied.png)

```sh
export FLYENV_EXPECTED_CLIPBOARD='git config --global user.name "[name]"
git config --global user.email "[email]"'
swift tests/ui/verify-tools-regex-clipboard.swift python3 tests/ui/verify-tools-reference.py --width 1200 --git-copy-only
```

## Markdown 列表对照

原版 Git 备忘录 Branching 一节的条目标记隐藏，条目标题和代码块同样缩进 32 点。标题的 28 点行框紧接代码块，块底到下一项为 24 点。共享 Markdown 的普通列表采用这些尺寸，正则备忘录的参考链接按原版每 36 点排列，并保留键盘焦点及链接回调。Markdown 任务列表保留复选框。

macOS arm64 正式入口在两档窗口均通过尺寸断言。独立后审对照截图确认前两项的左缘一致，上缘差约 0.5 点。Switch 条目的斜体注释使用原生字体，三行代码块比原版约高 4 点。[1200 点原版](original/reference-tools/original-reference-git-1200-en-light-branching.png) · [1200 点新版](tools-references/git-1200-en-light-branching.png) · [800 点原版](original/reference-tools/original-reference-git-800-zh-dark-branching.png) · [800 点新版](tools-references/git-800-zh-dark-branching.png)

```sh
python3 tests/parity/original-renderer/reference-tools-probe.py --screenshots-dir OUTPUT
python3 tests/ui/verify-tools-reference.py --width 1200 --git-branching-only --screenshots-dir OUTPUT
python3 tests/ui/verify-tools-reference.py --width 800 --git-branching-only --screenshots-dir OUTPUT
python3 tests/ui/verify-tools-regex-cheatsheet.py --width 1200 --link-fixture-only --screenshots-dir OUTPUT
FLYENV_POC_HOME="$(mktemp -d)" nsh test tests/ui/Markdown.test.tsx --target macos
```
