# Elasticsearch 在 Linux 的归档入口补审

2026-12-31。原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。本补丁起点为 Rust `f5d163d0f1827661e7b18fb748efb83af014d992`，工作区干净。前审核对者 source_review 独立确认以下边界。

* 原版 `src/fork/module/Elasticsearch/index.ts` 103–126、182–192 与 `src/fork/module/Base/index.ts` 715–763、800–851 区分 Windows 和 Unix 包。Linux 选择本机架构、缓存 `static-elasticsearch-V.tar.gz` 并展开顶层目录，安装入口为 `app/elasticsearch/vV/bin/elasticsearch`。历史 `bd3e0ca7` 引入平台和架构分流，`8fc3e88e` 统一非 Windows 缓存和入口，`860e354e` 展开包内顶层目录。`8a179202` 仅涉及启动。
* Rust 的注册与模块均为 Unix，发布器按系统选择 Linux 的 `jdk` 或 macOS 的 `jdk.app/Contents/Home`。共享归档实现及导出却仅在 macOS 编译。上两次远端 Linux arm64 检查和起点的本地 `cargo check --locked --offline --target aarch64-unknown-linux-gnu -p flyenv-elasticsearch --all-targets` 均在 releases.rs 导入处报 E0432。
* 本次限共享函数的条件编译和相关测试。保留受管下载任务原有的所有权、取消检查、失败回收、资源限制和私有暂存树。Elasticsearch 继续在常规项完成后才恢复同级 JDK 模块指向 java.base 的许可链接，拒绝绝对路径、越界、异名、重复、硬链接及缺少源文件。Java 供应商入口和其他模块的可用平台不变。
* 计划核对 Unix 下发布 URL 和 JDK 目录、合法包和损坏包、已有链接与取消反例，复跑 Linux arm64 工作区检查及受影响的单目标门禁。Windows 不增加入口。保留全库起点未通过的无关行为记录。

## 同一构建的后续错误

对齐归档条件后，`--workspace --all-targets --keep-going` 暴露了下列已有编译错误。source_review 在改动前独立核对了四项技术边界。

1. Linux arm64 的 stat 纳秒字段是无符号数。原版 `plugins/ai-memory/fork/RegularFile.ts` 校验描述符和命名文件，Rust 内部的比较还要保留时间戳的完整精度、设备、inode 和文件大小。只调整私有类型。
2. `src/render/components/ServiceManager/EXT/store.ts` 的 Windows 目录偏好保留原值。跨平台测试继续通过同一校验器检查离线路径，生产 Linux 不注册命令环境路由。
3. PHP 的 Windows 编辑恢复在单元测试中也编译。保留现有断言，仅补齐测试使用的 serde_json，不给 Linux 应用添加运行时依赖。
4. 按 composition.rs 注册平台生成合约样本。保留公共 DTO、Linux 的 Unix 搜索入口及其他可用路由的真实请求。macOS 专用模块和工厂不在 Linux 伪造。复验 macOS 桥接契约。
