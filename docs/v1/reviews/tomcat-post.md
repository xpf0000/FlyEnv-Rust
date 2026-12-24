# Tomcat macOS 独立后审 · 部分复核

2026-12-24，tomcat-independent-post。对照[前审](tomcat-pre.md)、原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3 至 7cc514a34e2eeae84f9afb1a098852a528800730 加工作区（含 base.rs）。复核范围为运行目录清理、跨安装卸载和私有收据。模块仍为 IN_PROGRESS。

## 发现与复测

- **tomcat.installed-foreground-jvm**。旧实现持有 TempDir，运行中移走 temp/run-* 并在原路径放入另一目录，停止会递归删除替代目录。主审保留的 negative 记录停止后读哨兵报 NotFound。现 service.rs 的 Runtime 创建时解除自动清理，记录设备和 inode，启动、恢复、销毁前核对规范路径和身份。独立重跑 selected_external_base_defaults_https_and_replacement，停止后替代目录的 not-owned 仍为 keep。旧目录移走后保留。测试覆盖先替换再停止，verified 与 remove_dir_all 仍为分开的路径操作，未排除两者之间并发改名。
- **tomcat.static / tomcat.base**。原版 AppDir/static-tomcat-B 下可能放着安装 A 选定的 base，仅检查运行 bin 可能误删 A 的数据。现 packages.rs 的 uninstall_confirmed 在公共 remove 的操作锁内、停止之前调用 base.rs 的 protect_bases，双向比较安装目录与全部登记目录和活动计划路径。独立重跑 never_remove_an_installation_containing_another_versions_base，登记 9 的 base 在 10 的子目录，拒绝包含和相等，放行无关 11。该单测直接写映射并调用保护函数。活动计划独有路径、安装位于 base 内、真实旧 AppDir 从确认到停止与删除均待验。既有 static.log 只证明隔离私有安装 10.1.63 的取消、确认卸载和配置保留。
- **tomcat.base / tomcat.installed-foreground-jvm**。初版仅验目录身份，丢失私有 base-owner 复验。现 launch 对私有路径重新调用 documents.rs 的 private_base，比较主版本和 webapps 的设备、inode。恢复外部计划沿用原目录身份。同一 bin 切换到另一目录，写入不存在的 Server 类再重启，测试收到 Restored 且 HTTP 仍返回旧 JSP。切换前绝对路径证书通过 curl --cacert，恢复后未再次握手或核对日志归属。双版本私有启动和恢复通过。收据被改后拒绝恢复仅核过源码，缺专门反例。

## 可复跑证据与边界

macOS arm64，JAVA_HOME 指向 OpenJDK 25，FLYENV_TEST_TOMCAT 依次指定两个隔离解包目录 10.1.63、9.0.120，以冒号分隔。默认命令选到 rustc 1.86.0，依赖版本检查失败。显式指定后独立执行下列命令，单测 5/5，前台 2/2，原 JVM PID 11717、12094，HTTP 55470、55471。与主审临时目录 `/tmp/tomcat-goal.ArlO5c/` 的 guard、fg2 结果一致。临时日志未归档到仓库。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export RUSTC="$(rustup which --toolchain 1.100.1 rustc)"
cargo +1.100.1 test --locked -p flyenv-tomcat --lib
cargo +1.100.1 test --locked -p flyenv-tomcat --test foreground -- --ignored --nocapture
```

初审未决项仍包括固定下载域名和三段版本过滤、旧缓存兼容、无选择时编辑入口、目录变更与延迟重启、旧日志清空、相对证书、多域 SNI、站点同步及同状态整窗对照。上述复测不覆盖这些分支，未作完整签结。
