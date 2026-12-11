# Caddy 日志与切换回滚独立后审

行为项 `caddy.foreground-service`，审查人 visual。macOS arm64，审查冻结点 `cc90ec3`。物理清空、按已保存的显式参数轮转以及服务代次回滚的主路径有真实双版本证据；手工编辑主日志 writer 后的默认值和未支持配置有差异。[正常日志实测](../evidence/macos/caddy-journal.md) · [切换与回滚实测](../evidence/macos/caddy-recovery.md)

- 正常配置先由所选真实程序 adapt，再把语法验证用的文件输出指定到临时目录。实际服务的标准输出和诊断通过私有 UnixStream 汇到一个追加 writer。clear 在该 writer 互斥区内排空已入队的数据，截断当前文件。归档使用另一条有界通知队列；未完成的压缩保留源文件。错误进入服务 owner 的状态。两引擎的真实用例覆盖五份有效 gzip、清空后新请求与实际文件首字节、次级日志和结束诊断。
- 运行中切换先预留新增监听、保留旧运行快照。候选实际启动失败时可以从快照恢复旧引擎并给出新 PID；恢复也失败时回执包括两份错误并清除运行 PID。进入 superseded/closing 后绕过恢复。测试中的门只延迟这次候选真实 run，旧/新监听、HTTP 与退出均由实际引擎完成。此处核对了代码和可复跑的已执行流程，未再独立制造进程启动故障。
- 落盘默认模板明确写了 1gb / 5 / 720h，两引擎适配为 954MiB / 5 / 30 天。另行独立实测用户显式选择主文件 writer、只填写 roll_size 1mib 的配置：两版 adapt 都只输出文件名、output 和 1MiB，不填保留数或期限。在临时目录给每个真实引擎各发 650 次本机 HTTP 请求（每个 URL 约 12KiB），两个引擎均留下 7 份归档。`cc90ec3` 的受管 writer 此时会删到 5 份。两个固定版本的引擎对显式 writer 的省略/零值采用 100MiB、10 份、90 天。[2.8.4 FileWriter](https://raw.githubusercontent.com/caddyserver/caddy/v2.8.4/modules/logging/filewriter.go) · [2.11.2 FileWriter](https://raw.githubusercontent.com/caddyserver/caddy/v2.11.2/modules/logging/filewriter.go)
- 2.11.2 的真实 adapt 还接受 roll_compression none、zstd 及 roll_interval 1h。主 journal 只读取 roll_gzip 并随即把适配的 file writer 改写为 stderr，原校验会静默放行它未执行的策略。原生需让不支持的主 writer 策略返回可见的配置错误；次级独立文件继续交实际引擎处理。系统 Caddy、全盘扫描、系统信任及其它平台未参与本次对照。
