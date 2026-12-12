# 原版 R-Nacos 四标签视觉基线

独立采集人 `etcd_visual`，依据 [R1–R8 前审](../../../../reviews/rnacos-pre.md)。原版 FlyEnv 固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，FlyEnv-Rust 探针基线为 `5261f14f1020782de424e4fe8ed4618788b4d36e`。在 macOS arm64 的离屏 Electron 窗口加载原版 `Rnacos/Index.vue`，使用英语、浅色窗口和首启的深色 Monaco。窗口 1200 × 800 pt，输出 2400 × 1600 px，左侧 280 pt 预留给外壳。四标签依次为 Service、Version、Configuration、Log。

| 同状态实拍 | 原版控件和数据 |
| --- | --- |
| [停止](original-rnacos-stopped.png) | 选中外部安装的 0.8.6，版本和路径高亮。标题左边一组含 R-Nacos 和添加目录按钮，右侧刷新。服务操作为启动。 |
| [配置](original-rnacos-config.png) | 停止状态打开 `rnacos.env`，原版 Conf 以 INI 语法显示。编辑器 866 × 605。底部三组按钮依次为打开、保存、恢复默认，导入、另存，以及 [环境变量文档](https://r-nacos.github.io/docs/env_config/)。 |
| [运行](original-rnacos-running.png) | 运行中才出现绿色 Web 图标。行内改为绿色暂停图标和重启，右侧更多操作保留。 |
| [标准输出](original-rnacos-out.png) | Log、Error Log 两个选项，初始选中 Log，读取 `rnacos-0.8.6-start-out.log`。日志编辑器 866 × 541。 |
| [标准错误](original-rnacos-error.png) | 点击 Error Log，读取 `rnacos-0.8.6-start-error.log`。底部与 Log 同为定位、刷新和清空。 |
| [Static](original-rnacos-static.png) | 停止后打开 Version，来源仅 Static、Homebrew。四行均为 Install，行高 59。地球按钮指向 [原版发行页](https://github.com/r-nacos/r-nacos/releases)，首行库名复制 0.8.9 的 arm64 tar.gz URL。 |
| [Homebrew](original-rnacos-brew.png) | 单行 `r-nacos`，快照版本 0.8.6，未安装。四列宽度 156、150、170、406，表头为 Library、Available version、Installed、Action。点击名称复制 `brew install r-nacos`。 |
| [0.8.9 已装](original-rnacos-installed.png) | 独立设置首行已安装，显示绿勾和 Uninstall，其他三行不变。 |
| [二次确认](original-rnacos-confirmed.png) | 点击 Uninstall、Force Delete，第二层显示不可撤销警告、粗体路径、精确输入提示和 Cancel、OK。窗口 (300,120)，600 × 280.5。空输入和末尾多一空格时 OK 禁用，准确输入 `Force Delete` 后启用。随后依次取消两层，首行仍为 Uninstall。 |

[窗口记录](rnacos-renderer.log)保存 DOM 起点、宽、高及是否溢出。卡片均从 (294,88) 开始，884 × 692。原版 `Rnacos/Config.vue` 和 `Logs.vue` 通过共用 Conf、Log 组件读文件。探针核对文件路径、完整编辑器文本、默认模板读取以及控件数量。即使两份日志都为空，也须先观测到各自读取完成。

## 数据与边界

本次采集读取新版 macOS 私有窗口导出的 0.8.6 安装行、7 行配置、4 行标准输出和 138 行标准错误。三个端口依次为 56627、56628、56629，日志来自首次启动。服务页同一安装在停止和运行两种状态下分别回放。原版只显示运行标志，新版运行图在底部显示重开后的 PID。

版本页重放原版 `app=r-nacos`、`os=mac`、`arch=arm` 的 API 响应，固定为 0.8.9、0.7.10、0.6.22、0.5.23。保留原版 `ModuleStaticItem`、Static 和 Homebrew 表格及其复制逻辑。外部 0.8.6 与 Static 安装状态独立。Homebrew 行来自隔离快照，绕过原版 `fork/module/Rnacos/index.ts` 的自动 tap。未调用包管理器或运行安装操作。

原版 `Rnacos/Index.vue` 的 Web 按钮读取 `rnacos.conf`，而配置页使用 `rnacos.env`。仅有 .env 时，点击按钮请求 `http://127.0.0.1:10848/rnacos/`。另用[旧配置回归夹具](rnacos-legacy-renderer.log)，在 .env 写入 18891，.conf 写入带空白和双引号的 19991，两份日志留空，实测请求端口为 19991。

原版 `fork/module/Rnacos/index.ts` 构造 `<AppDir>/rnacos/0.8.9/rnacos`。探针只在内存中标记对应的 `ModuleStaticItem.installed` 并提供该行的受管目录检查结果，使用原版 `ServiceManager/delDialog.vue` 验证输入与取消。探针拒绝删除，未调用真实文件检查或移除代码。新版受管路径为 `<home>/rnacos/packages/rnacos-0.8.9`，复拍显示该目录的完整路径。

离屏窗口限制网络和文件访问，只在内存中记录打开链接与复制请求。服务选中及运行状态由只读快照提供，控制台监听、实际启动停止、配置写入与日志跟随须由独立系统验证覆盖。共用探针修改后复跑了 `--views consul` 和 `--views consul-sources`，两组原有断言均通过。在相同输入下用 `cmp` 核对服务页四张图和版本页七张图，均与仓库现存图逐字节一致。

## 新版窗口对照

按相同 1200 × 800 pt 查看九组界面。首轮新版显示 `Error log`，复拍已按原版英语词典改为 `Error Log`。普通服务、配置和来源页沿用原生公共布局。底部对齐 y=780，卡片顶边由 y=88 移到 y=78。运行时 Web、暂停和重启出现，停止时隐藏。空备注显示横线，添加目录按钮采用普通文件夹图标，底栏保留服务状态和 PID。

配置保留左侧六个操作，右边增加公共搜索和刷新。日志选择器在原生卡片上方，正文从 y=133 开始，较原版上移 28 pt。两版从同一首行显示日志，长行折行和缩略图样式不同，原生右下保留更多操作。两种来源均按相同顺序展示，Static 行距 59 pt，Homebrew 行距约 49 pt。左侧导航不在原版探针的加载范围内。

早期新版已安装行未能进入强制删除，修复后再用同批导出的私有数据采齐九张。两版 0.8.9 行均变为绿勾与 Uninstall，二次确认同为 600 pt 宽，顶部 y=120。新版遮罩更浅，标题加粗，输入框有蓝色焦点边，OK 按钮的红色更深。复拍图和窗口测试记录显示，取消后目录仍在，再次打开时输入已清空，确认后保留归档、配置和外部 0.8.6。该操作只发生在新版隔离窗口测试中。此次同状态视觉复核通过，未覆盖侧栏和其他语言主题。

## 复验

使用隔离配置和日志，先检查无敏感内容。夹具目录包含 `rnacos-profiles.json`、`rnacos.env` 和完整版本的两份 `rnacos-<version>-start-*.log`。JSON 中 `rows[0]` 含 `version`、`path`、`bin`、`enable`，`baseDir` 记录私有根目录，`path` 为环境路径数组。若附带 `rnacos.conf`，可使用 `expectedWebPort` 指定期望端口。默认值为 10848。

```sh
python3 tests/parity/verify-original-renderer.py --views rnacos \
  --original-checkout ../FlyEnv --rnacos-fixtures "$shots/fixtures" \
  --screenshots-dir "$(mktemp -d)"
```
