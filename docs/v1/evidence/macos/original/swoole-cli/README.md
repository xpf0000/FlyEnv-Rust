# Swoole CLI 原版与官方预编译包

从仓库根执行 `node docs/v1/evidence/macos/original/swoole-cli/original-assertions.cjs ../FlyEnv`。固定版本的 [14 个断言](original-assertions.txt) 覆盖六个预设、路径、推断与版本解析。

按 [官方资产记录](macos-asset-metadata.tsv) 下载两份 macOS arm64 归档，核对 SHA256 后用 tar 单独解出 swoole-cli，在隔离 HOME 下运行 --ri swoole 和 -v。

- 6.2.5 的 SHA256 与 GitHub 一致，Mach-O arm64，LC_BUILD_VERSION 最低 12.0。macOS 15.0.1 上两次命令均因系统 libSystem 缺少 _strchrnul 而由 dyld 终止。实际安装验收须保留该失败。
- 5.1.8 的 SHA256 与 GitHub 一致。--ri swoole 退出 0，包含 Swoole => enabled 和 Version => 5.1.8。-v 退出 0，输出 Swoole 5.1.8 (cli)。以上为直接调用官方二进制的证据，应用安装和项目启动另验。

## Swoole CLI 原版 macOS 视觉基准

固定 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。隔离宿主挂载原版 Vue、Element Plus、SCSS/Tailwind、本地词典和 Swoole CLI 侧栏组件。以完全相同的 [内存数据](fixture.json) 拍摄英文浅色 1200 × 800 和中文深色 900 × 800，各 7 张。截图为 Retina 2× PNG。

| 状态 | 英文浅色 | 中文深色 |
| --- | --- | --- |
| 项目空态 | [截图](shots/original-en-1200-light-projects-empty.png) | [截图](shots/original-zh-900-dark-projects-empty.png) |
| 一个运行、一个停止的项目 | [截图](shots/original-en-1200-light-projects.png) | [截图](shots/original-zh-900-dark-projects.png) |
| 添加项目 | [截图](shots/original-en-1200-light-project-add.png) | [截图](shots/original-zh-900-dark-project-add.png) |
| 编辑项目上半 | [截图](shots/original-en-1200-light-project-edit.png) | [截图](shots/original-zh-900-dark-project-edit.png) |
| 编辑项目滚动到底 | [截图](shots/original-en-1200-light-project-edit-lower.png) | [截图](shots/original-zh-900-dark-project-edit-lower.png) |
| Service 两个可用与一个探测失败 | [截图](shots/original-en-1200-light-service.png) | [截图](shots/original-zh-900-dark-service.png) |
| Static 两个已装与一个可安装 | [截图](shots/original-en-1200-light-static.png) | [截图](shots/original-zh-900-dark-static.png) |

[断言通过记录](shots/renderer.log) · [布局 DOM 读数](shots/layout.jsonl) · [复拍记录](shots/replay.log) · [原始 PNG SHA256](shots/sha256.txt)

## 原版界面差异

- 英文页签和卡头呈现 `Swoole CLI Project` 单数，中文为 `Swoole CLI 项目`。第三个页签英文 `Version`、中文 `版本管理`。英文和中文的来源控件均保留 `Static`；标题旁是上游链接，最右为刷新。
- 英文窗口展开侧栏 280 逻辑点，中文 900 窗口低于原版的 960 点折叠阈值，收至 45 点。展开的项目聚合开关在空态禁用，有运行项目时为绿色。侧栏只挂本模块一项，图标在左栏顶部，没有原整窗的顶部工具、多模块分类和窗口系统标题。右侧面板从 x=280 或 x=45 开始，卡头 x=307 或 x=72，y=93，高 30。
- 项目表七列依原 Vue 排列，宽度为 80、300、100、160、80、110、110，内容宽 940。英文和中文窗口都会截短路径与备注，操作列靠右，900 窗口需横向滚动才能操作该列。两张编辑图背景已滚到操作列，列表图在默认的滚动位置。两组窗口表首行 y=191.2、高 49.2 逻辑点，运行项目链接和停止控件为绿色。
- 添加与编辑抽屉右对齐，宽 600、高 800，x=600 或 300，顶部栏高 55，内卡片宽 576。项目目录和 PHP Script 是独立的行；版本选择器下方是 6 个连续 preset。加载编辑记录后，首屏显示到 Run Settings 标题，下半屏需滚动才见环境、配置和 sudo。设置 sudo 没有在此探针执行。
- Service 是原版通用安装列表，依次显示版本、路径、备注、Env、别名和操作；错误路径红色，首行由 FlyEnv 加入环境时有勾。可用两个版本的项目运行态保留在侧栏，Service 行没有守护进程启停。Static 依次显示库名、留给下载进度的空列、独立版本、已安装勾、安装/卸载动作，行高 59 逻辑点。
- 真实 DOM 断言验证空态、项目追加、聚合开关状态、打开编辑、600 点抽屉、6 项 preset、默认端口/命令、载入路径/端口/指定环境变量、取消不提交、Service 挂载触发扫描、错误行、Static 独占及官方 URL。运行、安装、扫描结果和项目文件均由内存边界提供，系统权限、托盘窗口、实际进程及原生 NSH 截图不在本组证据内。

## 复跑

在 FlyEnv-Rust 根目录运行。原版工作树位于相邻 `../FlyEnv` 且已有项目依赖。可以通过 `--repo` 和 `--original-checkout` 指定路径。

```zsh
LC_ALL=C PYTHONDONTWRITEBYTECODE=1 python3 \
  docs/v1/evidence/macos/original/swoole-cli/swoole-probe.py \
  --screenshots-dir "$(mktemp -d /tmp/flyenv-swoole-shots.XXXXXX)"
```

脚本复用仓库的 `tests/parity/original-renderer/composer-probe.py`、Vite 隔离配置和离屏 Electron 宿主。运行只读取固定的 Git 对象，现有依赖经 APFS clone 在临时目录使用，临时源码副本和私有 HOME 随脚本结束清除。BrowserWindow 隐藏且离屏，持久化目录隔离，外部网络、真实系统对话框和任何安装动作被禁用。没有更改两个工作树。
