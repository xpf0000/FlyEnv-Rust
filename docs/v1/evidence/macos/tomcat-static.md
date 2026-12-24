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
