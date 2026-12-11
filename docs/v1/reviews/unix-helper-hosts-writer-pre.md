# Unix Helper 与系统 hosts 写入独立前审

原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，原生 `308258a`。现有 Rust 入口只能读取固定系统文件并生成合并预览。此次独立核对写入、退出、DNS 和安装边界，实测使用内存传输及普通用户临时文件。[已有预览与文件边界](helper-hosts-pre.md) · [原生预览后审](system-hosts-preview-post.md)

| 原版实际链路 | 必须覆盖的结果 |
| --- | --- |
| 手动编辑 | `Host/Hosts.vue → Host/UnixHosts.ts → App-Node-FN(host.readHosts/replaceHosts) → AppNodeFn → fork/module/Host/UnixHosts.ts`；`host.readHosts()` 返回 content/digest；`host.replaceHostsContent({content,digest})` 需要原摘要。失败保留编辑文本。保存中继续输入时，读回与提交内容一致才更新新草稿的摘要；若文件被其他人改过，旧草稿仍保留原摘要。 |
| 站点自动同步、开关 | `HostsSettingsController → app-fork:host writeHosts(write,ipv6) → Host.index → UnixHosts.syncUnixHosts`。从完整站点登记计算托管主域及别名，默认同时写 IPv4 与 IPv6；取消写入则清托管块。Go 的 sync/clear 参数是 `{entries:[{ip,domain}],digest}`；clear 只接受空项。原 Helper 只校验文件格式的分隔符，业务域名与 IP 归宿主派生。进度 code 200 不代表完成；最终 code 0 且 data 为 true 才改开关。磁盘偏好保存失败独立提示，已提交 hosts 不再写。 |
| 关闭 | `Application` 先阻止新的服务/站点任务并等待已受理工作，随后 `ServerManager.cleanHosts()` 在 Unix 调 `finishUnixHostsEditing()` 再 `syncUnixHosts([])`；服务停止和清理可并行。完整编辑和自动同步均排入 Promise 队列，上一项失败不毒化队列。关闭后拒绝非空同步及修改，允许最后一次清理。清理从系统快照开始，不能依赖仍有登记站点。退出、用户全篇编辑及自动同步共享文件边界。 |
| 系统文件与 DNS | Go 的 `unix_dispatch.go/unix_hosts.go` 固定文件目标，快照 sha256，限制 1 MiB；上锁、重读身份和摘要、保留权限和平台元数据，再原子发布。完全相同的内容不会改 inode 或触发 DNS。macOS `UnixHosts.refreshDNSAfterWrite` 只在写入有变化时调用 `host.dnsRefresh`；该方法有两项固定刷新动作，失败保留写入成功。Linux Go 同样声明 resolver 方法，但原 Unix 站点写入链只在 macOS 调用。 |
| Helper 版本、权限和取消 | `AppHelper.ensureReady` 合并准备、失败通知安装需求、本次业务仍失败；用户接受安装/修复后仍需健康握手，终端安装由 main 等实际退出。原版签名资源、协议版本 50、受信策略身份、端点/对端身份和经过鉴别的固定业务方法共同构成边界。旧服务未停、授权取消、发布失败或握手不合规均有独立终态。macOS 安装按受控位置暂存验证后再发布，先停止旧任务。Linux 原安装/系统服务能力与 macOS 签名授权另验，Windows 走另一实现。 |

历史 `6d56c61a` 跳过不变的写入；`072bd1b2` 涉及启动时同步；`96a8f0bf` 收窄 macOS 特权边界；`f2727a14` 处理签名发布资源的隔离属性；`c3e32496` 处理重复安装提示。Helper 契约静态工具对动态选择 sync/clear 的调用发出“未直接调用”警告，下面的队列测试实际观察到两者。

## 本机实测

- 固定检出归档中，`tsx scripts/helper-contract-check.ts` 通过 39 个注册方法；`tsx scripts/helper-version-sync-test.ts` 通过 Go、应用、macOS 安装资源版本 50 的一致性检查。
- `tsx scripts/macos-helper-installer-test.ts` 通过 12 项。原脚本把暂存、发布目标及 launchctl、安装/进程工具替换为夹具；签名不通过、旧任务延时退出、停止失败、发布失败、引导失败、受控 ACL、目录权限与临时目录回收均在私有目录检查。没有运行原版 daemon，也没有更改系统任务。
- macOS arm64、Go 1.26.11，以普通用户运行下列 Go 用例。13 个顶层测试通过，其中包括真实临时文件的原子更换、旧摘要拒绝、重复清理、CRLF、ACL/xattr 和文件标志保留。实际系统 hosts、DNS 和权限未参与。

```sh
cd src/helper-go
go test -p 2 -count=1 -v -run '^(TestManagedHosts.*|TestHostsContentAndConflict|TestHostsNoChangeAndHardlink|TestDarwinHostsNativeMetadata|TestDarwinHostsRejectsNonMutableFlagsWithoutTemporaryFiles)$' .
```

- 独立脚本直接加载上述 pin 的 TS 模块，仅向其提供逐项规定的内存依赖，执行取消 → 已入队同步 → 退出清理，断言 DNS 失败没有重写、Linux 分支没有刷新、关闭后新编辑被拒绝、进度与真正成功分离、偏好保存失败、并发草稿的摘要保留。两条平台分支在同一台 macOS 执行，Linux 的 OS 层尚无本次证据。[复现脚本](../../../tests/parity/verify-original-unix-hosts.cjs)

## 首段准入

从现有 Rust 全量站点登记和只读快照产生 typed 的 sync/clear/replace 计划。用户确认只消费本次计划，已取消、过期或服务内容已被更改的计划无写入；并发操作、保存中的草稿、新旧站点登记、退出清空与 DNS 诊断分别验收。生产固定目标及受信 Helper 部署校验由宿主承担，未取得可信授权时保留当前原文和预览、明确报告不可用。先用普通用户的私有 Unix socket、独立进程和私有绝对目录验证请求、真正字节发布、无变化、失败及回收；这类结果仅证明传输和状态机。原版签名安装/协议授权、真实系统 hosts/DNS、Linux/Windows 必须各自保留实机验收入口。
