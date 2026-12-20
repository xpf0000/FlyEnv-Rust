# Regex Tester · macOS 15.0.1 arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 b536c5d548ab3e3c807bbe5a8197c83370374b77（main ahead 48，原版 master clean）。目标代码及探针 35339c9eed46222fc3635ca80a56b743fdf1d62c。工作区沿用入场已修改的 Tools 外框、收藏译名、主题与图标等，提交只取本目标增量。以实际工作树运行，非干净 checkout 或发行包。每例独立临时根，NSH 0.8.1 开发宿主 App.tsx build 1，拒绝热重载。改动若影响外框或图示，分别复核对应项目。

## 原版与应用

- python3 -B tests/parity/original-renderer/tools-regex-probe.py 返回 0。固定 Vue Tools、Element Plus、生产语言提供器与隔离 Electron，外围导航由 padding 模拟，目录仅注入目标，参见 [坐标](original/renderer.log)。[浅色](original/original-tools-regex-1280-en-light-default.png) / [深色](original/original-tools-regex-800-zh-dark-default.png)。
- python3 -B tests/ui/verify-regex-tester.py 后分别传 wide、narrow、controls、session、diagram、long。六例均返回 0，以下均有效。实窗控制用 NSH attach，组合输入由 compose 驱动，未测实体输入法。
- R1.1 wide/narrow/session 侧树在 Regex Cheatsheet 后，或中文窄窗搜索 regex-tester 进卡片。R1.2 收藏 → Home → 收藏重开保留式和匹配，退出同根再开收藏仍在、两框空，临时标记不入数据根或日志。R1.3 [1280×800](app-1280-default.png) / [800×800](app-800-default.png) 标题、四卡、开关 3+3；两框 x=596/121，宽 608/603，y=261、464，高 73、115 与原版一致。R1.4 [controls](app-1280-controls.png) 组合、键入、粘贴、i 与 g 点击使 AB AB 的第二行出现后消失，拖动增高、悬停 v 出提示。
- R2.1 / R3.1 同式 (ab)(12)、同文 ab12 ab12。滚底核实 0、5 两行，捕获 0–2、2–4、5–7、7–9，样例 ab12，两个组。1280 [原](original/original-tools-regex-1280-en-light-bottom.png) / [新](app-1280-bottom.png)，800 [原](original/original-tools-regex-800-zh-dark-bottom.png) / [新](app-800-bottom.png)。NSH 表格行距、警告图标、图线和色彩有差别。R2.4 wide 输入 [ 清表、报错，ab 恢复第二行，[原](original/original-tools-regex-1280-en-light-invalid.png) / [新](app-1280-invalid.png)。引擎错误后缀不同，保留 Invalid regex 前缀。
- R3.2 [diagram](app-1280-branch.png) 分支、重复、可选、组与数字，R3.3 [long](app-1280-long.png) 横滚至组 8 和 lazy 尾节点。原 @regexper/parser 配合 render/lib/extensions 对命名组、后顾解析失败，新图同样独立留空，匹配仍可用。原 DOM SVG 改用 ret 语法树和 Canvas，非像素复制，未穷举语法。

## 逻辑检查与复测

按 README 在当前 shell 优先使用 ~/.cargo/bin 和 ~/.local/bin。初次运行时 MacPorts rustc 1.86 无法编译，切换已有 rustup 1.100.1 后 d/v 探针通过。nsh test tests/ui/RegexTester.test.tsx --target macos 返回 0，R2.1–3、R3.1–2 五测通过，覆盖命名和数字组、emoji、无 g、空匹配、未参与捕获、所有开关、无旗标校验、样例和分支。样例沿用原依赖，65536 次展开或字符上限，超限单独清空。同步 RegExp 沿用原版，病态回溯或极大匹配列表仍可能使界面迟滞。

R3.3 的 nsh test tests/ui/RegexDiagram.test.tsx --target macos 首测 a+? 高 170 而非 110，ret 将后缀另作可选层。Diagram.ts 合并嵌套量词、拒绝 a** 后只重测该文件，返回 0；long 为修复后冻结应用检查。其他样例不走嵌套分支，复用修复前证据。无 Rust、wire、系统服务、文件或公共组件实现变动。

离线依赖来自同一原版 node_modules，randexp 0.5.3、ret 0.2.2、drange 1.1.1，LICENSE 随附。在原版目录复建 randexp.js 用下列命令输出重定向到目标文件。

```sh
echo 'import RandExp from "randexp"; import parse from "ret"; export { RandExp, parse }' | node_modules/.bin/esbuild --bundle --format=esm --minify-whitespace
```

nsh check、../FlyEnv/node_modules/.bin/tsc --noEmit、python3 scripts/check-architecture.py 及 --runtime、--self-test 通过。仅 L1，不涉及其他工具的工程回归。

## R3.2 后审修复与冻结

a39c8524b3077388a45dc648a7f1c6e8b7643d8e 仅影响字符类图签，外框工作树 Git blob 前缀为 Module.tsx a3e584c0、lang.ts 49dd0e01、icons.ts 3213816e、tokens.json 2cd111f1。nsh test tests/ui/RegexClass.test.tsx --target macos 首测返回 1，三个字面字符误作 digit、嵌套类误作 [digita]。Diagram.ts 按完整节点识别简写并转义字面字符，原命令复测返回 0，九个标签含普通数字范围。tsc 首报测试桩 TS2352，仅补齐部分 Canvas 类型声明后 --noEmit 返回 0，运行语义未变。

python3 -B tests/ui/verify-regex-tester.py classes 返回 0，App.tsx build 1，同一隔离环境。键入 old、Mod+A 选中、粘贴 `[0\-9][\da][0-9]`，文本 `-a5 4a5`，只匹配首项，滚底见[三个不同标签](app-1280-classes.png)。分支图中的 [0-9] 标签由此重新覆盖，其他非字符类证据继续有效。R3.2 的判据以此次复核为准。
