# macOS Temporal 和 Temporal CLI 实测

[TM1–7](../../modules/temporal.md) · [原版 Vue 与布局记录](original/temporal/README.md) · [独立后审](../../reviews/temporal-post.md)

## 官方预编译

Apple Silicon 的官方压缩件分别核对压缩字节、GitHub SHA-256、Mach-O ARM64 与包内程序版本。

| 官方资产 | 字节数 | SHA-256 |
| --- | ---: | --- |
| Temporal Server 1.32.3 | 89,717,025 | `be602a827fe9457cc32e8e665347f598cfc04e4eebdc6f79ec6db4617bb91872` |
| Temporal CLI 1.10.4 | 36,278,153 | `25d8a7ecb19bb87d0e0052a4e30230c5734ab9830d3055240a4404b19b69bf1c` |
| Temporal UI 2.60.1 | 9,861,971 | `ddfd43871b179dd1a8fd35c7775849ff8a22bacd8871ccddf4c3b4ef032592a8` |

Server 与 CLI 使用 FlyEnv 原版 API 的两个目录和所选发行标签。CLI 目录首行 1.10.4 的 GitHub latest 曾为 1.10.2。独立 UI 才查询官方 latest 并绑定准确归档。三项目发布标签均提供 MIT 许可，CLI 和 UI 归档带 LICENSE。外部程序按需下载到模块私有目录。 [Server 许可](https://github.com/temporalio/temporal/blob/v1.32.3/LICENSE) · [CLI 许可](https://github.com/temporalio/cli/blob/v1.10.4/LICENSE) · [Web UI 许可](https://github.com/temporalio/ui-server/blob/v2.60.1/LICENSE)

Server 首轮 Static 真包发布失败，Rust 重现下载状态为 Error，摘要与官方匹配。归档包含 `config/development.yaml -> development-sqlite.yaml`。修复只在 Server 这个发行路径接受精确同目录别名，提取后生成内容相同的普通文件。默认解包继续拒绝链接。专项单元验证了普通别名物化及越界目标失败，Rust 后端真实官方缓存安装再运行成功。

## 实际服务与回收

直接运行官方三件预编译，按照原版实际 argv 启动 CLI dev、独立 Server 和独立 UI。测试把端口和路径放到临时根，显式为独立 Server worker 加回环设置，各监听用 lsof 核验。两套服务并行，均用正式 CLI 写入 workflow。两次真实重启后读回既有首事件，三份 SQLite 通过 `PRAGMA quick_check`。两套 Web UI 实际返回 Svelte HTML 与 default namespace JSON。

Rust 正式服务 provider 从两个已发现的官方二进制启动两套受管进程，CLI 内置 UI 回环地址完成所有权确认，两个 SQLite 数据区各自保留。分别停止、确认已查端口释放、重新启动并读回工作流历史，最后关闭应用模块，确认监听再次回收。主进程按原版用 SIGINT；独立 UI 在宿主 shell 包装下忽略 SIGINT 的实机结果触发了对已确认前台 PID 的 SIGTERM 适配，尚未发布 PID 时通过专用监管管道退出组。

独立面板专项用官方缓存实测同 PID 重用、配置改端口前后两个已确认监听、错误后复用及一次并发停止。父进程代次随后变化会拒绝返回浏览器地址，先停伴随资源再停父服务。配置修订、端口和真实点击确认的进程身份彼此绑定。

## 可复跑

```sh
python3 -B tests/ui/verify-temporal-upstream.py --cli CLI --server SERVER --ui UI
FLYENV_TEST_TEMPORAL_CLI=CLI FLYENV_TEST_TEMPORAL_SERVER=SERVER \
  cargo test --locked -p flyenv-temporal --test live supervised_instances_keep_independent_sqlite_histories -- --ignored --nocapture
FLYENV_TEST_TEMPORAL_SERVER_ARCHIVE=ARCHIVE \
  cargo test --locked -p flyenv-temporal --test live installs_official_server_from_verified_cache -- --ignored --nocapture
```

## 正常 AppKit 入口

```sh
python3 -B tests/ui/verify-temporal.py --empty-only --screenshots-dir EMPTY_OUTPUT
python3 -B tests/ui/verify-temporal.py --skip-empty --online-install cli \
  --server SERVER --cli CLI --server-archive SERVER_ARCHIVE --ui-archive UI_ARCHIVE \
  --screenshots-dir OUTPUT
python3 -B tests/ui/verify-temporal.py --skip-empty \
  --server SERVER --cli CLI --server-archive SERVER_ARCHIVE --cli-archive CLI_ARCHIVE \
  --ui-archive UI_ARCHIVE --screenshots-dir OUTPUT
```

新版空态和冷网步骤取自第二次 AppKit 完整验证。两种语言下第一次打开两模块均自动落到 Static，服务空表有七列，英文 No Data，中文 暂无数据。Server 1.32.3 用已验证缓存走同一安装入口，CLI 1.10.4 未预置归档并从 GitHub 冷网成功安装。实际表格两行进入可卸载态并检查执行文件已发布。测试也核对正式 Server 样本别名是普通文件，逐字节等于同目录目标。

第六次 AppKit 整套验证退出 0，英文浅色 1200×800 与中文深色 900×800 共三十六张已安装态截图。以普通编辑器保存三份私有配置并复查文件。两套进程同时运行，Server 使用已受管 CLI 自动建立 default namespace。上游从 namespace 可查询到工作流可写有短延迟，探针用固定工作流 ID 验证实际写入和读取。CLI 内置及 Temporal 独立 Web UI 返回真实 HTML 和 default namespace JSON。早一轮实点两入口，独立浏览器只读检查确认新增两个回环地址上的 `Workflows | default` 页面。

英文从空闲端口冲突、跨子页等待及红色失败恢复到真实可用，重复打开复用同一面板 PID。正常关闭 Server 及面板后，CLI 仍能读到自己的工作流。中文从同一数据根启动两个新 PID，工作流首事件与原实例一致。两个运行中的版本分别从 Static 停止并卸载，匹配的受管发布目录实际删除。卸载 Server 后 CLI 仍可查该工作流。两套配置中的三个保存文件逐字节保留，三份 SQLite 通过 quick_check。PID 与全部实测监听最后均消失。中文流程验证面板成功重开，英文另验证故障与等待。

| 状态 | 英文 | 中文 |
| --- | --- | --- |
| Temporal 空态 | [Static](temporal/en-temporal-no-installation-default.png) · [Service](temporal/en-temporal-no-installation-service.png) | [Static](temporal/zh-temporal-no-installation-default.png) · [服务](temporal/zh-temporal-no-installation-service.png) |
| CLI 空态 | [Static](temporal/en-temporal-cli-no-installation-default.png) · [Service](temporal/en-temporal-cli-no-installation-service.png) | [Static](temporal/zh-temporal-cli-no-installation-default.png) · [服务](temporal/zh-temporal-cli-no-installation-service.png) |
| Temporal 运行 | [Service](temporal/en-temporal-service-running.png) · [Web 等待](temporal/en-temporal-ui-opening.png) · [端口占用](temporal/en-temporal-ui-error.png) | [服务](temporal/zh-temporal-service-running.png) · [活实例卸载](temporal/zh-temporal-uninstall-running.png) |
| CLI 运行 | [Service](temporal/en-temporal-cli-service-running.png) | [服务](temporal/zh-temporal-cli-service-running.png) · [活实例卸载](temporal/zh-temporal-cli-uninstall-running.png) |
| Temporal 配置 | [Server](temporal/en-temporal-config-server.png) · [UI](temporal/en-temporal-config-ui.png) | [Server](temporal/zh-temporal-config-server.png) · [UI](temporal/zh-temporal-config-ui.png) |
| CLI 单页 | [配置](temporal/en-temporal-cli-config.png) · [日志](temporal/en-temporal-cli-log.png) | [配置](temporal/zh-temporal-cli-config.png) · [日志](temporal/zh-temporal-cli-log.png) |
| Temporal 四路日志 | [Server stdout](temporal/en-temporal-log-server-out.png) · [Server stderr](temporal/en-temporal-log-server-error.png) · [UI stdout](temporal/en-temporal-log-ui-out.png) · [UI stderr](temporal/en-temporal-log-ui-error.png) | [Server stdout](temporal/zh-temporal-log-server-out.png) · [Server stderr](temporal/zh-temporal-log-server-error.png) · [UI stdout](temporal/zh-temporal-log-ui-out.png) · [UI stderr](temporal/zh-temporal-log-ui-error.png) |

待覆盖 Intel Mac、升级与旧数据副本、活动下载取消的 AppKit 交互、原生托盘、MCP 通用调度、系统 Finder 和真实包管理器已装来源。英文与中文状态均遵守原版主窗尺寸约束。部分后台窗口由 NSH 在实际应用进程内绘制截图。

## 工程回归

macOS 15.0.1 arm64 运行应用架构登记与独立负例、桥接 schema 回归（63 个 DTO 和枚举、249 个模块方法）、迁移清单、NSH 检查、Temporal 严格 Clippy 及共享归档和模块测试。正式应用的 Nginx 配置保存、重开及默认值回退通过。两服务 AppKit 回归取得真实 Nginx HTTP 200、Redis PONG、配置值 23、分离回收及两路日志。项目 ohmyrust strict 依旧统计既有 94 个错误和 69 个警告，本轮范围未出现新问题。
