# Temporal CLI 的 macOS 实测

起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 加本轮工作区，macOS arm64。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。见[环境、命令和证据范围](../README.md)、[双向核对](parity.md)及[结构化结果](../../../../acceptance/module.temporal-cli.json)。

实际归档 `temporal-cli-1.11.0.tar.gz`，修复后 SHA-256 为 `ee09e808724092234551f530452f578e26622813b69815bb6af202f3dd7f31c2`。窗口另用 1.8.1 和 1.7.3 核对多版本。计次、异常安装、命令绑定和包管理器使用独立测试程序。

## temporal-cli.navigation · G1–G3、L1 正式导航与行操作

**core.entry**　首次使用 Temporal CLI 的原始桌面偏好中没有 current。正式版本页安装 1.11.0 后未点任何版本行即见已选项，配置页与 server/temporal-cli/temporal-cli-v1.11.0.conf 同时读到 headless=false，无错误提示。

**core.scope**　TemporalCli/Module.ts 与 Index.vue 冻结在 c39c72df。由 App.tsx 经 TemporalCli/Module.tsx 进入。服务表、文件栏和版本任务共享原有组件，仅 Static。独立 HOME 和运行根隔离测试，分界见总表。

**ui.frame**　21 组 Temporal CLI 等状态整窗测量覆盖 800、960、961、1200、1480 点，侧栏分别在 959 与 960 点检查折叠。1200 点英文浅色时图形实际宽高为 18×18 点。框线偏差不超过半点。

**ui.controls**　Temporal CLI 空表、两条可用行和故障行都检查了动作。主版本文字不可点，失效程序没有启动入口，悬停路径可看诊断。运行后显示直达内置 UI 的按钮，不查找独立面板。

**ui.extras**　一级依次为 Service、Version、Configuration、Log。Temporal CLI 的 macOS 行菜单只有 Add To PATH、Set Alias，空表无行菜单。正常运行和外部退出后均无多余状态栏。

**installations.rows**　Temporal CLI 的版本、路径、备注、环境、别名、服务、操作七列从表头到末行对应。两条普通行间距 53 点，窄窗操作仍可达，异常行环境操作禁用。

## temporal-cli.discovery · G2、G4、L1 已装与缓存

**interaction.nested**　首行进入备注编辑，Esc 退出再刷新。以隔离的 temporal 测试程序验证绑定，建立 localtemporalcli，重开仍能解析，确认删除后启动器消失。

**installations.first**　无预选的 temporal 1.11.0 安装后自动绑定 app/temporal-cli/1.11.0/temporal，磁盘 current.bin、版本和选中标记一致。另放两个版本与失效偏好，首行回落到 1.8.1。

**installations.coexist**　桌面树中 1.8.1 位于 1.7.3 上方。对 temporal --version 计数，同一真实路径的符号链接不重复执行。无法识别的独立文件仍可诊断，修复后变成普通行。

**installations.path**　在临时 HOME 重开验证 .bashrc 和 .zshrc。两种 shell 都能解析 temporal 与别名，删除管理项后保留程序本身。真实服务进程另用 94268 核查。

**cache.restart**　同根五次进程分别对 temporal 的主版本、次版本、异常文件计数。冷扫 1/1/1，重开 0/0/1，只换次版本 0/1/1，修复异常文件 0/0/1，再开 0/0/0。

## temporal-cli.sources · G5–G6、L1 Static 和卸载

**versions.catalog**　真实 temporal-cli 版本源返回 12 行，首版 1.11.0。重查获得同一结果且缓存时间不变。只用受支持的平台归档，复制的 URL 与安装回执逐字比对。

**versions.change**　直接下载和缓存安装均发布 app/temporal-cli/1.11.0/temporal。卸载取消和错误大小写均保留原 inode，正确输入 Force Delete 后受管目录消失，keep.txt 和压缩包保留。

**static.initial**　Temporal CLI 在受控进度窗口中轨道为 281 点。收到零字节及已收到数据但总量未知时填充均为零，安装操作仍留在原列。

