# Tomcat 入口、页签与 Java 预设

macOS arm64，原版 c39c72df。Rust 65bed120，宿主 SHA-256 ab04f175dba9bffa39755e137b0c32c48e3aeebd735039cb42990b006ab90ca3。复用[静止状态三档窗口和空选择](tomcat.md)、[扫描无可用行](tomcat-discovery.md)、[启动、停止及过渡](tomcat-readiness.md)、[下载进度](tomcat-static.md)。补测运行中和跨页。

- FLYENV_TOMCAT_NAVIGATION=1 python3 tests/parity/verify-original-renderer.py --views tomcat --screenshots-dir OUTPUT。navOriginal2 退出 0。首次隔离环境未转发开关，补传时缺 os 导入，修正后进入新用例。用原版 Tomcat/aside.vue、Index.vue 与 ServiceManager，适配器给出两行及选中和运行状态，非真实 JVM。侧栏仅挂目标项。其余四个页签只对比标题、顺序和选中，不把空内容适配器当面板证据。
- JAVA_HOME=JDK21 python3 -B tests/ui/verify-tomcat-consumers.py --navigation --distributions TOMCAT9 TOMCAT10 --screenshots-dir OUTPUT。navRust 退出 0。1200×800 浅色，10.1.63 绿图标、开关、停止、重启、勾选、列顺序和选中版本对照[原版](tomcat/original-running.png)及[正式窗口](tomcat/tomcat-nav-running.png)。两侧均保留 CATALINA_BASE 和修改入口，私有根更长，Rust 中间省略，原生编辑图标、边线和阴影有差异。[原版悬停及 Service 聚焦](tomcat/original-hover.png)与[实窗悬停](tomcat/tomcat-nav-hover.png)。依次点四个标签，Vue 逐一核实 is-active，Rust 逐一核实 selected 和对应面板控件。原版和 Rust 对照如下。

| 标签 | 原版标签 | Rust 内容 |
|---|---|---|
| Version | [Vue](tomcat/original-tab-versions.png) | [Static 与 Homebrew](tomcat/tomcat-nav-versions.png) |
| server.xml | [Vue](tomcat/original-tab-server.png) | [服务器配置](tomcat/tomcat-nav-server.png) |
| web.xml | [Vue](tomcat/original-tab-web.png) | [应用配置](tomcat/tomcat-nav-web.png) |
| Log | [Vue](tomcat/original-tab-logs.png) | [运行输出](tomcat/tomcat-nav-logs.png) |

返回服务页按 [Tab](tomcat/tomcat-nav-keyboard.png) 后仍选 10，JSP 前后均返回 Group 10，同一 PID 90707 和端口 64180，停机后连接失败。未断言所有原生键盘遍历顺序。编辑与失焦另见[配置面板](tomcat-config.md)。

## 入口与首次选择

python3 -B tests/ui/verify-tomcat-navigation.py --screenshots-dir OUTPUT。presetControl 退出 0。ModuleOnboarding/presets.ts 和 src/app/Onboarding/Presets.ts 的 Java 预设均含 Tomcat。从默认 PHP 切到 [Java](tomcat/tomcat-nav-java.png)，应用后[可进入](tomcat/tomcat-nav-preset.png)，onboardingVersion 为 1、showItem.tomcat 为真，重开不再显示引导。

原版 Module.ts 的 asideIndex 为 4。实际 Aside/Index.vue 与 Rust AppModules.ts 均按小写 typeFlag 排序，隐藏项会影响位置，并非固定行号。最初按索引猜测 Nginx 在 Caddy 之前，实窗反例后核对两端源码。使用隔离 legacy 根，仅显示四个 Web Server 项，[从上到下](tomcat/tomcat-nav-order.png) Apache、Caddy、Nginx、Tomcat 的 y 为 297、342、387、432。orderDebug 另测默认可见集合，顺序同样递增，中间还显示 HTTP Serve。

首次窗口无报错，重开 Java 预设时观察到 Fail。presetTrace 证实进入 Tomcat 前已有。presetControl 再以相同偏好隐藏 Tomcat，首次重开有同一提示，恢复可见仍有。最后一窗先记录关闭旧提示，再点 Tomcat，断言没有新错误。无安装自动进入版本页。该提示未定位到具体来源，隐藏模块不能证明后端未加载，未修改通用启动或其他模块。
