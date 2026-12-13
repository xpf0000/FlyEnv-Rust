# macOS 原版新建项目 · NodeJS、Python、Go

固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。在两种原版允许的窗口尺寸回放 Electron renderer。左侧栏保留原版宽度并留空，未挂载的其他业务页签用空组件代替。模块入口、Host/CreateProject/new.vue、三个语言画廊、创建表单和 XTerm 使用原版源码。站点选择器从同一窗口直接调用 AsyncComponentShow，背景停在 Go 新建项目。此探针不验证站点更多菜单的点击路径。

在仓库根运行 `python3 -B tests/parity/original-renderer/language-create-probe.py --original-checkout ../FlyEnv --screenshots-dir "$out"`，将 `out` 设为私有临时目录。依赖原版已有 Electron 和 node_modules，使用临时源码归档、APFS 副本、独立 HOME、应用数据和缓存。Electron 会话只允许本地构建输出和内嵌资源。目录选择器、已安装版本、外链、Finder、终端 IPC 全部为可追踪替身，不运行脚手架或软件安装。测试宿主禁用 GPU，XTerm 降级渲染，页面仍真实显示输出。截图坐标采用逻辑像素。

[原版 DOM、状态转换、命令和目录回传记录](language-create-renderer.log)

| 语言与窗口 | 模块 | 搜索 | 表单 | 运行时列表 | 运行 | 完成 | 站点分段 |
|---|---|---|---|---|---|---|---|
| 英文浅色 1200×800 NodeJS | [画廊](original-en-node-create.png) | [联想](original-en-node-create-search.png) | [默认](original-en-node-create-form.png) | [选项](original-en-node-create-runtime.png) | [终端](original-en-node-create-running.png) | [确定](original-en-node-create-created.png) | [继承](original-en-node-create-host.png) |
| 英文浅色 1200×800 Python | [画廊](original-en-python-create.png) | [联想](original-en-python-create-search.png) | [默认](original-en-python-create-form.png) | [选项](original-en-python-create-runtime.png) | [终端](original-en-python-create-running.png) | [确定](original-en-python-create-created.png) | [继承](original-en-python-create-host.png) |
| 英文浅色 1200×800 Go | [画廊](original-en-golang-create.png) | [联想](original-en-golang-create-search.png) | [默认](original-en-golang-create-form.png) | [选项](original-en-golang-create-runtime.png) | [终端](original-en-golang-create-running.png) | [确定](original-en-golang-create-created.png) | [继承](original-en-golang-create-host.png) |
| 中文深色 900×800 NodeJS | [画廊](original-zh-node-create.png) | [联想](original-zh-node-create-search.png) | [默认](original-zh-node-create-form.png) | [选项](original-zh-node-create-runtime.png) | [终端](original-zh-node-create-running.png) | [确定](original-zh-node-create-created.png) | [继承](original-zh-node-create-host.png) |
| 中文深色 900×800 Python | [画廊](original-zh-python-create.png) | [联想](original-zh-python-create-search.png) | [默认](original-zh-python-create-form.png) | [选项](original-zh-python-create-runtime.png) | [终端](original-zh-python-create-running.png) | [确定](original-zh-python-create-created.png) | [继承](original-zh-python-create-host.png) |
| 中文深色 900×800 Go | [画廊](original-zh-golang-create.png) | [联想](original-zh-golang-create-search.png) | [默认](original-zh-golang-create-form.png) | [选项](original-zh-golang-create-runtime.png) | [终端](original-zh-golang-create-running.png) | [确定](original-zh-golang-create-created.png) | [继承](original-zh-golang-create-host.png) |

## 原版实测

- 两种尺寸各 21 张截图，图像倍率 2。NodeJS 新建项目是 .npmrc 后的第五项，Python 和 Go 均为第四项。Go 第五项为 GVM。模块卡片左上角分别为 (294,78)、(59,78)，宽 884、819。搜索左上角为 (327,111)、(92,111)。首组标题 y=192，高 49，首卡 y=249，宽 393、360.5，高 104。
- 画廊数量依次 13、13、10。输入 v 时联想按声明顺序 Vue、VitePress、Svelte，列表为 Svelte、VitePress、Vue。uv 显示 U 组的 uv (Modern Manager)，Gin 1 反向匹配 Gin。点击悬停外链只请求打开官网，VitePress 为 https://vitepress.dev/。
- 三种语言创建表单均水平居中，y=120，宽 600，高 346.5。目录区域左距 46，y=221.5，508×42。运行时、框架版本左距 330，y=298.5、345.5，均为 224×32。页脚按钮 y=418.5，高 32。运行时下拉含环境、首项、禁用安装行。中文 Go 浮层因宽度 447.1 可置于控件左侧，实测 x=19.9、首行 y=263.5。其余弹出在下方，首行 y=349.5，每行 34。
- Node 已缓存不重复请求，Python、Go 首次各拉取一次。默认选首条安装及 latest，提交值为 *，未选目录时确定禁用，目录选择器支持创建和显示隐藏项。三种运行时均前置所选程序目录并继承代理，指定 Node 还传递 npm_config_prefix 和 npm_config_cache。站点侧切至环境 Node 后不再添加这三项。VitePress、Flask、Go (Standard) 各自原始参数顺序可查日志。
- 运行与成功始终保留 75% 宽高，分别为 900×600、675×600，y=120。终端 y=181.5，高 456，宽 848、623。按钮 y=658.5，成功只剩确定。运行时关闭并重开只发一次请求。成功点确定仅打开所选目录，目录保留。原版终端参数中 reportExitCode 为 false，脚本尾部明确退出 0，本记录不能证明命令实际成功。
- 站点侧选择器初次 PHP，依次切换 NodeJS、Python、Go，继承各自模块搜索。选择器 600×582，y=120，搜索左距 26，y=181，宽 548，卡片 y=319，258×104。站点侧 Node 运行中取消请求停止并回到原表单，再次取消只关内层。站点侧 Go 确认完成只打开目录，未触发 onMakeHost，外层仍显示，重开仍为 Go。
