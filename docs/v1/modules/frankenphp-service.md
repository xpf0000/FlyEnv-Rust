# NOW · FrankenPHP macOS arm64 · PARTIAL

仅 module.frankenphp。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 7315700bef3dc359b74c63fcaa6499346855b4d7，最后产品代码 a826c4f088fae00b55623ef2935ae1f993636a95。其后的驱动、证据及审查不更改产品。NSH 开发宿主 SHA256 0ce8a06fd78ca45e312b441f594f7b57d785d9134ed72b6738fd1de806cdcd28，逐次构建脚本，拒绝热更新。不涉及其他平台或发行验收。

旧目标专属门禁按用户要求移除，旧测试结果不计入本轮。保留共享消费者的断言。9 项由 /root 负责，CLOSED 0，DELTA 6，NEW 3（catalog、static、brew）。行为 IN_PROGRESS 4，BLOCKED 5，VERIFIED 0。18 个方向断言 PASSED 9、NOT_RUN 1、BLOCKED 8。实测仅限[索引](../evidence/macos/frankenphp-native.md)所列范围，33 项公共条件单独列出。没有签发严格通过索引。

| 工作包和行为（前缀 frankenphp.） | 进度与未决条件 | 定向恢复 |
|---|---|---|
| entry、discovery | 实窗选择、窄窗、菜单及缓存替换通过。原生图标、失败行、部分输出及 Finder 打开对象未完全核对 | 按索引 commands 的私有环境核对 Open 实际目录，再补分流探测 |
| catalog、static、brew | 静态真实下载 1.14.2 通过。目录异常、重下和完整请求计数待验。真实 Homebrew 查包通过，安装预演将升级已装的 11 项。未获升级授权。原版自动加 tap 和二次 info 与已有保护及实现有差异 | 只读运行 franken-brew-window.py，系统变更前重新核对预演与授权，不信任整仓库 |
| config、logs | 面板、运行中保存换代、轮转和普通用户拒绝写入已测。已有预检顺序、同目录冲突、root 日志保护分支未签结 | 见 files、restart、franken_catalog。需受控特权夹具才能补 root 所属文件分支 |
| foreground-service、sites | 两版真实请求、托盘、组控、MCP、TLS 及反代已测。1.12.2 间歇早退 139。既有 PID、候选校验、监听和 worker 约束保留。Host 补缺、旧字段及模板差异待解 | 见 no-sites.txt 及 default。补上游进程诊断，真正确认根因前不能改线程默认值或放宽检查 |

跨页静态任务归模块 provider，下载取消后不发布。包任务归共享终端会话，结束确认后刷新。服务归 OwnedService，以所选执行文件和代次监管，停止和退出释放。配置保存按修订保护。未申请后台提权，未改系统 PATH、证书或服务。

主集成下一步为定位 1.12.2 启动崩溃。[线程及 INI 对照](../evidence/macos/frankenphp-native.md#补充诊断与共享影响)未捕获原始故障栈。LLDB 批处理启动超时，下一次先在有本地调试能力的隔离环境确认调试子进程可启动，再捕获首次 SIGSEGV 的原始调用栈，勿原样循环或用 1.10.1 代替。Homebrew 授权单独等待，不触发其他目标。

[行为记录](../migration/frankenphp-service.json) · [独立前审](../reviews/frankenphp-service-pre.md) · [独立后审](../reviews/frankenphp-service-post.md) · [实测及命令](../evidence/macos/frankenphp-native.md)
