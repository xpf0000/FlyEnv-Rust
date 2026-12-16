# Numa · macOS arm64

[原版四页与无安装态](original/numa/README.md) · [独立审查](../../reviews/numa-post.md)。2026-12-16，隔离应用目录及 HOME。仅执行官方二进制、配置路径和版本探测，未安装系统服务或修改主机 DNS。

- 原版 one-env mac arm 报 24 个版本。GitHub 官方 [0.25.4](https://github.com/razvandimescu/numa/releases/tag/v0.25.4) 的 numa-macos-aarch64.tar.gz，4,629,810 字节，SHA256 `d4301bb0787800cef63dc92e370f0894f01a4634bb928ed6974aa9bf16d95160`。单文件版本输出 numa 0.25.4。
- `python3 -B tests/ui/verify-numa.py --archive ARCHIVE --screenshots-dir OUTPUT`。英语缓存安装后核对受管回执。两轮以安全测试配置启动，禁用外部订阅及代理。等待 3 秒后用 ps 和 lsof 复核启动参数、PID、回环地址及端口。dig project.numa.test 返回 192.0.2.14，管理页 GET / 返回 200 HTML。英语普通停止，中文重开后运行中确认移除。两轮 PID 消失、TCP 关闭、UDP 重新绑定成功，卸载后保留原始配置与数据标记。
- `cargo test --offline --locked -p flyenv-numa --lib` 8 通过，`cargo test --offline --locked -p flyenv-core --lib service::retry_tests` 1 通过，88 项过滤。架构 runtime、自测、TypeScript 和桥接 63 类型、327 方法通过。共享依赖变动需要重编应用，包括其它模块，未跑无关模块全套测试。
- 未实点浏览器、Homebrew、托盘或启动组。未接入其他客户端。未测试 Intel Mac。

| 界面 | 英文浅色 1200 | 中文深色 900 |
| --- | --- | --- |
| 安装和移除 | [静态列表](numa/en-static.png) | [运行中卸载](numa/zh-remove.png) |
| 已安装 | [图](numa/en-installed.png) | [图](numa/zh-installed.png) |
| 已停止 | [图](numa/en-stopped.png) | [图](numa/zh-stopped.png) |
| 运行 | [图](numa/en-running.png) | [图](numa/zh-running.png) |
| 配置 | [图](numa/en-config.png) | [图](numa/zh-config.png) |
| 日志 | [图](numa/en-logs.png) | [图](numa/zh-logs.png) |
