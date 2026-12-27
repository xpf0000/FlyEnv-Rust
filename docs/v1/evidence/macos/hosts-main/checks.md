# 站点目标验收实测

本表以[原版对照、测试步骤及截图](README.md)中的观测编号定位实际执行。修订号指对应的冻结代码。编辑器早期对照见[添加与编辑](../hosts-editor/README.md)，网络复核与原版恢复分开记录。

## core.entry · H04-first-site

58ddecdbaa202ecff9ed445ed3de9ed226c06005

WEB08–09 从正式站点页首次保存。未访问服务页即可通过回环访问 Nginx 和 PHP 8.4.23，修改和删除登记后核对响应及退出。

## core.failure · H01-registry-recovery

1e385a077cb55f143df4cf736f1c8350d31a9123

MAIN11–12 列表初读失败显示单条本地化错误，重试后恢复两条。外部破坏文件后刷新保留原行，修复成功后读到新内容。

## core.scope · H04-web-consumers

58ddecdbaa202ecff9ed445ed3de9ed226c06005

WEB03、08–10 固定真实私有目录和服务进程。两个 FastCGI 版本按已登记二进制区分，Web 变更后 Tomcat 实例更新，三次请求 JSP 均成功。没有运行时的站点不代替用户选版。

## ui.frame · H02-window-geometry

5c6f89ed17f4dd83df73568b841967ce148d18e6

MAIN01–02、07–08、15–16 原版和实窗中英文同状态对比。侧栏站点图标实际为 16 × 15 pt。800、1200、1440 宽核对折叠和展开，960 和 961 核对工具栏边界。

## files.collision · H01-import-snapshot

a0ae4b186fcfc14fd957cee61c9b60c90cf3d16b

DATA02、04 文件更改、删除和链接重定向均拒绝复用旧预览。含完整附件快照的备份按 ID 导入。最终 JSON 超过 5 MiB 时先拒绝，无新增附件或替换。

## messages.error · H03-stale-save

1e385a077cb55f143df4cf736f1c8350d31a9123

MAIN13 在编辑抽屉外部改动登记后保存失败。中英文顶层提示各一条，顶部 y=16，旧登记未被覆盖，关闭后仍可继续编辑。

## messages.lifetime · H03-error-retry

1e385a077cb55f143df4cf736f1c8350d31a9123

MAIN11–14 并发保存拒绝的消息可手动关闭或到时消失，关闭后不重弹。模板读取失败仅一条，移走软链接并重试后同一抽屉可恢复默认。

## dependency.cold · H04-cold-priority

58ddecdbaa202ecff9ed445ed3de9ed226c06005

MAIN09、WEB08–09 从未访问的 Caddy 服务页无需预选。私有安装被发现，初次日志命中该引擎，选中项仍空。首次保存真实 Caddy 返回 HTTP 200。占用优先端口不改选其他引擎。

## drawer.overlay · H03-drawer-state

1e385a077cb55f143df4cf736f1c8350d31a9123

MAIN08、13 抽屉宽 500 pt。切换代理、修改、删除、重开，丢弃确认选择取消保留草稿。并发保存提示关闭不点穿。WEB07 单独验证实际证书链。

## config.persist · H08-template-revision

1e385a077cb55f143df4cf736f1c8350d31a9123

MAIN04、14 普通 Nginx 模板 Cmd+S 落盘，再保存默认文本后原字节恢复。读取软链接失败、旁文件不变，替换为真实模板后原页可重试，取消不落盘。

## config.effective · H08-vhost-response

0dfe774d9f4c17b61486217e9f2de5851d275e50

WEB01、07 站点专属索引写入相应 ID 的虚拟主机配置。重新访问目标页面响应变化，同根站点保留自己的响应。两个引擎实际 HTTPS 通过校验。

## logs.rotate · H08-log-follow

e30b4e2ffddbec629dfefc109af93d70ca17cc65

