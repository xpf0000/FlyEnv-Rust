# R-Nacos 的 macOS 实测

起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 加本轮工作区，macOS arm64。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。见[环境、命令和证据范围](../README.md)、[双向核对](parity.md)及[结构化结果](../../../../acceptance/module.rnacos.json)。

实际归档 `rnacos-0.8.10.tgz`，修复后 SHA-256 为 `2b54f4e4820738b9075b83f0d2671f92dca29087a41a98e155d02cd88e5221fd`。窗口另用 0.8.6 和 0.7.10 核对多版本。计次、异常安装、命令绑定和包管理器使用独立测试程序。

## rnacos.navigation · G1–G3、R1 侧栏与服务页

**core.entry**　首次使用 R-Nacos 的原始桌面偏好中没有 current。正式版本页安装 0.8.10 后未点任何版本行即见已选项，配置页与 server/rnacos/rnacos.env 同时读到 RNACOS_DATA_DIR，无错误提示。

**core.scope**　Rnacos/Module.ts 与 Index.vue 冻结在 c39c72df。由 App.tsx 经 Rnacos/Module.tsx 进入。服务表、文件栏和版本任务共享原有组件，Static 和 Homebrew。独立 HOME 和运行根隔离测试，分界见总表。

**ui.frame**　27 组 R-Nacos 等状态整窗测量覆盖 800、960、961、1200、1480 点，侧栏分别在 959 与 960 点检查折叠。1200 点英文浅色时图形实际宽高为 28×5 点。框线偏差不超过半点。

**ui.controls**　R-Nacos 空表、两条可用行和故障行都检查了动作。主版本文字不可点，失效程序没有启动入口，悬停路径可看诊断。只在有效运行行显示网页按钮。

**ui.extras**　一级依次为 Service、Version、Configuration、Log。R-Nacos 的 macOS 行菜单只有 Add To PATH、Set Alias，空表无行菜单。正常运行和外部退出后均无多余状态栏。

**installations.rows**　R-Nacos 的版本、路径、备注、环境、别名、服务、操作七列从表头到末行对应。两条普通行间距 53 点，窄窗操作仍可达，异常行环境操作禁用。

## rnacos.discovery · G2、G4、R1 已装与缓存

**interaction.nested**　首行进入备注编辑，Esc 退出再刷新。以隔离的 rnacos 测试程序验证绑定，建立 localrnacos，重开仍能解析，确认删除后启动器消失。

**installations.first**　无预选的 rnacos 0.8.10 安装后自动绑定 app/rnacos/0.8.10/rnacos，磁盘 current.bin、版本和选中标记一致。另放两个版本与失效偏好，首行回落到 0.8.6。

**installations.coexist**　桌面树中 0.8.6 位于 0.7.10 上方。对 rnacos --version 计数，同一真实路径的符号链接不重复执行。无法识别的独立文件仍可诊断，修复后变成普通行。

**installations.path**　在临时 HOME 重开验证 .bashrc 和 .zshrc。两种 shell 都能解析 rnacos 与别名，删除管理项后保留程序本身。真实服务进程另用 89420 核查。

**cache.restart**　同根五次进程分别对 rnacos 的主版本、次版本、异常文件计数。冷扫 1/1/1，重开 0/0/1，只换次版本 0/1/1，修复异常文件 0/0/1，再开 0/0/0。

## rnacos.sources · G5–G6、R1 Static 和卸载

**versions.catalog**　真实 rnacos 版本源返回 4 行，首版 0.8.10。重查获得同一结果且缓存时间不变。只用受支持的平台归档，复制的 URL 与安装回执逐字比对。

**versions.change**　直接下载和缓存安装均发布 app/rnacos/0.8.10/rnacos。卸载取消和错误大小写均保留原 inode，正确输入 Force Delete 后受管目录消失，keep.txt 和压缩包保留。

**static.initial**　R-Nacos 在受控进度窗口中轨道为 281 点。收到零字节及已收到数据但总量未知时填充均为零，安装操作仍留在原列。

**static.partial**　R-Nacos 的同一行显示 25% 时在 281 点轨道上实测 70.5 点填充，另测完成态。分块数值由夹具提供，正式下载以文件和回执判定。

**static.cancel**　rnacos-0.8.10.tgz 通过按版本取消接口终止，旧状态路由读到 cancelled，无安装目录或 .transfer- 残留，原包仍可重试。版本页离开再返回后，损坏的缓存由真实源修复。

