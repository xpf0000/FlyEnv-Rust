# Tomcat 直接消费者增量实测

65bed120，macOS arm64。沿用[组控首次选版、切换、启动异常及系统托盘](tomcat.md)与[首次引导](tomcat-navigation.md)，本次补测以下路径。

## 本机 HTTP MCP

cargo test --locked -p flyenv-application --test tomcat_mcp --no-run。以临时 HOME、CFFIXED_USER_HOME、FLYENV_DATA_ROOT、PATH=/usr/bin:/bin、JAVA_HOME=JDK21、FLYENV_TEST_TOMCAT 为 10.1.63、FLYENV_TEST_TOMCAT_SECOND 为 9.0.120 运行生成程序 --ignored --nocapture，mcpDouble 1/1。两个 Apache 发行同时扫描。用已有的 Bearer 验证机制向临时回环端口发起工具调用，未记录令牌。

- 首选 10。get_service_exec_info、list_config_files、list_log_files 分别断言 10 的 catalina.sh、七项配置中首项 tomcat10/conf/server.xml 和 tomcat10/logs/catalina.out。显式初始化 10 后配置均存在。
- 显式请求 9 时可执行路径指向另一发行，七项配置与日志切到 tomcat9，文件枚举本身未创建 tomcat9 根。再次请求 10，配置集合及 bin 与原 10 相同。关闭 MCP 后能重新绑定原端口。
- 原版 MCPTools.ts 的 resolveVersionObj 按明确版本精确查找，Rust 服务文件查询走 services.rs 的 resolve_version，上下文走 context.rs 的 resolve。仅证明不同完整版本的显式查询隔离，不把相同版本的不同安装推断为可按路径指定。

## 组控失败恢复与托盘启动

JAVA_HOME=JDK21 python3 -B tests/ui/verify-tomcat-consumers.py --distributions TOMCAT9 TOMCAT10 --screenshots-dir OUTPUT 分别加下列选项。宿主 ab04f175dba9bffa39755e137b0c32c48e3aeebd735039cb42990b006ab90ca3。均为临时数据根，未修改系统服务。

- --group-retry，retryGroup3 退出 0。占用 9 的端口，组内记录[失败及原因](tomcat/tomcat-group-failure.png)，未误启 10。释放后同组按钮从停止恢复到启动，首选 9，JSP Group 9，监听 PID 4484、端口 65220。组内停止释放端口。首轮只匹配 Failed，但 UI 同一行还带原因，改为核对失败前缀。第二次附加遇到 Cargo 构建锁超时，待构建结束后重新执行。
- --tray-start，trayStart2 退出 0。关闭到托盘，主窗不可见。Swift 辅助功能仅操作本测试宿主的 tray-service-tomcat，启动首选 10。JSP Group 10、PID 3586、端口 65137，9 的端口空闲。再次操作后端口释放。首次驱动在已展开的托盘上重复打开导致找不到控件，改为复用仍可见的面板。首次测试 PID 98268 已退出。

## 导航后审补测

4fc2309d 后，仅 Tomcat 的注册与服务表参数改变。原版 Tomcat/aside.vue 为 30×30、内边距 5 的图标，SVG 与原版相同。运行绿前景筛选 g>115 且 g>r+35 且 g>b+22，2× 图片只取侧栏图标，Vue 40×29 px，首轮 Rust 36×35 px，发生裁剪。改为 20 pt contain 后[运行图标](tomcat/tomcat-nav-running.png) x72–111、y895–922 即 40×28 px，差 1 px。上次导航证据的同名 Rust 截图在本轮更新，旧图见 4fc2309d。

- navIcon 退出 0。复用 --navigation 命令。同一宿主、同一真实选版、PID 5613、65314 端口，点击[服务行菜单](tomcat/tomcat-nav-commands.png)顺序 Add To PATH、Set Alias。原版 ServiceManager/index.vue 的 EXT 插槽为空，EXT/index.vue 只有这两项。Rust 原先点按可进入额外详情，本轮只提供两条标准命令，断言无附加打开目录或详情，Escape 关闭。未写系统 PATH。五页签、键盘、两次 JSP 及停止通过。
- navEmpty 退出 0。verify-tomcat-navigation.py --order-only 以空安装进入版本再返回，原版表格为空，此处[显示 No Data](tomcat/tomcat-nav-empty.png)，不再增加 Browse versions。探测失败行仍无法绑定备注、PATH 或别名。原版错误行也显示命令入口，Rust 的 command_item 只信任已扫描且身份有效的安装。保留起点保护，避免对错误路径写入用户环境。

verify-tomcat-documents.py --distributions <9.0.120> <10.1.63> --commands 在最终窗口确认加入 PATH 并创建[别名 localcat](tomcat/tomcat-en-alias.png)。隔离 zsh -lic 读取私有 profiles/.zshrc，whence -p catalina.sh 解析到所选 10.1.63 的 bin/catalina.sh，localcat 解析到 command-env/alias/localcat，执行 localcat version 输出 Tomcat/10.1.63。未改用户 shell 配置。
