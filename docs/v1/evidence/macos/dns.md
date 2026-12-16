# DNS Server · macOS arm64

基准 [Vue 与 SCSS 实拍](original/dns/README.md)，仅在隔离目录运行普通 App.tsx。正式 127.0.0.1 UDP 53 返回 permission denied，未改系统 DNS、hosts 或权限。运行成功和外部设备请求尚未验证。

| 状态 | 英文浅色 1200 | 中文深色 900 |
| --- | --- | --- |
| 空闲与清空 | [图](dns/en-idle.png) | [图](dns/zh-CN-idle.png) |
| 源码 | [图](dns/en-config.png) | [图](dns/zh-CN-config.png) |
| 常用 | [图](dns/en-common.png) | [图](dns/zh-CN-common.png) |
| 地址下拉 | [图](dns/en-bind.png) | [图](dns/zh-CN-bind.png) |
| 自定义值重进 | [图](dns/en-bind-custom.png) | [图](dns/zh-CN-bind-custom.png) |
| 回环 | [图](dns/en-fixed.png) | [图](dns/zh-CN-fixed.png) |
| 启动失败恢复 | [图](dns/en-start-result.png) | [图](dns/zh-CN-start-result.png) |

- `python3 -B tests/ui/verify-dns.py --screenshots-dir OUTPUT` 12 组附着步骤通过。语言默认上游、resolveIP 大小写、改 bind 后保留 extra、回环绑定和失败后可操作。首轮脚本误以为保存后按钮会禁用，核对 Conf 后改等通知并断言文件。
- `cargo test --offline --locked -p flyenv-dns --lib -- --include-ignored --skip real_loopback_dns_port --nocapture` 11 通过，1 过滤。初次直跑 real_loopback_dns_port 在本机绑定失败。macos_listener_permission 单独确认错误与停止状态。高端口实际 UDP 查询、重复启动、同端口重启、抢占失败、退出立即重绑、TTL、历史、规则、站点失败和缓存已测。截断响应测试在回环 HTTP 模拟四次截断后切换，线上协议仍只允许 HTTPS，未验证真实公网 DoH。
- `cargo clippy --offline --locked -p flyenv-dns --lib --tests --no-deps -- -D warnings` 通过。复用网卡枚举后 `cargo test --offline --locked -p flyenv-http-serve --lib interfaces::tests` 1 通过。架构 runtime、自测和 check-wire.py --write --self-test 通过，63 类型、326 方法。
