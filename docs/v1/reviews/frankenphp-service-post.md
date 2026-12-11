# FrankenPHP 已安装服务与日志独立后审

审查人 visual，macOS arm64，集成冻结 `e4f831e`、`726d4e7`，原版 `c39c72d`。两套本地引擎在新数据根分别启动并执行 PHP，服务表两组内嵌版本与实际 banner 相符。已安装服务、普通用户本地 PHP 运行、版本化启动日志通过本段审查。[原生四张正常窗口实拍](../evidence/macos/frankenphp-service.md) · [原版重放证据](../evidence/macos/original/frankenphp/frankenphp-renderer.log)

| 真实引擎 | PHP / 内置 Caddy | 本次私有进程与监听 | stdout / stderr 快照 |
| --- | --- | --- | --- |
| 1.10.1 | 8.4.16 / 2.10.2 | 24690 / 50428 | 18 / 949 字节 |
| 1.12.2 | 8.5.5 / 2.11.2 | 24695 / 50435 | 17 / 19 字节 |

从 Git 直接读取原模板，加入私有 vhost 与回环监听，使用同一可执行文件依次 adapt、validate、run。两套真实 PHP SAPI 返回字符串 `frankenphp`、对应 PHP 版本与本次文档根。pidfile 对应本人子进程，退出状态 0，随后监听关闭。两套模板显式 `100mb / 5 / 720h`；适配结果为 96 MiB。原版两个配置文档通过真实 Config.vue/Monaco 逐字核对，各 1590 字节；启动日志则用与 AppKit 验收相同的 PHP stdout/stderr 标记逐字核对。原版直接启动 Caddyfile，当前 Native 启动已适配并验证的 JSON；进程代次、临时路径及 1.10.1 启动诊断行随运行改变。

- **服务表**。原版 1200×800 窗口显示 Service、Version、Configuration、Log，PHP 和 Caddy 各 90px，另有备注、环境、别名和固定操作列。两套选中/运行状态在独立原窗分别重放。新版同宽度显示两组真实组件值、整行高亮、直接切换入口和受管 PID；备注等移到行详情，当前无专门的 Version 页签。[原版 1.10.1](../evidence/macos/original/frankenphp/original-frankenphp-1.10.1-service.png) · [原版 1.12.2](../evidence/macos/original/frankenphp/original-frankenphp-1.12.2-service.png)
- **日志**。原版 Log.vue 在卡片内切换两个版本化文件，底部有打开、刷新、清空。新版保留两个通道、行号和工具，同时使用原生搜索、换行及概览。1.10.1 保留实际启动诊断，1.12.2 误差可精确分离：只写测试标记时对端错误流仅一行加换行。AppKit 截图中高亮来自明确执行的搜索，原版截图未执行搜索。[原版 1.10.1](../evidence/macos/original/frankenphp/original-frankenphp-1.10.1-error.png) · [原版 1.12.2](../evidence/macos/original/frankenphp/original-frankenphp-1.12.2-error.png)
- **Caddy 共存**。复查集成 `journal.rs`、`runtime.rs` 和服务组合。Caddy 的 `1gb/5/720h` 模板与显式主 file writer 省略字段后的 `100 MiB/10/90 天` 保有不同来源；只在 Caddy 路径把主日志交给受管追加/轮转 writer。FrankenPHP 有独立数据根、日志及 worker，启动流追加到自己的版本化文件，结构化全局日志由该引擎写入。现有集成用例核对并行 Caddy 原 PID/HTTP、两版独立 PHP SAPI/启动日志、失败切换后原 PID、关停回收；本次独立复跑的是原版模板及 Electron，未占用主线原生构建目标。[Caddy 显式 writer 实测](../evidence/macos/caddy-journal.md)

复现先运行 `python3 tests/parity/verify-original-frankenphp.py --original ../FlyEnv --renderer-fixtures OUTPUT BIN_1_10_1 BIN_1_12_2`，再运行 `python3 tests/parity/verify-original-renderer.py --views frankenphp --original-checkout ../FlyEnv --frankenphp-fixtures OUTPUT --screenshots-dir SHOTS`。全程未使用系统授权。Windows ini、受托低端口、静态/tap 安装、独立 Host/TLS/worker 与托盘仍按原前审保留。[适用范围](frankenphp-service-pre.md)
