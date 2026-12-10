# VersionManager 系统包来源首段后审

行为编号 `version.platform-sources`。

独立 reviewer `inventory` 检查固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、[独立前审](version-sources-pre.md)、[范围清单](../modules/version-sources.md)，并审查此工作树的 Rust 路由、平台命令、TSX runtime 与实际测试。下列裁定仅对应只读目录；基础管理器安装、升级、清理、权限及静态 Windows Redis 发行源另有依赖。

## 原生查询、身份与失败

- `CatalogSpec` 由 Nginx、Redis 模块声明，`packageCatalog` 与静态下载的 `versions` 是独立能力。模块解析来源，桥只传枚举。Nginx 限定自身；Redis 允许对应版本化配方和数字后缀 port。原生将可信参数逐项交给子进程，保留 full_name；查看、刷新和复制路径无包修改、tap 或 sudo 调用。命令按同一个 25 秒截止时间和既有受控进程及输出边界执行。Homebrew 禁用自动更新、分析和提示，MacPorts 调用 search/installed。这里核对的是包及服务不被修改，工具本身管理的元数据缓存可能有常规读写。
- 后审之初 Homebrew 将批量成功返回中缺指定配方当作目录完整，重复身份可产生重复行；MacPorts 搜索中正常行遇到畸形行时原先整批失败。修订后保留已证实条目，遗漏项按身份重查，只返回唯一行并将无效项显示为警告。独立临时 CLI 测试通过生产 `redis.packageCatalog` 注入 search 返回 redis@6.2 而 info 始终只返回 redis，实际结果保留 redis、报告缺失 redis@6.2。MacPorts 输入一行合规 redis 及一行无效文本，结果保留 redis 7.4 和警告。两个注入程序只接受对应只读 verbs。
- 实际运行 `FLYENV_ARCH_REDIS=1 cargo test --locked -p flyenv-application --test package_catalog -- --include-ignored --nocapture`，两个测试通过。Nginx 的 Homebrew/MacPorts 目录为 1.31.10/1.28.0；Homebrew 本机已链接 1.27.5，MacPorts 未安装。Redis 的 Homebrew 基础包 8.12.1 / 已装 8.6.0，另见两个版本配方；MacPorts 可安装 7.4.2，却已安装未激活 7.2.1_0。每组查询比较真实 service status；两模块、两管理器均未被启动或改变包安装。MacPorts 的索引过期提示可见。平台能力矩阵及实际 CLI 输出见[本机查询](../evidence/macos/package-manager-queries.md)。

## 页面与缓存

`PackageSources` 由模块 runtime 持有。macOS 提供 Homebrew/MacPorts，有 Static 时优先 Static；无 Static 时根据工具探测决定默认来源。Linux 无 MacPorts，Windows 无系统包管理器来源。手选在迟到的探测结果和同一 runtime 的切页/返回后保留。Static 只在本来源激活期间调用 enter/释放。两类系统管理器分别合并在途读取，显式刷新至多排队一轮，dispose 后丢弃迟到回复。失败保留上次有效快照并禁止从该陈旧状态复制命令；安装状态未知不生成安装/卸载命令。MacPorts 展示已装与 active 标记分别来自管理器输出，复制的可能涉及 dependent 的 sudo 命令仍须用户在外部明确执行。

独立 Node 24 探针加载该树生产 ManagerCatalog/PackageSources，只注入 signals 与可手动完成的 provider。实跑确认两个普通调用复用首请求、两次强制刷新复用一次后继读取、失败保留旧快照、成功空快照清除旧行、dispose 后不回写，以及显式选择不被迟到的默认探测替换。

Nginx 的旧受控动作继续通过 HomebrewController 和原来的模块声明、Rust confirmation 与 PTY owner；新行复制使用独立 Clipboard API，普通 render / 点击来源不启动包操作。原有 provider 仅有 Static 或 brew 时仍走兼容分支。具体的版本动作预检/升级和软件包修改不在此首段验收。本轮未安装、卸载或升级任何软件。

## 平台范围

Windows 的 Redis 正式 Static 依赖尚未接入；Linux/Windows 目前只有平台注册/分支证据。父工作树已有的 ServiceManager 状态修复应在集成时保留。实际 AppKit 结果与最终裁定见下文。

合并后的主树复用热构建缓存，独立执行 `nsh test tests/architecture/Homebrew.test.tsx --target macos`，1/1 通过，验证原终端控制器的确认、隐藏后终态、刷新不完整、重试与回收。初轮 Redis 导航新增了“扫描后无 bin”判断，但扫描会自动选中首个可执行，原版只看设置中明确的 `server.redis.current.version`。在有 Redis 8.6.0、全新空偏好目录的主树 AppKit，独立探针实际停在 Service 表，等待 Versions 选中 6 s 超时；修订及复测见下文。Nginx Windows 标题+URL 的分支已按模块标题修订，Redis Windows 无真实 Static provider，继续单列。

