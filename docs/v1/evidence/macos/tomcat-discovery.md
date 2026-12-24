# Tomcat 安装选择与跨进程扫描

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3。cc14ae39 后只补测 [原有双版本实机证据](tomcat.md) 未覆盖的分支。下文 T9、T10 使用同一组校验过的 9.0.120、10.1.63 发行目录，JAVA_HOME 为本机 JDK 21。所有写入均用临时根。

## 旧选择和备注

原版 fork/module/Tomcat/index.ts 在扫描时为列表设置 startup.sh，但启动使用 catalina.sh。Rust 保留起点的前台 JVM 管理及发行文件校验。[用户决定](../../approvals/module.tomcat-discovery.json)仅适用于旧启动脚本记录。用户需要重新选择偏好的版本。正常首次扫描仍可按原版 resetCurrentVersion 选首个有效行。外部数据目录单独[重新选择](tomcat-base.md)。

```sh
export JAVA_HOME=$(/usr/libexec/java_home)
FLYENV_TEST_TOMCAT="$T10" cargo test --locked -p flyenv-application --test tomcat_import -- --ignored --nocapture
FLYENV_TEST_TOMCAT="$T9:$T10" cargo test --locked -p flyenv-tomcat --test discovery_restart -- --ignored --nocapture
```

- tomcat_import 1/1。通过 AppContext 的正式预览、取消和应用接口。在同套安装、完整版本一致、两个脚本都存在的情况下，旧 startup.sh 发出警告，首选和备注均不转换。取消、预览后换文件、版本不同、目录不符、version.sh 都未选中。精确 catalina.sh 记录可导入并重开，重复导入没有变化，已有选择和备注未被覆盖，源文件字节不变，未建立目录授权。
- discovery_restart 1/1。四个子进程共用一个缓存根，真实执行 Java 探测。按命中、未命中、失效计数，冷扫 0/3/0，重开 3/0/0。仅将第二套 catalina.jar 替为第一套时得到两个 9.0.120，计数 2/1/1，再次重开为 3/0/0。两份安装只复制探测所需五个文件，不用于运行服务。耗时约 896、220、446、341 毫秒，单机观测不设速度阈值。
