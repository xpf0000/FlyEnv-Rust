# NEO3 · Java 选择的存储边界

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 中，`src/render/components/Neo4j/store.ts` 是 `flyenv-neo4j-java-bindings` 唯一读写者。提交 `aa8d39e0` 将绑定移出 AppStore，删除前的 `043533fa` 中 `scripts/neo4j-renderer-test.ts` 要求异步存储和渲染纯读。`src/render/util/Storage.ts` 负责解开 localForage 的 `{data,expire?}`，Neo4j 未传过期时间。[原版调用记录](original/neo4j/requests.jsonl) 第一行显示两个独立 bin，手选 Java 25 后另一条仍为 21。

当前版本迁移入口 `crates/application/src/version_migration{.rs,/source.rs}` 只接收显式偏好副本中的安装目录、当前版本和独立的版本备注导出。原版未提供此绑定的独立导出，旧版 localForage 不会随上述偏好自动导入。首次使用时可在服务表重新选择 Java。没有新增读取用户浏览器存储或从任意导出文件执行 Java 的入口。

`cargo test -p flyenv-neo4j --lib saved_java_survives_missing_runtime_and_revalidates_on_remount` 使用隔离根、原版解包后的映射结构和仅响应版本的夹具。断言包括空候选保留手选、缺少运行时拒绝启动、同址改为仍兼容的 Java 17 也拒绝无提示切换、恢复 21 后可用，以及误放外层封装时报错且不改原字节。该检查覆盖绑定读取和启动前复验。真实 JVM 与 AppKit 的结果另见[模块实机记录](neo4j.md)。
