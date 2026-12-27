# macOS 站点网络和同名 Helper

2026-12-27，macOS 15.0.1 arm64。临时验收和用户指定的长期安装使用不同数据根，分开记录。系统服务名 `com.flyenv.helper`、套接字 `/private/var/run/flyenv-helper/helper.sock`、托管块边界 `#X-HOSTS-BEGIN#` 与 `#X-HOSTS-END#` 沿用原版。客户端通过 Rust 公共提权和 Helper 客户端发请求。系统写入、分域文件、UDP/TCP 监听与缓存刷新由本仓库的 Go Helper 处理。

## NET10–14 · 经授权的临时作用域

用独立备份保护旧服务、策略、密钥、系统 hosts 及启动项。临时根为当前用户拥有的 `/private/tmp/flyenv-live-*`，内有 `.disposable-site-network` 标记。下列命令会产生真实系统写入，须先单独授权并安排恢复。脚本本身不提供管理员凭证。后端用例在退出 UI 后移走本次私有选项副本，在同一已注册的空登记上验证默认值。

```sh
python3 -B tests/ui/verify-site-helper.py --allow-temporary-system-changes --screenshots-dir "$D/live"
cargo test --locked --offline -p flyenv-application --test site_network -- --ignored live_site_network --nocapture
```

两条命令均需在上述临时根设置 FLYENV_TEST_SITE_NETWORK。实测使用 5c97d2e7 的应用及随后提交到 f25f5d9d 的开发安装中转修正。此阶段 Go 二进制摘要前缀 ba7ec94a46939837。未启用后续的本机 test 接管。

| 编号 | 实际动作和可核对结果 |
| --- | --- |
| NET10 | [打开 DNS 面板](helper-before.png)识别旧版 v50。首次安装遇到 macOS 拒绝管理员子进程读取桌面源码目录。调试版改用已校验的私有中转副本，复查摘要、签名和退出清理，正式签名要求不变。复测从界面启用 [DNS 单独运行](helper-authorized.png)，系统授权后同名 v51 和套接字就绪。主名及别名在系统 getaddrinfo 均得 127.0.0.1，UDP A 和 TCP AAAA 分别为 127.0.0.1、::1，未登记子域无地址，hosts 摘要不变。 |
| NET11 | 新数据根初次开启 hosts 拒绝覆盖另一个根的旧托管块。通知遮挡按钮导致第一段自动化超时。按同根同摘要重开，[冷启动](helper-after-cold.png)仍保留原文件，复测确认取消无写入，确认同步后才接管。驱动已增加等待通知消失的步骤。随后[两开关同启](helper-both.png)，关闭 IPv6 后私有映射、系统托管块和 DNS 同时撤去 IPv6。 |
| NET12 | 通过站点编辑器修改主名和别名，两条旧规则和地址失效，新名生效。[站点条目页](helper-entries.png)仅列当前登记。手工编辑取消无改动，确认后增加测试注释，撤回注释，再清空并同步。重新同步后的 SHA-256 前缀 8934c506d67f8be9 与手改前一致，手改后为 4524ac614ea6e2ed。 |
| NET13 | 正常退出撤销本次托管块和路由，释放监听，保留开关。[重新打开](helper-restarted.png)无须再次安装，再关闭分域只用 hosts。删除最后一个站点后[规则清空](helper-empty.png)，已关闭两个开关。 |
| NET14 | 正式 AppContext 经真实 Helper 运行 live_site_network，1 项通过。覆盖已绑定根的默认 hosts、不同根拒绝、仅分域、更名、一次性票据、删除和关闭。另以已有 .test 制造真实冲突，分域失败时独立 hosts 发布仍成功，关闭 IPv6 及部分成功后的回收均验证。 |

临时验证结束后，由独立回滚流程还原到运行中的同名 v50。系统 hosts 的 SHA-256 前缀 9084a3e2f57bb6f3、原 test 规则 388b5f50173389e3 均匹配，策略、原程序与启动项逐一核对。完整系统文件、认证密钥与个人站点不入库。

## NET15 · 指定 test 规则的保护边界