MAIN09 读入 ID 101 的请求日志并跟随追加和轮转。先取消再确认清空，原轮转文件保留。切换到错误日志核对内容及偏好，登记字节不变。另有共享 LogReader 的多字节与定位断言。

## wire.contract · H07-protocol

d09f23ff1fb59630c2186aae4344f564048f139c

协议自测匹配 82 个 DTO 或枚举和 634 个模块方法。MAIN25 普通、旧格式及混合登记无菜单标志和 MAIN28–30 模板读取含旧请求与反例。模块发现、反向依赖与注册反例通过，MCP 建站和网络状态分开核对，Tomcat 经应用路由查询真实运行实例。

## ui.controls · H02-conditional-toolbar

a96d740489ce70bcbe14d4188b9b7b68e62a4af7

MAIN11–12、15–17 空表、筛选零条、两条记录、加载失败和重试均进入正式窗口。系统 hosts 关闭时隐藏 IPv6，开启后两开关可见。省略号和刷新为图形，窄窗 DNS 仍有文字。

## interaction.nested · H08-link-scroll

a96d740489ce70bcbe14d4188b9b7b68e62a4af7

MAIN02、03、08、17 从行菜单打开 8 条链接，缩到 800 × 600 后实际滚到底，复制并核对系统剪贴板，关闭消息后原弹窗仍在。排序不变时不写入，切换置顶有预览，关闭后保存。

## files.write · H01-backup-files

a1ec1dd58be43277f720179463efc338fc6df6bd

DATA05 保存至独立目标并按 ID 导入新根，读回 11–13 三份不同配置。原站点登记和源配置逐字节核对不变。向受保护的当前根另存失败且未创建文件。

## batch.mixed · H01-batch-companions

a1ec1dd58be43277f720179463efc338fc6df6bd

DATA05 含同名不同端口 11 和 12 及独立站点 13 的备份。首次写出一个可读旁件、跳过两个有歧义的目标。再次导出跳过三个且保留已修改文件。全部内嵌配置可读，源文件未变。

## ui.extras · H01-menu-scope

d09f23ff1fb59630c2186aae4344f564048f139c

MAIN01–05、15、18–19、23–25、27 和 WEB12–15。两组普通更多菜单均六项，Web 行无引擎八项、全安装十二项，Tomcat 行六项。空表禁用导出。四个配置按 Nginx、Caddy、Apache、FrankenPHP 排列。Nginx 与 Apache 在 URL 行上复制和打开。Nginx 行无需运行，Apache 打开须平台支持和端口至少 1024。Caddy 和 FrankenPHP 的独立访问须运行且有对应实例绑定。四个创建页签和六模板均实际打开。原有刷新与错误恢复、旧表与混合表六项、失败重试和用户新增的 DNS 单独核对，没有新增右键或页脚入口。

## tasks.owner · H07-ticket-owner

ed08b414c8ea2c732049791af933b16f0e502127

NET04–05、WEB15、MAIN26。实窗切换分组及保存中刷新。两个入口并发只安装一次，取消不写，旧响应后到不覆盖新状态，释放后不发安装。私有端点一次消费、不同目标并行及退出排空。

## tasks.partial · H07-independent-results

552e8ed056bbbf7627ec1b931f991efd656b6a91

NET04–06、DATA04、WEB15。模拟一个发布目标出错仍保留另一个目标收据与刷新警告。重试不重复安装，退出已清理只重试 DNS。实际 Web 失败后的登记保留，不会用重新导入来恢复应用。

## panels.native · H01-native-panels

6171eba94d9c6a4ba0f63b62e2cc5ec09cc02c92

PANEL01–08。按本次启动的 PID 与私有目录驱动 AppKit，目录、证书、私钥、原版备份、站点导出和两组二维码分别取消两次并确认。导入两条后重启、导出 ID 51 和配置附件、两张 300 像素 PNG 经 Vision 解码均通过。再次打开和保存目录保留，Finder 精确选中两个二维码、映射、项目目录和 101.conf。
