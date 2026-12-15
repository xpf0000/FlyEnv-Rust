# RustFS macOS 独立后审

固定原版 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。核对 fork RustFS、共享 ServiceStart、ModuleInstalledItem 与 d6feaa215 的 macOS 适用断言。测试使用两份官方 arm64 ZIP，先投放私有缓存，生产 VersionProvider 再通过 GitHub 正式发行元数据验证归档并依次完成检查、解包、发布和回收。单个归档不经系统包管理器重新构建。审查者 `rustfs_backend_check`。所有写入发生在私有数据根。

| 证据 | 实际结果 |
| --- | --- |
| RFS2 官方安装与取消 | 1.0.7 和 1.1.0-preview.1 的原始 ZIP 均经生产 VersionProvider 正常安装，其 Catalog 记录实际 managed/receipt 和完整版本。最初独立取消在预览包展开至 9,860,413/889,691,208 B 时发生，0.008 秒到达 Cancelled。未发布目录或收据，暂存清理，现存文件保留。同一归档直接重试成功并带收据正常卸载。两次附加回归分别在 10,150,510 B 和 11,298,650 B 时取消，0.015 秒和 0.008 秒到达终态。 |
| RFS3 配置 | 无安装时可读真正的空 `rustfs.conf`，default 返回空且磁盘没有 .default。真实 release 启动前后通过 ConfigProvider 保存原始配置，revision 变更，未知键中等号与注释原样保留。正常 UI 双态的视觉复测另立记录。 |
| RFS4 独立目录 | 仅对已经探测的 bin 赋值。未选版本共享组控入口可读取该 bin 的私有映射。选定目录使用带空格、中文和单引号的真实原子路径，进程参数为 `server .`，数据只进预期目录。运行中改映射后旧 S3 对象仍从旧目录读取且候选目录保持空。完整关闭再创建 provider 后原路径恢复。原版 Node 的路径求值在触碰文件系统前会消去不存在的中间目录与 ..。补齐后两份实际包都从所指的旧安装相对目录读取临时凭据和 TLS 证书。 |
| RFS5 服务与失败 | 两份实际包各自通过真实签名写读，未认证和错误签名 403。两个监听均由当前子进程独占，Console 导航 HTTP 302 /rustfs/console/ 到真 HTML 200。一个新 Console 端口被本次测试另一个进程占用时，配置重启保留旧 PID 与对象。无效 TLS 目录真正启动失败，同一安装的已有进程恢复并可用同一对象。 |
| RFS5 TLS、地址及诊断 | 预览版在基础实现以 TLS 启动时，生产 provider 返回 Running 后实际 /health/ready 返回 503。调整后对已经核对归属的同一 TCP 连接匿名检查 HTTPS readiness，两个版本均在 Running 返回后立即得到信任本地临时证书的 HTTPS 200 和真实 Console 302。官方相同标签的省略主机语法解析 IPv6 wildcard，两份官方包迁移后分别以两个 `[::1]:0` 输入得到不同且已核对归属的实用本地端口，S3 与 Console 均响应。密钥文件内容未出现在 argv 或两流日志中。原版自由文本还支持 Vault token、KMS master key、RPC secret，补长任务 stderr 的值和字段名过滤。 |
| RFS6 重开与卸载 | 两份实际包均由共享 Save restart 正常停旧进程，用配置禁用 Console 并保留对象。shutdown 后原端口关闭。新 provider 可继续按保存的路径启动，真正运行时走带两阶段版本标识的卸载，完成后包目录与监听消失，原卷、配置和两流日志保留，独立 runtime 暂存为空。原版全局 MCP 的跨模块实际集成不由此证明。 |

四项库测试通过。仓库内的真实预览包取消与重试回归见 [live_release.rs](../../../crates/modules/rustfs/tests/live_release.rs)。真实 provider 的 TLS、IPv6 与目录证据在[实机索引](../evidence/macos/rustfs.md)。Intel 运行、冷下载、显式 mTLS 联机及共享 MCP 用户入口继续验证。

[官方 1.0.7 地址函数](https://github.com/rustfs/rustfs/blob/1.0.7/crates/utils/src/net.rs) · [官方 1.1.0-preview.1 地址函数](https://github.com/rustfs/rustfs/blob/1.1.0-preview.1/crates/utils/src/net.rs) · [RustFS 状态检查](https://docs.rustfs.com/en/operations/status-check) · [RustFS 环境变量](https://docs.rustfs.com/en/reference/environment-variables)

## 独立视觉复核

审查者 `rustfs_native_check`，逐项核对 Rustfs 的原版 Index、aside、Config、Logs、公共 Conf 与两种主题。

最终正常入口的运行日志与 56 张原生实拍覆盖两种外观、空页和两份官方 arm64 包。预览版 EN/保存重启/ZH PID 为 37324 / 37390 / 37504、API/Console 为 59360/59361。稳定版 PID 为 37729 / 37803 / 37913，端口为 61060/61061。两份实包通过预检占用、签名对象写读、配置保存后真实重启、关闭 Console 后仅保留 S3、设备路径及对象内容重开、短日志与运行态卸载。最终进程已退出，记录无失败。浏览器按钮以正常 AppKit 点击并通过浏览器请求头验证真实跳转 HTML。浏览器标签继续验收，实际系统选目录由下方独立复测覆盖。

两种语言在真实照片中完整显示原 SVG 字标，在 30 点方框内按原图 1558:260 比例绘制，运行时绿，停止时保留共享前景色。中文暗色原版及 Native 约在 y686 停止绘制 Common 可滚动输入卡，保留至 y710 底栏的 24 点固定边距。Common 禁用源文字输入与卡体已有清晰色块区分，Native 测点 RGB 58/60/60 vs 48/51/69。原版 RGB 50/52/52 vs 53/58/78。实拍并非逐像素相同，原版分隔线、浮起阴影和部分字体边缘仍有区别。Console 左组和正文列均保留原有次序。英文 Data Directory x448.5 vs 原版 448，中文两侧均 x212.5。运行中长路径保持单行且末端 Edit 仍在卡头以内。绿色 globe 与原版两边误差分别不超过 0.5 点。[对应色值与像素记录](../evidence/macos/rustfs/native-final-paired.log)。本次发现的模块专属三项可见回归均复查通过。共享编辑器缩略图在独立工作包核对。

## 系统目录面板独立复测

审查者 `rustfs_picker` 从干净提交重建本地 ad hoc 签名包，对解包应用的两个独立 bin 实点原生选择和取消。两次重跑通过，确切配置和目录未发生额外变化。 [真实选择器与包](../evidence/macos/release-preflight-c1132eb.md)
