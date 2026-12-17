# Command Shortcuts 0.1.3 在 macOS 上的迁移

固定原版 c39c72d，历史 b4e114ba。[独立行为清单](../reviews/command-shortcuts-pre.md)和[官方包复跑](../reviews/plugin-command-shortcuts-pre.md)用于验收。仅覆盖 macOS。以插件目录内相对路径标识原版文件。

| 归属 | 实现选择和回归 |
| --- | --- |
| CS01–02 | plugin.json、render/Module.ts、aside.vue 和 PluginManager。沿用现有官方包身份、正式来源、启用状态和冲突检查。API 1 原包须匹配打包后的固定清单。加载应用内的原生入口，禁用和卸载撤销入口和新请求，保留用户目录、保存数据和已经交给系统的终端。console 组按宿主排序，图标 18 点，不参加托盘与服务。验证安装、隐藏、同版本替换、撤销、重开和伪造包。原版 registry URL 为空，不杜撰下载地址。 |
| CS03–05 | render/manager.ts、controller.ts、shared.ts。复用控制器、版本 1 目录形状和唯一 ID 约束，忽略旧图标。独立同名存储键，Rust 管理新数据根，未登记或过期为空目录，坏数据与读失败显示重试，禁止写入。加载单飞，保存进行中禁止第二次修改，持久化成功才发布快照，提示失败不改变结果。不开启旧用户数据库。 |
| CS06–10 | 从 Index、FolderCard、FolderAvatar、FolderDialog、CommandDialog 的 Vue 模板顺序转写。原版标题、空态、工具栏、卡片层级、响应式列数、弹框尺寸和焦点、路径按钮、目录选择、删除确认及取消均按原版验收。保留首码点与渐变散列、翻译参数、说明 trim、目录和整段命令原文。保存只检查结构，不要求目录存在。 |
| CS11–12 | 两级手柄拖动，原组两条起显示，禁止跨目录。拖动时保存本地顺序并禁止交叉动作。结束提交完整 ID 排列，原顺序不落盘，非法排列和保存失败还原，拖动控制随页销毁，保存由控制器持有。 |
| CS13–15 | path.ts、manager.ts、ForkTerminalRequest.ts。Finder 按目录、目录终端按目录、预设按命令各自防重，允许独立并行。点击时固定参数，期间编辑和离页不改运行目标。超时 60 秒解除观察，迟到结果不改终态，未知交接先检查终端，不自动重放。背后的进程交接由宿主持有到结束，成功只说明已交接。 |
| CS16–18 | fork/index.ts、terminal.ts、launch.ts。仅原版目录验证、Finder 和系统 Terminal。打开前验证非空绝对目录，允许合法目录链接，保留原路径。预设不能空白或含 NUL。目录单引号与 AppleScript 字面量各自转义，预设保持多行且受 cd 成功分支保护。目录模式只 cd。验证假启动器参数、失败目录、命令标记和真实交接，不擅自关闭用户终端。 |

控制器先回放原版测试，再用隔离 macOS 窗口与[原版同状态截图](../evidence/macos/original/command-shortcuts/shots/)复核，单列覆盖英文 1200 与中文 900。不得把假启动器当作真实系统验收。Rust 宿主无 JS 进度帧，桥接 Promise 的成功、失败和超时对应消费方的终态。前置核差已通过，系统交接单独验收。

源码已归入 [plugins/command-shortcuts](../../../plugins/command-shortcuts/)。正式静态路径保留官方归档校验。独立验证使用同一套表单、控制器与 Rust 目录存储。[独立包证据](../evidence/macos/command-shortcuts.md#独立插件包)记录可执行范围和未验项。
