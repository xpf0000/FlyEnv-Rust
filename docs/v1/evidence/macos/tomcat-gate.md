# module.tomcat 目标证据索引

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 75bc79e825d7acd012b64262f401c29daf0287f3 起。4fc2309d 是本表汇集的代码基线。此后在同一工作树补齐图标、行菜单、空态、站点交互与定向测试。每条场景下的原始运行版本以分项记录为准，未将历史安装、静态发布重写为最终日运行。变更影响按下列记录核对。

- [主证据与触发原因](tomcat.md) 覆盖实机发行、归档、Brew 安卸、数据归属、Finder、配置、文件、权限、站点、协议和历史异常。 [原生面板影响](tomcat-native-impact.md)、[Homebrew 影响](tomcat-brew-impact.md) 与 [共享下载影响](../../reviews/tomcat-download-impact.md) 限实际调用链。
- [navigation](tomcat-navigation.md)、[consumers](tomcat-consumers.md)、[discovery](tomcat-discovery.md)、[readiness](tomcat-readiness.md)、[base-post](../../reviews/tomcat-base-post.md)、[config](tomcat-config.md)、[static](tomcat-static.md)、[brew](tomcat-brew.md)、[site](tomcat-site.md)。[十组组件探针](module.tomcat-probes.json) 中 TerminalProviders 为本轮新增，其余九组复用未变摘要。
- 目标入口 App.tsx，NSH 开发宿主 ab04f175dba9bffa39755e137b0c32c48e3aeebd735039cb42990b006ab90ca3。每次使用新数据根，重开用例复用本次根。拒收测试期间重载。宿主二进制标识不包含单独分发的 TSX，最终 UI 源另锁定如下。

## 共享回归

- 目标运行增量未改公共查询以外的服务、通知、配置编辑、日志、传输和终端逻辑。作用域仅 Tomcat，非本模块的真实包、系统 PATH、hosts 和证书信任未写入。Homebrew 经授权真实安装卸载及五项依赖保留见主证据。
- cargo test --locked -p flyenv-terminal --test pty 4/4。cargo test --locked -p flyenv-application --lib scoped_packages_resume_legacy_sessions 1/1。真实同键不同提供方隔离，恢复同一 owner，shutdown 后旧句柄读取返回 session_missing。TerminalProviders 共享窗口 1/1。
- cargo test --locked -p flyenv-core --lib download:: 7/7，进行中的任务重复申请返回 busy，取消回收暂存后重试，拒绝截断响应。静态安装每模块只有一份传输状态，不支持同模块多包并发。独立 PTY 另验。cargo test --locked -p flyenv-application --test workflow log_cursor_tracks_rotation_truncation_utf8_and_large_files -- --nocapture 1/1，复用日志读层，100 MiB 稀疏文件初读 6275 µs，非 Tomcat 实际吞吐量。
- cargo test --locked -p flyenv-application --test tomcat_sites tomcat_export 1/1，受管目录同名和另名均受保护。外部文件可重写，软链和目录写入失败无残件。测试工程提取方式同 site。TomcatPanel 使用已有 AppContext 导出保护，非导出格式转换器。
- JAVA_HOME=JDK21 python3 -B tests/ui/verify-tomcat-documents.py --distributions TOMCAT9 TOMCAT10 --web-panels --resume-import --collision --screenshots-dir OUTPUT，collision3 退出 0。先后打开和另存会影响 AppKit 最近路径，首次跨操作验证未回到导入目录，改为各自成功后立即重开。第二次前台身份校验未通过，无输入，增加仅该错误可重试。最终分别返回临时导入目录和 Tomcat-Export，原生同名提示 Cancel 保留 protected，Replace 后逐字节等于导入稿，原 web.xml、server.xml 和导入文件未改，无额外文件。导出默认名 apache-custom.conf 是共用控件现状。
- 本表进度数值取自 2× PNG 水平中心线。服务表操作和站点菜单按分区列顺序记录，配置和日志另随对应公共组件探针核对。清空需确认，缺权限不提权。无第三方 tap 授权入口。隐藏启动组或 Java 页均不是 JDK 选择步骤。站点增改后的 hosts 写入按用户确认保留原生预览，系统调用未授权，不计作实写。
- src/modules/Tomcat/Module.tsx · Git blob b3409bc5c5333e383688d56fe93e3fa62d864766
- src/modules/Tomcat/SiteRow.tsx · Git blob 3ccaa253f8a82170588dbe3acfeb119f62540b6f
- src/modules/Tomcat/Sites.tsx · Git blob e75b9c46d1e18602337d14a0f791561e4a1f3ed2

