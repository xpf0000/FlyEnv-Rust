# Qdrant 增量后审

初审 CHANGES_REQUESTED · /root/post · macOS arm64 · 原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。对照[增量前审](qdrant-delta-pre.md)、[旧后审](qdrant-post.md)、a95ca47a..f94a1a4a 的实际差异、Qdrant MCP 和 AppKit 新探针与实测记录。原版 fork/module/Qdrant/index.ts 的启动工作目录和静态资源位置决定了旧库应当按程序目录识别。

## Q6 高优先级，须修正后复核

我在临时目录复制官方 1.18.3，单独写 config/config.yaml，关闭遥测，service.host 为 127.0.0.1，grpc_port 为 null。顶层 `storage.storage_path: ./other` 使 PID 99009 在端口 65397 运行时创建了 other，未创建 storage。另两次以 Storage 和 STORAGE_PATH 大小写变化测试，只创建了 storage。均已 SIGINT 退出并回收副本。f94a1a4a 的 settings::layout 只检查嵌套字段。即使登记时核对了原 storage，实际启动仍可能切到空目录。须在预览和启动前拒绝无法核对的点路径，且 wire 直接检验预览拒绝。cluster 场景也须直接检查预览，避免旧摘要本身即足以拒绝写入。

其余登记逻辑核对了选中偏好、已扫描的程序指纹、初始化文件、主配置摘要、目录身份、peer、链接检查和 lsof 对程序和工作目录的占用检测。operation 与 files 锁内重验后只写私有凭据，持久化不覆盖。该机制无法替代停服备份和全库内容检查。取消和离页在提交前终止确认。

## 已核实的增量

- Q3 [冷下载](../evidence/macos/qdrant-download.md) 的测试真实调用 VersionProvider，检查错误终态、链接与外部文件、安装代次、无包起步、下载字节、发布方摘要、两份文件哈希和实际入口。旧缓存安装不代替这一项。
- Q8 [MCP](../evidence/macos/qdrant-mcp.md) 走生产 HTTP + SSE 和一次性批准，验拒绝不存在的版本、预置缓存安装后的真实列表，以及启停、换 PID、回环 HTTP 200、gRPC TCP 和停止回收。四文件精确路径与 exists 为 false、true 均在两个上下文复核。使用隔离子进程后的证据。
- Q1/Q5/Q6/Q7 核对 verify-qdrant-delta.py、main 和 main2，1200×800 英文浅色截图 register、group、saved、rotated。首轮虚拟侧栏找不到启动组，补滚动定位后，旧库取消、确认后 61 份文件摘要未变，启动组展示指定 1.18.3 路径且已运行。PID 98937、端口 65342，经窗口保存后 PID 99039、端口 65344，旧端口关闭。错误日志显示新内容，取消保留、确认清空。隐藏主窗后真实托盘停止，重开读回 42。登记按钮仅附加在符合条件的停止态，原版五页顺序保留。沿用旧版同状态九图的未改区域。
- Q7 浏览器。主线点击 Web，独立 Chrome headless 访问回环仪表盘后取得 Collections，DOM 23021 字节。此项独立渲染未证明默认浏览器收到了点击的实际地址，需补证。

## 修订复核

Q6 的 settings.rs 已在 root、storage、snapshots_config、service 和 cluster 层拒绝复合键，在任何 launch 和登记预览之前执行。wire 改为对每个非常规布局同时检查预览和登记失败。server 中新增 Start 对点路径拒绝且不产生 other 的断言，server 常规 3 项通过，另两项需要外部程序单独运行。大小写异常键作为保守限制，未将其描述为实测有效的配置。

## 第二轮增量

独立复核者 /root/post。行为 ID 为 `qdrant.server-lifecycle` 和 `qdrant.sources`。核对 8988492e、176da696 实际差异和[新增实测](../evidence/macos/qdrant-delta.md)。

- Q6.guard 高优先级已关闭。wire2 正常及异常样本通过，匹配 82 种 DTO/枚举和 602 个模块方法，server 3 项通过、2 项 opt-in 沿用旧结果，clippy2 无错误。未将路径登记解释成数据库内容校验。
- Q1/Q2 原版 ServiceManager/index.vue 保留版本、路径、备注、环境、别名和右侧固定的服务与操作。176da696 只为 Qdrant 启用现有 keepColumns。核对 dark3 的 800×800 中文深色 register-dark、scrolled、details。横滚时别名向左移动，右两列位置误差小于 2 pt，行详情展示实际 1.18.3 和带空格的程序路径。cmd 的备注与 PATH 已写临时根。首轮点击进入详情，修正为悬停后 alias 测试运行 qdlegacy --version 得到 1.18.3。
- Q1/Q6/Q7 freeze3 英文浅色 1200×800 复核 registered-candidate 和 running。取消与确认仍保持 61 份文件摘要，首窗服务行启动 PID 3910，重开窗口侧栏启动，49590 上的现有点 42 在重开后可读。点击绿色 Web 后、启动独立 Chrome 前断言服务日志内 Mozilla 的 GET /dashboard 200，随后 headless 渲染 Collections。浏览器证据缺口已关闭。
- Q5/Q7 panels 已完成配置和标准输出两次 Finder 定位，之后面板驱动超时不影响此前独立断言。Swift 只放行开发宿主 PID 和指定前缀临时根内的确定文件名。
- Q5 文件面板。files 首次错误断言 config.yaml，复核 ext/flyenv-native/src/lib.rs 的 macOS 文件名为 stem-custom，AppKit 补后缀。files3 经真实 Open 和 Save 面板导入 Input.yaml，导出 config-custom.yaml 并核对字节一致，主配置保持原样。停机下恢复默认、保存后字节匹配模板。驱动延长等待，未降低对产物的断言。

**APPROVED · /root/post · qdrant.server-lifecycle、qdrant.sources**。本次 macOS arm64 增量的高优先级问题已关闭，适用范围见前审与验收记录。仅覆盖受核对的本地单节点数据布局和开发宿主，未对自定义外部目录、集群或签名发行包作通过判断。
