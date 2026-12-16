# Pure-FTPd 和 ftp-srv · 原版 Vue 对照

FlyEnv 固定在 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，FlyEnv-Rust 调查起点 1d1a7ce3d474db5c9b1fe6dd3cd17c6bfc4ed6e3。按组件名检索 ui-reference 未发现 FTP 对照。

## 采集范围

直接挂载 src/render/components/{FTP,FTPSRV} 的 Index.vue、aside.vue、Service.vue、ftp.ts 和 Add.vue，Pure-FTPd 同时挂载 VersionManager 的 brew、port 以及 FTP/Config.vue → Conf。使用原版样式、图标、Pinia、Element Plus、Monaco、语言包与 ElConfigProvider。侧栏按原版 Aside/Index.vue 的 typeFlag 排序，只放两个相关条目，外围复用离屏容器。截取英文浅色 1200×800、中文深色 900×800，PNG 为双倍像素。

真实组件通过内存适配器接收虚构账号、路径、地址、软件版本、配置与状态。预览域内的新增只更新内存数组。文件读取、选目录、剪贴板、打开路径、版本选择和服务命令均不触达真实系统。Electron 仅放行隔离构建资源和 data URL。未启动 FTP 或提权助手，未调用包管理器。截图仅用于界面和交互核对。

## 复拍

在 FlyEnv-Rust 根目录运行，需要 macOS、Python 3 和相邻 FlyEnv 已有的 Electron 依赖。输出到临时目录。

```sh
OUT="$(mktemp -d)"
python3 -B docs/v1/evidence/macos/original/ftp/ftp-probe.py --screenshots-dir "$OUT/shots"
(cd "$OUT/shots" && shasum -a 256 -c sha256.txt)
```

脚本调用 tests/parity/original-renderer/composer-probe.py 的隔离宿主，导出原版固定提交后加载适配器。临时构建目录在退出时删除。每次运行生成当次的 [摘要](shots/sha256.txt)、[交互记录](shots/renderer.log)与[布局度量](shots/layout.jsonl)。截图可能因加载动画时刻和宿主字体略有差异。

## 断言

- [Pure-FTPd](shots/original-en-1200-light-pure-ftpd-empty.png) 无选中版本先显示 Homebrew，切到 MacPorts 后返回服务页，新增禁用。已选版本时可打开选择器，含错误版本项。切换有效版本会更新当前项。配置页确认 Monaco 实际读到预览内容。ftp-srv 只有服务页，空表可新增。
- 点击用户名、密码、目录分别断言模拟剪贴板和路径调用。新增先检查自动密码长 16，再用固定假值替换。重复用户名和缺失目录同时标红，选择虚构目录、提交并复查新增行，编辑时用户名只读。删除确认取消后行数不变。
- 模拟启动期间有加载指示，结束后显示停止和重启。原版 252c05bd 的地址选择优先非虚拟网卡，回环地址在首项，选中后复制完整本地地址。模拟停止后还原启动操作。每轮核对 IPC 请求和移除监听数。原版 96a8f0bf 移除了侧栏直接提权提示，未运行原版系统测试。

## 状态索引