默认探测亦发现独立反例。原版 `src/main/utils/CheckBrew.ts` 将运行 `--cellar` 的成功结果用于默认选择，失败时留下可手动查看的 BrewError。修订前的 Rust `managers()` 只按 locate 有返回值报告可用。我在临时 PATH 提供一份可执行但始终 exit 73 的 brew 和可查询 redis 7.4 的 port，通过正式模块请求得到 `packageManagers={brew:true,port:true}`，显式读取 brew 报实际错误而 port 有效。初版增加单独的健康子进程后，独立 reviewer 发现多次入页多次执行命令；最终实现使用同一个应用环境快照，对当次解析的 brew 读取对应 cellar 探测结果，MacPorts 使用原版可执行位置判断。

## 修订与最终验收

- 健康与故障默认来源。正式 registry 回归先复现 exit 73 的 brew 仍被标为可用，修订后 `{brew:false, port:true}`。用户明确打开坏 brew 时仍得到具体路径和 Broken Homebrew；同一应用的 MacPorts 表可用。可用快照同时服务于 installed、Nginx 与 Redis。启动两次探测后，四次跨模块来源判断新增子进程从 4 降至 0；重探和替换同路径二进制后各启动两次，后续来源判断继续复用。环境的负缓存与重试、局部故障、根目录重绑定、在途取消及 shutdown 沿用现有 owner。针对这一处我参与了修复，由另一位 reviewer 复测并裁定。[默认来源独立后审](version-source-availability-post.md)
- Homebrew 别名。复核本机 `brew info --json --formula redis redis@8.12` 仅返回 full_name=redis、tap=homebrew/core、aliases 含 redis@8.12。初轮窗口将该 alias 误报为缺项。注册模块现在接受同 tap 中明确列出的别名，用 canonical full_name 显示一次。针对混合批量、逐个返回、跨 tap 别名与真正缺项的回归先红后绿。此修复由发现问题的另一位 reviewer 独立核对并重跑同 tap 与跨 tap 两个分支。实际 Redis 返回三条目录行和空的 warnings；两个 MacPorts 目录仍保留其真实索引过期提醒。[CLI 实证](../evidence/macos/package-manager-queries.md)
- Redis 显式选择。审查 `4088dac` 的 provider、私有普通文件身份检查、原子写入与最新可信扫描集合；独立重跑 `cargo test --locked -p flyenv-application --test redis_preferences` 1/1。已关闭 owner 拒绝晚到请求，新 AppContext 可读前次偏好，未重新验证的程序无权启动；不可信选项与文件链接被拒，已保留的偏好可单独编辑。AppKit 同样的全新目录由最初停在 Service 改为默认 Versions / Homebrew，没有自动写出偏好文件。此处验证的是当前版本选择；Redis 生产注册与 major 间配置等另有验收。[偏好与服务证据](../evidence/macos/redis-selection.md)
- 独立执行 `python3 tests/ui/verify-package-sources.py --screenshots-dir /tmp/flyenv-v1-catalog-images-final`，退出 0。Nginx 的实际 App.tsx 与 Redis opt-in 的完整 AppShell，分别刷新 Brew / Port，检查版本、已装与 Inactive，并从真实系统剪贴板逐字核对 4 条命令。返回 Versions 后保留上次选的 Port。Nginx 偏好文件字节持平；Redis 点击确认可执行文件后切模块再返回，勾选保留，新进程复用同根后进入 Service 且选择一致。独立比对四张窗口图与 CLI 输出，Redis/Brew 已替换为修复后的同状态图。旧 Homebrew PTY 入口继续可见，仅 Nginx 声明了这组动作。[四张窗口图与命令](../evidence/macos/package-catalog-ui.md)

**后审结论**　macOS arm64 上 Nginx 与 Redis 的只读来源首段通过。系统目录 core 测试 5/5、真实及故障模块路由 3/3、平台缓存 7/7、A8.6 交叉消费者进程计数、Clippy、Wire 负例和架构负例均通过。该批原版实证包括固定提交的来源实现、历史断言和真实管理器输出。现有原版 Electron 归档中的版本表为 Static，没有这四张平台包表的同状态原版截图；像素对照以及 Windows/Linux 真实系统交互继续待验。安装、移除、升级和所需权限留在后续范围。
