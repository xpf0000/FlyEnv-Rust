# Tomcat 站点独立后审

tomcat-independent-post（/root/post）核对原版 c39c72df、Rust 起点 75bc79e8 至 4fc2309d 与当前工作区、tomcat-pre.md 及[历史后审](tomcat-post.md)。本次仅复核源码、[既有实测](../evidence/macos/tomcat.md)、[新增实测](../evidence/macos/tomcat-site.md)、原始回执和截图，未重跑业务。

## 已核对的路径

- 站点发布按 Tomcat 记录生成受管配置，冲突时保留手写描述符与旧服务。对照 publication.rs、xml.rs、Sites.tsx 和 tomcat_sites.rs。sslSwitch2 1/1，覆盖同端口双域 SNI、JSP、WAR、Context、Rewrite 与 mapped.xml 冲突。空私钥拒绝后登记和 XML 原文保留。自动切手动再恢复自动，手动文件不变，先前自动证书在切换时未删。删除站点核对当前受管证书和用户旁文件，未导入系统信任。
- 按[目录及 HTTPS 授权](../approvals/module.tomcat-base.json)和[hosts 决定](../approvals/module.tomcat-site.json)，先保存，再预览。仅同步成功、登记修订仍有效且有重启目标时继续原 bin 和代次。旧实窗仅预览，取消、拒绝和警告不触发重启按 TomcatHosts 与 SystemHosts 隔离回执，未写系统 hosts。
- 按[读取最新日志](../approvals/module.tomcat-site-log.json)和[文件命名决定](../approvals/module.tomcat-log-pattern.json)，documents.rs 核对当前 ID 和域名，按有效日历日期取最新，仅无匹配时回退无日期文件。受管 AccessLogValve 仅修改目录，保留条件、轮转和命名属性，不推断自定义文件。复核独立目录、非法日期、跨日重置、拒绝旧游标清空及只清新文件的断言。未将自定义命名作为已支持的读取路径。
- drawerCase 与 overlay 退出 0。缺手动证书未进入预览，切自动、展开重写与上下文、放弃取消后继续编辑、确认后重开无残留，注册表未改。遮罩上的真实点击未穿透到启动组。复核历史 QR 面板、跨类型快速编辑重名与菜单回执。exportCheck 与 collision3 属于配置另存保护，不能代替站点验收。

## 待复核

- 原版 Edit.vue 显示重写、SSL 与自动 SSL 标签。当前 Sites.tsx 和 SiteRow.tsx 的这些开关及置顶只传 Toggle 的无障碍名称。Fields.tsx 未绘制该文本，missing-key 和 expanded 截图可见无说明的开关。
- 原版 ListTable.vue 用默认展开的子域树，备注可悬停，快速编辑重名标红。当前列表只缩进，没有折叠入口、完整备注浮层或重名样式。原版输入变化也触发提交，未改字段在行内换焦点时仍可编辑。当前失焦即退出。原版 Sort/index.vue 在调整时定位行并在关闭时保存，当前缺少排序时定位与置顶标记。

以上问题交回实施方。tomcat.site 暂不签结。

## 修订后复核

复核 4fc2309d 后 Sites.tsx、SiteRow.tsx 和对应测试增量，文件标识与 tomcat-gate.md 一致。labels 截图可读 Rewrite、SSL 和自动 SSL 文字，置顶也有可见标签。treeAligned 三行实窗默认展开，折叠只隐藏 child.base.test，备注列对齐，悬停显示完整文本。排序预览先移动 peer.test，关闭后登记首项且已置顶。定位请求按行高和可视区计算，三行未测长表滚动距离。quickAligned 未改字段换焦后仍可编辑，跨类型重复名称红框后恢复旧值，登记内容和修改时间不变。siteFinal 正式窗口新增、编辑、JSP、取消与删除通过。结合前述目录、证书、轮转和 hosts 边界，先前待复核项关闭。tomcat-independent-post 对 macOS tomcat.site 的决定为 APPROVED。

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

tasks.partial TC28 保存先提交登记和 XML。同步取消、拒绝或警告均不调用原代次重启，失败路径据隔离写入器，无系统 hosts 实写。

interaction.nested TC29 行菜单、访问日志和二维码回执相符。原生面板取消两次后确认导出，解码网址正确。抽屉可取消丢弃，继续编辑。

drawer.overlay TC34 overlay 对后方启动组位置真实点击，取消丢弃仍在编辑，确认后未切页，重开无旧字段。未测动画时长。

wire.contract TC37 核对 AppContext 的站点专属请求、标准文件访问、旧客户端和注册负例。沿用 82 个 DTO 或枚举及 613 个方法的回执，本轮 UI 无新桥接操作。

PARITY module.tomcat tomcat.site tomcat-independent-post APPROVED c2ca2e33fbb8b3a77743260b6a3b44abc648917d005d2ac1c3b275ef6fe456de
