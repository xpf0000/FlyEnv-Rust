# OpenSearch 正反向核对

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。新版起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d，受测内容包括启动时已有变更和本次工作区修改。

[运行步骤、边界和原始结果](checks.md) · [逐项范围](../../../../reviews/search-engines-pre.md)

## OSP01

原版 启用插件才注册搜索引擎入口，停用注销，不列入内置 MCP。

PARITY plugin.opensearch OSP01 OSP01.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在隔离市场安装 0.1.1 前 status 被拒绝，启用后获得 stopped 并可进入搜索引擎。停用后模块请求与 terminal.catalogOpen 均拒绝。

PARITY plugin.opensearch OSP01 OSP01.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 白名单测试排除插件的内置 MCP 启动、目录和文件入口。安装、升级、停用、卸载的旧代清理由宿主处理，未新增内置注册。

## OSP02

原版 图标名称与电源分开，当前安装开关，忙或不可用时禁用。

保护边界 保留既有 A7.3 对运行进程的监管与按需扫描。原版显现会取安装列表，隐藏时尝试停止。新版显示偏好只改变入口，未以此停服或再次扫描。

PARITY plugin.opensearch OSP02 OSP02.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 正式窗口中名称负责切页，独立电源启动选中项，启动组保存的 versionBin 与运行目标相同。收起和展开侧栏可再次访问服务。在设置页开服务、隐藏单项、恢复和隐藏整类后核对 showItem、PID 和退出清理。

PARITY plugin.opensearch OSP02 OSP02.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 服务启动中不提供第二个启动入口，空选择、无版本和繁忙状态受公共开关约束。托盘停止后同一 PID 退出。隐藏保持原进程和监测，恢复时沿用同一 PID。

## OSP03

原版 四页并列，无偏好进版本管理，首次主动扫描。

PARITY plugin.opensearch OSP03 OSP03.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 隔离插件无预选值时仅出现 Homebrew，自动选择 2.19.0 的 wrapper。旧配置只含目录和版本时恢复 2.18.0，写回目录不改其他设置。另对 3.9.0 通过设置导入，wrapper、自定义目录和四项备注键均保留。

PARITY plugin.opensearch OSP03 OSP03.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 服务、版本管理、配置和日志四页并列。未把三个文件提升为新顶层页，也没有衍生内置下载源。

## OSP04

原版 七列按路径与版本合并，停旧成功再启目标，同模块忙态互斥。

保护边界 探测失败时保留旧备注和安装身份检查。未验证路径不写环境或别名，不允许停掉正常实例去启动失效项。

PARITY plugin.opensearch OSP04 OSP04.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗行内从停止到忙再到运行，安装路径、七列和实际控制按钮对应同一 wrapper，显示服务时没有第二个底栏。无版本行的提示、四项备注键、刷新、菜单和顺序实测通过。启动组可按路径保存和重开该行。

PARITY plugin.opensearch OSP04 OSP04.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 版本文字禁用主动换版。服务忙时不提供面板，更多菜单保留环境变量和别名。超时后核对原 PID 和选择，从侧栏第二次发送 TERM 后退出。已保存的路径匹配失败版本时，默认阻断后续成员，勾选继续后依次执行。未覆盖有效选择，环境请求均拒绝。

## OSP05

原版 macOS 仅 Homebrew，查询 opensearch，无静态包请求。

保护边界 macOS 只查询和操作 Homebrew 的 opensearch。沿用已有系统变更确认，取消时不修改管理器。

PARITY plugin.opensearch OSP05 OSP05.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缺少管理器时只显示 Homebrew 安装提示。有管理器时查询 opensearch，复制安装和卸载命令，在隔离终端完成后重读行。

PARITY plugin.opensearch OSP05 OSP05.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无 Static、MacPorts 或对应下载请求。安装取消不执行，确认分支只运行 homebrew/core/opensearch，保留当前系统管理器保护。

## OSP06

原版 清目录缓存，优先 bin 启动器再常规探测，文件变化使版本失效。

PARITY plugin.opensearch OSP06 OSP06.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 隔离的 2.19.0 和 2.18.0 首次各执行一次版本命令，再开两行都可见且没有新执行。替换第二个启动器后仅它重新探测。

PARITY plugin.opensearch OSP06 OSP06.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 再次重开两个计数均为零。JVM 版本号与构建号未被当作 OpenSearch 版本，查询路径按真实程序区分。

