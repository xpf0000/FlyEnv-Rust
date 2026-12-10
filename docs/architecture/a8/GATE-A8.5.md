# A8.5 综合验收

本阶段在 macOS arm64 从产品查询、原生界面和应用退出三个入口复验 A8.1–A8.4。保存期间新增版本的测试让第二个线程在第一次快照写入期间发布另一条有效规则，随后从磁盘读回两条结果，再以两个独立进程分别验证命中。另一个测试保持应用运行，在不调用 flush 的情况下等到防抖后台写入。界面调度回归覆盖一轮强制刷新期间再次发生变更的情况，确保最后一轮变化有人处理。Redis Shell 完成与全局刷新复用同一调度入口。

[开发手册](../../DEVELOPMENT.md)补充两层缓存的排障、性能与独立进程复测入口。[新增模块指南](../ADDING-A-MODULE.md)、根 AGENTS.md 和 flyenv-migration 的流程记录了先验证原版业务行为、历史修复与性能优化的要求。已有 CI workflow 加入格式检查并复核生成契约与锁文件。

| 验收内容 | 可复核证据 |
|---|---|
| 同机 A7/A8，各五次首次启动和同根再次启动 | [查询与子命令记录](evidence/A8.5/performance.jsonl) · [原生窗口和首条可选行](evidence/A8.5/windows.csv) |
| 缓存命中、失效、损坏、异常终止与恢复 | [独立进程试验](evidence/A8.5/invalidations.jsonl) · [两级缓存契约](VERSION-DISCOVERY-CONTRACT.md) |
| Rust、架构、协议、原生 GUI、真实服务与终端 | [逐条退出码](evidence/A8.5/commands.tsv) · [回归结果及限制](REGRESSION-REPORT.md) |
| 适用行为、延期模块与平台 | [对照矩阵](VERSION-DISCOVERY-PARITY.md) · [最终判定](FINAL-REPORT.md) |
