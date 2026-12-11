# macOS 站点页系统 hosts 预览

2026-12-11，macOS arm64，原版 c39c72d、原生基线 6d86df9。原生入口为 Site → Open Hosts，右侧抽屉占窗口宽度的 75%。本轮使用临时应用根、保留的 .invalid 测试域名后缀及只读系统文件。截图只显示新建站点的四条记录。[原生窗口截图](system-hosts-preview-site-entries.png)

| 实际命令 | 结果 |
| --- | --- |
| `python3 tests/ui/verify-system-hosts.py --screenshot docs/v1/evidence/macos/system-hosts-preview-site-entries.png` | 退出 0。正常 App.tsx 从全新应用根进入，Rust 读取 /private/etc/hosts。临时清单中历史 Tomcat 站点和别名各有 IPv4、IPv6 行，sub.localhost 排除。实际切换站点条目与合并预览，故意损坏私有清单后仍可读系统原文，恢复清单、刷新并再次打开成功。进程退出后，系统文件的设备、inode、mtime 与 SHA-256 对比相等。 |
| `nsh test tests/ui/SystemHosts.test.tsx --target macos` | 退出 0。单独的窄窗 fixture 注入拒读，出现错误并能原样重试。原生正文只读。关闭等待中的抽屉并重开，再返回上次请求，新视图保留最新正文。 |
| `cargo test --locked -p flyenv-hosts` | 退出 0，7 项。临时磁盘回归覆盖第三方同名映射、BOM、CRLF、无末尾换行、旧摘要冲突、重复与歧义标记、无变化 inode、超限和链接文件，以及完整历史站点登记。 |
| `cargo clippy --locked -p flyenv-hosts --all-targets -- -D warnings` | 退出 0。 |
| `python3 scripts/check-wire.py --write --self-test`、`python3 scripts/check-architecture.py --runtime --self-test` | 均退出 0。wire 验证 31 个公共 DTO/枚举与 40 项专属方法；回归输出在保存协议样本前屏蔽当前系统文件内容与摘要。 |
| `nsh check App.tsx`、`tsc -p tsconfig.json --noEmit --skipLibCheck` | 均退出 0。使用原版 node_modules 中的 tsc。 |
| 原版 `go test -p 2 -run '^TestManagedHosts' -count=1 -v .`、`go test -p 2 -run '^TestHosts(ContentAndConflict\|RejectsSymlink\|NoChangeAndHardlink\|IntermediateSymlink)$' -count=1 .` | 均退出 0。使用现有 Go 1.26.11；第二组实际在 Go 测试创建的临时根发布新 inode、拒绝旧版本并核对文件身份。 |

单独运行 `python3 scripts/check-architecture.py --runtime` 退出 1。基线 6d86df9 已有 PostgreSQL Rust manifest，尚无 PostgreSQL TSX module。检测列出的差异限于 PostgreSQL；Hosts 两侧均为原有空能力表，调用方通过模块专属只读路由访问。需在 PostgreSQL 组合合入后由主线再跑。

新工作树首次共用 Cargo 输出时，NSH 的生成工具遇到 SIGBUS。为本树 native、describe 与 macos-host crate 使用独立开发 profile 指纹后重新生成，正常窗口与组件回归通过。初版运行夹具在宿主接管空目录之前写入站点，触发正常的目录归属拒绝；最终夹具先等正常 Site 页面初始化，再写临时测试登记。

托管条目以 Go 的五空格分隔及默认双栈生成。Unix 规则允许原位替换第一个完整块、移除后续完整重复块；残缺标记时仅保留当前正文。系统文件写入、DNS 刷新、正式 Helper 授权及低端口启动属于后续 W6。Linux 固定路径、Windows broker 与系统面板的真实系统经历须分别验证。[前审](../../reviews/helper-hosts-pre.md)

主线已通过架构运行时对照。后审复现原版子串匹配把普通标记示例之间的第三方映射当成托管内容。修订只识别独立标记行，保留文件开头的 BOM、外部注释、CRLF 与原始映射。已计算的站点条目与合并结果分别交给窗口，因此残缺标记仍可查看原文及站点条目。Rust 回归现为 8/8；正式路由另外验证调用方路径和条目参数被拒、链接的私有清单报错、外部文件及真实 hosts 保持原样。
