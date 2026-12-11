# PostgreSQL 软件源

固定原版 `Postgresql/index.ts::brewInfo/portinfo`。Homebrew 发现 `postgresql@<版本>`；MacPorts 发现 `postgresql` 的数字版本系列，按实际包描述及安装状态识别。新版本沿用已验证包管理器目录、精确行身份及终端确认。Homebrew 通用别名通过管理器元数据解析成同一条具名公式。MacPorts 的 `postgresql17-server` 附属项在本机 Portfile 中只负责系统启动项，FlyEnv 直接监管 `postgres`，因此本版只请求实际提供工具的基础包。

2026-12-11，正常 macOS arm64 AppKit。独立 `brew info` 报告 `postgresql@17` 的可用版本 17.12、本机已安装 17.10；实际 MacPorts 目录报告 `postgresql17` 17.4 未安装，并保留本机目录陈旧的提示。两个实际来源都打开精确行操作确认并取消。[Homebrew](postgresql-brew-row.png) · [MacPorts](postgresql-port-row.png)

隔离 PTY 启用独立临时可执行文件，分别确认 Homebrew `postgresql@17` 与 MacPorts `postgresql17` 的安装、卸载，核对每条命令、动作结果、目录与已安装表刷新。正式 AppKit 事先用本机真实 17.10 创建了集群；两组包操作完成后，选中项及 `PG_VERSION`、`postgresql.conf`、`global/pg_control` 文件逐字节保持。MacPorts 执行已有的 clean 与 `uninstall --follow-dependents` 协议。系统包只读查询，不执行系统变更。合并测试还复跑了 Nginx 与 Redis 的两个实际目录和四个受控 PTY 场景。

```sh
python3 tests/ui/verify-server-package-rows.py --modules postgresql nginx redis \
  --screenshots-dir /tmp/flyenv-postgresql-catalog-proof
cargo test --locked -p flyenv-application --test server_package_rows
python3 scripts/check-architecture.py --runtime
```

Linux 的 Homebrew、系统下载安装，以及原版 Windows 静态包仍待实测。
