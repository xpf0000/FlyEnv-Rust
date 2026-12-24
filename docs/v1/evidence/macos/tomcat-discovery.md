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

## 登录 PATH 与不可用行

原版 fork/util/Version.ts:354 的 versionLocalFetch 在第 405 行 用 execPromiseWithEnv 执行 which catalina.sh，shared/child-process.ts 与 EnvSyncLocal.ts 读取 shellEnv。Rust 公共 DirectoryBatch 只读进程 PATH。首次以独立 .zprofile 设置临时发行时列表为空。Tomcat 现在从已有 macos_login 快照补充第一个可执行的 catalina.sh，按真实路径合并，保留继承的 PATH 和既有来源，仍由 ServerInfo 及五文件身份校验决定可用性。未运行 version.sh 或修改脚本权限。改动影响发现路径，重新验证四进程 discovery_restart，计数仍为 0/3/0、3/0/0、2/1/1、3/0/0，约 651、99、174、93 毫秒。

`JAVA_HOME=$(/usr/libexec/java_home) python3 -B tests/ui/verify-tomcat-discovery.py --distributions "$T9" "$T10" --screenshots-dir OUTPUT`，ddadf01a 后追加登录查找，宿主 6c0230d88c85d98cd8a0776c7d8fa1a368f69696ffe927e718e5bbfa00bdfcb1。只在隔离的 HOME 与 ZDOTDIR 写入登录脚本。初始宿主等待编译超时，构建中途切换清单导致旧构建缺 serde_json，完成重建后核实。原先的探针错误假定扫描失败和成功返回空列表的页签相同。

- discUI7 前四项通过。相对 JAVA_HOME 导致[明确错误](tomcat/tomcat-discovery-bad-java.png)，开关为关，允许重试初始化，无可选行。恢复真实 JDK 后第一次默认选中 10，再选仅存在于登录 PATH 的 [9](tomcat/tomcat-discovery-choose.png)，同根[重开仍为 9](tomcat/tomcat-discovery-reopen.png)。移除 9 后[回退 10](tomcat/tomcat-discovery-fallback.png)，均核对 preferences.json。故障行可定位，不可选择。
- discUI7 末项误用了初始化失败时允许重试的断言。通过 `--boundary-only` 重建临时选择并检查 version.sh 的 0644 保持不变，移除全部有效安装时自动显示版本页，返回服务页[仅剩错误行](tomcat/tomcat-discovery-invalid.png)，开关关闭且禁用，无启动选择。discUI8 退出 0。

- 独立后审发现前述选择截图仅复制五个探测文件，自动初始化时缺少 conf，报错不影响选中和持久化断言。补齐两份真实发行，以 --selection-only 重测选择、重开和失效回退，额外断言每次出现对应主版本的 CATALINA_BASE，且两类错误通知均为零。discUI9 退出 0，上述三张选择截图已更新为完整发行结果。非法 JDK 和仅剩错误发行分支未改动，不重复运行。
