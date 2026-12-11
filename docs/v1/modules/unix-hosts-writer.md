# Unix hosts 写入与 Helper 授权

用于站点页面的“打开 Hosts”。现有三个标签仍可读取系统文件、查看站点派生条目和合并预览。普通安装缺少与当前应用绑定的受信写入端点时显示授权不可用。已有原版 Helper 的 socket 本身不足以证明本应用获得写入授权。[原版源码、历史和回归](../reviews/unix-helper-hosts-writer-pre.md)

| 应用入口 | 结果和失效条件 |
| --- | --- |
| `systemHostsWriterStatus({})` | 验证固定端点和握手，返回 available、reason。该调用只在打开或刷新编辑器时发生。 |
| `prepareSystemHosts({action,digest,content?})` | sync 从 Rust 读取站点登记，clear 只生成清除托管块的计划，replace 需要限定为 1 MiB 的 UTF-8 文本且不能含 NUL。计划返回 id、action、path、digest、changed。新计划使旧计划失效。 |
| `cancelSystemHosts({id})` | 只释放同一张未消费的票。取消后的草稿仍留在输入框。 |
| `commitSystemHosts({id})` | 用户确认当前动作及文件后调用。每张票有效 90 秒，只能领取一次。Rust 和受信端分别检查同一文件的设备、inode 和 SHA-256；sync 还重查原始站点清单。已消费、已取消、超时、同内容换 inode、换 Helper 会话或文件被修改均须重新预览。成功返回 changed 和独立的 DNS warning。 |
| 退出 | 先关闭新写入入口，再等待在途写入。只有本次应用确认 sync 的托管块会在退出时请求清除，退出清理保留块外的外部编辑。若第三方更改了托管块、写入回执未知或已明确清除，则不会盲目重放。退出清理出错向应用关停流程返回。 |

## 宿主与帮助程序

生产客户端固定连接 macOS 的 `/private/var/run/flyenv-helper/hosts-v1.sock` 或 Linux 的 `/run/flyenv-helper/hosts-v1.sock`。它检查 canonical 路径、根所有的 socket 和父目录、目录写权限，以及内核报告的对端 UID。宿主向该连接发送数据根、固定系统文件、适配协议 1 及原 Helper 协议 50，且核对返回的身份和授权。确认票持有准备时的原连接，进程替换不会重连并发送旧票。每次请求和回应有大小限制与三秒期限；适配端必须在发布锁内重新核对请求时限、票号、文件身份及原始摘要，再核对待发布内容的 resultDigest 与已确认预览完全相同。原版 Go 按子串定位标记的边缘情形与新版预览不同，适配端须拒绝不一致的输出，或将已验证的合并文本交给原版带摘要的替换方法。macOS 的刷新请求使用独立授权连接，失败不覆盖成功写入。Linux 写入后不请求 DNS 刷新。

正式签名适配端与安装包仍待交付。部署方需用操作系统对端身份和签名/安装策略验证客户端、绑定其授权数据根，并仅把上述固定方法转交原版 Helper；大文本必须满足原协议编码后的帧限制。普通用户可运行的夹具没有系统写权限，也不随产品注册。当前不使用原版通用 RPC socket，不读取旧授权密钥。未来安装/升级须接受用户的操作系统授权，单独验证签名、原版策略、对端版本、取消或失败后的恢复，再在受控系统镜像验证 hosts/DNS。

首段提供明确点击的写入和本次会话的退出清理。自动响应站点登记变动、持久开启的设置开关、安装/升级交互、macOS 实际系统写入和 resolver、Linux 真机与 Windows 均待后续验证。[macOS 与临时 IPC 证据](../evidence/macos/unix-hosts-writer.md)
