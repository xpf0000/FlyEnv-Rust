# Tomcat 双配置页独立后审

tomcat-independent-post（/root/post）对 tomcat.config 的 macOS arm64 结论为 APPROVED。核对 tomcat-pre.md、原版 c39c72df 和 Rust 起点 75bc79e8 至当前实现、[既有实机记录](../evidence/macos/tomcat.md)、[补充回执](../evidence/macos/tomcat-config.md)。本次未重跑业务。

- 原版 Config.vue 使用当前 base 下两份 XML 和对应 .default，隐藏命令，Conf/setup.ts 默认另存 apache-custom.conf。Module.tsx 分别绑定两页。documents.rs 按安装、版本和目录身份区分修订，读默认文件不生成缺失项，写入仍核验归属、内容摘要、XML 及 server 监听端口。对照 0962e780 的双向断言及[目录中断记录](../evidence/macos/tomcat-base.md)，首选目录缺 server.xml 才初始化，已有文件保留，完成标记存在时不补回 web.xml。外部修改或切目录后旧修订写入被拒。保留 AGENTS.md 要求的既有保护。
- 既有 server 面板及运行中未改保存证据仍适用。webNative 在导入失焦前已两次取消打开和另存，整轮失败。webNative2 热重载排除。webNative3 从导入续测成功，核对脚本的文件断言和 web 默认截图。导入草稿与默认原文分别另存，源文件、当前文件字节及修改时间、另一份配置均未被改写。
- 对照 ModuleInstalledItem.ts、ConfigRestarts.ts 和原版延时重启，修订变化且原服务运行时安排重启，绑定 bin 与代次，显式停止或目标失效取消，800 毫秒调度及一次失败重试按源码复核。retryConfig 和失败截图确认连续保存后 63193 被占用时第二份修改已落盘，另一页未变，原 PID 68618 在 63187 仍提供 JSP。释放占用后再改注释保存，新 PID 68804 接管 63193，旧端口释放，停止成功。该实测没有测量精确延迟、自动重试次数或切换瞬间的并发时序。

仅签本项，Windows、Linux 及整目标不在结论内。

PARITY module.tomcat tomcat.config tomcat-independent-post APPROVED 434c3068e0fd9396dd38e98f782685f40c28e200810e483fbd5465dc40b7e2aa

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

config.persist TC24 两页分别读取对应默认文件和导入稿。另存未改源文件，未改保存时间戳不变，外改或切目录后旧修订写入被拒。

config.effective TC25 retryConfig 连续保存后冲突端口 63193 未使旧进程掉线。释放再保存，68804 按新值响应，旧监听释放。

files.write TC30 exportCheck 通过正式导出方法验证受管 conf 同文件及新文件都拒写，外部草稿可覆盖读回，原 XML 未变。

files.collision TC31 collision3 原生同名取消保留 protected，确认后逐字节匹配导入稿。目录和软链拒写由 exportCheck 补验，未留临时文件。

panels.native TC32 对照两次取消、原生导入与另存，分别在成功后立即重开到原目录。跨操作目录不作保证。Finder 另核对实选日志。