## OSP07

原版 后端按 libexec 启动器判 home，配置优先已存在的 libexec 文件。

PARITY plugin.opensearch OSP07 OSP07.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实测 Homebrew 3.9.0 的安装选择与隔离 wrapper 两种布局，按 libexec 下实际入口定位 home，逐个解析配置来源。

PARITY plugin.opensearch OSP07 OSP07.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 有 libexec 配置而无对应启动器时，YML 取 libexec，JVM 文件按自身是否存在独立回退。配置链接改向和引擎替换会使既有绑定失效。

## OSP08

原版 保留 wrapper 与 home、conf、PID 参数，失败仅清本次进程树。

PARITY plugin.opensearch OSP08 OSP08.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗启动包装脚本明确校验当前目录、OPENSEARCH_HOME、OPENSEARCH_PATH_CONF 及第一个参数 -p。真实服务启动后 JVM 为 87677，启动前核对旧版安装导入、四项备注和自定义目录。

PARITY plugin.opensearch OSP08 OSP08.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 停止后两个监听均不能再连接。启动器失败按本次进程组收尾，不按进程名称批量停止其他 Java。

## OSP09

原版 核 PID 树、JVM 主类及目录参数、本轮 Node started 才登记服务。

PARITY plugin.opensearch OSP09 OSP09.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 核对启动器 PID 树、Java 主类和两个目录参数。真实 3.9.0 复测使用 59905/59906。status 返回同一 JVM，后端可访问。

PARITY plugin.opensearch OSP09 OSP09.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 近似目录、缺主类或旧的 started 行不会触发就绪。独立测试用当前内核进程表核验二进制路径。

## OSP10

原版 只读新增日志，尾部限 64 KiB，截断或轮转重置，旧标志无效。

PARITY plugin.opensearch OSP10 OSP10.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 测试先放旧标志，再追加分两次写完的新 Node 行，只有完成后才就绪。轮转后 JSON 形式的标志再次被识别。

PARITY plugin.opensearch OSP10 OSP10.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d NodeX 与 startedLater 都被排除。截断后旧状态清零，诊断只保留 SSL failed。读取和尾部保留上限均为 65536 字节。

## OSP11

原版 主服务和面板分别尝试停止并聚合结果，单独停面板保留主服务。

PARITY plugin.opensearch OSP11 OSP11.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实面板独立停止释放 5602 及两份标记，主服务仍响应。重开面板后停止主服务，两者的监听和面板标记均消失。停止使用 TERM，超时后仍可对原 PID 重试。

PARITY plugin.opensearch OSP11 OSP11.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 面板停止后的旧 generation 无法重开。清理路径分别收集主进程与面板结果，一个错误不吞掉另一项结果。重试后收回进程，保留所选安装。

## OSP12

原版 单页三分段逐文件定位，只有 yml 切常用，无默认恢复或缺失补建。

PARITY plugin.opensearch OSP12 OSP12.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗核 YML、JVM、Log4j 三个文件在单个配置页的切换，分别可读 cluster.name、-Xms512m 及 rootLogger.level。配置与日志的着色依据原版编辑器参数。

PARITY plugin.opensearch OSP12 OSP12.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 仅 opensearch.yml 显示常用配置。其他文件不显示常用或默认恢复，丢失配置链接时不重建同名文件。仅 opensearch.yml 走 YAML，高亮使用可见文本标记。其他配置和全部日志使用 INI，文件内容未因显示而改写。

## OSP13

原版 按规范路径保存，切版本、常用和签发后回读实际安全配置。

保护边界 保留规范路径绑定及草稿保护。签发成功且无草稿时主动刷新磁盘内容，防止旧源码覆盖新证书设置。

PARITY plugin.opensearch OSP13 OSP13.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 切文件回读规范路径。开发模式切换后读实际 YAML，签发成功且无待保存草稿时源码编辑器立即出现新证书目录。每次写完等 800 毫秒，到期时合并停止或等待新代启动成功后再次停止。更晚提交的保存按编辑器跟进。配置与日志的着色依据原版编辑器参数。

PARITY plugin.opensearch OSP13 OSP13.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 旧 revision、旧选择、失效链接写入均拒绝。切换过程中迟到的显示状态不覆盖当前安装，已有草稿不会被签发结果覆盖。普通服务失败不自动重试，显式操作或换代不重放旧请求。仅 opensearch.yml 走 YAML，高亮使用可见文本标记。其他配置和全部日志使用 INI，文件内容未因显示而改写。

