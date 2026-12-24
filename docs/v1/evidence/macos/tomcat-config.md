# Tomcat 配置文件与运行中保存

macOS arm64，原版 c39c72df，Rust 起点 75bc79e8。继承[首次进入、server.xml 面板、默认文件缺失和过期写入反例](tomcat.md)。依照 AGENTS.md 保留 Rust 起点配置目录、文件归属、XML 和回环端口校验。仅当前 CATALINA_BASE 的两个文件可由对应修订保存。原版 Config.vue 与 Conf/setup.ts 的导出名、未修改跳写和运行中变更后重启仍生效。

以下使用独立数据根、已验证 9.0.120 与 10.1.63 及 JDK 21，宿主 89e8f0cd0cba31e70afff19a281c72153d1712919fd06ca131209f2ddabc1645。相对 ddadf01a 增加服务表退出显示调整及探针。之后的安装发现和卸载身份补查不改变配置目标与保存流程。

```sh
export JAVA_HOME=$(/usr/libexec/java_home)
python3 -B tests/ui/verify-tomcat-documents.py --distributions "$T9" "$T10" --web-panels --screenshots-dir OUTPUT
python3 -B tests/ui/verify-tomcat-consumers.py --distributions "$T9" "$T10" --retry-config --screenshots-dir OUTPUT
```

- 补 web.xml 的独立原生面板。webNative 两次取消打开、两次取消另存，导入前失去前台焦点，驱动安全退出 18。随后用 --resume-import 跳过已测取消，第二轮因热重载不计。webNative3 退出 0，导入 XML 带有 TomcatImported，另存 apache-custom.conf 与草稿逐字节一致。再读 [web.xml.default](tomcat/tomcat-en-web-default.png) 另存与缺省原文相同。两轮另存均不改 web.xml 的字节和修改时间，server.xml 和导入源字节不变。临时目录自行放入 .default 用于触发该分支。
- retryConfig 退出 0。真实 10.1.63 持续运行时连续保存连接器端口及注释。63193 被另一套接字占用，重启[明确报错](tomcat/tomcat-save-restart-refused.png)，第二份草稿已落盘，web.xml 不变，原 JVM 68618 仍在 63187 返回 Group 10。释放占用后修改注释并再次保存，旧端口回收，68804 在 63193 返回相同 JSP，显式停止后端口可释放。本例验证失败后可重试及真实状态，未用通知数量推断后端重试次数。ConfigRestarts.ts 的 800 毫秒窗口与 retryRestart 的一次重试另由调用链核对。
