# Tomcat 站点证书与抽屉增量

## 自动与手动证书切换

原版 Host/index.ts 在保存前校验 Tomcat 与证书对，Host/Host.ts 的 updateAutoSSL 在改为自动时签发，手动时保留输入。Rust 65bed120 的测试副本以 b8ab77d7、对应共享查询变更和库内 contracts 构建，仅增加 tomcat_sites.rs 的切换探针。首次副本漏带 contracts 导致 include_str 编译失败，取回同提交的 contracts 后测试通过。

JAVA_HOME=JDK21 FLYENV_TEST_TOMCAT=Apache-10.1.63 cargo test --locked -p flyenv-application --test tomcat_sites -- --ignored --nocapture，sslSwitch2 1/1。空私钥切换请求被拒，host.json 和 server.xml 原字节保留，旧自动证书仍在。改用既有手动证书，登记与 XML 均切到手动路径。恢复自动后引用新签发的证书，手动证书与私钥仍逐字相同。编辑没有删除上次自动签发的文件，不将其视作用户可清理文件。删除当前自动站点时移除本次受管证书，旁边的用户文件保留。继续通过两域 SNI、JSP、WAR、冲突与回滚验证。所有证书在临时根内，不导入系统信任。

## 抽屉保护

65bed120，JAVA_HOME=JDK21 python3 -B tests/ui/verify-tomcat-sites.py --distribution TOMCAT10 --drawer --screenshots-dir OUTPUT。drawerCase 退出 0。手动 SSL 未输证书对时[保存失败](tomcat/tomcat-site-missing-key.png)，没有进入 hosts 预览。切换自动后手动字段消失。800×600 展开[重写与上下文](tomcat/tomcat-site-expanded.png)。关闭时先取消，编辑器仍在，再确认放弃。[重新打开](tomcat/tomcat-site-reopened.png)没有遗留上次重写或证书字段。注册表字节和存在性未变。此处未进行系统 hosts、证书信任写入。

## 日志决定

原版只读无日期路径。按用户对[最新日志](../../approvals/module.tomcat-site-log.json)的范围确认，默认 .yyyy-MM-dd 按有效日历日期读取最新，无日期文件为回退。保留手写 Valve 的条件、前后缀和轮转选项，抽屉不推测自定义命名。站点 ID 未变化，旧游标和跨站点拒绝仍生效。系统 hosts 仅预览，未执行真实写入，失败保留记录并跳过重启的隔离回执见 tomcat.md。

--overlay 退出 0。App.tsx 实窗从 [打开](tomcat/tomcat-site-opening.png) 到 [关闭](tomcat/tomcat-site-closing.png)，输入未保存域名后，在后方启动组的屏幕中心点用 Swift 发出单次真实点击。限定 NSH 测试宿主 PID、前台身份和窗口范围。取消丢弃后编辑器仍在，确认丢弃后没有打开启动组，重新打开和关闭后注册表仍未写入。打开和关闭截图只作操作时序见证，未测动画时长。
## 后审修复

[日志命名确认](../../approvals/module.tomcat-log-pattern.json)。4fc2309d 后按原版 ListTable.vue、Edit.vue、Sort/index.vue 修复。SiteRow 备注停留 800 ms 显示完整文本，同一行未改内容的切焦保留编辑，外部重名标红，已改内容失焦仍提交。子域默认展开，折叠只影响对应分支。置顶开关和 SSL、自动 SSL、Rewrite 有可见文字。排序中按目标索引预览，按行高和滚动区高度请求居中，关闭时提交。使用公共主题区分排序中与置顶。

同一 verify-tomcat-sites.py 命令，附加不同参数，各次新根。labels 的 --drawer 核对标签后通过。--tree 使用临时三行数据，第一轮子域与父行的备注列没有对齐。调到名称列内部后 treeAligned 核对[展开](tomcat/tomcat-site-tree.png)、[折叠](tomcat/tomcat-site-fold.png)、[悬停](tomcat/tomcat-site-remark.png)、[排序](tomcat/tomcat-site-sort.png)、[关闭](tomcat/tomcat-site-sticky.png)。只有展开时显示 child.base.test，peer.test 不受影响。关闭后 peer.test 第一且 isTop 为真。只有三行，未量长表滚动距离。siteFinal 不加参数，全程新增、编辑、JSP、取消和确认删除通过。--quick 用测试宿主定向双击，先切换未改字段，再输入跨类型重名，[错误反馈](tomcat/tomcat-site-duplicate.png)后回退，无 hosts 预览且注册表内容和 mtime 不变。