## OSP14

原版 只恢复专用标记，落盘后再确认重启，取消保留配置。

PARITY plugin.opensearch OSP14 OSP14.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 先写入专属开发标记再显示重启询问，取消时 starts 仍只有原 PID。普通保存按每次写完后 800 毫秒调度。正常服务失败不补试，未收到结果且没有错误码的异常只补试一次，关闭和换代不补试。再次恢复并确认后出现不同 PID，YAML 还原。

PARITY plugin.opensearch OSP14 OSP14.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未打标记的设置仍保留。停用开发模式的管理员警告与成功消息各出现一次。确认期间更换运行代次时不会重启新实例。

## OSP15

原版 按 path.logs 与 cluster.name 读取集群日志，缺省回落 home/logs/opensearch.log。

PARITY plugin.opensearch OSP15 OSP15.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 按 path.logs 和 cluster.name 得到 logs/local-search.log。追加、替换文件、重新读取、取消与确认清空后分别比对原文件及轮转副本。配置与日志的着色依据原版编辑器参数。

PARITY plugin.opensearch OSP15 OSP15.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未选版本时显示 No Logs，三项工具均禁用，恢复安装后重扫恢复。删除当前日志后显示本地化无日志并禁用清空。有启动器但无 libexec 配置时按根配置读取日志。有配置无启动器时按 libexec 配置读取。旧日志游标不能清空新文件。仅 opensearch.yml 走 YAML，高亮使用可见文本标记。其他配置和全部日志使用 INI，文件内容未因显示而改写。

## OSP16

原版 默认根证书和私钥分开选择，运行、忙或输入不全时禁用。

PARITY plugin.opensearch OSP16 OSP16.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗初始两个独立文本框分别指向隔离 CA 证书和私钥，两个选择器都可选无扩展名的 Runtime-CA，单独选择不改变原文件。切至 jvm.options 后返回 YAML，自动回到常用视图并保留自选双路径。切服务再回配置仍为常用视图，两栏重读 FlyEnv-Root-CA.crt 和 .key。运行中 TLS 不可点，开发模式仍可操作。

PARITY plugin.opensearch OSP16 OSP16.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实桌面的默认路径取 server/CA，缺目录时未创建文件。清空证书字段立即禁用签发。缺失文件、非 CA 与错配私钥均有本地化错误，未生成目录或 YAML 备份。

## OSP17

原版 快照单任务，互斥启动，超时退订，成功刷新并显示备份，不自动启动。

PARITY plugin.opensearch OSP17 OSP17.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 选定文件的快照只发起一次签发。窗口结果可定位证书目录，切换源码看见新配置。成功后服务保持停止。

PARITY plugin.opensearch OSP17 OSP17.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 前端定时器反例证明超时不重放，迟到回复不能覆盖新选择，失败后释放忙态。签发中和启动中的互斥由后端复核。

## OSP18

原版 检查 CA 密钥、有效性与用途，区分节点和管理员身份，不复制 CA 私钥。

PARITY plugin.opensearch OSP18 OSP18.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实测输出 root-ca.pem、节点和管理员各自的证书及私钥，两个私钥内容不同。校验证书用途、有效期及签发者。

PARITY plugin.opensearch OSP18 OSP18.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未出现根私钥副本。缺失、错配、过期、尚未生效和不具签发用途的输入按各自错误分支返回。

## OSP19

原版 私有证书目录，保留原权限备份，重读防冲突后原子替换，失败只撤本次写入。

PARITY plugin.opensearch OSP19 OSP19.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 签发后只出现一份匹配原文的备份和一个新身份目录。重签后保留单组安全设置，既有用户配置仍在。

PARITY plugin.opensearch OSP19 OSP19.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 写前复核失败保留原备份并只撤本次目录。外部替换的输出不被回滚删除，清理失败单独上报。

## OSP20

原版 macOS 仅复用或安装同版 Homebrew 面板，验证 CLI、包版本与 Node。

PARITY plugin.opensearch OSP20 OSP20.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实 Dashboards 3.9.0 与同版后端配对。隔离测试将已安装的 Node 22.23.2 放进临时搜索路径，校验版本和入口后使用。

PARITY plugin.opensearch OSP20 OSP20.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 损坏的 node@22 单独复现，报告 Node 版本探测失败，未误报缺少 Dashboards。真实验证使用已装包，没有执行系统安装。

