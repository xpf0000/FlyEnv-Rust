# MongoDB 的两个系统软件包来源

macOS arm64。原版基线 c39c72d。正常 App.tsx 使用新数据根及临时用户、Homebrew 缓存与日志目录。实际 Homebrew、MacPorts 均只执行查询。独立的两个受控 package-manager 可执行程序只在各自临时前缀下写入，经过相同生产路由、PTY、终端窗口与退出回读。

| 入口 | 实际观察 |
| --- | --- |
| 全新应用启动 → MongoDB | 本机已有 7.0.34 和 8.2.9 服务可扫描，尚无明确选择时进入 Version。 |
| 系统 Homebrew | 现有 mongodb/brew 的 search 输出八个 community/enterprise 名称。brew info 对这个 tap 返回 untrusted tap，UI 保留完整失败；这一结果与独立的只读 CLI 查询一致。[实际窗口](mongodb-brew-diagnostic.png) |
| 系统 MacPorts | 目录返回 mongodb 6.0.7，installed 返回未安装。原版摘要过滤留下一行，显示了系统索引陈旧警告。上下文允许安装，但这次系统验证仅查看。[实际窗口](mongodb-port-catalog.png) |
| 私有 Homebrew | 缺 tap 时取消确认没有创建 tap 标记。确认后只执行一次固定的 tap；行中对 community@7.0 安装、卸载，进程实际更改临时前缀，退出后标记、行按钮和状态同时恢复。点分版本与完整来源可区分。[860 × 640 窗口](mongodb-brew-controlled-narrow.png) |
| 私有 MacPorts | 在正常窗口安装再卸载；记录显示两次 clean -v、一次 install -v 和一次 uninstall --follow-dependents -v。custom prefix 使用当前用户。 |
| 包变更失败 | 受控真实 PTY 另验清理/安装失败、非零退出、缺确认、第三方目标、过期版本、已安装时重复安装、来源重读、已运行会话的无二次确认恢复，以及未声明行操作的模块拒绝。应用真实 shutdown 回收终端。 |

重新运行安装表和数据库服务流程。7.0.34 与 8.2.9 的明确选择与另一行备注在重启后恢复。两个实际服务分别写入并读回测试数据，各自日志可读；再次启动应用后均能重新启动并读回数据。

执行过的命令包括：

```sh
python3 tests/ui/verify-mongodb-sources.py --screenshots-dir docs/v1/evidence/macos
python3 tests/ui/verify-mongodb-installed.py --mongod /opt/homebrew/opt/mongodb-community@7.0/bin/mongod --mongod /opt/homebrew/opt/mongodb-community@8.2/bin/mongod
python3 tests/ui/verify-mongodb-service.py --mongod /opt/homebrew/opt/mongodb-community@7.0/bin/mongod --mongod /opt/homebrew/opt/mongodb-community@8.2/bin/mongod --node /opt/local/bin/node --mongosh /opt/homebrew/bin/mongosh
cargo test -p flyenv-core --lib package_manager
cargo test -p flyenv-application --test mongodb_packages --test package_catalog
cargo clippy -p flyenv-application -p flyenv-core -p flyenv-mongodb --all-targets -- -D warnings
python3 scripts/check-wire.py --self-test
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
nsh check App.tsx
```

Core 包管理器回归 9 项通过。应用包目录的两个默认测试与新增真实 PTY 测试通过；系统查询由上述正常窗口脚本复核。协议与构建覆盖 31 个公共 DTO/枚举和 15 个模块方法。Linux 尚无实机截图，Windows 版静态下载、mongosh 生命周期、系统 sudo 密码交互、修改真实系统包及 brew trust 均在这份实测覆盖之外。安装更新、镜像、停服升级策略见独立前审。[前审](../../reviews/mongodb-sources-pre.md)

独立后审另核对了命令预览。Rust 目录返回本次实际管理器的绝对路径与权限，安装/卸载的复制和确认正文共用这份回执。受控窗口前缀同时含空格和单引号；正常对话框逐字符核对当前用户执行的两行 MacPorts 命令。真实系统前缀的确认显示 /usr/bin/sudo /opt/local/bin/port，两行检查后选择取消。隔离的 AppKit 测试还核对私有前缀复制命令不含 sudo。已提供的 managerPath 与实际发现不同会拒绝；原有客户端省略路径仍能经目录复核、确认和 PTY 执行。