**static.partial**　Temporal CLI 的同一行显示 25% 时在 281 点轨道上实测 70.5 点填充，另测完成态。分块数值由夹具提供，正式下载以文件和回执判定。

**static.cancel**　temporal-cli-1.11.0.tar.gz 通过按版本取消接口终止，旧状态路由读到 cancelled，无安装目录或 .transfer- 残留，原包仍可重试。版本页离开再返回后，损坏的缓存由真实源修复。

**tasks.owner**　temporal-cli-1.11.0.tar.gz 的安装任务按版本持有。离页重入继续观察，重复确认只能作用于原安装身份。共享任务测试检查两行独立、旧请求与取消后释放。

**tasks.partial**　Temporal CLI 缓存版本表在外部移走程序后恢复 Install，放回并刷新又为 Uninstall。测试中磁盘上的版本列表已换为 0.0.1，重读本地状态没有重发安装或替换当前表。

## temporal-cli.files · G9–G10、L2 配置与日志

**files.write**　AppKit 将 Temporal CLI 编辑内容中的 edited=中文=2 分别另存到原目录与另一目录。两份均按原文读回，导入源和受管文件字节未变，点击保存后才写回受管文件。

**files.collision**　Temporal CLI 同名另存第一次在系统提示点取消，existing=old 留在磁盘。再次选择 Replace 后只替换目标。对过期修订的配置写入另有拒绝断言。

**panels.native**　Temporal CLI 的打开与另存原生面板分别连续取消两次。选入隐藏文件后重开仍在上次目录。Finder 通过前台选中项确认配置和日志目标，驱动只操作本次临时根。

**config.persist**　首次 server/temporal-cli/temporal-cli-v1.11.0.conf 按模板落盘。切换目标、读默认、导入未编辑文本不覆盖原件，过期修订写回被拒。重开 Temporal CLI 后读取与磁盘一致。

**config.effective**　保持原文保存时进程 16776 不变。编辑 http-port 后实际进程换成 16926，监听由 [60318, 60319, 60320] 变为 [60318, 60436, 60320]，托盘停止后原端口和新端口都不再占用。

**logs.rotate**　CLI 版本对应的 start-out 单路。实窗追加 new-line-追加，重命名并创建 log-rotated 后刷新只见新行，取消清空保留原值，确认仅清目标。后端另验旧文件身份。

## TM4 · G8、L2–L3 开发服务与控制台

**core.failure**　用另一个套接字占住 [51535, 51536, 51537] 的第一个端口。两次启动均退回未运行状态，旧监听仍可接收连接。释放后同一行启动得到 PID 88379。

**service.direct**　服务行直接启动官方 temporal 1.8.1，从应用退出后重新打开，进程 79199 更换为 79465。两次都核对 [50405, 50406, 50407] 和两份 PID 文件，停止后释放。官方客户端读取两次工作流历史，首个事件相同。

**service.transition**　仅暂停临时根内核准的 temporal 进程 94268。10 秒超时后启动时间、[57436, 57437, 57438]、开关与选中版本都保持原值。离页回来仍可重试，恢复后全部释放。

**messages.error**　Temporal CLI 中英文端口冲突各触发两次。1200 点窗口顶部只出现一个 Operation failed 或操作失败提示，手动关闭后仍停在当前页，底部无重复错误。

**messages.lifetime**　悬停 3.3 秒仍可手动关闭，第二次移出后自动消失。已就绪的 Temporal CLI 被外部终止时不复现启动错误或退出码页脚，英文 88379 → 88466，中文 95575 → 95655 均能重新启动。

## temporal-cli.consumers · G1、G8、G11、L3 服务消费者与依赖

**service.consumers**　启动组将 Temporal CLI 从进程 16670 切到 16776，修改配置后由托盘停止 16926。独立 MCP 适配层按 1.7.3 启动和重启 10551 → 10581，不改另一条页面偏好。

**wire.contract**　temporal-cli 的正式扫描、服务、配置、日志和版本路由均走真实序列化。ext.localReleases 与旧 downloadStatus 交叉核对。非法版本和跨目录请求被拒，架构注册及旧代排空由公共检查覆盖。
