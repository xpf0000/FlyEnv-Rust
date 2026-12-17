# macOS 公共 Homebrew 安装入口后审与视觉复验

**结论**　[OpenSearch 首轮视觉审查](opensearch-plugin-visual.md)中 OSP05 的缺失页两组均通过复验。未安装时已恢复说明、官网、文档和安装动作，找到程序但不可调用时仅显示诊断。取消、拒绝、确认重查和跨页保留同一终端均有 macOS arm64 实窗证据。未实际安装 Homebrew，不据此宣称安装成功或整包验收完成。

2026-12-17。原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，工作树干净。迁移仓库 `43a773f13e574d009599531469882102ef89cfdb` 之上的未提交 Homebrew 变更，含新增脚本、Rust 模块及测试。按[前审 HBS01–10](brew-setup-pre.md)与[模块记录](../modules/brew-setup.md)核对。brew_post 独立审查了前端和实窗。首次审查后我参与了有效 PATH、安装脚本和后端测试修订，下列后端结果属于实现者验证，需另一人独立复核。

## 发现与复核

| 行为 | 首次发现与处置 | 复核依据 |
| --- | --- | --- |
| HBS01、04 | Nginx 可能同时出现两个同名安装按钮。现在 `VersionManager/Index.tsx` 的旧公式页脚在缺失、故障、加载及安装时隐藏。RabbitMQ 原先没有 operations，安装一直禁用。现由 `Composition.ts` 注入共享会话，`RabbitMQ/Module.tsx` 只提供检测、安装引导和任务状态，保持原来没有行操作的边界。 | 对照原版 `VersionManager/{index,all}.vue`、`RabbitMQ/Index.vue` 和新版 `ManagerTable.tsx`。OpenSearch 只显示 Homebrew，主页及刷新保留。Nginx、RabbitMQ 和组合版此次为源码复核。 |
| HBS02、03 | 原始 GUI PATH 可能缺少标准目录。原版 `CheckBrew.ts` 的 which 经 `spawnPromiseWithEnv` 使用 `EnvSyncLocal.buildUnixPath`。现 `catalog/{mod,availability}.rs` 复用 `macos_login::path_list`，优先用户路径，再查支持目录。仅在额外前缀发现的程序不冒充有效 PATH 入口。 | 保留按所选程序查 Cellar 的缓存，失败时对同一程序补查 `--cellar`。替身覆盖空格路径、故障、替换后读到 Nginx 1.28.1 和删除后回到缺失。独立 MacPorts 仍返回 1.28.0。未写全局 Git 信任设置。 |
| HBS05、09 | 另一页在安装中会读包，确认时也可能漏掉仍在加载的页。现普通版与 `Combined.tsx` 经 `CatalogOperations.loadBrew` 记录访问并跳过安装中的自动请求，`watchSetup` 对已访问、加载中或已有结果的目录强制重查。 | `PackageSources.ts` 在旧请求之后排一次强制查询。UI 可见状态由共享 `BrewUpdates` 持有。后端 `HomebrewCoordinator` 串行准入，隔离测试验证同一键恢复同一 PTY，第二模块被拒绝。 |
| HBS06 | 原脚本直接把 curl 输出交给 shell，下载中断仍可能执行部分内容，末行输出还会掩盖错误。新版 `homebrew/setup.rs` 只接受会话与语言，嵌入固定脚本。英文走官方，中文保留官方、国内及默认国内的选择。 | 保留 Y/y 确认和中文授权步骤。固定系统命令路径，curl 禁用配置文件且只允许 HTTPS。授权失败、下载失败、空正文均停止，安装器错误码向上传递。肯定回答的测试只运行替身。未验证远端内容或执行远端代码。 |
| HBS07、08 | 初版取消仅写 Ctrl+C，写失败锁住按钮，关闭失败会隐藏任务，读取失败后也可能永久锁住。修订后 `brew/Updates.ts` 关闭所属 PTY，早到取消等取得 id 后执行。丢失打开回包时只恢复原键。关闭失败保留诊断和重试，避免重放安装。 | Node 回归核实关闭失败、重试、迟到回包与单次重查。另用内存桥替身模拟读失败后确认，关闭一次，忙碌与可见状态均解除。实窗切至服务后返回，脚本检查同一后代 zsh PID。取消后及拒绝后该进程均已退出。 |
| HBS10 | 本次仅接入注册的公共包目录，不给只读 AI 状态入口添加安装动作。 | 独立集群插件的事务及清理仍归各自控制器。本次没有运行它们的安装流程。 |

## 同态图与交互

原版取自 [OpenSearch 0.1.1 隔离窗口](../evidence/macos/original/opensearch-plugin/README.md)。原版只渲染当前插件侧栏，新版保留原生外壳工具、分组及设置，比较区域为版本卡片。`ui-reference` 的 1796914262 和 1796914244 是不同数据的 Static 页，只用于参考来源、官网及刷新位置。实际文案和分支根据原版 `VersionManager/brew/{index.vue,setup.ts}` 与双语 `versionmanager.json` 核对。

