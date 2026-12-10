# MongoDB 安装扫描与服务首段独立前审

Reviewer visual。核对固定原版 c39c72d 和 3e403a4 的工作包后，准入 macOS 已安装 mongod 扫描、明确选择、按 major.minor 的私有文档与前台服务生命周期。Brew/MacPorts 软件安装、Windows 下载、DbGate 和集群各有额外持久化与退出责任。[实现清单](../modules/mongodb.md) · [DbGate 调查](dbgate-pre.md)

- 原版 MongoDB/Index.vue 的四个页签为服务、版本、配置、日志，挂载即 checkVersion。全新根只扫描到 mongod 时应打开 Versions；显式选择可信 bin 后才形成当前版本。allInstalledVersions 在 Windows 找 mongod.exe，Unix 找自定义目录与 mongodb- 前缀、MacPorts bin 和 sbin 中的 mongod，按实际二进制去重，并从 --version 的 v 后读取点分版本。mongosh 不能列为服务器。回归应含同一 keg 的多个别名、失效/未选路径、迟到扫描与跨启动选择。
- 原版服务使用 mongodb-X.Y.conf、data-X.Y、mongodb-X.Y.log，模块共用 mongodb.pid；三份平台模板一致，dbPath 指向当前系列，bindIp 包含 127.0.0.1、::1。首次启动按需生成文件，已有配置不覆盖。原始配置编辑器无常用项并按当前系列读文件。新版须声明 YAML 支持范围，解析失败、未知或不支持的运行选项应清楚显示且阻止误启动；配置/日志的 revision、clear 和重启均绑定实际系列。跨补丁同系列恢复同一数据；跨系列切换后另一数据目录与配置仍完整。
- 原版 _startServer 向 serviceStartSpawn 传真实 bin、--config、--logpath、--pidfilepath。单靠 PID 文件存在或端口可连接不足以确认实例；产品用真实协议握手和自有子 PID 进行核对。覆盖被占用的端口、陈旧/冒名 PID、启动后立即退出、并发 start/stop、停止失败保留状态、整应用关闭及两个系列分别重开后读回不同文档。Unix 原版 data 目录 chmod 0777；本地普通用户的私有根可使用更窄权限，无需改系统目录。
- 原版 Brew 搜 mongodb-community、mongodb-enterprise 和带 @版本的变体。首次显式进入 Brew 的特殊流程尝试 mongodb/brew tap 并保存 initiated 标记；返回指定状态才重新取结果。MacPorts 筛 mongodb 加数字的名字和指定描述，检查 /opt/local/bin 或 sbin。Windows 的官方 ZIP 识别带旧版嵌套目录的 mongod.exe，安装完成另处理 mongosh 2.5.2。请分开记录目录可用、真实安装和卸载。未经明确请求，本次只读已有 keg。
- Windows stop 从拥有的 PID 候选与启动配置定位真实监听者，再按配置端口（缺省 27017）使用已存在的 mongosh 执行 admin shutdown；缺少工具时走已归属进程树，停止本身不下载。等待确认退出后才清匹配 PID，认证/TLS 失败保留错误。DbGate 按独立 Node 及进程所有者开放，另有三个日志，普通 stop 先确认 companion 已退出，独立停面板不触及 mongod。历史 defd79ab（扫描性能）、ba4cb5c2（模块持有配置/日志列表）、d6a87d55/24cc9c45（退出和组生命周期）、f6314ba2/559fdd56（伴随服务与面板控制器）可追溯。

**固定原版和真实二进制前测。** 独立从 git show c39c72d 提取原始 Manager.init、getConfigFiles、_startServer，使用 TypeScript 转译执行；模板同样直接读取该 pin。首次调用只收集 shared serviceStartSpawn 所收参数，逐字节断言生成的 macOS 模板与系列 data 路径，再在该原配置插入空闲的回环端口及私有 socket 前缀。第二次运行保留修改后的配置，从模块收集的同一组参数启动实际 7.0.34 和 8.2.9。各自确认子 PID 与 PID 文件一致，实际 mongosh 写入一条文档，SIGTERM 后重开并查回原值。所有文件与客户端 HOME 仅在临时目录。在本机 mongosh 2.8.3 的原始 shebang 指向缺少的 Node，因此用本机 /opt/local/bin/node 显式运行已安装的 mongosh JS。未改全局符号链接或用户配置。此处为原版模块参数与 MongoDB 实机基线；新版仍须通过正式 AppContext 和正常窗口验证。

追踪条目 `mongodb.installed-and-service`。本次独立审查人 visual。
