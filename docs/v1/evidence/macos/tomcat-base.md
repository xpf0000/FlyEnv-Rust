# Tomcat 安装与数据目录的归属

macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3。在 45ab3531 后补充 tomcat.base 中断恢复验证，未改变原先通过的面板或写入代码。

原版 setup.ts 在首次使用时读取 flyenv-tomcat-server-root。bin 对应用户选择，缺省为 BaseDir/tomcat/tomcat 主版本。Tomcat/index.ts 的 _initDefaultDir 遇到已有 conf/server.xml 直接返回，复制时 server.xml 最后写入。Rust 缺省仍以主版本隔离在私有根，选定外部目录后保存安装对应的目录凭据。只接受用户明确选定的目录，[目录授权](../../approvals/module.tomcat-base.json)与[旧记录决定](../../approvals/module.tomcat-base-mapping.json)分别覆盖这两个差异。旧 Electron 数据库、历史目录和已有文件不因导入版本偏好而被接管。旧版用户需为有外部目录的每套安装重新选择一次。没有新增导入对话框。

复用[原生选择、取消、重开、JSP 与同名目录替换](tomcat.md)的实机结果及其独立复核。新验证使用已校验的 10.1.63 官方发行、JDK 21 与全新临时数据根。因正常宿主在使用默认构建目录，单独指定临时 CARGO_TARGET_DIR。

```sh
JAVA_HOME=$(/usr/libexec/java_home) FLYENV_TEST_TOMCAT=TOMCAT10 \
  cargo test --locked -p flyenv-tomcat --test foreground -- --ignored --exact interrupted_base_keeps_previous_choice_until_retry --nocapture
```

退出 0，1/1。先绑定旧目录，再用新目录下的同名目录阻止写入 web.xml。实际复制在 server.xml 发布前中断，前面独立写入的 catalina.properties 保留。bases.json 未变化，重开仍选中旧目录。仅移除本测试的冲突后重试成功，旧 context.xml 手写内容保留，已写配置的 mtime 不变，web.xml 与发行原件一致。原路径内容不变，旧 revision 无法写入新目标。已有 server.xml 时再次选择，不补写用户移除的 web.xml。该测试直接调用正式 Rust 目录接口，未再次驱动 AppKit。
