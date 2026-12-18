# V1 迁移清单

每个 JSON 文件是一个工作包的行为记录数组。文件名与 [modules](../modules/) 中的验收文档同名。记录的原版提交以 [INVENTORY.json](../INVENTORY.json) 的 `baseline.legacy` 为准。

- 按工作包增补记录。比如快捷命令的记录在 [command-shortcuts.json](command-shortcuts.json)。
- 每个文件最多 32 KiB。条目较多时，按子功能保存为 `<工作包>/<子功能>.json`，例如 [Podman 容器](podman/containers.json) 和 [Podman Compose](podman/compose.json)。同一工作包的记录沿用同一个验收文档。
- 行为 ID 在所有工作包间保持唯一。保留原版路径、实现、平台状态、审查与验证证据。按 ID 查找可运行 `rg -n '"id": "CS01"' docs/v1/migration`。
- 在仓库根运行 `python3 scripts/check-migration.py --self-test`。脚本自动发现分文件，检查文件大小、归属、跨文件重复 ID 与证据引用，并拒绝重新建立旧的总表。
