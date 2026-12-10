# Redis Commander 独立前审

本审查细化 [Redis 总前审](redis-pre.md) 的伴随服务部分。固定原版为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。正常入口是 Redis 服务页，Node 模块负责已安装运行时的发现及当前选择；Redis 模块负责选择**正在运行**的实例、读取相应 major 配置和 Commander 私有数据。后续实现与实机后审尚未进行。

| 可操作的原版行为 | 迁移前需锁定的验收断言 |
| --- | --- |
| `src/render/components/Redis/{Index.vue,RedisCommanderPanel.ts,RedisCommanderRequest.ts}` 在有运行中 Redis 时显示工具。点击强制刷新 Node 列表。扫描失败、没有当前 Node、Redis 在点击期间退出是三种独立故障。 | 显式选择并验证实际 Node；Redis 从可信运行快照取实例。不要把仅安装的 Redis、当前未运行的选中行或 PATH 上任意 node 当作这两个身份。覆盖两条同版本不同路径、扫描失败后恢复、服务刚停的情况。 |
| 单例 panel 在打开中禁用按钮并显示等待状态。冷安装 code 200 换成不自动消失的通知；终态关闭通知、取消监听、解锁按钮。成功用系统浏览器打开当前请求的短效单点登录地址。 | 连点、离页、重返、失败重试、退出时均应有确定的请求所有者。通知只发给当前会话。正常窗口打开系统浏览器须单列验证；本次只验证服务器端 SSO 握手。将系统浏览器拒绝作为可重试的可见错误，并保留已成功启动的服务。 |
| `src/fork/module/Redis/RedisCommander.ts` 从运行实例的 `redis-N.conf` 读回环主机、最后有效 port 和 requirepass。缺少版本或配置中断。第一套默认端口为 6379。面板使用另一组 8081 至 8100 的回环候选端口。 | Redis 与 HTTP 两端独立探测。服务切换 major、实际 PID/重启或端口变化时须复核关联目标。原版并发 open 和受管已启动复用都未用 Redis 实例身份作键；新实现须验证当前目标，避免复用连向前一个实例的健康面板。 |
| 冷启动在 app 数据根的 redis-commander 维护私有 manifest 和依赖。使用当前 Node 相邻的 npm-cli.js 或 Unix 相邻 npm；Windows 单独解析 JS。写 manifest 时保留现存依赖，安装成功后检查具体 JS 入口。已有入口时跳过 npm。 | 受管目录与 Redis db-N 分离；安装与 npm 缓存放在隔离根，覆盖网络失败、npm 缺失、半成品无入口、修复后重试、断网暖启动、平台路径含空格。已有入口但包损坏应给出可恢复的错误。避免用户级 npm cache/config、全局安装及要求修改个人安装。 |
| HTTP 绑定回环；凭据文件为 0600，含 HTTP 登录与 SSO 密钥。每次成功打开签发独立的 60 秒 token。原版以 Basic auth 检查 HTTP，再比对实际监听 PID 和已启动 PID。 | 私密值只在受管进程中使用。面板请求最小化；浏览器目标必须是当次已确认的本机 URL。启动参数、错误、日志摘要、通知、测试截图及持久化 UI 状态均需避免传播密码/token。覆盖旧/损坏凭据、HTTP 失败、端口被他进程占用及凭据轮换。 |
| 并发 open 合用一次安装/启动，stop 作废未完成的 open 并等待，open 遇 stopping 先等待。同一服务可复用，重复 stop 合并。旧 PID/port 只在归属确认后清理或复用。原版用私有 JS 入口、进程树及实际监听证据，遇未验证仍存活的父 PID 拒绝重启。 | 验证 PID 重用、标记陈旧、监听不匹配、子进程未退出、停止失败、启动后健康检查失败等边界。保留仍存活且未确认的记录；新开、应用退出、旧请求迟到不可删掉新进程记录。运行 Node 的其他进程须保留。 |
| Redis fork 的 companionStopArgs 将面板登记为独立停止目标。普通 Redis stop 先确认 companion 退出，再停数据库、合并真实退出 PID。commanderOnly 只停面板。主进程 ServiceProcess 的 companion 记录与 Redis 主服务分开，退出使用启动时的快照。 | 正常 App 退出必须等待已拥有或启动中的面板，配合 Redis 服务退出。单独关闭面板或浏览器不能误停 Redis。停止失败不能把二者均显示为已停。重复退出、仍有数据库数据、面板独立停止后重新打开需要实测。Redis 的 getLogFiles 还列出面板 stdout/stderr 两个实际文件。 |

