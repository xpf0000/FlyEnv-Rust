# 默认版本来源与共享环境独立后审

visual 在 macOS arm64 审查了 `packageManagers`、`DiscoveryEnvironment`、模块注册、原生来源选项、包查询错误和 W1 页面重入，并与 inventory 核对修订。**通过默认来源可用性子段。** 其余版本来源工作包沿用各自审核范围。

初修把“存在 Brew 文件”改成每次执行 `brew --cellar`、`port version`。我使用 A8.6 的真实 AppContext 及受控 Brew，在正常启动、双模块列表加载/刷新和列表失效后，再对 Redis/Nginx/Redis/Nginx 发出四个 `packageManagers` 请求。启动已完成 2 个 manager 命令，四次请求又发出 4 个，测得合计 492.37 ms。该版本未通过；普通 UI 的单 runtime 合并不能覆盖模块释放重建及跨模块请求。

修订后应用注册表复用其 DiscoveryEnvironment 的快照。Brew 的布尔值来自此次实际选中的可执行文件的绝对 Cellar 探测结果；一个失效的工具不会让另一实际工具继承其成功标记。MacPorts 按原版 CheckBrew.ts 的 which 判断可执行文件，手动选择仍进正常读取并保留诊断。应用级探测保持独立的代次、失败冷却与关闭回收；主动包查询仍由模块源独立执行。TS 控制器保留用户已选源与上次成功数据，迟到的默认探测不会改选，显式读取失败仍展示错误并可再次刷新。

| 独立验证 | 结果 |
| --- | --- |
| 上述同一四次生产路由与同一 A8.6 夹具 | 修订后启动共 2 次，四次新探测 0，合计 0.55 ms。耗时是本机样本；外部命令计数是可重复断言。 |
| `cargo test --locked -p flyenv-application --test discovery_environment --test package_catalog -- --nocapture` | 主动 redetect 和替换同路径工具身份各触发 2 次；各代内重复查来源仍为 0。失败 Brew + 可用 Port 返回 false/true；手选坏 Brew 返回实际 managerFailed，Port 可独立返回 1.28.0。 |
| `FLYENV_ARCH_REDIS=1 cargo test --locked -p flyenv-application --test package_catalog real_registered_sources -- --ignored --nocapture` | 真实本机 Homebrew、MacPorts 对 Nginx/Redis 的四份目录可读取且模块服务状态保持。 |
| `nsh test tests/ui/PackageCatalog.test.tsx --target macos` | 4/4。包含重入、请求合并、失败保留快照、手动重新读取、旧 provider 及 Windows 来源标题的 macOS 模拟分支。 |

该结论涵盖 macOS 的可用与失效默认来源和此处的重复请求性能。凭证、变更安装、其他平台原生 UI 和平台目录属于后续相应工作包。
