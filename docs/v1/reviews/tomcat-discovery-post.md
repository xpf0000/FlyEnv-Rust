# Tomcat 安装发现独立后审

tomcat-independent-post（/root/post）对 tomcat.discovery 的 macOS arm64 结论为 APPROVED。复核 tomcat-pre.md 的冻结范围、原版 c39c72df、Rust 起点 75bc79e8 至当前实现与 [实机记录](../evidence/macos/tomcat-discovery.md)、[原有双版本记录](../evidence/macos/tomcat.md)。本次检查现存回执及断言，未重跑业务。

- 原版 Version.ts:405 从登录环境查找 catalina.sh，Tomcat/index.ts 运行 version.sh 后以 startup.sh 表示安装。Rust 在进程路径之外补入登录快照中首个可执行候选，按真实路径合并。延续起点的 Java ServerInfo 和文件身份检查，避免改权限、执行发行脚本。全局 Java 故障保留明确提示，单项错误可定位但不可选。旧 startup.sh 首选与备注按[用户决定](../approvals/module.tomcat-discovery.json)不转换。importTom2 通过，核对取消、来源改变、版本或路径不匹配、精确 catalina.sh 导入及重开，旧文件未改，未授予外部目录权限。
- 对照 discovery_restart 与 loginCache，四次进程的命中、未命中、失效依次为 0/3/0、3/0/0、2/1/1、3/0/0。仅换第二份 catalina.jar 后两行同版本，保留各自路径。结合已有别名去重和损坏恢复证据，未发现跨安装复用陈旧版本。
- discUI7 的 Java 错误与 discUI8 的仅剩故障行分别复核，后者成功扫描后开关禁用。原选择夹具缺 conf，不能证明目录初始化。复核补齐发行目录的 discUI9 三次 PASS、断言及新截图，默认 10，选择仅在登录路径的 9，重开仍选 9，移除后回到 10。偏好文件、选中行及 tomcat9、tomcat10 目录一致，未再出现缺文件通知，version.sh 保持 0644。

限定上述行为。未验 Windows 或 Linux，未签整目标。

PARITY module.tomcat tomcat.discovery tomcat-independent-post APPROVED e743487b7fcb8caf9fe2fbb3827876ec9a7bbfe379a614f6926845b7d2e07024
