# Consul 的 macOS 实测

起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 加本轮工作区，macOS arm64。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。见[环境、命令和证据范围](../README.md)、[双向核对](parity.md)及[结构化结果](../../../../acceptance/module.consul.json)。

实际归档 `consul-2.1.1.zip`，修复后 SHA-256 为 `f8ab4b38edbabb4fe789491e007711122d47a4ef3c60f81cf1d82f3ce071bad2`。窗口另用 2.1.1 和 2.0.3 核对多版本。计次、异常安装、命令绑定和包管理器使用独立测试程序。

## consul.navigation · G1–G3、C1 侧栏与服务页

**core.entry**　首次使用 Consul 的原始桌面偏好中没有 current。正式版本页安装 2.1.1 后未点任何版本行即见已选项，配置页与 server/consul/consul-2.json 同时读到 bootstrap_expect，无错误提示。

**core.scope**　Consul/Module.ts 与 Index.vue 冻结在 c39c72df。由 App.tsx 经 Consul/Module.tsx 进入。服务表、文件栏和版本任务共享原有组件，Static、Homebrew 和 MacPorts。独立 HOME 和运行根隔离测试，分界见总表。

**ui.frame**　27 组 Consul 等状态整窗测量覆盖 800、960、961、1200、1480 点，侧栏分别在 959 与 960 点检查折叠。1200 点英文浅色时图形实际宽高为 16×16 点。框线偏差不超过半点。

**ui.controls**　Consul 空表、两条可用行和故障行都检查了动作。主版本文字不可点，失效程序没有启动入口，悬停路径可看诊断。运行后出现地球和目录编辑，停止即撤下。未授权的旧目录见保护说明。

**ui.extras**　一级依次为 Service、Version、Configuration、Log。Consul 的 macOS 行菜单只有 Add To PATH、Set Alias，空表无行菜单。正常运行和外部退出后均无多余状态栏。

**installations.rows**　Consul 的版本、路径、备注、环境、别名、服务、操作七列从表头到末行对应。两条普通行间距 53 点，窄窗操作仍可达，异常行环境操作禁用。

## consul.discovery · G2、G4、C1 已装和当前版本

**interaction.nested**　首行进入备注编辑，Esc 退出再刷新。以隔离的 consul 测试程序验证绑定，建立 localconsul，重开仍能解析，确认删除后启动器消失。

**installations.first**　无预选的 consul 2.1.1 安装后自动绑定 app/consul/2.1.1/consul，磁盘 current.bin、版本和选中标记一致。另放两个版本与失效偏好，首行回落到 2.1.1。

**installations.coexist**　桌面树中 2.1.1 位于 2.0.3 上方。对 consul version 计数，同一真实路径的符号链接不重复执行。无法识别的独立文件仍可诊断，修复后变成普通行。

**installations.path**　在临时 HOME 重开验证 .bashrc 和 .zshrc。两种 shell 都能解析 consul 与别名，删除管理项后保留程序本身。真实服务进程另用 88194 核查。

**cache.restart**　同根五次进程分别对 consul 的主版本、次版本、异常文件计数。冷扫 1/1/1，重开 0/0/1，只换次版本 0/1/1，修复异常文件 0/0/1，再开 0/0/0。

## consul.sources · G5–G6、C1 Static 和卸载

**versions.catalog**　真实 consul 版本源返回 7 行，首版 2.1.1。重查获得同一结果且缓存时间不变。只用受支持的平台归档，复制的 URL 与安装回执逐字比对。

**versions.change**　直接下载和缓存安装均发布 app/consul/2.1.1/consul。卸载取消和错误大小写均保留原 inode，正确输入 Force Delete 后受管目录消失，keep.txt 和压缩包保留。

**static.initial**　Consul 在受控进度窗口中轨道为 281 点。收到零字节及已收到数据但总量未知时填充均为零，安装操作仍留在原列。

**static.partial**　Consul 的同一行显示 25% 时在 281 点轨道上实测 70.5 点填充，另测完成态。分块数值由夹具提供，正式下载以文件和回执判定。

**static.cancel**　consul-2.1.1.zip 通过按版本取消接口终止，旧状态路由读到 cancelled，无安装目录或 .transfer- 残留，原包仍可重试。版本页离开再返回后，损坏的缓存由真实源修复。

**tasks.owner**　consul-2.1.1.zip 的安装任务按版本持有。离页重入继续观察，重复确认只能作用于原安装身份。共享任务测试检查两行独立、旧请求与取消后释放。

**tasks.partial**　Consul 缓存版本表在外部移走程序后恢复 Install，放回并刷新又为 Uninstall。测试中磁盘上的版本列表已换为 0.0.1，重读本地状态没有重发安装或替换当前表。