| 语言、主题、视口 | 原版缺失页与本次实窗 | 可见结果 |
| --- | --- | --- |
| 英文浅色 1200×800 | [原图](../evidence/macos/original/opensearch-plugin/shots/original-en-1200-light-opensearch-initial-no-brew.png) 与 `en-1200-light-brew-setup-missing.png` | Homebrew 链接在前，五行说明及文档无截断。按钮左边同为 x=315。蓝色区域原版 y=301–333，新版 y=297–328。 |
| 中文深色 900×800 | [原图](../evidence/macos/original/opensearch-plugin/shots/original-zh-900-dark-opensearch-initial-no-brew.png) 与 `zh-900-dark-brew-setup-missing.png` | “未检测到”在前，文档带 /zh，完整显示勿跳过 Homebrew-Core 的提醒。按钮左边同为 x=80。蓝色区域原版 y=302–332，新版 y=297–328。 |

按 PNG 的 RGB 逐像素读取，在按钮附近取蓝通道大于 205 且比红通道高 105 以上的边界。两组按钮均窄约 2 像素、上移约 4 至 5 像素，新版中文稍粗，原版卡片阴影更明显。来源、内容和操作没有遮挡或换行丢失。此结论限于上述两个视口。

[本次 11 张实窗图](../evidence/macos/brew-setup/shots/)已归档。其余 9 张为新版状态核验，无同态原版配对。两组 `prompt` 与 `reattached` 的终端区域 RGB 完全一致。中文全图一致，英文差异仅为 Service 页签范围内 127 个像素。运行时刷新禁用，底部仅有取消。中文 `official` 显示选择 1 后再询问。两组 `declined` 均显示 n、退出信息和确认按钮，未报告安装成功。确认前放入不可执行的私有标记，`unavailable` 显示对应路径及退出码 126，安装按钮消失。删除标记并刷新可回到缺失页。

## 验证与剩余边界

- 实窗由主代理运行 `python3 tests/ui/verify-brew-setup.py --screenshots-dir <输出目录>`。本机目录 `/private/tmp/flyenv-resume.z8xkmiei/` 中，`brew-window.log` 为首次冷构建等待 1200 秒超时，`brew-window-retry.log` 记录 en、zh 两组通过，`shots/` 下共 11 张 PNG。临时目录可能被系统清理。在这批截图的目录中执行 `LC_ALL=C shasum -a 256 *.png | LC_ALL=C shasum -a 256` 的清单摘要为 `9a38b0b92aa54d0ef965daa6b192fe6e2ae80c80860dd849ddee2f8c7b59cb37`。
- 本机 Node 24 执行 `node --experimental-transform-types tests/architecture/homebrew-updates.mjs` 通过。旧断言预期安装取消写入 Ctrl+C，与新版受管关闭不符，已改验无写入、回收失败可重试及晚到结果不重复关闭。普通升级的 Ctrl+C 断言仍保留。
- 共享目标下 `cargo test --locked --offline -p flyenv-core --lib package_manager::homebrew::setup::tests` 3 项、同命令过滤 `package_manager::catalog::availability::` 2 项、`cargo test --locked --offline -p flyenv-application --test package_catalog -- failed_brew_probe_preserves_manual_diagnostic_and_other_source --exact --nocapture` 1 项通过。应用测试在沙箱中屏蔽系统包管理器、下载与提权，启动并关闭真实受管终端，未向其发送输入。脚本另经 zsh 语法检查和 24 组替身检查。受审 Rust 文件格式与 diff 空白检查通过。按当时仓库记录运行 `python3 scripts/check-migration.py` 通过，尚未纳入 HBS 清单。复核时 `python3 scripts/check-architecture.py` 仍报告并行开发中的 `flyenv-llama-cpp: missing inspectable capability manifest`。
- 未验证 Intel Mac、800 点窗口、外部浏览器跳转、键盘焦点遍历、剪贴板、输入法、密码交互、安装中应用退出或重启、实际下载及成功安装。下一次隔离复拍宜覆盖 Nginx 与 RabbitMQ 之间切换、组合版、在途查询晚到及可执行替身恢复后的界面。现有成功恢复证据限于应用层替身，不能外推为真实安装后实窗。

## 登录环境补审

独立 reviewer brew_post_review 复查确认公共目录和版本缓存原先各自计算 PATH，且会漏掉只写在登录配置中的 Homebrew。brew_login_fix 从隔离环境复现后接入同一份已缓存登录 PATH。路径含空格的符号链接保持原入口。包目录、现有版本发现、安装准入和旧终端版本查询均使用同一选择。两套管理器并存时优先登录 PATH 首项，显式重检可切换到第二项。[隔离回归日志](../evidence/macos/brew-setup/login-discovery.log)

现有目录的冷检测记录两次管理器调用。跨模块重复查询与列表刷新增加零次，显式重检和可执行文件替换各增加两次。平台发现测试另过 7 项。安装终端确认或取消后会重新读取登录 PATH，再通知已访问过的目录刷新。并发确认只触发一次环境重检。英中 AppKit 复跑通过缺失、终端重挂、取消、拒绝、确认及故障恢复。[复跑日志](../evidence/macos/brew-setup/window-recheck.log)用户在应用外修改 shell 配置后，重开应用也会重新采样。标准安装目录的新可执行文件由已有文件观察发现。

独立复核还指出现有 PTY 的取消只验到初始提示及拒绝。真实 sudo 已创建 root 子进程后的取消、转发和清理需要单独验证，当前普通用户的回收证据只覆盖自己所有的进程。
