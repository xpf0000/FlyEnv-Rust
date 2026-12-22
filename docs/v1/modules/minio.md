# MinIO · macOS V1

COMPLETE · module.minio · macOS 15.0.1 arm64。对照 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。起点 c17d4618fdc16627f43605d2d38b52edba7959d5，业务冻结 8467e2d67b0e950293e78ba143d932fc72fa561a。实窗使用 NSH 0.8.1 的 App.tsx 开发宿主。无活动工作包。到此停止。

## 行为与证据

[CLOSED 复用依据](../evidence/macos/minio-service.md) 为 507a0a34 的双发行私有分库、遮盖与旧游标保护。旧工作包仍有缺口，整条归入 DELTA。三条行为均 VERIFIED，目标断言 34/34，另有 [10 项公共探针](../evidence/macos/module.minio-probes.json) 和 9 类不适用。详见[清单](../migration/minio.json)、[目标门禁](../acceptance/module.minio.json)和[增量实测与复跑命令](../evidence/macos/minio-delta.md)。

|分类及行为|负责人范围|验收|
|---|---|---|
|DELTA · minio.installed-object-store|MinIO 服务、凭据和存储|12 项。按完整 RELEASE 选择，私有卷或授权单盘、签名 S3、失败恢复、TLS、Console 登录与剪贴板、日志、组和托盘。|
|NEW · minio.version-and-package-library|MinIO 版本库及程序身份|15 项。[来源](../evidence/macos/minio-sources.md)覆盖静态包、缓存、Homebrew、MCP。应用内包会话使用隔离提供者，真实配方独立安装再卸载，仅 minio。|
|NEW · minio.common|MinIO 文档与分组设置|7 项。[配置](../evidence/macos/minio-form.md)覆盖 6 组 29 字段、即时草稿、保存重启、导入、脱敏导出与冲突。|

[前审](../reviews/minio-service-pre.md)及[后审](../reviews/minio-service-post.md)通过。9593d0b1 接入功能，f39039a9 补上外部库启动复核、授权撤销和离线日志，8467e2d6 修复组启动后 Console 丢失。契约以 src/modules/Minio/contract.json 为准，新增 cancelStorage，原 setStorage 字段保留。

仅验证本机回环与单盘副本。未测生产对象、外部 etcd 集群、系统信任变更、发行包、Windows 和 Linux。共享回归保留两处范围外失败，Neo4j 类型检查、PHP 多 keg 清理按钮位置。未修改这两处。目标检查命令为 `python3 scripts/check-migration.py --target module.minio --self-test`。
