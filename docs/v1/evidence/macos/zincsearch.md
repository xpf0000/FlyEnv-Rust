# ZincSearch macOS AppKit 实机验证

2026-12-14 在 macOS 15.0.1（24A348）arm64 从正常 FlyEnv-Rust 侧栏运行 ZincSearch。英文浅色 1200×800 和简体中文深色 900×800 的空态及两套官方程序完整路径均通过。两次命令均退出 0。 [命令结果摘要](zincsearch/appkit-results.txt) · [原版 Vue 实拍](original/zincsearch/README.md) · [迁移范围](../../modules/zincsearch.md)

## 官方安装和真实运行

| 版本 | Static 归档来源 | 官方 SHA-256 | 英文首启 / 中文重开 | 私有监听 |
| --- | --- | --- | --- | --- |
| 0.4.10 | 冷下载，未预置归档 | `4458201fc76b01647d04efb948ab6012e60a8687fda79263cb3c594ff9c1b01d` | 65449 / 65620 | `127.0.0.1:53448` |
| 1.0.0-beta3 | 17,691,518 字节官方归档缓存 | `44436ad257a5d3f42323a02e2ea5f77e7242022d19b96ce45dea0a58b04865b2` | 66698 / 67514 | `127.0.0.1:54111` |

- 两版经正常 Static 操作安装，均读取受管收据并按版本核对官方资产 URL 和 SHA-256。beta3 使用预先按整包 SHA-256 核对的本地归档。 [0.4.10 官方资产](https://github.com/zincsearch/zincsearch/releases/expanded_assets/v0.4.10) · [beta3 官方资产](https://github.com/zincsearch/zincsearch/releases/expanded_assets/v1.0.0-beta3) · [官方目录与独立运行](zincsearch-upstream.md)
- 独立读取旧版文件名中 `Darwin` 首字母大写的官方归档 `zincsearch_0.4.0_Darwin_arm64.tar.gz`。其 SHA-256 为 `e4a5131a6abc47b70b3ae2af3e523b8f0709d2367619c5419d7d204e0ed94ba4`，内含 `LICENSE`、`README.md` 和 `zincsearch`。官方二进制在私有工作和数据目录实际返回 `zinc version 0.4.0`，发行件旁无新增文件。本条为直接上游探测，AppKit 安装验证见上表两版。 [0.4.0 官方资产](https://github.com/zincsearch/zincsearch/releases/expanded_assets/v0.4.0)
- 无安装默认选中 Static，版本页只有这一种来源。七列服务空表正确显示两个语言的文案。独立配置页正常生成 `zincsearch.env` 和 `.default`，两路缺失日志工具均禁用。安装后经编辑器保存私有 Env，逐字读回，并确认中文重开沿用同一文件。 [空配置](zincsearch/en-zincsearch-no-installation-config.png) · [中文空服务](zincsearch/zh-zincsearch-no-installation-service.png)
- 英文首启前先以私有监听器占用端口，实际点击启动返回绑定错误，关闭监听器后经服务页重试成功。宿主检查监听者是指定受管归档的确切 PID，且该进程只有一个 IPv4 回环监听。 `/healthz` 为 200，`GET /api/index` 缺失、错误及有效认证分别为 401、401、200。英文写入、刷新并检索测试文档，经正常停止、关闭英文窗口，再开中文窗口后读回同一文档 ID。 [端口错误](zincsearch/0.4.10/en-zincsearch-port-error.png) · [0.4.10 运行](zincsearch/0.4.10/en-zincsearch-service-running.png) · [beta3 中文运行](zincsearch/1.0.0-beta3/zh-zincsearch-service-running.png)
- 双语均点击正常地球按钮。官方 HTTP 根为 302，`./ui/` 正式页面为 HTML 200。独立浏览器读取确认，0.4.10 的 `ZincSearch` 和 beta3 的 `ZincSearch Console` 标签实际进入各自回环 `/ui/login`。API 鉴权由真实 HTTP 请求验证。 [英文地球提示](zincsearch/0.4.10/en-zincsearch-web-tooltip.png) · [中文地球提示](zincsearch/0.4.10/zh-zincsearch-web-tooltip.png)
- 两路日志分别出现在顶级页，运行期文件工具启用，退出后两路文件均非空。中文经受管卸载二次确认删除正在运行的包，确认包目录消失、保存的配置内容逐字保持、索引目录仍非空，两个日志文件仍在。宿主复查四个 PID 和两个端口均已回收。 [0.4.10 活卸载](zincsearch/0.4.10/zh-zincsearch-uninstall-running.png) · [beta3 活卸载](zincsearch/1.0.0-beta3/zh-zincsearch-uninstall-running.png)

## 原版界面对照

| 状态 | 英文 | 中文 |
| --- | --- | --- |
| 无安装 | [Static](zincsearch/en-zincsearch-no-installation-default.png) · [服务](zincsearch/en-zincsearch-no-installation-service.png) · [配置](zincsearch/en-zincsearch-no-installation-config.png) · [缺失日志](zincsearch/en-zincsearch-no-installation-error-log.png) | [Static](zincsearch/zh-zincsearch-no-installation-default.png) · [服务](zincsearch/zh-zincsearch-no-installation-service.png) · [配置](zincsearch/zh-zincsearch-no-installation-config.png) · [缺失日志](zincsearch/zh-zincsearch-no-installation-error-log.png) |
| 已装与服务 | [Static 0.4.10](zincsearch/0.4.10/en-zincsearch-version-static.png) · [Static beta3](zincsearch/1.0.0-beta3/en-zincsearch-version-static.png) · [停止 0.4.10](zincsearch/0.4.10/en-zincsearch-service-stopped.png) · [运行 0.4.10](zincsearch/0.4.10/en-zincsearch-service-running.png) · [运行 beta3](zincsearch/1.0.0-beta3/en-zincsearch-service-running.png) | [Static 0.4.10](zincsearch/0.4.10/zh-zincsearch-version-static.png) · [停止 0.4.10](zincsearch/0.4.10/zh-zincsearch-service-stopped.png) · [运行 0.4.10](zincsearch/0.4.10/zh-zincsearch-service-running.png) · [运行 beta3](zincsearch/1.0.0-beta3/zh-zincsearch-service-running.png) |
| 编辑器 | [初始配置](zincsearch/0.4.10/en-zincsearch-config.png) · [已装无 stderr](zincsearch/0.4.10/en-zincsearch-error-log-missing.png) · [stdout](zincsearch/0.4.10/en-zincsearch-log.png) · [stderr](zincsearch/0.4.10/en-zincsearch-error-log.png) | [stdout](zincsearch/0.4.10/zh-zincsearch-log.png) · [stderr](zincsearch/0.4.10/zh-zincsearch-error-log.png) |

对照原版 Vue 的同尺寸实拍，五个顶级页、卡片入口、七列表头和运行中的地球位置一致。交互断言实测地球热区约 36×26 点，与自定义目录按钮相隔约 12 点，并用独立浏览器证实打开的地址。服务表分隔线在原生窗口约高 1 点，共享原生按钮边界和字重有细微差异。单编辑器起点与原版一致，底栏从 y710 开始，高 69 点。原版 Env Monaco 可见 minimap，当前原生 Env 视图未显示该区域，真实日志视图的 minimap 可见。原版夹具运行行显示截短的 `1.0.0`，新版服务行保留受管归档完整的 `1.0.0-beta3`。

本组 AppKit 证据涵盖所列 arm64 版本各自的数据目录与同版本重开。Intel 实机、共享同一索引的跨版本成功迁移以及旧资料副本仍待验证。归档收录所选 28 张截图和命令摘要。

## 真实端口与切版失败复测

两份官方缓存通过生产版本 provider 安装并核收据。两项后端实机回归在 macOS arm64 退出 0，用时 33.25 秒。

- 原来运行在 IPv4 回环时，不相关的同号 IPv6 监听阻止重启改绑具体 IPv6 或双栈通配地址。原 PID 继续返回 HTTP 200。同地址 IPv4 重启仍成功，另一监听保持存在。
- 真实 HTTP 连接进入 `TIME_WAIT` 后，可以立即同端口重开。无其他监听者时，IPv4 回环可以在同端口重启为双栈，两族地址都由同一新 PID 返回健康响应。
- 原来运行在 IPv6 回环时，不相关的同号 IPv4 监听也会阻止双栈改绑。旧 IPv6 实例与健康响应保留。
- 0.4.10 写入真实索引后，beta3 因无效 TLS 配置退出。不同数据目录时恢复旧服务并按原 ID 读回文档。共用目录时两版保持停止，原偏好和索引保留。显式重开 0.4.10 可读到同一文档，测试监听全部回收。

## 复跑命令

```sh
CARGO_TARGET_DIR=SHARED_TARGET CARGO_INCREMENTAL=0 \
  python3 -B tests/ui/verify-zincsearch.py --empty-only --screenshots-dir EMPTY_OUTPUT
CARGO_TARGET_DIR=SHARED_TARGET CARGO_INCREMENTAL=0 \
  python3 -B tests/ui/verify-zincsearch.py --skip-empty --online 0.4.10 \
  --beta-archive ZINCSEARCH_BETA_ARCHIVE --screenshots-dir FULL_OUTPUT
FLYENV_TEST_ZINCSEARCH_STABLE_ARCHIVE=STABLE_ARCHIVE \
  FLYENV_TEST_ZINCSEARCH_BETA_ARCHIVE=BETA_ARCHIVE \
  cargo +stable test --offline --locked -p flyenv-zincsearch --test live -- --ignored --nocapture
```

本地网络需能读取 GitHub 发行 API 和归档。缓存复跑以 `--stable-archive ZINCSEARCH_STABLE_ARCHIVE` 代替 `--online 0.4.10`，命令会预核对所给缓存的整包 SHA-256。
