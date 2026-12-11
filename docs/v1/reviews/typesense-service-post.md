# Typesense 服务独立后审

实现 `720370a`，普通窗口证据 `68ccfaf`，原版源码 `c39c72d`。macOS arm64，两个已安装发行版都在新临时目录与回环网络中运行。

原版 `src/fork/module/Typesense/index.ts` 在空目录生成共用 INI/.default，取 server.data-dir、顶层 data-dir 或默认索引目录，向引擎传配置及日志目录。原界面文件消费者为 `Typesense/{Config,Logs,Index}.vue`，服务日志位于 typesense/log/typesense.log。新产品使用私有随机凭据、仅回环和默认禁用 CORS；每版索引需有经确认的发行记录以防不兼容写入。静态／软件源安装及 Windows 独立待验。[固定原版前审](typesense-service-pre.md)

| 独立实跑 | 29.1 | 30.2 |
| --- | --- | --- |
| 原版产生配置，真实进程写入、停止、重开 | 52851/52852，PID 86686 → 86963 | 53049/53050，PID 87356 → 87490 |
| 产品 AppContext 实际 API/peering、退出、目录和认证 | 52607/52608，PID 85808 → 86320 | 同组端口，PID 86633 → 87190 |

固定源码回放及公开 AppContext 两项全部通过。版本探测允许这两版真的 --version 返回 1；私有集合文档通过真实授权搜索，错误／空凭据为 401，两个监听归属于监管的实例。任一端口被外部占用时保持旧 PID，迟发失败恢复原引擎和索引。实际保留配置 CRLF、两个区的不同密钥、确认日志清空时旧文件身份拒绝。两次重开均可取回文档，端口最终释放。[原版回放](../../../tests/parity/verify-original-typesense.py) · [产品端到端测试](../../../crates/application/tests/typesense_service.rs)

逐张核对普通窗口实拍。服务表显示 29.1 正在运行、30.2 可选及真实 PID；配置页密钥字段为占位符，API 和 peering 各占一行；Server log 展示 29.1 对指定私有目录初始化的真实记录。此处独立执行的是原版和产品进程；两次普通 AppKit 会话由实施者执行。[窗口证据](../evidence/macos/typesense-service.md)

## 首启失败会错误保留空索引的版本标记

在新建临时根通过正规扫描选取 29.1 fixture。该 fixture 的 --version 委托真实发行版，启动直接退出 41；该分支并无写索引程序。正式 start 返回 start 错误，数据目录唯一条目为本次新建的 .flyenv-release。随后扫描并选择真实 30.2，继续在同一空索引首次启动，实际被 dataVersion 拒绝。故障在独立公开路由测试复现，已发实施者。恢复时须保留所有已有标记及已落盘的数据，只允许撤销失败尝试自己创建、身份未变且目录内唯一的版本标记。
