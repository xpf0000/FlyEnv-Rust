# Consul 版本管理普通窗口

macOS arm64，FlyEnv c39c72d。[前审](../../reviews/consul-sources-pre.md) · [原版七态](original/consul-sources/README.md) · [真实下载与服务](consul-static.md) · [来源独立复审](../../reviews/consul-sources-post.md)

```sh
python3 tests/ui/verify-consul-sources.py --archive /private/path/consul-2.1.1.zip --other-bin /private/path/2.0.3/consul --screenshots-dir "$(mktemp -d)"
```

应用正常入口与现有服务监管、目录发现、成功探测缓存共用 ConsulModule。受管预编译包与 etcd 共用快照、任务提交和删除确认。进度归模块所有，离开页面不取消任务。文件校验完成并提交后刷新版本目录和已装程序。普通包命令归现有 TerminalSessions 和 CatalogOperations，按退出结果重新查询。原版 MacPorts 脚本停用其它软件和系统包变更未执行。

1. 两次完整流程分别为 fcAJeKYa 和 g463skFD。后一次 3 个窗口共 17 段通过。无安装时进入版本管理，Static 默认显示 7 行。macOS 剪贴板读回 HashiCorp 的完整 arm64 URL，使用先前实测下载的 ZIP 和发布方摘要。点击安装，运行已安装程序确认版本，对照静态安装标志、服务选择和磁盘偏好。临时移走整个包、刷新服务后重入 Static，操作变回 Install。移回同一目录并刷新恢复 Uninstall。未改动安装收据或程序文件。
2. 先拒绝添加 tap，私有管理器无写入。明确确认后只添加一次 hashicorp/tap，重查只对 consul 执行单公式 info。旧实现的回归用例因错误调用 search 退出 8，修正后拒绝无关来源及版本化名称。复制短命令，确认绝对命令，用私有 PTY 分别执行 install 和 uninstall，核验参数、退出反馈、标志文件与刷新状态。
3. MacPorts 匹配完整描述和名称，按实际 /opt/local/bin 的版本逐行判定。服务器缓存逻辑未改。系统入口复制 sudo port 两行，私有前缀沿用明确路径不提权。取消没有执行命令，离页重入保留来源。第二次复跑在私有前缀执行一次 clean 和 install，退出 0，有独立标志并随后重查。系统路径没有匹配二进制，仍显示 Install。Rust 用独立路径测试版本变化、错误名称、近似描述、探测失败与同名多版本。未实测系统安装或卸载。
4. 添加真实另一版 2.0.3 副本，重开后显示受管 2.1.1 的备注。拒绝多余空格、返回与取消无删除。精确输入后删除，ZIP 摘要不变，选中项回退 2.0.3，只移除目标备注。第三次打开仍为保留的选择。
5. 初次后审发现已载入的 Static 行不随外部变动更新。两个受管 ZIP 来源现在每次重入都复检，目录在一小时内命中磁盘缓存。另修复单公式 tap 错走版本化搜索。桥 43 个类型和 104 个方法，架构 runtime、自测、调度、三个 crate 常规测试与 Clippy、nsh check、四组 NSH 测试 9 项通过。临时日志见 dist/.v1-work 的 consul-regression、consul-style 和 consul-catalog-ui。

当前 tap 确认展示短命令，提交时按可信声明核对 tap 并重新定位管理器。普通公式操作另外核对确认时的管理器路径。Intel Mac、应用代理、升级清理、缺管理器引导、系统包写入与 MCP 消费者仍待验。

[独立视觉复核](../../reviews/consul-sources-visual.md)覆盖七组同状态版本页截图。共享回归在 6GcWycy9 用私有 PTY 验证 etcd 的 Homebrew 行、Nginx、Redis、PostgreSQL 的 Homebrew 与 MacPorts 行。sFNIS71i 验证 MongoDB 的带 tap 版本族。A3kZp1Or 验证 etcd 3.7.4 实际预编译 ZIP 和 3.6.14 的两次删除、版本回退与重开。均通过。
