# RabbitMQ 普通本地服务后审

冻结实现 `8ef5864`，对照原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。独立运行环境为 macOS arm64、Homebrew RabbitMQ 4.3.5 与 Erlang/OTP 28.5.0.6。测试中只访问临时根和回环高端口；宿主已有 EPMD 在 4369 的监听 PID 50936 仅作只读身份对照。

## 原版与入口

原版 `src/fork/module/RabbitMQ/{index,Process}.ts`、`src/helper-go/module/rabbitmq.go` 和 `scripts/rabbitmq-stop-test.ts` 记录了已登记 PID/创建身份、拒绝复用 PID、按当前 broker 树停止与清理 pidfile 的约束。原脚本在这台 Mac 独立通过 8 个身份断言；活 Windows 进程树分支需要 Windows。`src/render/components/RabbitMQ/{Index,Config,Logs}.vue` 提供服务、版本、配置和日志，当前所选安装运行才出现管理页入口，旧版打开固定的 localhost:15672。新版在临时配置指定的实际端口核对归属后返回管理 URL。[原版前审](rabbitmq-service-pre.md)

已对照正常窗口脚本、最终运行日志与三张 1200×800 pt AppKit 图。服务图显示已选 4.3.5、运行行、PID 43965 与网页入口；配置图显示四个私有端口及专属插件/目录；日志图显示真实 BEAM 启动日志及该根下 Mnesia 的节点路径。该普通窗口中停启改为 PID 44376 且原消息可读。截图是实施者实拍，本次独立执行的是 Rust 业务入口与真实 broker。浏览器交接、另一个实际发行版、Windows/Linux 和包的安装/卸载仍待各自验收。[服务](../evidence/macos/rabbitmq-service.png) · [配置](../evidence/macos/rabbitmq-config.png) · [日志](../evidence/macos/rabbitmq-log.png)

## 冷扫描、所有者与恢复

- 独立在私有临时发行目录给 `rabbitmqctl` 与 `epmd` 放置计数后 `exec` 原程序的入口，生成真实安装行。第一次 `rabbitmq.scan` 各启动一次；同一应用再次扫描、重新打开同一根再扫描，累计仍各一次。扫描返回时临时 EPMD 已退出。反向对照在相同的私有 HOME、随机端口、`-start_epmd false` 和该端口没有 daemon 的条件下运行真实 `rabbitmqctl version`，退出 78 且无监听残留。冷探测有一个配套进程成本；缓存命中不启动两者。
- 独立重跑正常业务用例。四端口 55992–55995；实际 BEAM PID 46646 → 46919 → 47108。分别占用四个准备改用的端口，运行节点保持；备选安装通过真实版本探测后故意启动失败，原节点恢复；应用退出重开，同一持久消息仍在。整个流程已有系统 EPMD 保持不变。
- 独立用私有启动收据及 broker PID 文件对照 `lsof`。EPMD 端口监听者为私有 EPMD；AMQP、分布端口和 HTTP 管理端口为同一受管 BEAM。暂停自己启动的 BEAM 51652 并调用产品 stop，在 `stopping` 期间 EPMD 51645 保持监听；恢复 BEAM 后 stop 成功，四端口全部可释放。分别使 EPMD/BEAM 意外退出，节点终止、网页入口撤下、各端口释放，重开后仍能从管理 API 查询原持久队列。生成的私有 cookie 权限为 0400；将私有数据标记显式改为另一个节点会得到 `dataVersion`。恢复原标记和同一安装后数据仍在。

## 冻结版需修正的三处

1. 单独使私有 EPMD 退出，Rust 看见配套进程死亡并终止自己的 BEAM，但随后把错误改成 `RabbitMQ exited (exit status: 0)`。这个终态掩盖了直接原因。单独 BEAM 非正常退出时则真实报告了退出状态 137。
2. 正常读取 broker 日志后，把该日志轮转并在原路径创建有内容的新日志。节点、安装及配置 revision 均相同，窗口确认回调仅携 `kind`。真实 `rabbitmq.logClear` 成功将新文件 15 字节清成 0。需要同时传入确认前读到的文件身份，在写入句柄上复核；旧请求和节点选择守卫需继续工作。
3. 只改变隔离根内 cookie 的 Unix mode 为 0644，现有 PID 50756 当时服务正常。`rabbitmq.check` 仍返回成功，接着 `restart` 撤掉旧实例；由于 Erlang 拒绝该权限，新实例和自动恢复均失败，最终 `recovery` 且 PID 为空。恢复 0400 后原持久队列可用。需要在停止活实例前验证 cookie 是否符合真实 Erlang 的权限/归属要求，显示准确错误。此测试只检查 mode 和状态，未记录 cookie 内容。

## 修订后独立验收

冻结修订 `d3f49a4`。在独立工作树进入正式 AppContext 路由，分别使用本包提交的两个集成测试与另写的两个实际 broker 测试。两组各通过 2/2。私有根、端口和各进程均重新创建，系统 4369 的 EPMD 仍为 PID 50936。

| 验收项 | 独立复测结果 |
| --- | --- |
| 依赖死亡和恢复 | 私有 EPMD 55268 意外退出，节点最终保留 `Private RabbitMQ EPMD exited`；单独终止受管 BEAM 55482，报告退出状态 137。两次均可显式启动并查询停机前的持久队列。正式集成另测 EPMD 56078 与 BEAM 56085，代次 4 保留直接原因，恢复后 PID 为 56218。 |
| 正常停止、扫描及跨进程恢复 | BEAM 55669 等待退出时 EPMD 55662 仍监听；BEAM 放行后两者退出，四端口释放。独立计数复测冷查 EPMD 与 CLI 各运行一次，当次重复查询和应用重开后的查询累计仍各一次。正常集成在 59094–59097 上经历 PID 56448 → 56603 → 56771，重开可取原数据。 |
| 同名日志轮转 | 保持节点及配置不变，以原日志读到的文件身份确认清空，返回过期错误，替换文件的 15 字节内容逐字保留。已核对窗口确认回调从读取收据捕获身份，Rust 在实际打开的目标文件上核验。 |
| 私有 Cookie 与 HOME | 0644 cookie 及 0777 HOME 都在干扰运行节点前被拒绝。独立区分保存触发和手动重启。过期保护下的 `restartSaved` 保留原代次、PID；明确发起的手动 `restart` 按公共控制规则推进操作代次，返回权限错误，仍保留 PID 55845。恢复权限后原数据可用。 |

正式集成用例复跑命令如下，使用本机已安装的 4.3.5 与 OTP 28。两个测试均使用独立根。

```sh
FLYENV_RABBITMQ_SERVER=/opt/homebrew/opt/rabbitmq/sbin/rabbitmq-server \
  cargo test --locked -p flyenv-application --test rabbitmq_service -- \
  --include-ignored --test-threads=1 --nocapture
```

上述三项冻结版问题均已关闭。独立验收通过 macOS arm64 普通本地服务首段；本轮采用实施者实拍的三张 AppKit 图核对界面，修订后的独立运行覆盖业务路由与真实进程。实际浏览器跳转、第二发行版本及其他平台的边界仍如前述。