## consul.packages · G7、C2 两种包管理器

**packages.partial**　Consul 使用公共包表。共享解析反例保留可核实的行，缺失条目与待信任配方分列，未知安装状态的动作禁用。单配方界面的顺序和实际调用另查。

**packages.trust**　拒绝 hashicorp/tap 时无 tap 写命令。重新确认只执行一次，查 consul 独立完成。MacPorts 复制 sudo port 短命令，隔离管理器实际先 clean 后 install。

**upgrade.preview**　Consul 暴露 Brew 升级能力。共享预览测试覆盖 stable 同版但 revision 变更、未链接同版、依赖冲突和不确定身份，重采样不复用已失效的操作确认。

**terminal.session**　Consul 私有管理器经实际 PTY 执行，隐藏后回到任务并重读目标行。TerminalProviders 的同号句柄夹具另验退出 17 与另一终端退出 0 互不覆盖。

## consul.files · G9–G10、C3 配置和单日志

**files.write**　AppKit 将 Consul 编辑内容中的 edited=中文=2 分别另存到原目录与另一目录。两份均按原文读回，导入源和受管文件字节未变，点击保存后才写回受管文件。

**files.collision**　Consul 同名另存第一次在系统提示点取消，existing=old 留在磁盘。再次选择 Replace 后只替换目标。对过期修订的配置写入另有拒绝断言。

**panels.native**　Consul 的打开与另存原生面板分别连续取消两次。选入隐藏文件后重开仍在上次目录。Finder 通过前台选中项确认配置和日志目标，驱动只操作本次临时根。

**config.persist**　首次 server/consul/consul-2.json 按模板落盘。切换目标、读默认、导入未编辑文本不覆盖原件，过期修订写回被拒。重开 Consul 后读取与磁盘一致。

**config.effective**　保持原文保存时进程 99851 不变。编辑 ports.http 后实际进程换成 811，监听由 [58004, 58005, 58006, 58007, 58008] 变为 [58529, 58005, 58006, 58007, 58008]，托盘停止后原端口和新端口都不再占用。

**logs.rotate**　consul.log。实窗追加 new-line-追加，重命名并创建 log-rotated 后刷新只见新行，取消清空保留原值，确认仅清目标。后端另验旧文件身份。

## consul.server-lifecycle · G8、C3–C4 服务和数据目录

**core.failure**　用另一个套接字占住 [51305, 51306, 51307, 51308, 51309] 的第一个端口。两次启动均退回未运行状态，旧监听仍可接收连接。释放后同一行启动得到 PID 86654。

**service.direct**　服务行直接启动官方 consul 2.1.1，从应用退出后重新打开，进程 76744 更换为 77726。两次都核对 [50057, 50058, 50059, 50060, 50061] 和两份 PID 文件，停止后释放。在两次启动之间，独立进程 77375 写入 KV，重开读回 retained。

**service.transition**　仅暂停临时根内核准的 consul 进程 88194。60 秒超时后启动时间、[56502, 56503, 56504, 56505, 56506]、开关与选中版本都保持原值。离页回来仍可重试，恢复后全部释放。

**messages.error**　Consul 中英文端口冲突各触发两次。1200 点窗口顶部只出现一个 Operation failed 或操作失败提示，手动关闭后仍停在当前页，底部无重复错误。

**messages.lifetime**　悬停 3.3 秒仍可手动关闭，第二次移出后自动消失。已就绪的 Consul 被外部终止时不复现启动错误或退出码页脚，英文 86654 → 87110，中文 93749 → 94292 均能重新启动。

**database.empty**　只有私有监听配置的空根启动 Consul 2.1.1。未预建用户数据文件，首次启动由程序自行创建 node-id 和 Raft 存储。

**database.existing**　应用 76744 退出后用原数据目录启动独立官方进程 77375。客户端写入 governance/reopen 对应的 retained 标记，关闭该进程后由新实例 77726 从原存储读回。

**database.guard**　缺失 Raft 存储时拒绝新建替代库。切版期间替换候选程序走恢复，已有数据目录选择取消时 PID 和目录不变。

## consul.consumers · G1、G8、G11、C4 组控与外部入口

**service.consumers**　启动组将 Consul 从进程 99214 切到 99851，修改配置后由托盘停止 811。独立 MCP 适配层按 2.0.3 启动和重启 8845 → 9432，不改另一条页面偏好。

**wire.contract**　consul 的正式扫描、服务、配置、日志和版本路由均走真实序列化。ext.localReleases 与旧 downloadStatus 交叉核对。非法版本和跨目录请求被拒，架构注册及旧代排空由公共检查覆盖。
