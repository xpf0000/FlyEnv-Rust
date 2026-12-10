# 公共日志阅读器后置审查

行为 `log.file-actions`，独立 reviewer `inventory`。依据固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 中的 Nginx/Logs.vue、Redis/Logs.vue、Log/setup.ts 和 Log/tool.vue，以及前审、原生 LogView、LogOverview、Nginx/Redis provider、Rust 文件与宿主 reveal 路径复核。

- 缺失、存在但零字节、非空与读错误现在有不同界面；错误时隐藏旧编辑器。工具栏顺序、只读行号、折行和中文已对照实际 macOS 窗口。轮询游标有读取上限及跳转/截断重置。离页回收轮询，以代次屏蔽过期读；Nginx 两页捕获固定 kind，Rust 只接受模块声明的日志名。普通文件浏览不从渲染层接收任意系统路径。
- macOS NSH fixture 测试 `tests/ui/LogReader.test.tsx` 核实缺失→创建空文件→追加、读拒绝与恢复、取消/确认清空和删除。隔离原生 App 测试实际向两个文件写入不同内容，点击刷新、定位并确认清空后核对错误日志长度为零、访问日志内容不变。点击定位能正常返回；此测试没有读取 Finder 选中项，不能进一步宣称已验证系统选中精确目标。初次真实工作流曾因数据准备时序等待 No Logs 超时，修订后有独立的成功运行及磁盘断言。
- 我从历史 `043533fa` 归档原版代码并在 macOS arm64 临时目录实际运行 `tsx scripts/linux-helper-migration-test.ts log` 和 `tsx scripts/linux-helper-migration-test.ts log darwin`，两者退出 0。历史 fixture 验证清空被拒后通知错误、不报成功且不调用通用提权。Vue 输出缺少活动组件的生命周期警告；此结果只覆盖模拟拒绝分支。该文件于 `885e2c2b` 删除。
- 首次成功原生截图显示整行被同色强调。修订后的 `ext/flyenv-native/src/highlight.rs` 按日志单独分词，复拍后时间与普通文本已经区分，保留真实逻辑行号、续行缩进及右侧缩略图。原版与原生截图的日志样本、字号、窗口宽度和主题 token 仍不完全一致。Windows/Linux 文件管理器与日志工作流、深色及大字号视觉待测。
- 首轮代码复核发现三处未闭合：同一受管根内的链接别名可能对应其他资源；截断已经成功而随后读失败时容易错误归类；缩略图初始可见区域仅在滚动时刷新。已交给实现者逐项处理。最终前两项需用隔离文件/result 断言，第三项需核对初始化及布局后的状态。

## 修订复核与裁定

1. 现在受管日志必须解析到模块分配的真实规范路径。截断前比较打开句柄与当前路径身份，并在 Unix 确认单链接；截断后直接返回该句柄身份、零偏移和空锚点。后续读取独立，不会把已提交截断改判为失败。同根别名、另一文件内容保留、截断后追加可读已有断言。
2. 布局变化和加载新内容后主动读取编辑器可见范围。过期的范围读取不会覆盖最新值。复看最新正常入口截图，色彩分段、右侧缩略图、只读折行及紧凑操作均可见。
3. 独立复跑 Rust 用例：在仓库要求的用户 rustup stable 上，`cargo test --locked -p flyenv-core files::tests::different_file_or_kind_resets_cursor_and_does_not_modify_either_file` 与 `cargo test --locked -p flyenv-application --test workflow log_cursor_tracks_rotation_truncation_utf8_and_large_files -- --nocapture` 分别 1/1 通过。后者覆盖轮转、截断、UTF-8 和 100 MiB 稀疏日志。首次从未调整 PATH 的 shell 选中了系统 rustc 1.86，构建前因依赖最低版本失败，按项目工具链重跑通过。最新 AppKit 正常入口运行记录 `/tmp/flyenv-v1-log-real3.log` 为 1/1，通过独立磁盘断言。

裁定 **APPROVED（macOS 已核实的阅读、刷新、确认及受管文件清空行为）**。Windows 文件身份分支仍以创建时间近似，文件管理器的最终选中项、其他平台、不同显示状态和严格同状态的原版 UI 配色对比仍需各自验收。
