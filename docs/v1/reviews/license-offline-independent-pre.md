# 离线许可证与既有数据独立前审

审查原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c；本结论写成时未读取原生许可证实现草稿。检查共享 license.ts、machineId.ts、项目锁定的 node-machine-id、App fork、主进程、设置与实际使用许可的组件。全程未读取本机身份、账户目录或真实许可，未发网络请求。

- **本地资格**。src/shared/license.ts 对可选的 base64 码使用内建 RSA 公钥与 Node publicDecrypt 的 PKCS#1 v1.5 填充，取 UTF-8 文本并与 machineId() 的返回值逐字比较。没有码、无法解码、空明文、机器不符、取身份失败均应返回未激活。原版不从离线负载解析用户名、产品档次、过期日、签发者或部署数量，不能将这些字段当成已核实事实。激活码、原始 ID、摘要 ID 和 Github 身份绑定是不同的数据。许可证有效与否、能否得到当前机器身份、是否成功请求网络也分别记录。
- **机器绑定**。默认 node-machine-id 返回规范化字符串的 SHA‑256 小写十六进制；original=true 才要原形。macOS 从 IOPlatformExpertDevice 的 IOPlatformUUID 提取，Windows 首选注册表 HKLM 的 MachineGuid（考虑 32 位进程在 64 位系统中的路径），Linux 按 dbus machine-id、etc machine-id、hostname 的原命令取首行，去空白并小写。Windows 节点取值失败后才按顺序试 PowerShell 注册表、Win32_ComputerSystemProduct.UUID，验证 GUID 及超时后归一再哈希。Unix 不使用 Windows 的 GUID 正则。若原依赖读出空串，拒绝空身份比接受空哈希可靠；不得悄悄改成随机或应用目录 ID。仅隔离协议夹具可覆盖这些路径，本次没有实际取值。
- **旧数据所有者**。ConfigManager 选择 Electron userData/user.json，ServerManager 把 setup.license 载入 global.Server.Licenses，IPCHandler 在 APP-Licenses-Code 成功事件后更新同一键及主进程缓存。独立应用的数据根与 Electron userData 原来就不是同一概念。读坏、缺失、不可读或绑定失败非同一状态，不应重写整份旧配置。设置的请求留言在 localStorage，GitHub 账户及绑定列表在 localForage，其数据本身不能授予能力。
- **在线与请求**。licensesInit 先获取当前身份并调用 licensesState；服务端正常回应会刷新状态，通信失败才用原来落盘的码走本机校验。licensesRequest 发送机器摘要、UserUUID 和留言；账号登录、绑定、解绑、刷新及赞助跳转是独立用户操作。绑定列表可包含其他设备，主动解绑当前设备会清除本地许可。七天后每日最多一次的提醒与某一功能的试用时长各自独立。原 fork 错误分支有直接 publicDecrypt，坏码可能抛出；稳定的离线判定需提供终态并保留旧文件。
- **具体消费边界**。StartupGroup 已有 1 个、Cron 当前 host 统计范围已有 1 个时限制下一次新增；Host、语言项目、CodeLibrary 与自定义模块在既有数量大于 2 时限制新建。自定义模块内部子条目也有独立阈值。CloudflareTunnel 对已有隧道和 DNS 条目限制是两个动作。ImageCompress 批处理、Capturer 和 Ollama/AI 用首次使用起的三天试用，自定义条件见对应 setup/fork。PluginManager 的安装或更新与迁移 v1 无 token 记录需要许可；已具备有效 v2 安装记录重新发现无需新许可。原版 Host、新建显示和 fork 都有判断。所有既有多条记录的读、编辑、删除与运行应逐项核其原动作，不应全局禁用页面。
- **验收**。建议在私有根和临时 RSA 密钥对上覆盖缺码、错误填充/签名、错机、相同离线持久码、替换/损坏记录及两个 scope 的新建阈值；注入只在测试构造中生效。对有现存激活码的原版文件，导入需明确授权，按同一身份只读迁移或使用受管副本；不可借原版配置、机器命令输出或普通 JSON 参数自行声明已激活。记录和对外 DTO 只包含本次操作需要的状态。线上授权、跨系统宿主和实际账号仍需各自验证。

已在全临时包目录运行固定原版 PluginManager 的授权回归并核对合法 v2 重开、v1 迁移和坏库不会覆写。该夹具有明示注入的许可函数，不构成对真实机器签发的证据。[插件记录](../evidence/macos/plugin-catalog.md)