**tasks.owner**　rnacos-0.8.10.tgz 的安装任务按版本持有。离页重入继续观察，重复确认只能作用于原安装身份。共享任务测试检查两行独立、旧请求与取消后释放。

**tasks.partial**　R-Nacos 缓存版本表在外部移走程序后恢复 Install，放回并刷新又为 Uninstall。测试中磁盘上的版本列表已换为 0.0.1，重读本地状态没有重发安装或替换当前表。

## rnacos.packages · G7、R1 Homebrew

**packages.partial**　R-Nacos 使用公共包表。共享解析反例保留可核实的行，缺失条目与待信任配方分列，未知安装状态的动作禁用。单配方界面的顺序和实际调用另查。

**packages.trust**　拒绝 r-nacos/r-nacos 后没有 tap 写入。确认时只补一次，重新读取 r-nacos 的元数据，随后才可安装。取消卸载时保留已装标记。

**upgrade.preview**　R-Nacos 暴露 Brew 升级能力。共享预览测试覆盖 stable 同版但 revision 变更、未链接同版、依赖冲突和不确定身份，重采样不复用已失效的操作确认。

**terminal.session**　R-Nacos 私有管理器经实际 PTY 执行，隐藏后回到任务并重读目标行。TerminalProviders 的同号句柄夹具另验退出 17 与另一终端退出 0 互不覆盖。

## rnacos.files · G9–G10、R2 配置与日志

**files.write**　AppKit 将 R-Nacos 编辑内容中的 edited=中文=2 分别另存到原目录与另一目录。两份均按原文读回，导入源和受管文件字节未变，点击保存后才写回受管文件。

**files.collision**　R-Nacos 同名另存第一次在系统提示点取消，existing=old 留在磁盘。再次选择 Replace 后只替换目标。对过期修订的配置写入另有拒绝断言。

**panels.native**　R-Nacos 的打开与另存原生面板分别连续取消两次。选入隐藏文件后重开仍在上次目录。Finder 通过前台选中项确认配置和日志目标，驱动只操作本次临时根。

**config.persist**　首次 server/rnacos/rnacos.env 按模板落盘。切换目标、读默认、导入未编辑文本不覆盖原件，过期修订写回被拒。重开 R-Nacos 后读取与磁盘一致。

**config.effective**　保持原文保存时进程 10831 不变。编辑 RNACOS_HTTP_PORT 后实际进程换成 10976，监听由 [59640, 59641, 59642] 变为 [59930, 59641, 59642]，托盘停止后原端口和新端口都不再占用。

**logs.rotate**　日志页的 out 和 error 两路。实窗追加 new-line-追加，重命名并创建 log-rotated 后刷新只见新行，取消清空保留原值，确认仅清目标。后端另验旧文件身份。

## rnacos.server-lifecycle · G8、R2 直接启动与持久数据

**core.failure**　用另一个套接字占住 [51266, 51267, 51268] 的第一个端口。两次启动均退回未运行状态，旧监听仍可接收连接。释放后同一行启动得到 PID 86302。

**service.direct**　服务行直接启动官方 rnacos 0.8.6，从应用退出后重新打开，进程 84883 更换为 85029。两次都核对 [50938, 50939, 50940] 和两份 PID 文件，停止后释放。客户端向 DEFAULT_GROUP 写入配置，重开读回 retained。

**service.transition**　仅暂停临时根内核准的 rnacos 进程 89420。10 秒超时后启动时间、[56777, 56778, 56779]、开关与选中版本都保持原值。离页回来仍可重试，恢复后全部释放。

**messages.error**　R-Nacos 中英文端口冲突各触发两次。1200 点窗口顶部只出现一个 Operation failed 或操作失败提示，手动关闭后仍停在当前页，底部无重复错误。

**messages.lifetime**　悬停 3.3 秒仍可手动关闭，第二次移出后自动消失。已就绪的 R-Nacos 被外部终止时不复现启动错误或退出码页脚，英文 86302 → 86388，中文 93310 → 93380 均能重新启动。

## rnacos.consumers · G1、G8、G11、R3 组控与外部入口

**service.consumers**　启动组将 R-Nacos 从进程 10748 切到 10831，修改配置后由托盘停止 10976。独立 MCP 适配层按 0.8.6 启动和重启 10081 → 10111，不改另一条页面偏好。

**wire.contract**　rnacos 的正式扫描、服务、配置、日志和版本路由均走真实序列化。ext.localReleases 与旧 downloadStatus 交叉核对。非法版本和跨目录请求被拒，架构注册及旧代排空由公共检查覆盖。
