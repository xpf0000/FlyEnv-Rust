# Tomcat 主窗导航独立后审

tomcat-independent-post（/root/post）对 tomcat.navigation 的 macOS arm64 结论为 APPROVED。对照原版 c39c72df、Rust 起点 75bc79e8 至 65bed120、tomcat-pre.md 和[实窗与预设记录](../evidence/macos/tomcat-navigation.md)，核查现有驱动、回执及截图，未重跑业务。

- 原版 Tomcat/Module.ts 和 Rust Module.tsx 注册 Web Server、asideIndex 4。实际两端分别在 Aside/Index.vue 和 AppModules.ts 过滤可见项后按小写 typeFlag 排组内项目。presetControl 的四项 y 坐标 297、342、387、432 对应 Apache、Caddy、Nginx、Tomcat。orderDebug 默认可见集合中间多一行，故不要求所有集合保持相同绝对位置。两端 Java 预设均含 Tomcat，核对预设选择、偏好写入、重开跳过引导及无安装显示版本页。
- presetTrace 退出 1，重开后点击前已有 Fail。presetControl 退出 0，隐藏 Tomcat 时同样出现，恢复后末窗关闭旧通知再进入，未见新错误。此对照支持入口可用，不能证明启动时未加载 Tomcat。提示来源仍未知，保留为启动观察，不签收通用启动无错误。
- 原版 Index.vue 与 Rust 的五标签顺序、服务工具栏 CATALINA_BASE 和版本来源一致。navOriginal2 用 Vue 真实控件配合运行行数据，仅对照目标侧栏项、服务表、悬停及四个其他页签的选中状态。原版空适配器不用于证明面板内容。对照 navRust 的运行截图和各页控件断言，实际显示 Static、Homebrew、两份 XML 与日志。返回服务页按 Tab 前后同一 JVM 90707 在 64180 返回 Group 10，停止后连接失败。该操作不能证明完整键盘遍历顺序。
- 沿用[停止态三档尺寸、首选及滚动记录](../evidence/macos/tomcat.md)和[不可用行反例](../evidence/macos/tomcat-discovery.md)。运行态私有路径中间省略、编辑图标与阴影等差异已记录，不影响选中项及切页。

结论仅限本项，不延伸到 Windows、Linux 或整目标。

PARITY module.tomcat tomcat.navigation tomcat-independent-post APPROVED 477e7658053a9f64e3d2dd7657b8ef9337b97c48b0006acea785fff36fde3886

复核 4fc2309d 后仅本模块的图标尺寸、菜单和空表修订，结合 navIcon、navEmpty 替换前轮相应截图结论。未改原有扫描、服务和文件操作。

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

core.entry TC01 复核侧栏首次进入、原版 Index.vue 及无预选回执。服务表显示两套发行，默认 10.1.63，五标签原序。

ui.frame TC04 对照 800、1200、1440 停止态整窗和 1200 运行态。核对同源 SVG 和 20 pt 等比显示，更新后运行图标 40×28 px，原版 40×29，未见前轮裁剪。

ui.controls TC05 navEmpty 返回空表只有 No Data。navIcon 悬停、点按菜单、Escape 及 Tab 后五页签可切换，前后 Group 10 的 PID 都为 5613。

ui.extras TC06 对照 EXT 默认插槽、CommandMenu 与截图，省略号只有 PATH、别名，不进入详情。核对五标签、两版本来源和站点六项菜单顺序，无额外状态栏。

installations.rows TC15 窄窗横滚保持右侧服务与操作列，故障行无有效启动目标。navIcon 菜单先 PATH 后别名，运行行停止和重启按 bin 定位。

tool N/A Tomcat 从 Web Server 和站点管理进入，不是工具箱卡片。

dynamic N/A 表格横滚和显式添加 Context 控件不涉及按输入大小切换结果占位的动态测量。

batch N/A 安装和站点提交每次明确一个目标，配方元数据的批量部分失败单列 packages.partial。

database N/A 没有数据库初始化和已有数据集接管入口。

sql N/A Tomcat 不提供 SQL 连接管理或数据库恢复。

project N/A Hosts 中的 Tomcat 项目由同一 Catalina 服务部署，未注册独立项目进程或项目运行时管理器。
