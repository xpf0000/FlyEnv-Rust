# Tomcat 主窗导航独立后审

tomcat-independent-post（/root/post）对 tomcat.navigation 的 macOS arm64 结论为 APPROVED。对照原版 c39c72df、Rust 起点 75bc79e8 至 65bed120、tomcat-pre.md 和[实窗与预设记录](../evidence/macos/tomcat-navigation.md)，核查现有驱动、回执及截图，未重跑业务。

- 原版 Tomcat/Module.ts 和 Rust Module.tsx 注册 Web Server、asideIndex 4。实际两端分别在 Aside/Index.vue 和 AppModules.ts 过滤可见项后按小写 typeFlag 排组内项目。presetControl 的四项 y 坐标 297、342、387、432 对应 Apache、Caddy、Nginx、Tomcat。orderDebug 默认可见集合中间多一行，故不要求所有集合保持相同绝对位置。两端 Java 预设均含 Tomcat，核对预设选择、偏好写入、重开跳过引导及无安装显示版本页。
- presetTrace 退出 1，重开后点击前已有 Fail。presetControl 退出 0，隐藏 Tomcat 时同样出现，恢复后末窗关闭旧通知再进入，未见新错误。此对照支持入口可用，不能证明启动时未加载 Tomcat。提示来源仍未知，保留为启动观察，不签收通用启动无错误。
- 原版 Index.vue 与 Rust 的五标签顺序、服务工具栏 CATALINA_BASE 和版本来源一致。navOriginal2 用 Vue 真实控件配合运行行数据，仅对照目标侧栏项、服务表、悬停及四个其他页签的选中状态。原版空适配器不用于证明面板内容。对照 navRust 的运行截图和各页控件断言，实际显示 Static、Homebrew、两份 XML 与日志。返回服务页按 Tab 前后同一 JVM 90707 在 64180 返回 Group 10，停止后连接失败。该操作不能证明完整键盘遍历顺序。
- 沿用[停止态三档尺寸、首选及滚动记录](../evidence/macos/tomcat.md)和[不可用行反例](../evidence/macos/tomcat-discovery.md)。运行态私有路径中间省略、编辑图标与阴影等差异已记录，不影响选中项及切页。

结论仅限本项，不延伸到 Windows、Linux 或整目标。

PARITY module.tomcat tomcat.navigation tomcat-independent-post APPROVED becbce850c786dbc52cf2498fcb37565ffb98d354a994e6ed31442a9f380a0e5