## 历史与复验

`8f6685c0` 定契约，`4af40e53` 接入运行时，`afddf9c3` 连通停止，`e17cedb8` 实现界面，`51108d6d` 恢复陈旧状态，`8a7d6544` 加强生命周期，`fd0461b2` 引入 SSO，`e9fa30b1` 缩小跨 IPC 数据，`3bcbd2c6` 补安装提示。最近含专属测试的历史树为 `043533fa41973ca81e9bb3863a99314fb637bbe3`；`885e2c2b` 删除该测试。上述运行时与 renderer 在 043533fa 和固定 SHA 的源码一致。

| macOS arm64 实际操作 | 观察结果 |
| --- | --- |
| 用私有 npm userconfig、globalconfig、cache、prefix 和空配置，在新临时根运行 `/opt/local/bin/node /opt/local/lib/node_modules/npm/bin/npm-cli.js install --loglevel error --prefix <私有包目录> --no-package-lock --no-audit --no-fund redis-commander`。设置 ignore_scripts；实际发布包附构建好的 JS。 | 退出 0。Node 22.14.0，redis-commander 1.0.0，安装 121 个包，28.79 秒。npm config get cache 确认实际为本次目录；私有缓存约 64 MiB，node_modules 约 26 MiB。 |
| 用原版 RedisCommanderRuntime、真实 npm 入口、真实 Redis 的私有 major 配置。Redis 8.6.0 PID 96795 监听 51006，Commander 使用回环 51007。启动适配器只通过私有环境传 HTTP/SSO 凭据，cwd 与包配置目录均在临时根。进程适配器仅枚举本次子 PID，通过 ps 与 lsof 分别核实启动命令和监听者。 | 退出 0。并发两次 open 仅启动一次且 URL 不同，授权 HTTP 200，真实 SSO HTTP 303，Redis CLIENT LIST 确认该端口有客户。第三次复用同 PID，文件权限 0600。单独 stop 后 PID/port 文件移除，Redis 仍 PONG。一次注入的启动失败后原样重试得到新 PID 96808，首次 PID 96798。两次均无额外 npm 安装或进度通知，最后两个面板及 Redis 子进程均已退出。测试未打开系统浏览器，也未调用原版提权 helper。 |
| 在临时档案展开 `fd0461b2`，从其 lock 确认 compare-versions 6.1.1，隔离补上该依赖后运行 `tsx scripts/redis-commander-test.ts`。 | 退出 0，输出 Redis Commander contract tests passed。 |
| 从 043533fa 的临时档案执行同一历史脚本；另在干净的固定原版运行 `tsx scripts/renderer-operation-boundaries-test.ts`。 | 两次退出 1。前者注入 kill 错误“process still running”，而陈旧断言仍要求统一重启错误；后者的 Redis 最小请求/敏感 IPC 断言先通过，随后在无关的 ntp-server 侧栏 el-switch 断言失败。不能把这两套完整测试计为通过。 |

Windows 的 npm、监听查询与服务停止分支，Linux 实机，正常 NSH 发起外部浏览器、网络失败重试，以及生产 App 的退出收尾，留给实现后验证。面板本次回环进程及 npm 环境只使用新建临时位置。普通服务关停与 PID 归属的集成需在真实主程序复验。
