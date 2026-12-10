# Node 已安装列表与选择

macOS arm64，Darwin 24。正常 App.tsx 打开 NodeJS，Service 表格使用 application.installed 的版本/路径/来源、真实已确认选择、nodePreferences 的备注和目录。原版版本来源与消费者对照见 [独立前审](../../reviews/node-installed-pre.md)。

`python3 tests/ui/verify-node-installed.py --screenshots-dir /tmp/flyenv-node-product` 退出 0。三个正常 AppKit 进程共五段附着式操作。测试在私有 FNM/NVM 目录放置两份真实可执行文件，分别来自 Homebrew node@22 22.23.3 与 MacPorts 22.14.0；两份 -v 均独立核对。测试进程不继承 HOME，工具缓存使用现有 NSH/Rust 位置，业务仅读写新根。原版两套管理器的假目录名与真实执行结果不同。安装表依据实际版本显示。

| 操作 | 外部观察 |
| --- | --- |
| 首次进入，选择 22.14.0，为 22.23.3 备注，切换到 Nginx 并返回 | 两项最初均未选。确认后只有显式选择写入 node/preferences.json，备注以第一项的完整 bin 为键。返回 Node 页面保留两者。运行时行没有伪造运行/停止按钮。[宽窗](node-installed-wide.png) |
| 重开，在已登记扫描路径出现坏版本，移除该目录，缩为 860×640 打开详情 | 两个可运行时及备注与磁盘一致，错误候选有诊断；移除后该项消失，三个文件都仍在。详情展示当前真实选中二进制。[窄窗](node-installed-narrow.png) |
| 在关闭的私有根制造无效 preferences.json，重新进入，修复后刷新 | 错误可见，已选行不可操作，磁盘上的坏数据没有被覆盖。刷新后恢复原有显式选择，文件内容逐字节保持。 |

`nsh test tests/ui/PackageCatalog.test.tsx --target macos` 退出 0（包括既有 Redis 选择的迟到写、切会话和重试断言）。`node --experimental-transform-types tests/architecture/scheduling.mjs`、`nsh check` 和 `python3 scripts/check-architecture.py` 均退出 0。本次移除的是已在私有偏好登记的测试目录；Finder 和真实系统选目录的交互另验。该列表不授予环境 PATH、版本安装或项目执行能力。
