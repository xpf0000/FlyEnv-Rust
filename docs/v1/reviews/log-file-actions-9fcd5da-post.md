# macOS Nginx / Redis 日志确认的独立后审

**定向通过。** 对冻结提交 `9fcd5da3576c06b60ab926d7615494c51c6f0b82`，正常 Nginx 访问日志、Redis 服务日志在打开确认框后发生同名轮转，旧确认会报错并保留替换文件。依据为独立审阅固定原版、改动与原生测试断言，对照修复前后四份实机输出，以及独立校验发布 ZIP。本轮没有重新编译或启动图形应用。

## 从按钮到磁盘

1. 固定原版 c39c72d 的 `Log/tool.vue` 和 `setup.ts` 提供定位、刷新、清空，缺文件时禁用。macOS 成功清空使用普通用户 `fs.writeFile(file.value, '')`，失败显示错误；其读写和路径观察均未绑定确认文件身份。新版本的确认框和轮转拒绝是额外的保护。原版 Windows 专属失败后写入路径与本次 macOS 无关。
2. `LogView.clear` 在显示确认前抓取 path 和读回的 cursor；clearing 阻止重复动作和新轮询。取消无写请求；销毁或路径变化导致返回。确认后使用抓取的 cursor，成功才清显示内容、发成功通知并刷新。读取使用已打开文件的 metadata，macOS 的 id 是设备号和 inode。正常追加不改变 id，允许确认所示文件后清除其新增内容。
3. Nginx 的 access/error 组件在挂载时绑定 kind。Redis 正式页按已选 bin 加载 major 文档目标并保存 kind，选行重挂；其 VersionDocuments 明确提供 clearConfirmed。旧 Redis 验证入口的 server 行也使用同一助手。ModuleClient.clearConfirmedLog 缺 cursor/id 直接 conflict；真实请求只发送 kind 和 expectedId，未传通用文件路径。
4. `application/src/routes.rs` 对有 expectedId 的请求调用 clear_confirmed，无该字段的既有调用保留 clear。Nginx 仅允许 prefix/logs 下的 access 与 error，写操作加模块锁。Redis 正式服务在 files 锁内重新核对当前选中 major 的目标，验证入口限定 server；Commander 的日志使用其自己的路径与根，Rust 同样能接收 expectedId。此提交没有改变其他 VersionDocuments 消费者的可选回退，也没有将 kind-only 调用改为必须确认。
5. `core/src/files.rs::clear_module_log` 先以不截断的写模式打开受管普通文件。macOS 使用 O_NOFOLLOW，核对目录项、句柄、唯一硬链接以及允许的根，再比对调用者 id。不同即返回 conflict；匹配时对同一个已开句柄 set_len(0)，新游标从偏移零开始。旧 kind-only 请求也使用受管句柄，但没有用户先前所见 id 可比。配置/日志兼容回归可见 `application/tests/workflow.rs`、`redis_major.rs` 和 `redis_commander.rs`。

## 原生工件与红绿证据

独立读取主工作树 `dist/.v1-work/` 中的以下原始日志，对照冻结脚本及[发布记录](../evidence/macos/release-preflight-9fcd5da.md)。

| 记录 | 可核对的结果 |
| --- | --- |
| macos-eae1a62-nginx-clear-rotation-before.log / macos-eae1a62-redis-clear-rotation-before.log | 两个旧包实测均在“替换文件内容应原样保留”的断言失败，调用者记录退出 1。 |
| macos-log-identity-nginx-clear-rotation-after.log | 访问日志改名、向已核验的 Nginx PID 71867 发 SIGUSR1，实际 HTTP 写入同路径新文件。旧确认后替换文件、归档与 error.log 均逐字节保持；脚本等待具体冲突通知。重新读取确认才清空当前文件，回环 62485 上的服务、取消、失败恢复、继续追加及正常重开可从脚本与日志对应。 |
| macos-log-identity-redis-clear-rotation-after.log | 7.2.1 开确认后改名，SAVE 产生同名新日志；旧确认显示“Log file changed before clearing”，替换文件、归档及另一日志保持。断言还核对同一 PID 及真实 GET；两版 RDB 均在重开后读回。8.6.0 的 62561 覆盖到持久化及组操作，日志轮转断言运行在 7.2.1 的 62560。 |

旧实测的断言及退出 1 直接见原始日志。两份修复后输出跨过相同断言并继续至应用退出或重开，发布记录给出其命令和退出 0。另一个 `macos-9fcd5da-nginx-integrated.log` 也含同一轮转通过行。这些是对已有实机运行的证据复核。

本轮独立执行 SHA-256、Python ZipFile.testzip() 以及对一次性私有解包副本的 `codesign --verify --deep --strict`，均通过。ZIP 为 21,740,839 字节，SHA-256 为 `20706e4b80db4cf927dadc354facc8d79075aa3c9c4bd3b86b4e4abfdb94bc38`；其 Mach-O 为 44,328,464 字节，SHA-256 为 `56191db22ee83f9b9a28c087eeb1abf8106b2b8f037eba4bc4235dd652ad3e54`。签名检查为 arm64、com.flyenv.native.poc、本地 ad hoc。这与冻结 Git 树 7d1dff57b047069cc1977934bfcb9015625a997e 的发布记录一致。

## 范围

当前结论覆盖**确认期间以另一个 inode 替换同名服务日志**。同一 inode 被另一个程序截断、原地重写或追加不会改变该物理身份。若路径恰在最后一次身份核验之后才改名，截断仍作用于已打开的原文件；外部轮转与截断并非跨进程原子事务。这里没有应用日志的清空代次语义。

独立的签名包现场复跑、Redis 8 自身或 Commander 的轮转确认、Redis 旧客户端无 expectedId 的同包实测，以及不同系统与正式公证发布均未在本轮执行。它们不能由这一组 Nginx/Redis 7 的红绿记录推定。
