# 原版快捷命令实窗基准

2026-12-16，macOS arm64。基准为 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。该插件由 `b4e114ba` 引入。按 `plugins/command-shortcuts/tests/controller.test.ts` 中首次读取、损坏数据、保存失败后重试及顺序持久化的场景选择状态。

[采集脚本](../../../../../../tests/parity/command-shortcuts-window/)从固定提交导出源码，沿用隔离 Electron 窗口和 Vite 配置。页面、侧栏条目、卡片、头像、弹窗、控制器、词典和共享样式均来自原版。外层仅挂载该项导航与内容区，不包含其他模块和公共操作。使用独立 HOME、非持久分区、禁止导航和外部请求的离屏窗口，关闭 Node 集成。读写、UUID 和侧栏上下文使用合成夹具。选择目录、打开路径、终端和运行预设均禁止，命令仅作为表单文本。没有执行 preset 或加载 fork 入口。

## 结果

[布局](shots/layout.jsonl)记录 CSS 像素尺寸、颜色、按钮和校验状态。[回执](shots/receipts.jsonl)保存排序前后合成目录及读写次数。每种语言均为 2 次读取、10 次成功写入、1 次失败写入、0 个页面错误。截图按窗口宽度等比输出 PNG。离线检查通过 36 张截图的 [SHA256](shots/sha256.txt)、唯一性、尺寸、状态和布局断言。

| 状态 | 英文浅色 1200×800 | 中文深色 900×800 |
| --- | --- | --- |
| 单列卡片 | [首卡 x294 y100 宽884](shots/original-en-1200-light-command-shortcuts-catalog.png) | [首卡 x59 y100 宽819](shots/original-zh-900-dark-command-shortcuts-catalog.png) |
| 文件夹 | [编辑](shots/original-en-1200-light-command-shortcuts-folder-edit.png) | [编辑](shots/original-zh-900-dark-command-shortcuts-folder-edit.png) |
| 多行命令 | [编辑](shots/original-en-1200-light-command-shortcuts-command-edit.png) | [编辑](shots/original-zh-900-dark-command-shortcuts-command-edit.png) |

两种宽度下卡片均高 432，间隔 16，内滚动区高 248，命令行高 56，间隔 8。文件夹和命令对话框分别宽 560 和 640，顶边均位于 y120。

每种语言的 18 个状态如下。

- `load-error` 初次读取版本无效，新增禁用。点击重试后返回 `no found`，显示 `empty`。
- `folder-new`、`folder-required`、`folder`、`folder-edit`、`save-error`。创建 Orchard，编辑时写失败保留表单，恢复写入后再次提交。错误文本来自夹具。
- `command-new`、`command-required`、`command`、`command-edit`。首次命令保留换行。
- `catalog` 在 Orchard 保存五条命令后新增空目录 Atlas。`command-delete`、`folder-delete` 均在确认框取消。
- `commands-scrolled`、`folders-scrolled` 分别滚动内、外层。`commands-reordered`、`folders-reordered` 依次通过原版控制器反转命令和目录，核对保存结果与命令归属。未模拟拖拽手势和拖动中样式。

## 复核

从仓库根运行。第一行只读取现有证据。重新采集需要相邻 FlyEnv 已安装的本地依赖及 macOS 图形会话。临时源码、构建缓存和窗口数据由脚本退出时回收。

```sh
python3 -B docs/v1/evidence/macos/original/command-shortcuts/verify.py
python3 -B tests/parity/command-shortcuts-window/probe.py
```
