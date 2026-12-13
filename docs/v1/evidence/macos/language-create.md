# macOS NodeJS、Python、Go 新建项目

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，macOS arm64。[迁移清单](../../modules/language-create.md) · [原版 42 张图、尺寸、终端与历史](original/language-create/measurements.md) · [独立复核](../../reviews/language-create-post.md)

## 正式应用

`python3 -B tests/ui/verify-language-create.py --node "$NODE" --go "$GO" --python "$PYTHON" --screenshots-dir "$out"`。参数是三种程序的绝对路径，测试令其优先进入隔离 PATH。使用私有 HOME、缓存和空包目录，通过 App.tsx 进入各模块，搜索模板，核对默认项的完整程序路径、latest 和无目录禁用。经 Site 的更多菜单进入，初始 PHP，三个语言同步搜索和表单，关闭重开保留 Go，站点及项目清单不变。

| 版本 | 正式页 | 真实扫描 | 站点 |
|---|---|---|---|
| Node 24.14.0 | [新建项目](language-create/app-node.png) | [VitePress](language-create/app-node-versions.png) | [共享搜索](language-create/app-node-picker.png) |
| Python 3.15.3 | [新建项目](language-create/app-python.png) | [Flask](language-create/app-python-versions.png) | [共享搜索](language-create/app-python-picker.png) |
| Go 1.24.5 | [新建项目](language-create/app-golang.png) | [Go (Standard)](language-create/app-golang-versions.png) | [共享搜索](language-create/app-golang-picker.png) |

Python 第四项，Go 第四项且后接 GVM。本批 Node 正式页第三项，缺 Version 和 .npmrc，须在这两页完成后重新核对顺序。没有为了对齐顺序而展示不可用标签。

## 组件同状态对照

`nsh test tests/ui/LanguageCreate.test.tsx --target macos`，在私有 FLYENV_POC_HOME 和 FLYENV_DATA_ROOT 运行。截图时将测试源码中的 screenshots 指向临时目录。LanguageCreateProbe 与原版对照宿主一样保留侧边栏空位和邻接标签。使用正式画廊、表单、终端、会话和站点分段组件，替换已装数据、目录选择、下载命令、PTY 传输、网址和 Finder。入口顺序以上表为准。

| 窗口及模块 | 初始 | 搜索 | 表单 | 版本 | 运行 | 成功 | 站点 |
|---|---|---|---|---|---|---|---|
| 1200×800 明 node | [列表](language-create/en-node-create.png) | [search](language-create/en-node-create-search.png) | [form](language-create/en-node-create-form.png) | [runtime](language-create/en-node-create-runtime.png) | [running](language-create/en-node-create-running.png) | [created](language-create/en-node-create-created.png) | [host](language-create/en-node-create-host.png) |
| 1200×800 明 python | [列表](language-create/en-python-create.png) | [search](language-create/en-python-create-search.png) | [form](language-create/en-python-create-form.png) | [runtime](language-create/en-python-create-runtime.png) | [running](language-create/en-python-create-running.png) | [created](language-create/en-python-create-created.png) | [host](language-create/en-python-create-host.png) |
| 1200×800 明 golang | [列表](language-create/en-golang-create.png) | [search](language-create/en-golang-create-search.png) | [form](language-create/en-golang-create-form.png) | [runtime](language-create/en-golang-create-runtime.png) | [running](language-create/en-golang-create-running.png) | [created](language-create/en-golang-create-created.png) | [host](language-create/en-golang-create-host.png) |
| 900×800 暗 node | [列表](language-create/zh-node-create.png) | [search](language-create/zh-node-create-search.png) | [form](language-create/zh-node-create-form.png) | [runtime](language-create/zh-node-create-runtime.png) | [running](language-create/zh-node-create-running.png) | [created](language-create/zh-node-create-created.png) | [host](language-create/zh-node-create-host.png) |
| 900×800 暗 python | [列表](language-create/zh-python-create.png) | [search](language-create/zh-python-create-search.png) | [form](language-create/zh-python-create-form.png) | [runtime](language-create/zh-python-create-runtime.png) | [running](language-create/zh-python-create-running.png) | [created](language-create/zh-python-create-created.png) | [host](language-create/zh-python-create-host.png) |
| 900×800 暗 golang | [列表](language-create/zh-golang-create.png) | [search](language-create/zh-golang-create-search.png) | [form](language-create/zh-golang-create-form.png) | [runtime](language-create/zh-golang-create-runtime.png) | [running](language-create/zh-golang-create-running.png) | [created](language-create/zh-golang-create-created.png) | [host](language-create/zh-golang-create-host.png) |

首卡 y=249、高 104，两列间距 16，英文宽 393、中文宽 360.5。表单高 346.5。终端顶点 181.5、高 456，完成保留宽度。运行中标题关闭后重新进入不二次启动，站点入口触发同一语言所有者，取消先退回表单。只有成功后确定才请求 Finder。系统环境、卸载运行时、uv 安装授权拒绝和接受均以替身验证。菜单按可用空间定位，字宽估算、系统选中颜色、滚动条与 Element Plus 略有差异。

## Rust 和命令边界

- `node --experimental-transform-types tests/architecture/language-templates.mjs` 从固定原版只读导入三个模板文件，对照名称、顺序、框架版本、网址和所有步骤。固定命令由 Rust 读取，不接受前端命令串。Go 源文件保留引号，脚本与源码内容分开传递。
- `cargo test --locked --offline -p flyenv-application --test language_create -- --nocapture` 在真实 PTY 配合隔离命令替身跑 13、13、10 个模板及三种系统分支。覆盖目录含空格与特殊字符、路径与缓存、工具选择、在途重挂、输入和尺寸、取消、非零退出、只读目录、拒绝文件覆盖、链接和运行时替换。Flask 清除 CDPATH 和 shell 启动环境，Go 和 uv 在工具有输出但退出 19 时停止。未联网或安装依赖。
- `FLYENV_TEST_GO="$GO" cargo test --locked --offline -p flyenv-application --test language_create -- --ignored --nocapture` 私有 HOME 下真实 Go 1.24.5 运行 go mod init，检查 go.mod 和 main.go。未编译软件。
- `node --experimental-transform-types tests/architecture/php-create.mjs` 复用控制器的断线、终局、取消和重试。输入、输出或调整尺寸异常叠加成功回执，展示警告且不再运行命令。

尚未验证系统面板隐藏文件和新建目录、成功后真实 Finder 操作、外部安装、应用代理设置联动。以上不等于在线创建或系统集成通过。

## 公共回归

- 私有根下 `cargo test --locked --offline` 逐测试程序取最外层结果，420 通过、0 失败、98 忽略。子进程的重复回显未累加。变更涉及的五个 Rust 包 Clippy 全目标拒绝警告通过，cargo fmt、架构自测与运行时、wire 自测 63 种 DTO 或枚举及 190 种模块方法通过。
- App.tsx 的 NSH 检查、项目 TypeScript 和 scheduling、site-state、php-ini、php-visibility、php-extensions、homebrew-updates、node-project-documents、node-project-runs 回归通过。PHP 组件两种语言均通过。首次站点回执夹具在关闭选择器后错误地模拟可见内层。改为从站点模拟时一并恢复外层，再断言建站时已关闭。verify-php-create.py 重跑通过 Laravel、PHP 默认、站点保存、清除规则和静态确认。
- ohmyrust audit --json 返回 2，与此前同为 91 错误、69 警告。组合根篇幅从 956 增至 985 行，另有既存 clone 计数告警。未做无关重构。