## OSP21

原版 首个有效运行行显示地球，点击绑定快照，重复合并，仅打开回环 HTTP。

PARITY plugin.opensearch OSP21 OSP21.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 完整运行行显示绿色地球，启动中及停止后消失。并发点击共享一次打开操作，按版本、bin、PID 和代次固定目标。

PARITY plugin.opensearch OSP21 OSP21.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 不完整行、非法地址和非回环响应不会交给浏览器。启动浏览器失败仅报告当前操作，不重放 prepare。

## OSP22

原版 prepare 后带同一 generation 打开，保留跨页进度，超时或终态退订。

保护边界 原版到期清理计时与事件订阅并返回错误。保留任务起点已有的面板进程保护。准备或打开超时时，发出请求前再次核对服务仍可用且 bin、PID、generation 均一致，才调用 stopDashboards 结束受管面板。取消或已换代不会从旧请求发起这次清理。

PARITY plugin.opensearch OSP22 OSP22.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 准备完成取得 generation，打开阶段传回同一值。进度轮询延长空闲时间，开关与进度由插件模块持有。

PARITY plugin.opensearch OSP22 OSP22.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 反例核对 120 秒空闲、960 秒准备和 390 秒打开上限。同一服务超时只请求停止面板一次。两阶段各测更换代次后的空闲超时、总超时、轮询取消和组件销毁。没有发出旧请求的停止操作，所有定时器被释放，迟到成功没有打开浏览器。

## OSP23

原版 准备和打开各探测一次后端，拒绝不支持的 TLS、认证错误和版本不符。

保护边界 保留两阶段后端校验，并沿用既有受监管 JVM 和本地监听归属核验，拒绝冒名的同版后端。

PARITY plugin.opensearch OSP23 OSP23.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实后端两阶段验证后才允许访问面板。TLS 夹具点击 Dashboards 后明确提示当前不支持启用 TLS 的集群。

PARITY plugin.opensearch OSP23 OSP23.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 认证重定向、非成功状态、200 但缺少版本或版本字段非字符串分别被拒绝。版本不符时中英文提示给出实测和期望版本。未新增降级 TLS、替换用户凭据或重试安装的分支。

## OSP24

原版 包按版本加锁，实例按生命周期互斥，停止使旧代次失效。

PARITY plugin.opensearch OSP24 OSP24.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 复用同一真实面板时端口和 Node PID 均未变化。按版本的包锁独立于后端实例互斥，停止操作使已排队的旧代失效。

PARITY plugin.opensearch OSP24 OSP24.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 独立持有者释放后旧 epoch 仍不能继续准备。锁与实例目录重定向被拒绝，旧 generation 无法重开。

## OSP25

原版 版本、安装路径与 bin 区分实例，回环端口从 5601 起探 80 个，保留无关项。

PARITY plugin.opensearch OSP25 OSP25.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 隔离用例预占 5601 后选择 5602。受测实例键包含版本、安装目录和启动器，源码范围从 5601 起最多探测 80 个回环端口。

PARITY plugin.opensearch OSP25 OSP25.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 更换 PID 或新的代次不冒充其他安装。保留用户面板设置，替换冲突的多行列表时不会误删无关项。

## OSP26

原版 核实 PID、启动文件、监听与状态版本才复用，失败回收本次进程。

PARITY plugin.opensearch OSP26 OSP26.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实测 Node 87801 在 127.0.0.1 的 5602 响应状态接口，重复打开相同 URL 复用该 PID。受验入口、监听与版本一致。

PARITY plugin.opensearch OSP26 OSP26.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 错误状态版本以及不属于本进程的监听不复用。单停后标记和监听均消失，旧代请求受阻。

## OSP27

原版 取消任务并恢复有效实例记录，仅停可证归属进程，失败保留重试线索。

保护边界 保留既有进程归属保护。经宿主监管和身份核验的面板可复用和清理，仅凭旧版 instance.json 不恢复控制权或结束外部 PID。

PARITY plugin.opensearch OSP27 OSP27.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 再次准备并打开面板，主服务停止后检查 HTTP、transport、面板端口和两个标记均已回收，停用后旧入口不可访问。

PARITY plugin.opensearch OSP27 OSP27.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实格式的旧 instance.json 指向无关子进程，另放伪造实例目录。停止后无关 PID 仍活着，两个文件均保留，预占 5601 的进程不受影响。
