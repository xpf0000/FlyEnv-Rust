# Temporal 和 Temporal CLI 原版 macOS 实拍

本次通过 40 张截图、40 条布局记录和 4 组请求记录的校验。

固定 FlyEnv 4.21.2 提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。隔离 Electron 窗口为英文浅色 1200×800 与中文深色 900×800，2× 缩放。侧栏占位按原版分别为 280 和 45 点。原版的四页 Vue、公共 Service/VersionManager、Config/Log、Element Plus、Monaco、主题与 CSS 实际运行。用户六张旧参考图对应 Nginx 的公共界面，此处补齐两个 Temporal 模块独有状态。

服务空表继承主窗口的 `ElConfigProvider` 和原版语言加载器。英文显示 `No Data`，简体中文显示 `暂无数据`。

## 复拍

从 FlyEnv-Rust 根目录执行。相邻原版 checkout 已有 Electron 和 Vite 依赖。探针复用 `tests/parity/original-renderer` 的隔离宿主、固定 Git 对象、临时 APFS 克隆和截图流程。

```sh
python3 -B tests/parity/original-renderer/temporal-probe.py \
  --original-checkout ../FlyEnv \
  --screenshots-dir /tmp/flyenv-temporal-original
```

| 原版状态 | 英文浅色 | 中文深色 |
| --- | --- | --- |
| Temporal 停止 / 运行 | [停止](original-en-temporal-service-stopped.png) [运行](original-en-temporal-service-running.png) | [停止](original-zh-temporal-service-stopped.png) [运行](original-zh-temporal-service-running.png) |
| Temporal 无安装 | [默认 Version](original-en-temporal-no-installation-default.png) [Service 空表](original-en-temporal-no-installation-service.png) | [默认版本](original-zh-temporal-no-installation-default.png) [服务空表](original-zh-temporal-no-installation-service.png) |
| Temporal Static | [版本源](original-en-temporal-version-static.png) | [版本源](original-zh-temporal-version-static.png) |
| Temporal 配置 | [Server YAML](original-en-temporal-config-server.png) [UI YAML](original-en-temporal-config-ui.png) | [Server YAML](original-zh-temporal-config-server.png) [UI YAML](original-zh-temporal-config-ui.png) |
| Temporal Server 日志 | [stdout](original-en-temporal-log-server-out.png) [stderr 空文件](original-en-temporal-log-server-error.png) | [stdout](original-zh-temporal-log-server-out.png) [stderr 空文件](original-zh-temporal-log-server-error.png) |
| Temporal UI 日志 | [stdout](original-en-temporal-log-ui-out.png) [stderr 缺文件](original-en-temporal-log-ui-error.png) | [stdout](original-zh-temporal-log-ui-out.png) [stderr 缺文件](original-zh-temporal-log-ui-error.png) |
| Temporal Web UI | [打开中](original-en-temporal-ui-opening.png) [失败](original-en-temporal-ui-error.png) | [打开中](original-zh-temporal-ui-opening.png) [失败](original-zh-temporal-ui-error.png) |
| Temporal CLI 停止 / 运行 | [停止](original-en-temporal-cli-service-stopped.png) [运行](original-en-temporal-cli-service-running.png) | [停止](original-zh-temporal-cli-service-stopped.png) [运行](original-zh-temporal-cli-service-running.png) |
| Temporal CLI 无安装 | [默认 Version](original-en-temporal-cli-no-installation-default.png) [Service 空表](original-en-temporal-cli-no-installation-service.png) | [默认版本](original-zh-temporal-cli-no-installation-default.png) [服务空表](original-zh-temporal-cli-no-installation-service.png) |
| Temporal CLI Static | [版本源](original-en-temporal-cli-version-static.png) | [版本源](original-zh-temporal-cli-version-static.png) |
| Temporal CLI 配置与日志 | [参数文本](original-en-temporal-cli-config.png) [单路 stdout](original-en-temporal-cli-log.png) | [参数文本](original-zh-temporal-cli-config.png) [单路 stdout](original-zh-temporal-cli-log.png) |

## 模板映射

| 固定原版函数 | 夹具与原版窗口 |
| --- | --- |
| `src/fork/module/Temporal/util.ts::buildServerYaml` | 从 Git 对象直接提取原版 YAML，仅替换 data 路径为私有标识，对应窗口 `Server` 选择器。[实拍输入](temporal-server.yaml) |
| `src/fork/module/Temporal/util.ts::buildUiYaml` | 原模板直接进入窗口 `UI` 选择器。第一次截图保留 8233，随后只在内存中改为 8293 验证外链解析。[实拍输入](temporal-ui.yaml) |
| `src/fork/module/TemporalCli/util.ts::buildDefaultConf` | 保留原版注释、参数及顺序，代入虚拟 `dev.db` 路径。画面为无文件选择器的单编辑器。[实拍输入](temporal-cli.conf) |

每份配置初始在内存中缺失。真实 Vue 发出各自初始化 IPC，模拟 `code=200` 进度和终态 `code=0`，同时生成配置与相同内容的 `.default`。使用真实编辑器读取并核对文本。日志样文固定，分别覆盖非空、零字节和不存在三种读法。CLI GUI 只有 stdout，Temporal GUI 列出 `server-out`、`server-error`、`ui-out`、`ui-error`。

## 布局实测

- 两组外卡片分别为 EN (294,78) 884×702、ZH (59,78) 819×702。Static 卡头高 59，首行 y197、行高 59；两模块共用此版式。
- 服务停止时卡头高 59、首行 y191.2、高 53。Temporal 运行/打开中/失败的面板按钮 40×32，使卡头增为 61、首行 y193.2。CLI 运行入口只有 36×26，卡头和表格未下移。两者可见图标均 20×20。
- Temporal 配置与日志选择器卡头高 61.5。英文编辑区 (303,148.5) 866×553，中文 (68,148.5) 801×553。CLI 配置和 stdout 无卡头，英文从 (303,87) 起、中文从 (68,87) 起，高均 615。底栏两模块均 y710、高 69。编辑器按原版首次设置为 `vs-dark`、字号 16，两种应用主题下都照此采样。

## 请求证据

- 两个模块、两种语言均验证四个标签、七列服务表、无安装默认 Static、已安装时可开始服务。只有 Static，即使夹具声明可发现两个包管理器。刷新只调用 Static，各自官网 URL 真实来自原版 Vue。
- Temporal 使用原版 `uiServerInfo → fetchUiLatest → installUiLatest → startUiServer`。回放下载进度并切走服务标签，返回仍有 Loading 且按钮禁用。点击错误消息来自模拟 start 终态，图标变红，成功才记录浏览器地址。重试复用已安装状态从 `uiServerInfo` 直接进入 `startUiServer`。包和进程都在内存中模拟。
- CLI 无额外打开面板 IPC。原版在端口文件读取延迟时仍保留普通绿色链接；无 conf 先请求 8233，出现 `ui-port=8293` 后才读出 8293。模拟浏览器拒绝触发原版未处理的 Promise rejection，按钮保持普通绿色，没有页内错误消息。探针记录并拦截该已知拒绝的默认控制台输出，成功和失败的链接参数都保留。
- [逐图布局](layout.jsonl) 与 [请求记录](requests.jsonl) 用于后审。工作区不挂完整侧栏模块树，文件、安装、服务、浏览器与监听在受控夹具中回放；未启动上游服务、系统终端或包管理器，也没有打开实际浏览器或编辑真实配置。此处只提供源码和视觉前置证据。
