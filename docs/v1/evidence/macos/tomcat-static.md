# Tomcat 静态版本表和归档分支

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3。接续[真实安装、卸载与损坏缓存](tomcat.md)。真实下载使用同一上游的 10.1.63。测试设置 FLYENV_TOMCAT_ARCHIVE 为已校验的 apache-tomcat-10.1.63.tar.gz，JAVA_HOME 为 JDK 21。使用临时完整 Cargo 源码副本和独立 target 避免影响并行的 NSH 构建。归档与用户数据均在测试根。

## 版本来源和进度

原版 render/util/Brew.ts 和 fork/module/Base/index.ts 读取版本表，使用各行 URL。按[用户选择](../../approvals/module.tomcat-static-source.json)固定 Apache dlcdn 地址及三段数字版本。异常行独立丢弃。保留原请求、架构参数和一小时缓存。版本解析位于 Tomcat 的 packages/catalog.rs，复用共享 HTTP、限长、三段校验和一小时缓存读取。serde_json 已在两套工作区锁定，新增模块直接引用，不增加运行时依赖。混合正常记录、错误域名、非三段版本、空行、缺字段、重复行的夹具仅输出 10.1.63、9.0.120 和同数值的 9.00.120。字符串次键避免同数值行隔开重复记录。最终仓库命令 `cargo test --locked -p flyenv-tomcat --lib catalog_skips` 通过 1/1。共用控件的[取消与字节数决定](../../approvals/module.tomcat-static-progress.json)限 Tomcat。

## 归档和取消

- [可解压但缺文件](../../approvals/module.tomcat-static-cache.json)与不能解压分开处理。前者在发布前明确报缺少的路径，清除本次私有坏副本，保留旧缓存原件。当前模块实例记住被拒的来源文件身份，同一安装重试跳过该文件，原件被替换则重新判断。重开应用会重建内存状态。其他发布者缺省仍走原重试策略。
- `cargo test --locked -p flyenv-tomcat --test legacy_cache -- --ignored cancellation_during_legacy_copy missing_launcher_requires_manual_retry --nocapture` 通过 2/2。旧缓存含可解压的 bin/README，缺少 bin/catalina.sh。首次在 fetch 前报错，接收零字节，包目录为空，旧缓存逐字节不变。显式再次安装才接收 14,815,539 字节，发布后与已校验包一致。另一例在私有暂存已写 65,536 字节时取消，暂存及私有缓存均无残留，用户旧缓存不变。原件重试成功，网络零字节。
- `cargo test --locked -p flyenv-tomcat --lib downloaded_tarball` 通过 1/1。向实际 Transfer 暂存提供缺启动文件的完整 tar.gz，发行解包器返回 incomplete，目标不存在。此例模拟下载内容，未替换真实 Apache 响应。
- `cargo test --locked -p flyenv-tomcat --test legacy_cache -- --ignored --exact legacy_directory_removal_rechecks_identity --nocapture` 通过 1/1。缺确认凭据、目录替换后沿用旧凭据、其他安装的数据目录位于待删除目录内都拒绝删除。重新选择并迁出数据后取得新凭据，删除仅作用于目标旧目录，旁路文件和已迁出的配置仍在。
- 共享影响限原有下载入口分派、缓存失败回调，详见[受影响的旧签名](../../reviews/tomcat-download-impact.md)。默认 `cargo test --locked -p flyenv-core --lib invalid_cache_is_replaced_after_install_check_fails` 通过 1/1，验证原路径仍会替换坏缓存。未触碰其他模块注册、源地址、桥接或依赖。

- 共享分派改动触发原 `cache_copy_and_retry` 分支复测。首次截断包自动重取遇到 Apache 请求发送错误，重试同一用例通过 1/1。完好旧缓存零字节，截断缓存重下 14,815,539 字节，网络下载收到 212,992 字节时取消，重试使用测试写入的有效缓存，下载零字节。未将此结果当作复制中取消。

## 正式窗口传输

`JAVA_HOME=$(/usr/libexec/java_home) python3 -B tests/ui/verify-tomcat-static.py --version 10.1.63 --progress --screenshots-dir OUTPUT`。ddadf01a，退出提示仅另改服务表，宿主 89e8f0cd0cba31e70afff19a281c72153d1712919fd06ca131209f2ddabc1645。首次探针误以为有总量时正文也显示字节，实际在详情显示，正文为百分比，等待期间已安装。改为按共享控件规则检查非零百分比或无总量的字节后，通过真实目录及下载。控制台首次读到 2%，随后[下载截图](tomcat/tomcat-downloading.png)为 4%，切至服务再回来[进度](tomcat/tomcat-reattached.png) 11%，其他行禁用，目标可取消。[取消](tomcat/tomcat-cancelled.png) 后目标可重试，发行与暂存不存在。此结果独立于 0、1 KiB、25%、100% 共享进度像素夹具。

## 运行中卸载的归属

独立复核发现手里拿着同路径新安装的有效确认凭据时，按路径停机仍可能影响旧进程。更正后先检查本次目录凭据，再核对启动时记录的实际安装文件身份。已替换的安装需要先处理原服务，不能通过卸载新目录误停旧 JVM。

`JAVA_HOME=$(/usr/libexec/java_home) FLYENV_TOMCAT_ARCHIVE="$ARCHIVE" cargo test --locked -p flyenv-tomcat --test foreground -- --ignored removal_only_stops --nocapture`，1/1。两个独立临时根分别从相同 10.1.63 缓存安装。A 实际提供 JSP 时将其目录移开，B 原位替入，重扫且取 B 新凭据后拒绝卸载，A 的 PID 73460 未变，B 仍在。复位后原 JSP 正常，再以 A 当前凭据确认，原 JVM 退出，63444 可重新绑定，仅 A 安装删除，B 和 server.xml 原文保留。
