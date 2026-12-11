# Cron 的正常 AppKit 窗口与真实命令结果

2026-12-11，macOS arm64。在正常 `App.tsx` 的 Cron Jobs 创建禁用定时计划的任务，指定临时工作目录。保存后磁盘上的 `cron-jobs.json` 记录任务 ID 和准确命令，尚未创建命令的回执文件。点击 Run Now 后进程在工作目录中写入 `run-receipt`，返回 `private stdout`、`private stderr` 和退出码 7。正常输出窗及 JSONL 历史均核对这三个值。重开原数据根还能读到同一次记录，取消删除保留任务，确认后从登记表移除，历史文件仍保留供恢复。

相关的 Rust 回归另覆盖旧字段、原版 Map 文件、拒绝不一致修订、禁止逃出历史目录，及 UTC 和本地时区的原版表达式对照。AppContext 真实执行独立 shell 并核对文本，正式 wire 记录同时检查登记、运行、历史和删除路由。系统 crontab 未作为测试目标。

```sh
python3 tests/ui/verify-cron.py --screenshots-dir OUTPUT
cargo test --locked -p flyenv-cron --lib
cargo clippy --locked -p flyenv-cron --all-targets -- -D warnings
python3 scripts/check-wire.py --write --self-test
```

本次两张图为功能验证轮次。随后已接入项目公共的居中布局和遮罩，待调度器验收时一并补拍。[创建](cron/cron-edit.png) · [实际执行结果](cron/cron-run.png)