用户随后明确保留同名 v51、绑定新版默认目录，仅对本机既有 test 规则允许备份后接管，关闭时恢复。其他机器的同文规则仍报告冲突。授权范围与前审见 [M5–M6](../../../reviews/module.hosts-main-pre.md)，实现见 [Helper 说明](../../../../../helper-go/README.md)。

f25f5d9d 在 macOS 私有目录及真实回环端口运行 `go test -race -mod=readonly ./...`、`go vet -mod=readonly ./...`、`CGO_ENABLED=0 go build -mod=readonly -o /dev/null .` 均通过。系统链接器对 Go 竞态对象报告 LC_DYSYMTAB 警告。覆盖两轮启停、模拟丢失内存状态后重新接续、只移除最后一个 test 名、端口占用、其他后缀冲突、暂存失败与回滚、并发替换、缺失或改写备份、链接、权限和目录替换。先复现另一绑定可占用丢失的公开条目、闲置的外部变更会影响无关后缀两例，修正后通过。另核对恢复中的大小写冲突。无 cgo 仅为构建检查，受保护操作仍要求原生 ACL 支持。

## NET16–18 · 默认目录实际交付

在本机正常使用的 NSH 开发窗口上确认当前登记与默认目录一致。此处没有借用临时注册根，未改写原站点登记。f25f5d9d 的 Go 源经本机调试版离线构建和 ad hoc 签名。检查签名标识、运行器嵌入的摘要及安装后的文件一致。此次使用与 Rust 安装入口相同的内嵌安装脚本、启动脚本和 plist，合并一次本机管理员备份授权。原生界面触发安装已在 NET10 单独实测。

- NET16 先检查旧策略、二进制、原文件身份和摘要。管理员确认后在 root 私有目录备份 test 并写入只针对该规则的授权。原安装回滚包保留到正式 Rust 的 Endpoint::system().health(&[51]) 通过，另验当前数据根摘要、用户和 siteNetworkRevision 2。系统服务 PID 2848，版本 51，进程持续运行。绑定 `~/Library/Application Support/FlyEnv-Native-PoC`。安装时 test 原件仍是 21 字节、root:wheel、0644、inode 39840558。默认根的系统 hosts 抽屉确认同步，管理区外的非空行保持一致。安装后的 Helper SHA-256 为 `465fbda24a90ea22f8feabc1e47c3d14f52d3e4aea5a6cd8aeaafd71c1a2ee8a`，当次应用程序为 `5023ddc597436f1ec3753bb844016be310506a2a4ad91da69970c1142b4c4c11`。
- NET17 DNS 面板先关闭 hosts，确认系统文件不含默认站点。在面板开启分域，`scutil --dns` 显示 test 由 127.0.0.1:1053 处理。系统 getaddrinfo 同时返回 127.0.0.1 与 ::1。直接向该监听器查询 UDP A 与 TCP AAAA 分别得到相同结果。在面板关闭 DNS 后，test 原 inode、SHA-256、属主、0644 和 21 字节完全恢复，系统规则不再有 port 行，原默认端口 53 生效。TCP 连接关闭，1053 的 UDP 和 TCP 分别可重新绑定。
- NET18 依次在面板重新打开 DNS 和 hosts，保持 IPv6。正常窗口回到站点列表。三个偏好均为 true，系统 hosts 只含一个原边界的托管块，带这条登记的两个回环地址。系统 hosts 摘要前缀 dd9487403ea44cf8 与 NET16 确认同步后相同。再次查询系统和两种传输都通过，进程 PID 不变。没有二次安装或系统授权。原件在 DNS 开启期间存于受保护目录的 test 中，另存有本机管理员备份 original。关闭 DNS、移除最后一条对应登记或正常退出会还原原件。

已知范围为本机 macOS arm64 调试构建。这里的独立系统授权不授予其他数据根或机器。正式 Developer ID 签名、发布、公证、Windows 和 Linux 不在本次验收内。其他客户端需要兼容同名 v51 的绑定与鉴权。没有改动机器的通用 DNS、网络接口、系统目录权限或 VPN 设置。
