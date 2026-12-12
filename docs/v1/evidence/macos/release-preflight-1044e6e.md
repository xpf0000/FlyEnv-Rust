# macOS arm64 集成包预检 1044e6e

2026-12-12，从干净 Git 归档 `1044e6e6d272df298238e68f02cc60d42d8fc581` 构建，含 PostgreSQL 旧状态查询误清理新实例的修复。环境为 macOS 15.0.1 arm64、NSH 0.8.1（98b97b1）和 Rust 1.100.1。TSX、扩展和发行 runner 均构建成功，构建器记录三个已知的 `@font-face` 跳过警告。[PostgreSQL 修复与回归](postgresql-status-retirement.md)

| 项目 | 实测 |
| --- | --- |
| ZIP | `dist/v1-preflight-macos-1044e6e/FlyEnv-Native-PoC-macOS-arm64.zip`，21,738,594 字节，SHA-256 `9f01ae4b91a82c476269d02f95abd3677cd1a5cdcb11cd4685c8e40fdc4cdb9a`，ZIP CRC 校验通过。 |
| 应用与签名 | `com.flyenv.native.poc`，`0.1.0` build 1，arm64 Mach-O，SHA-256 `95208944a4f0dd6fb86a9c05b8c86777dd38edc28b078b3f27f7d0db8550ef01`。解包后 `codesign --verify --deep --strict` 通过，签名为本地 ad hoc。 |
| 发行声明 | `Licenses/` 含 621 个文件。 |
| 锁文件 | 构建前后与归档一致。根 `Cargo.lock` SHA-256 `42af9942c0cb9dc69f401e38c9a83d50b6d34bcc7a33846ab04138e4f4a1ce0b`，`.nsh/rust/Cargo.lock` 为 `973d83b7de9522b27f5f71f4fd3ecd2875e35a070576dcc93110e3043f51d5d7`，`nsh.lock` 为 `11f9dfaef09c6037412c4983e8514f3046f487c253ffb23205e103ec611f5291`。 |

```sh
nsh package --target macos --arch arm64 -o "$package_dir"
python3 scripts/archive-macos.py --dist "$package_dir"
unzip -tq "$package_dir/FlyEnv-Native-PoC-macOS-arm64.zip"
codesign --verify --deep --strict "$app"
python3 tests/ui/verify-packaged-nginx.py --app "$app" --nginx /opt/homebrew/bin/nginx \
  --check-folder-cancel --check-scan-folders --check-config-panels
python3 tests/ui/verify-packaged-postgresql.py --app "$app" --pg-ctl \
  /opt/homebrew/opt/postgresql@17/bin/pg_ctl /opt/homebrew/opt/postgresql@18/bin/pg_ctl
```

- **Nginx**。同一解包应用实际返回 HTTP 200 和夹具正文，写入访问日志，退出并回收实例。重开后核对同一二进制和配置。完整复跑退出 0，应用 PID 28727、Nginx PID 28752、回环端口 64814。HTTP 路径使用隔离夹具预写的配置。应用内配置编辑后重启见独立证据。[配置保存与重启](config-restart.md)
- **扫描目录**。连续两次从原生 AppKit 面板取消并核对原来设置。随后通过面板选择夹具一，再替换为夹具二。应用扫描出各自复制的真实可执行文件，替换后旧行消失，重开时仍选中夹具二，两份磁盘可执行文件均保留。实际正向验证与其它 Nginx 步骤同次退出 0。[安装表与扫描目录](service-table.md)
- **配置工具**。原生 Open 和 Save 面板各取消一次，核对草稿干净或修改状态以及受管文件。Finder 在新夹具窗口中实际选中 `nginx.conf`，随后关闭该窗口。正向导入和导出及覆盖仍待测试。[系统面板](config-system-panel.md)
- **访问日志定位**。追加复跑中的 Nginx 通过实际 HTTP 200 写入 `access.log`。从日志页操作后，Finder 新窗口显示本次私有日志目录的唯一标记，并选中 `access.log`。只关闭该目标窗口。配置和日志文件均逐字一致。此次用 `--check-config-panels`，实际应用 PID 31146、服务 PID 31179、回环端口 49324，退出 0。[日志工作流](../../modules/log-reader.md)
- **PostgreSQL**。实际窗口启动、建表写入并停止 17.10 和 18.4。重开后恢复 18.4 选择并读到原行，在安装表直接切换到 17.10 后读到另一库原行。夹具在初始化后为两库分别写入空闲回环端口配置。正常退出后核对测试 PID 和监听全部消失。持久测试脚本独立执行退出 0。

构建目录、测试解包和各自数据根均已回收。`eae1a62` 通过实际包内复测后，清理本地 ZIP 及校验副本。最终 macOS V1 的独立审查和发行条件见交付清单。[当前预检包](release-preflight-eae1a62.md) · [V1 交付清单](../../RELEASE-CHECKLIST.md)
