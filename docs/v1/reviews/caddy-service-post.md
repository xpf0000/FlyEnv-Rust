# Caddy 首段独立后审

复核原版 c39c72d 与原生 3050fb0。原版 Caddy/Index.vue 调用公共 ServiceManager、VersionManager、配置和日志页；fork/module/Caddy/index.ts 通过真实安装的 run --config … --watch 保持前台。静态模板的全局日志配置会按 1GB 滚动，保留五个归档、720 小时。复读相关历史 548e4c52、d728f6a3 与 96a8f0bf，并对照[前审](caddy-service-pre.md)。

| 项目 | 独立复核结论 |
| --- | --- |
| 安装身份、服务与回收 | 两个用户级真实 Caddy 的版本探测、私有回环 HTTP、对已占监听的拒绝、旧 PID/HTTP 保留、文档共享、进程级重开与退出回收通过。原生每次启动生成新的私有 JSON 并等待该次唯一探测响应。 |
| 主窗口 | 核对生产正常窗口两张服务图和两张日志图。页签及顺序与原版一致，真实高亮分别落于 2.8.4、2.11.2，服务开关与 PID 78499、78805 分别对应。另一行仍能启动。两张日志图显示外部请求的 200 和 404、行号及底部操作。独立后审使用已捕获窗口，未重新驱动此轮 AppKit；未取得同数据原版 Caddy 窗口图。 |
| 切换与失败恢复 | 当前普通行与组共用 startVersion。组请求 B 可能替换与其无关的运行 A。候选在预检后实际启动失败时，旧进程已停且旧 Plan 已回收，此时不具备恢复机制。需要单独的行与组动作，并以迟发错误覆盖恢复及恢复失败。 |
| 路径、监听与信任 | 两个真实引擎的正常、全部位于临时根内的配置经 adapt 输出三项独立文件引用，分别是 storage.root、HTTP handler.root 及日志 writer.filename。原生逐项检查已声明监听的回环地址及非特权端口、关闭 admin/自动 HTTPS、明示 PKI 的 install_trust、可选 storage 的位置。它没有逐项限制 HTTP handler / 日志 writer 的目标和作用，原文的 import 也先由 adapt 解析。要把完整编辑器称为受管私有文件能力，还须定义所支持指令并审查实际资源边界。该项仅核对正常根内路径以及生产源码。 |
| 文档与热加载 | 共用 Caddyfile 和默认副本，修订检查、适配、真实 validate 和确认后定向重启得到验证。直接在外部编辑文件不会触发原版 --watch 的自动应用。现有产品采用手动确认后应用的模式。 |
| 日志 | 正常读取、追加与真实外部请求有据。默认的进程 stdout/stderr 继承父进程打开的 caddy.log，生产代码未设置原版滚动边界。轮转后既有写句柄仍引用旧文件，需明确指定活动文件的写入所有者。 |
| 平台及来源 | 已接 macOS 包目录和正常页，静态发布物、Windows、各 Linux 打包布局、Host 命名站点、PHP 及 TLS 另行验证。 |

两条独立命令均退出 0。在 macOS arm64 临时根，原版前台流程的 2.8.4、2.11.2 PID 分别为 81568、81575，均成功获取 HTTP 200 和日志并结束。原生正式应用回归 1/1。用于独立编译的目标是 APFS 克隆，使用独立的 flyenv-platform 与 flyenv-module-api 构建指纹；两套二进制在测试内只读使用。

```sh
python3 tests/parity/verify-original-caddy.py /opt/homebrew/bin/caddy "$HOME/Library/PhpWebStudy/env/caddy/caddy"
FLYENV_TEST_CADDY_BINS="/opt/homebrew/bin/caddy:$HOME/Library/PhpWebStudy/env/caddy/caddy" cargo test --locked -p flyenv-application --test caddy_service -- --ignored --nocapture
```

初审通过普通服务基线；切换恢复、受管配置范围与全局日志滚动待分别补足。实现这些修订的作者须另交独立复核。
