# macOS 安装表环境与别名实测

固定原版 c39c72d，Apple Silicon。原版调用链、文件归属和历史断言见[独立前审](../../reviews/path-alias-pre.md)。[原版实图](original/path-alias/)先于实现提交在 667c130。早期版本只提供详情，原版从每行三点悬停进入两项操作。保留点击详情兼容已有流程。

## 实际操作

- `python3 -B tests/ui/verify-command-env.py <已创建的临时截图目录>` 使用临时 HOME、ZDOTDIR、独立应用默认目录和受控包管理器。要求 /opt/local/bin/ruby3.3 版本 3.3.5 和 /usr/bin/ruby。窗口关闭时自动移除私有资料。应用只使用普通用户权限。
- 首轮 g5IulFY7 两个正常 1200 × 800 AppKit 窗口。拒绝后无链接或配置改动，确认后因 .bashrc 是目录而部分失败，.zshrc 仍成功并保留 EDITOR。只重试配置，槽位 inode 未变。未确认别名保留草稿。注册 ruby33 后从 Bash 与 Zsh 分别 source 对应文件，在仅有 /usr/bin 与 /bin 的基础 PATH 上用 ruby33 执行真实脚本，两者都输出 3.3.5，三个参数依次为空串、a b、星号。重开后编辑为 ruby335，取消删除、确认删除、从菜单移除 PATH。零槽仍保留 alias 目录。
- `nsh test tests/ui/InstalledAlias.test.tsx --target macos` 首轮 4/4。真实 AppKit 控件，回执、剪贴板和 Finder 回调为夹具。英文布局、中文深色窄窗、输入法组合、40 个循环行、取消、拒绝、保存时拒绝关闭和逐层 Esc。真实 Finder 只验到宿主调用前的受控路径。
- `node --experimental-transform-types tests/architecture/command-environment.mjs` 用可控时钟和请求实测共用在途、20 秒超时、仅成功冷却 60 秒、失败释放、迟到结果、同 bin 防重、不同 bin 先后接收最新修订、已存未投影的修复。未将手动时钟等同为现场耗时。

## 后端与失败复现

- `cargo test --locked --offline -p flyenv-core --lib command_env::` 12/12。普通安装与 Python 的原子换槽、原版本归属验证、失效项和异物、同目标解释器链接、Python 2、两种工具 HOME、重复写入、特殊字符、外部文件、权限 0700、改名失败回滚、跨 bin 同名、PHP CLI 包装及明确缺失后清理。
- `cargo test --locked --offline -p flyenv-application --test command_env` 3/3。每例独立子进程和临时 HOME。普通自定义根只写 command-env/profiles，不改用户 profile。验证未登记、伪造、失败和过期安装项、过时修订、替换包装、同版本异路径、换槽后保留旧别名以及重开。初版部分失败后重开 failures 为空，补测先失败，再用独立 profile 回执复验通过。共享前缀偶有 bin/java 会错误覆盖 JAVA_HOME，反例先失败，再按选中的程序匹配通过。
- `cargo test --locked --offline -p flyenv-application --test command_identity --test installed_lists` 2+1 通过。修前 L2 首行刚命中、后续探测期间替换首行，以及只替换 PHP CLI 两种负例均被错误接收。修后收集本次扫描首个真实指纹，取消扫描结束后的额外全表 stat，两个场景均拒绝旧行。刷新后可操作。平台 version_cache 6 项复验通过。
- 读事务及写事务使用与项目目录 hook 相同的进程内编辑锁和命令目录独占租约。系统 profile 与个人项目登记互不删除。两份配置按修订各自发布，配置写入错误和已经提交后的重新读取错误分开处理。环境列外部状态取自版本扫描的进程 PATH，受管勾取已提交的 bin。新 shell 载入配置后才有实际作用。目录下只有版本后缀命令时，不保证不带后缀的名字会跟随切换。Python 用原版专属链接。
- 差异与限制。只替换带明确标记的配置段。只允许使用 ASCII 字母数字和 _ . + - 的单个安全文件名，不能以 . 或 - 开头。全局重名与外来文件保留原件。APFS 不跟随链接的扩展属性和原子交换已实测，缺少这些能力的卷未验。未验证断电恢复，旧版无标记行、Composer 的 PHP 选择、其他消费者、完整多主题窗口矩阵单列复测。没有写系统或真实用户配置。

## 复验与边界

- 第二轮 1U1R4Zlb 两窗口成功。对照[正常窗口](path-alias/)和[独立复审](../../reviews/path-alias-post.md)。新增 ../bad 被拒后编辑层保留输入和原因，目录外无文件，改正可继续。包管理器调用日志在编辑前后逐字相同。未提交含本地随机缓存目录的图片。
- UOeg4ugr 第一轮复验 InstalledAlias 3/4。复制第 40 行插入成功提示后列表回到第一行，目标按钮已不在可见区。把动态提示移到列表后方仍失败。固定提示位置只更新文本后 4/4，通过复制内容、文本提示以及原位删除末行断言。仅在模态层呈现消息。InstalledRows 3/3、PackageCatalog 5/5、StaticVersions 2/2。
- 同批 `python3 scripts/verify-redis.py --screenshots-dir OUTPUT` 返回 RESP PONG、CONFIG GET timeout 23，并发 Nginx HTTP 200，独立关闭和回收端口通过。`python3 scripts/verify-workflow.py --screenshots-dir OUTPUT` 真实 Nginx HTTP、配置、访问日志、选中和备注、重开中文深色及来源通过。NSH 提示部分截图来自进程内渲染，实测服务断言独立于图片。
- 复查锁等待后，核心 command_env 13/13，应用 command_env、command_identity 和 installed_lists 共 6 项全部通过。补充锁内失效注入，确认失败时不生成槽或包装、配置，未模拟真实线程抢占。之前的两库 lib 18 + 55、service_directories 和 interpreter_projects 各 1。两库全目标 Clippy、fmt、nsh check App.tsx、tsc、架构 runtime/self-test、调度和 wire 自测（48 个类型、162 个方法）通过。ohmyrust audit 退出 2，95 错误、69 警告（含生成的 42 条警告），与本批手写基线比较无新增，仍不计通过。