| 状态 | Pure-FTPd 英 | Pure-FTPd 中 | ftp-srv 英 | ftp-srv 中 |
|---|---|---|---|---|
| Homebrew | [图](shots/original-en-1200-light-pure-ftpd-brew.png) | [图](shots/original-zh-900-dark-pure-ftpd-brew.png) | — | — |
| MacPorts | [图](shots/original-en-1200-light-pure-ftpd-port.png) | [图](shots/original-zh-900-dark-pure-ftpd-port.png) | — | — |
| 账号列表为空 | [图](shots/original-en-1200-light-pure-ftpd-empty.png) | [图](shots/original-zh-900-dark-pure-ftpd-empty.png) | [图](shots/original-en-1200-light-ftp-srv-empty.png) | [图](shots/original-zh-900-dark-ftp-srv-empty.png) |
| 两个账号 | [图](shots/original-en-1200-light-pure-ftpd-accounts.png) | [图](shots/original-zh-900-dark-pure-ftpd-accounts.png) | [图](shots/original-en-1200-light-ftp-srv-accounts.png) | [图](shots/original-zh-900-dark-ftp-srv-accounts.png) |
| 版本选择 | [图](shots/original-en-1200-light-pure-ftpd-versions.png) | [图](shots/original-zh-900-dark-pure-ftpd-versions.png) | — | — |
| 新增 | [图](shots/original-en-1200-light-pure-ftpd-add.png) | [图](shots/original-zh-900-dark-pure-ftpd-add.png) | [图](shots/original-en-1200-light-ftp-srv-add.png) | [图](shots/original-zh-900-dark-ftp-srv-add.png) |
| 重复用户名和缺少目录 | [图](shots/original-en-1200-light-pure-ftpd-duplicate.png) | [图](shots/original-zh-900-dark-pure-ftpd-duplicate.png) | [图](shots/original-en-1200-light-ftp-srv-duplicate.png) | [图](shots/original-zh-900-dark-ftp-srv-duplicate.png) |
| 待提交 | [图](shots/original-en-1200-light-pure-ftpd-ready.png) | [图](shots/original-zh-900-dark-pure-ftpd-ready.png) | [图](shots/original-en-1200-light-ftp-srv-ready.png) | [图](shots/original-zh-900-dark-ftp-srv-ready.png) |
| 编辑 | [图](shots/original-en-1200-light-pure-ftpd-edit.png) | [图](shots/original-zh-900-dark-pure-ftpd-edit.png) | [图](shots/original-en-1200-light-ftp-srv-edit.png) | [图](shots/original-zh-900-dark-ftp-srv-edit.png) |
| 删除确认 | [图](shots/original-en-1200-light-pure-ftpd-delete.png) | [图](shots/original-zh-900-dark-pure-ftpd-delete.png) | [图](shots/original-en-1200-light-ftp-srv-delete.png) | [图](shots/original-zh-900-dark-ftp-srv-delete.png) |
| 启动中 | [图](shots/original-en-1200-light-pure-ftpd-starting.png) | [图](shots/original-zh-900-dark-pure-ftpd-starting.png) | [图](shots/original-en-1200-light-ftp-srv-starting.png) | [图](shots/original-zh-900-dark-ftp-srv-starting.png) |
| 运行 | [图](shots/original-en-1200-light-pure-ftpd-running.png) | [图](shots/original-zh-900-dark-pure-ftpd-running.png) | [图](shots/original-en-1200-light-ftp-srv-running.png) | [图](shots/original-zh-900-dark-ftp-srv-running.png) |
| 地址选择 | [图](shots/original-en-1200-light-pure-ftpd-ip.png) | [图](shots/original-zh-900-dark-pure-ftpd-ip.png) | [图](shots/original-en-1200-light-ftp-srv-ip.png) | [图](shots/original-zh-900-dark-ftp-srv-ip.png) |
| 配置 | [图](shots/original-en-1200-light-pure-ftpd-config.png) | [图](shots/original-zh-900-dark-pure-ftpd-config.png) | — | — |

## 实跑与差异

在 macOS arm64 上运行脚本退出 0，四轮交互完成，48 张图片的尺寸与逐张 SHA256 已核验。首次采集时 SVG 的 offsetWidth 不适用，改取边界宽度。随后观察到按钮和内部图标都带加载类，改为只断言加载按钮。两项均已重新实跑。

- 1200 宽时卡头从 (295,79) 起，大小 882×59。900 宽时从 (60,79) 起，大小 817×59。两个模块的编辑弹窗均宽 600、高 408.5，距顶 120。地址选择为 150×32，版本选择为 208×32。
- Pure-FTPd 英文操作列表头为 Action，ftp-srv 为 Setup。两个新增窗口的输入占位大小写及目录文案各异。ftp-srv 启动成功有提示，Pure-FTPd 的服务调用由适配器替代，不能从其截图推断底层提示行为。
- 未覆盖真实配置写入、改动包、目录失败、删除提交、重启、实际网络访问及凭据保存。截图中的配置示例仅用于确认编辑器显示。
