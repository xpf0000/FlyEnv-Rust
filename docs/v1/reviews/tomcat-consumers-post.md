# Tomcat 直接消费者独立后审

tomcat-independent-post（/root/post）对 tomcat.consumers 的 macOS arm64 决定为 APPROVED。按 tomcat-pre.md 对照原版 c39c72df、Rust 起点 75bc79e8 至 4fc2309d 和本次工作区。[既有实测](../evidence/macos/tomcat.md)、[增量回执](../evidence/macos/tomcat-consumers.md)及截图均按实际覆盖区分。本轮未重跑业务。

- 原版 aside.vue 的服务开关、组控和启动参数与 Rust 的 ownedServiceControls、startupTargets、按安装解析 base 对应。历史实窗冷启 9、侧栏 10、组内切回 9，首选、进程、JSP 与旧端口释放一致。retryGroup3 占用端口后显示失败，未误启 10，释放后同组重试得到 Group 9、PID 4484、端口 65220，组停回收。trayStart2 在主窗隐藏时以测试宿主托盘启动 10，Group 10、PID 3586、端口 65137，9 未启动，再操作后端口释放。旧托盘停机回执另行保留。
- 对照 tomcat_mcp.rs 与 mcpDouble 1/1。真实回环 HTTP 工具查询 10.1.63、9.0.120、再回 10.1.63。可执行、七配置集合及 catalina.out 归属匹配。列举不创建目录，显式读取配置后 10 的文件存在，9 根未建立，关闭后监听地址可再绑定。未据此推断同版本多安装可按路径指定。
- Java 预设、可见性及重开沿用[入口记录](../evidence/macos/tomcat-navigation.md)。重开前已有的 Fail 来源未定。Host 消费者按用户确认的预览流程，仅同步成功才继续原目标，取消、拒绝及警告按隔离写入器核对，未改真实系统 hosts。站点编辑细节另审。
- 核对本轮仅 Tomcat 的 Module.tsx 参数。原版图标 30 内边距 5，资源一致，改为 20 等比显示。navIcon 运行图和菜单显示 PATH、别名，无额外打开目录或详情，未写 PATH。五标签切换后仍为 PID 5613、端口 65314，JSP 一致。navEmpty 核对返回服务表 No Data。错误行保留安装身份保护。exportCheck、collision3 的另存保护不用于证明组控、MCP 或站点行为。

已核对目标索引及本项摘要。未签整目标或其他平台。

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

service.consumers TC09 trayStart2 隐窗启停 3586，retryGroup3 原组重试启 9，mcpDouble 明确查询 9 再回 10，未切换首选。

dependency.cold TC33 托盘冷启动未先访问 Java 页，JDK 21 实际返回 Group 10。无效 JAVA_HOME 的错误及恢复按扫描回执核对。

PARITY module.tomcat tomcat.consumers tomcat-independent-post APPROVED 253ae13c826386b31886be0b4fd752743fbc5cd212fe484083958ae787a3240b
