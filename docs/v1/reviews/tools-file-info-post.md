# 文件信息独立后审

Reviewer `/root/post`。对照干净原版 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、[前审](tools-file-info-pre.md)、新版 `ab818ab71fff1d1dbe00f8c78a6a29ae1e9a4ccf` 的实际改动和验收时工作树的共享 Tools 外框。复核现有日志、脚本和[成对截图](../evidence/macos/file-info/)，未重复执行测试。范围限 macOS arm64 开发宿主及对应 Rust、桥接检查。

## 逐项复核

- **tool.FileInfo.FI01**　通过。核对 Vue 的标题与 like 插槽、Module 注册和 TSX 目录、卡片、标题、星标。Development 组在 Regex Tester 后。新版 `tests/ui/verify-file-info.py` 从 App.tsx 正式侧栏进入，wide 走目录，narrow 搜索 FileInfo 点击首页卡片，race 点收藏、回首页、从收藏目录重开。共享收藏冲突测试通过。原版对照仅载入单工具和模拟 IPC，左栏占位不证明全局导航或真实对话框。
- **tool.FileInfo.FI02**　新版整个内容区接收文件，取首个本地 URI，保留上方单选按钮。双文件、空格中文、# 和 % 字符、结果显示后再投放均有宿主证据。成功后同路径不刷新，失败后可原地重试。投放用 app.dropFiles，未声称手动 Finder 拖拽。
- **tool.FileInfo.FI03**　通过。路径、大小和四个时间的原版标签与顺序保留，左侧可读值、右侧原值。核对本地 ISO 秒和毫秒小数输出。同源 abc 在两次读取之间访问时间有变化。errors 覆盖不存在、恢复、0 Bytes、目录保留属性和 256.25 KB。Rust 单测覆盖链接、替换、删除、FIFO，权限用例在仍可打开时改走取消，单凭通过标志不能推断必然命中拒读。
- **tool.FileInfo.FI04**　原版五条流改为 128 KiB 分块单次读取，四个摘要同时更新，Base64 使用 SHA-512 原始字节。先显示属性，五个结果一起提交，读错保留属性并显示错误。宿主日志中 abc、空文件、262400 字节二进制与 Python 独立计算的五个完整字符串相符，abc 和多块输入回读内容不变。
- **tool.FileInfo.FI05**　通过。Vue 全局选择器逐帧滚动改为实例滚底，适应减少动态效果。核对自动到底与手动上滚图。race 在 128 MiB 属性出现后切至空文件并核验五值，再启动慢读、离页重开确认无旧结果。页面代次隔离、清定时器、迟到 stat 取消、Rust 任务表移除和 shutdown 排空有代码与单测依据。取消按块检查，未测量读线程退出耗时，也不保证中断进行中的系统读取。

## 对照范围与质量检查

逐对查看 empty、top、result。1200×800 英文浅色与 800×800 中文深色中，原版 renderer.log 与新版宿主的滚区分别同为 (563,140) 594×631 和 (88,140) 669×631。70% 选择区圆整至 416×442、468×442。保留标题、图标、提示与表格层级。接受原生虚线、颜色、滚动条和字体差异。原版按内容分列，长值可能超出右侧。新版等宽分列且长摘要换行，滚到底时上缘显示内容有少量差异。

核对 `/tmp/fi-{wide,narrow,errors,race,checks,denied,nsh,wire4,arch,self,lint}`。fileStat、fileHashes、cancelFileInfo 从 Tools 到应用样本均接入，额外参数被拒。wire 自检匹配 81 类型、570 方法，NSH 与架构检查通过。严格 Clippy 早期失败中的新增权限字面量已改为八进制，普通 Clippy 仍有既有警告。全局 audit 退出 2，未见 file_info.rs 命中，不计为全局通过。

## 增量复核

- FI04.3 权限补验通过。`/tmp/fi-permission-4` 的 AppKit 流程先确认无读权限，再验保留 3 Bytes、显示错误、未返回旧摘要，恢复权限后同路径重试五项一致。
- FI04.4 通过。初次定向拖动未选中，系统剪贴板未变，不能用脚本内的 copy passed 判成功。改为聚焦目标窗口后连续拖动，复核 [选区图](../evidence/macos/file-info/copy-selection.png) 两行覆盖完整 SHA-512。`/tmp/fi-copy2` 宿主与系统剪贴板外层校验均退出 0，原剪贴板已恢复。FI04 通过。
- FI02.1–2 通过。早期 AX 面板驱动超时，后续键盘驱动的临时目录检查也曾拒绝执行。对照规范化路径后，`/tmp/fi-panel5` 退出 0。正式按钮打开原生面板，以键盘选定临时文件，核对路径及五值，再回滚、打开并按 Esc，确认按钮可用且原 MD5 保留。FI02 通过。

结论为 APPROVED。核对 [FI01–05 清单](../migration/file-info.json) 的断言与工作树共享模块指纹。未发现仍需阻断此工具在本次 macOS 范围内验收的问题。结论限上述工作树和证据级别，未单独验证脱离共享外框修改的干净检出。