## 场景记录

- TC01 `core.entry` 英文浅色首次从侧栏进入五标签；双发行无选择时 10.1.63 自动选中，未点击版本行。navigation、discovery
- TC02 `core.failure` 损坏的启动类无法加载，恢复发行后可以重新发现；无有效行时侧栏开关禁用。discovery、tomcat.md
- TC03 `core.scope` 仅对用户选定的外部目录建立归属；中断时保持旧选择，重试通过。沿用受管目录、版本表和 PTY，未推广专属选择。tomcat.md、base-post
- TC04 `ui.frame` 800 折叠、1200 和 1440 展开整窗，两个发行、浅色英文；运行图标 2× 下从裁切的 36×35 改到 40×28，原版 40×29。navigation、consumers
- TC05 `ui.controls` 空服务页只见 No Data，运行中按 Tab 仍为 10，悬停、点击、Escape 关闭，切遍五标签不换 PID。consumers、navigation
- TC06 `ui.extras` 实际点击省略号只见 Add To PATH、Set Alias，未打开详情或额外目录；五页签、静态与 Homebrew 两来源，站点六项，服务额外状态栏隐藏。consumers、tomcat.md
- TC07 `service.direct` 两套真实 JVM 返回各自 JSP，隔离根、运行状态、端口、停止释放和重开均核实。tomcat.md、readiness
- TC08 `service.transition` 暂停自有 JVM 后停机超时仍受管，重复点击被挡，恢复进程后可再停，无多余运行底栏。readiness
- TC09 `service.consumers` 隐藏主窗托盘启停 PID 3586，组控失败重试只启 9，MCP 指定 9 后再次读取 10 一致。原版组控冷启动同步首选，显式只读查询不执行切换。consumers
- TC10 `messages.error` 中文窗口无权限时仅一条顶部错误，禁用清空，手动关闭后两次轮询没有重复提示。服务冲突另测 y=16。tomcat.md、readiness
- TC11 `messages.lifetime` 占用端口有错误，释放后重试成功。成功后的外部退出仅更新状态，不弹退出码；保存成功通知覆盖 web.xml 标签，首次点击未切页，关闭通知后可切页。readiness、tomcat.md
- TC12 `installations.first` 未预选且未点行时默认 10，手选 9 重开保持，原安装消失后回退，有效行全失时不能启动。discovery
- TC13 `installations.coexist` Java 实际加载两个发行的 catalina.jar，变更其中一个只重探一套，扫描状态与实际 JSP 监听分开验证。discovery、tomcat.md
- TC14 `installations.path` 登录壳可见发行进入列表，软链去重，旧 startup.sh 偏好不转换；实际监听进程指向选中发行。隔离 zsh 验证 PATH 指向所选 10.1.63，localcat version 返回 Tomcat/10.1.63，不写系统命令环境。discovery、consumers
- TC15 `installations.rows` 窄窗横滚后固定操作列，错误行不可启动，实际运行行 PATH 在别名前，停止和重启仅作用于该行。tomcat.md、consumers
- TC16 `versions.catalog` 官方只读查询返回裸名和 @9、@10，搜索失败无 info，批量失败逐项恢复。静态列表过滤不合规行并保留数字版本，未知项不可安装。brew、static
- TC17 `versions.change` 真实 10.1.63 下载发布后验证脚本版本，取消和错短语均未删除，确认后文件消失且保留用户配置。另有 Homebrew 实际安卸。tomcat.md、static
- TC18 `static.initial` 共享实窗夹具首帧无总量，接收 1 KiB 仍为空条，2× 下两帧填充均 0，轨道 326 px。tomcat.md 的 unknown、received
- TC19 `static.partial` 正式窗口返回后 11% 蓝色 45 px，轨道 410 px，折算 22.5/205 pt。另有 25% 夹具填充 80/326 px。static、tomcat.md
- TC20 `static.cancel` 真实下载离页后回连，目标可取消，其他行禁用；取消后无暂存和发行且可再试。static
- TC21 `packages.partial` 批量 info 和 @9 单项失败时裸名与 @10 仍能用，未知行无安装操作，后续刷新恢复。brew
- TC22 `packages.trust` 仅官方配方，无声明 tap 或信任操作。实机 tomcat@10 内联终端切页后回连，取消卸载仍在，确认卸载后恢复 Install。tomcat.md、brew
- TC23 `upgrade.preview` 仅 revision 变更触发升级。取消无写命令，隔离 PTY 首次拒绝退出 7，重试生成 10.1.63_1 回执且升级入口消失。brew
- TC24 `config.persist` 两 XML 的默认、导入和草稿另存分离；不改内容保存不改 mtime，旧修订不能覆盖新内容。config、tomcat.md
- TC25 `config.effective` 连续修改连接器，冲突端口 63193 时旧 JVM 仍响应，释放后重试按新值运行。config
- TC26 `logs.rotate` 缺失禁用、创建后显示、追加和截断、改名重建后只读新内容，Finder 选中 catalina.out。共享长文件补测 100 MiB 与 UTF-8。tomcat.md
- TC27 `tasks.owner` 真实静态任务离页回连，单模块排斥第二次提交，取消释放暂存后重试；独立终端相同 key 分离，关闭回收。static、共享回归
- TC28 `tasks.partial` 站点先提交，hosts 确认取消或写入端失败时保留记录、不继续重启；写入失败使用隔离端点。tomcat.md
- TC29 `interaction.nested` 站点修改后进入链接和二维码，保存取消两次后导出并解码，访问日志有 GET 200；抽屉修改后取消丢弃仍可继续。tomcat.md、site
- TC30 `files.write` 受管 conf 内同名及不同名另存均拒绝，外部新文件和重写可读，XML 原文件未变。site、共享回归
- TC31 `files.collision` 系统 Save 面板同名取消保留 protected，确认替换为导入草稿；目录和软链目标拒绝且无临时残件。共享回归
- TC32 `panels.native` 两次取消后真实导入和导出，分别立即重开定位到上次所选文件夹。Finder 实选 Catalina 日志。共享回归、tomcat.md
- TC33 `dependency.cold` 未访问 Java 页，隐藏其它模块的托盘使用系统 JDK 21 回应 Group 10；无效 JAVA_HOME 另测错误和恢复。Java 页没有必选状态。consumers、discovery
- TC34 `drawer.overlay` 物理单击遮罩后方启动组坐标，取消丢弃保留抽屉，确认关闭不切页，再次打开无旧字段。正式站点另有 JSP 与访问日志验证。site、tomcat.md
- TC35 `terminal.session` 真实 PTY 同 key 分 owner，隐藏会话可重连，独立退出不串号；Homebrew 实际操作和隔离升级均核对终态。brew、共享回归
- TC36 `cache.restart` 同根四进程，命中/未命中/失效 0/3/0、3/0/0、2/1/1、3/0/0，单独替换第二套 jar。discovery
- TC37 `wire.contract` 标准请求和 Tomcat 专属站点操作经正式 AppContext；旧客户端、契约、注册和负例见 wire、架构检查，82 个 DTO 或枚举、613 个模块方法。tomcat.md
