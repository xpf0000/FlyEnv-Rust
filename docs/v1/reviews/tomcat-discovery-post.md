# Tomcat 安装发现独立后审

tomcat-independent-post（/root/post）对 tomcat.discovery 的 macOS arm64 结论为 APPROVED。复核 tomcat-pre.md 的冻结范围、原版 c39c72df、Rust 起点 75bc79e8 至当前实现与 [实机记录](../evidence/macos/tomcat-discovery.md)、[原有双版本记录](../evidence/macos/tomcat.md)。本次检查现存回执及断言，未重跑业务。

- 原版 Version.ts:405 从登录环境查找 catalina.sh，Tomcat/index.ts 运行 version.sh 后以 startup.sh 表示安装。Rust 在进程路径之外补入登录快照中首个可执行候选，按真实路径合并。延续起点的 Java ServerInfo 和文件身份检查，避免改权限、执行发行脚本。全局 Java 故障保留明确提示，单项错误可定位但不可选。旧 startup.sh 首选与备注按[用户决定](../approvals/module.tomcat-discovery.json)不转换。importTom2 通过，核对取消、来源改变、版本或路径不匹配、精确 catalina.sh 导入及重开，旧文件未改，未授予外部目录权限。
- 对照 discovery_restart 与 loginCache，四次进程的命中、未命中、失效依次为 0/3/0、3/0/0、2/1/1、3/0/0。仅换第二份 catalina.jar 后两行同版本，保留各自路径。结合已有别名去重和损坏恢复证据，未发现跨安装复用陈旧版本。
- discUI7 的 Java 错误与 discUI8 的仅剩故障行分别复核，后者成功扫描后开关禁用。原选择夹具缺 conf，不能证明目录初始化。复核补齐发行目录的 discUI9 三次 PASS、断言及新截图，默认 10，选择仅在登录路径的 9，重开仍选 9，移除后回到 10。偏好文件、选中行及 tomcat9、tomcat10 目录一致，未再出现缺文件通知，version.sh 保持 0644。

限定上述行为。未验 Windows 或 Linux，未签整目标。

PARITY module.tomcat tomcat.discovery tomcat-independent-post APPROVED 456f83f6dff7097dd9fdb005a2764b9d02e909a610d09b783b7216b4cd013a8b

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

core.failure TC02 损坏 catalina.jar 后只显示可定位的错误行，恢复可重探。discUI8 无有效版本时开关禁用，和 Java 初始化错误可重试不同。

installations.first TC12 discUI9 首次未点行已选 10，改选登录路径中的 9，重开保持，移走后回到 10。仅故障行不能启动。

installations.coexist TC13 对照双发行真实探测及双 JSP 回执。替换第二份 jar 后只失效该项，两个同版本路径未被合并。

installations.path TC14 核对登录路径、别名去重及不转换旧 startup.sh 的授权。commands 在隔离 zsh 中解析到选中脚本，localcat 返回 10.1.63，未写系统 PATH。

cache.restart TC36 loginCache 四次命中、未命中、失效为 0/3/0、3/0/0、2/1/1、3/0/0。仅第二份 jar 更换后重新探测。
