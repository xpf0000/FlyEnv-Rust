# ClickHouse 原版视觉基线

固定原版 FlyEnv 4.21.2 提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。在 macOS 15.0.1 arm64 的隔离 Electron 使用 2× 缩放。英文浅色 1200×800，中文深色 900×800。侧栏占位分别为 280 和 45 点，沿用共享探针的原版侧栏 CSS。六张用户 `ui-reference` 图属于 Nginx 的原版与新版共享静态表、Common 配置和日志，未发现 ClickHouse 专属画面。本次图来自固定源码中的真实 Vue、Element Plus、Monaco、Tailwind 和原版主题。

服务空表继承主窗口的 `ElConfigProvider` 和原版语言加载器。英文显示 `No Data`，简体中文显示 `暂无数据`。

## 复拍

从 FlyEnv-Rust 根目录执行。相邻 FlyEnv 需预先具备 Electron/Vite 依赖。探针读取固定 Git 对象，在临时目录解包并 APFS 克隆依赖，关闭时清理临时工作区。

```sh
python3 -B tests/parity/original-renderer/clickhouse-probe.py \
  --original-checkout ../FlyEnv \
  --screenshots-dir docs/v1/evidence/macos/original/clickhouse
```

| 状态 | 英文浅色 | 中文深色 |
| --- | --- | --- |
| 已安装未运行 | [Service](original-en-clickhouse-service-stopped.png) | [服务](original-zh-clickhouse-service-stopped.png) |
| 正在运行 | [Service](original-en-clickhouse-service-running.png) | [服务](original-zh-clickhouse-service-running.png) |
| 面板等待与错误 | [等待](original-en-clickhouse-service-chui-opening.png) [错误](original-en-clickhouse-service-chui-error.png) | [等待](original-zh-clickhouse-service-chui-opening.png) [错误](original-zh-clickhouse-service-chui-error.png) |
| 版本管理 | [Static](original-en-clickhouse-version-static.png) | [Static](original-zh-clickhouse-version-static.png) |
| 未安装时的默认页与服务空表 | [版本](original-en-clickhouse-no-installation-default.png) [服务](original-en-clickhouse-no-installation-service.png) | [版本](original-zh-clickhouse-no-installation-default.png) [服务](original-zh-clickhouse-no-installation-service.png) |
| 配置编辑 | [config.xml](original-en-clickhouse-config-xml.png) [users.xml](original-en-clickhouse-users-xml.png) | [config.xml](original-zh-clickhouse-config-xml.png) [users.xml](original-zh-clickhouse-users-xml.png) |
| 两路数据库常规日志 | [server](original-en-clickhouse-log-server.png) [error 空文件](original-en-clickhouse-log-error.png) | [server](original-zh-clickhouse-log-server.png) [error 空文件](original-zh-clickhouse-log-error.png) |
| 两路数据库启动日志 | [start-out](original-en-clickhouse-log-start-out.png) [start-error](original-en-clickhouse-log-start-error.png) | [start-out](original-zh-clickhouse-log-start-out.png) [start-error](original-zh-clickhouse-log-start-error.png) |
| 两路面板启动日志 | [ch-ui-start-out](original-en-clickhouse-log-ch-ui-start-out.png) [ch-ui-start-error 缺文件](original-en-clickhouse-log-ch-ui-start-error.png) | [ch-ui-start-out](original-zh-clickhouse-log-ch-ui-start-out.png) [ch-ui-start-error 缺文件](original-zh-clickhouse-log-ch-ui-start-error.png) |

## 实测

- 四个页签为 `Service / Version / Configuration / Log` 和 `服务 / 版本管理 / 配置文件 / 日志`。现有选中版本进入 Service，未装任何版本先进入 Version。两组服务表均为七列，独立的 Service 启停列在 Action 操作列之前。第一行从 y191.2 开始，高 53 点。在运行行上显示停止和重启按钮，CH-UI 只在有运行行时出现。可点区域 36×26，图标 20×20，运行入口色为 `#01cc74`。打开后切换页签并返回，按钮仍显示等待且禁用。进度包不打开浏览器，成功终态只记录一次回环 URL，错误终态展示消息并允许重试。
- 所有卡片英文为 (294,78) 884×702，中文 (59,78) 819×702。服务和 Static 卡头高 59。Static 只有一个来源按钮，即使夹具报告两个包管理器均已安装。刷新只触发 Static。原版静态表第一行 y197，行高 59，库名和进度列英文各 218、中文各 185.5，版本、安装状态和动作列固定 200、120、120。五个预编译版本保留上游 stable/lts 标签。
- 配置和日志卡头高 61.5。英文编辑区 (303,148.5) 866×553，中文 (68,148.5) 801×553；底栏位于 y710，高 69。夹具沿用原版初始编辑器的 `vs-dark` 和 16 点，即浅色应用里的编辑器也为深底。配置两文件切换前确认初始化和各自默认文件存在，日志六项按源序挂载。零字节文件显示空编辑器，缺失文件显示 `No Logs` / `当前无日志`，底栏三项禁用。
- [逐控件几何数据](layout.jsonl) 按截图记录 viewport、逻辑框、字体、颜色、滚动范围与禁用状态。[只读请求记录](requests.jsonl) 包含两次面板打开、一次配置初始化、各日志和文件读取的请求。右侧卡片与顶部间距复用现有 Nginx、Rust 原版探针对照。

## 夹具范围

保留原版 ClickHouse `Index.vue`、`Config.vue`、`Logs.vue`、`ChUiPanel.ts` 和调用的公共页组件。服务版本与启动结果、安装目录、文件数据、文件监听和 IPC 由夹具提供。CH-UI 和发行页链接只记入内存；图中目录及日志为测试文本。空安装情况下仍使用同一 Static 目录。

本轮没有挂载完整启动器、侧栏模块列表或托盘。Electron 用户目录独立，浏览器请求只允许对应打包目录和 data URL。机械点击覆盖以上页面动作，未启动数据库与 CH-UI，也未运行系统包命令、调用原生文件选择、写真实配置/日志或登录。供新版后续在相同夹具状态下独立复核。

另用现有 macOS arm64 官方 ClickHouse 26.7.1.1315 在临时目录运行原版 `configContent` 的 XML，探针只替换目录、两个回环端口和测试密码。PID 92148 的 HTTP 50176 返回 `/ping`，无凭据的 SQL 被拒，带凭据的 `SELECT version()` 返回 `26.7.1.1315`。原生 TCP 50177 的 `SELECT 1` 返回 1。进程退出后清理了临时目录。该验证针对原版启动参数和 XML，产品接线将单独实测。
