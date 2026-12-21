# Qdrant 增量前审

APPROVED · /root/review · macOS arm64 · FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c · Rust a95ca47a7f3d5bf465010d134373cee2cc6ee91d

审查范围为 `qdrant.server-lifecycle` 与 `qdrant.sources`。

先独立查原版 src/render/components/Qdrant、fork/module/Qdrant、Version、BaseManager、util/ServiceStart、main/core/mcpToolMetadata 和 3c11196e，再核对[旧前审](qdrant-pre.md)、[后审边界](qdrant-post.md)与主线处置。Q1–Q8 范围吻合。沿用已有证据的具体通过项。补验正式侧栏组控、托盘、客户端完整下载、运行中窗口保存后实际监听变化、Web 打开、MCP 服务与指定安装及配置和双日志存在标志。仅有目录声明、URL 返回或已缓存的安装不证明对应动作。

## 旧库接管 ADAPT

原版无参数、程序父目录启动，默认使用同级 storage 与 snapshots，无 Rust 私有凭据。现有 storage.rs 在凭据缺失且已初始化时拒绝，不能直接放宽 check_directory。批准主线单独显式登记方案，保留未知目录的启动拒绝和已登记的身份检查。

- 只向停机、选中且探测通过、缺凭据的完整候选显示入口。确认中展示真实路径，明确先停外部进程和备份。取消、切版、失败不写库、不启动。不以本应用没有 PID 推断外部已停。
- 后端复核选中程序和指纹、原版初始化文件、配置 revision、默认本地布局、目录身份和非零 peer。复用 settings、record 与链接检查，拒绝覆盖层、未知或残缺目录、链接及已登记身份冲突。检查与登记须串行化，确认后资源变更应拒绝。仅原子无覆盖写入私有凭据。不得通过启动补文件来探测候选。
- 用隔离副本验证确认前后字节、取消、重复操作、替换或链接失败后原状恢复、单独启动读回向量及停止重开。凭据登记不是数据库内容校验。自定义布局、集群等须明确报告适用边界。

本结论限前审，运行结果与实际实现留待独立后审。

Q1/Q2 窄窗补审。/root/review 复核原版 ServiceManager/index.vue 29–249，版本 140，路径自适应，备注 140，环境 100，别名 120，右固定服务 110 和操作 100。800 pt 时仍应保留各列，使用现有 keepColumns 和横向滚动。要求检查路径提示、滚动后固定位置及行目标。
