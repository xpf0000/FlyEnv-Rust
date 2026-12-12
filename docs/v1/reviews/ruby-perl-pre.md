# Ruby 与 Perl 的 macOS 业务前审

独立审查者 bun_deno_pre。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，接手时原生树 `848c7e2`。先从原版独立提取 R1–R4 交主审，再核对主审处置。未读取原生实施清单或其他审查。以下覆盖业务、历史与回归输入，界面由独立视觉审查处理。

## R1 入口和资源归属

`src/render/components/{Ruby,Perl}/{Module.ts,Index.vue,aside.vue}` 均声明 language、asideIndex 19、isService 和 isTray，isOnlyRunOne 为 false。三个页签按项目、已安装、版本管理排序。项目使用 LanguageProjects，已安装使用 ServiceManager/base 且创建即查。版本管理使用共享 VersionManager。侧栏开关针对本模块已登记的服务项目，多项目可同时运行，每个项目单独监督。解释器没有独立常驻开关，两个 fork 模块的 getConfigFiles 和 getLogFiles 均返回空表。

- 项目保存按照 typeFlag 分开。搜索不影响数量，服务和非服务都计入未激活时三项上限，锁跳到设置许可页。保留系统解释器与有效选择、目录、主附端口和链接、备注、完整表单及按 ID 快编、排序、配置和日志、复制及目录打开、项目环境、IDE 与终端、删除确认。Ruby 的 openin 额外提供 RubyMine，经 `src/render/util/Project.ts` 和 `src/main/core/IPCHandler.ts:199,424–454` 打开登记目录。Perl 无专属 IDE。
- `LanguageProjects/index.vue:420` 按 version、bin 且 enable 非 false 过滤选择。指定版本持有 binBin、binPath、binVersion，项目登记负责 .flyenv 的带 ID 条目和目录登记。运行器按选定可执行文件的父目录设置 PATH，支持命令或文件、none / specify / file 三态变量、显式终端。只在运行服务项目时登记本次 PID，停止失败不得删除或再起。批量启动仅按主端口去重，停止针对运行中项目。启动组只消费服务项目。切换、卸载及重新扫描不能暗中改绑项目。
- `ServiceManager/base.vue`、`setup.ts` 和 `EXT/index.vue` 提供自定义目录、刷新、显示实际路径和错误、打开目录、版本备注、环境 PATH 状态和按 bin 设置别名。macOS 不提供直接删除解释器的 EXT 入口。环境突出显示与项目选版分别处理。`core/Module/Module.ts:126–206` 原版正常刷新保留仍有效的当前版本和路径，失效时可选首个有效条目。升级专用刷新可禁止改选和剪除备注。沿用原生已验证的显式选择及真实路径身份策略。

## R2 候选、版本和缓存

`src/fork/BaseManager.ts` 分派 ruby、perl，`src/fork/module/Version/index.ts:67,211,282` 统一清本批目录缓存并加载两种 allInstalledVersions。共用 `src/fork/util/Version.ts:23–73,104–176,206–525`、`Dir.ts` 和 `src/fork/Fn.ts:406`。

| 项目 | Ruby | Perl |
| --- | --- | --- |
| 普通发现 | setup.ruby.dirs 并加 /opt/local/lib，精确 ruby，Cellar 目录名包含 ruby | setup.perl.dirs，精确 perl，Cellar 目录名包含 perl |
| 专项发现 | 原版只查通用名，MacPorts 的带版本文件差异见 R3 | 额外枚举 /opt/local/bin，getAllFileAsync(false) 取以 perl5 开头的相对文件名，versionMacportsFetch 解析真实路径并标记 macports |
| 参数与匹配 | `-v`，区分大小写的 `ruby ` 后跟 2–5 段十进制数字，`ruby 3.3.4p12` 取 3.3.4 | `--version`，小写 v 后跟 2–5 段数字，`This is perl 5, version 40 (v5.40.1)` 取 5.40.1 |

1. 普通候选包含 /、/opt、/opt/local、/usr、自定义目录和 which 所得目标的真实父目录，检查到下一层。AppDir 和匹配 Cellar 公式下的版本目录检查到两层。BrewCellar、Homebrew 和 Nanobrew 候选、which -a、--cellar、--prefix 与路径推导共同服务发现，Nanobrew 不另开软件源。每处按目录本身、bin、sbin 顺序取首个命中。真实路径去重，同版本不同路径保留，安装根由真实路径中最近的 bin 或 sbin 上级推导，无该段则取父目录。
2. TaskQueue 有界调度，在可执行文件的父目录运行查询，成功时合并 stdout 与 stderr，取首个匹配。versionFixed 各段规范为整数，num 拼接前两段，版本数值降序。非零退出保留错误输出，不匹配需保留路径和通用错误提示。原版 enable 用 version !== null，undefined 仍可能为真，但项目实际选择还要求非空版本。禁止把坏行当可用版本。
3. `src/fork/util/BinVersionCache.ts`、`src/main/core/BinVersionCacheStore.ts` 和 Persistence 以真实路径、mtimeMs、size 复用成功探测。无指纹、读取失败、条目失效或失败结果均可重试。持久化需处理保存中的新修订和退出排空。ServiceVersionManager 的缓存只读、按需获取与显式刷新分开。renderer 同模块合并进行中请求，fresh 可等待旧请求再发起，60 秒超时释放并忽略迟到响应。保留已验原生目录批次、规则版本、指纹、缓存失效与查询预算，不引入全局串行刷新。

## R3 软件源、操作与 MacPorts 映射

两项桌面页均显式 hasStatic=false。`VersionManager/index.vue:7–28,124–141` 默认打开 Homebrew 和 MacPorts，SDKMAN 默认关闭。保留模块已记住的 LibUse，否则优先可用 Brew，其次 Port，均缺时进入 Brew 的缺失提示。原版仍提供 [Ruby 版本页](https://github.com/oneclick/rubyinstaller2/releases) 和 [Perl 版本页](https://github.com/StrawberryPerl/Perl-Dist-Strawberry/releases) 外链。链接不授予 macOS 静态包安装能力。

| 项目 | Homebrew | MacPorts |
| --- | --- | --- |
| Ruby | 先放 ruby，再以 `brew search -q --formula "/^ruby@[\d\.]+$/"` 查版本公式，搜索失败仍查询基础包 | `^ruby([\d]+)?$` 且结果行含 `lang ruby` 和 `Powerful and clean object-oriented scripting language` |
| Perl | 仅对 perl 调 info，无版本公式搜索 | `^perl[\d\.]+$` 且含 `lang` 和 `Practical Extraction and Report Language` |

- `src/fork/util/Version.ts:527–637` 使用当前 BrewBin，info --json --formula 读取 full_name、stable 和 installed。批量失败时多个公式逐个回退，保留成功项。按完整公式名更新既有行。MacPorts 用 port search --name --line --regex，解析制表符字段后按版本数值降序。缺包管理器、查询中、空结果、刷新失败和操作忙碌分别呈现。
- `VersionManager/{brew,port}/{index.vue,setup.ts}`、`ModuleHomebrewItem.ts` 提供命令提示与复制、安装、卸载、终端进度、取消和完成后刷新。Homebrew 另有已装版本、冲突与不可升级原因、升级确认和旧版本清理选项，应遵循原有资格与互锁。Port 提供自身操作，不能把 Brew 的升级和清理选项移给它。软件安装及依赖处理交已有包管理器，范围不含构建工具、第三方软件修复或新增来源。
- **纠正 Ruby 的安装误判。** `src/fork/module/Ruby/index.ts:122–137` 对全部 Ruby 包误查同一个 `/opt/local/lib/ruby/bin/erl`。这与 Ruby 解释器无关。按 MacPorts 的 [ruby 端口](https://raw.githubusercontent.com/macports/macports-ports/master/lang/ruby/Portfile) 和 [ruby18 映射](https://raw.githubusercontent.com/macports/macports-ports/master/lang/ruby/files/ruby18)，无后缀 ruby 对应 `/opt/local/bin/ruby1.8`。带版本端口按 [ruby33 Portfile](https://raw.githubusercontent.com/macports/macports-ports/master/lang/ruby33/Portfile) 的主次版本后缀核验。[ruby27](https://raw.githubusercontent.com/macports/macports-ports/master/lang/ruby27/files/ruby27)、[ruby33](https://raw.githubusercontent.com/macports/macports-ports/master/lang/ruby33/files/ruby33)、[ruby34](https://raw.githubusercontent.com/macports/macports-ports/master/lang/ruby34/files/ruby34) 分别对应 bin/ruby2.7、bin/ruby3.3、bin/ruby3.4。不得仅凭通用 ruby 链接给所有版本打勾。原版 /opt/local/lib 保留为发现范围，实际带版本文件在 /opt/local/bin。需验证同目录多版本下的项目别名确实调用指定文件。
- **Perl 的区分。** `src/fork/module/Perl/index.ts:131–144` 按 /opt/local/bin/ 加包名判断。[MacPorts perl5 Portfile](https://raw.githubusercontent.com/macports/macports-ports/master/lang/perl5/Portfile) 的 perl5.40 子包对应 `/opt/local/bin/perl5.40`，完整补丁版本名可为同一文件的链接。perl5 本身是包装端口，原描述条件会排除它。保留一般 perl 入口的发现，真实路径重复只计一次。上述上游文件用于校核命名，未调用本机软件源或安装软件。

## R4 公共消费者、历史与复验

- `ModuleOnboarding/presets.ts` 的 Ruby 预设还含 node、nginx、mysql、postgresql、redis，无 Perl 专属预设。CodePlayground 读取安装列表，识别 rb 和 pl，`src/fork/module/Code/index.ts` 分别使用 main.rb、main.pl 与 ruby、perl 命令。Podman 的镜像和编排表单独立消费语言名。未发现这两个语言模块有独立 Gem、CPAN、RVM、rbenv 或 Perlbrew 管理入口。
- `src/main/core/mcpToolMetadata.ts` 两者可查询、可安装，未列入独立生命周期或数据库。`MCPTools.ts:765–804` 的在线查询和安装确实调用 fetchAllOnlineVersion，空列表或指定版本缺失时失败，成功后刷新并通知。Ruby 在线路径是 ruby.exe，Perl 分支有非 Windows 目标。该公共入口需另核真实可用来源，不由桌面版本管理推断已验。
- 历史核查使用 git log、-S、-G 及对应 diff。`e72c9811` 新增 Ruby 并已有 erl 误判，`28373a21` 增加项目管理与 RubyMine，`ade8411f` 可见 Perl 的 perl5 补扫，`36e08db5` 将两个项目页置首并接入侧栏与托盘，`608cd61a` 修正 RubyMine 菜单结构，`c9264299` 明确解释器配置与日志返回空表。`9f8dd196` 增补多 Cellar 发现，`817241a3` 接入探测缓存，`53800878` 修复 flush 排空，`c73fbfa9` 增加批量 info 逐个回退，`a9c8714d` 统一 Brew 可执行文件与终端，`cbdebb26` 增加旧版本清理选择。
- 只读核对现有 scripts 下的 language-project-ports-test、startup-group-runner-test、homebrew-package-runner-test、homebrew-upgrade-catalog-test、homebrew-upgrade-admission-test 和 homebrew-upgrade-refresh-test，涵盖主端口、停止与 PID、部分失败、终端退出码和取消、版本和架构资格、过期确认及设置保留。`885e2c2b` 删除前最后的 `043533fa:scripts/bin-version-cache-test.ts` 验指纹变化、无效存储与并发保存，brew-info-json-fallback-test.ts 验部分公式查询失败时的有效结果。未查到 Ruby 或 Perl 专属的直接回归。
- 主审接受 R1–R4 和 Ruby 安装状态纠偏。沿用既有语言项目、包管理器和服务监督架构，Onboarding、MCP、Playground 各自验收。后审应分别输入正常输出、坏输出和非零退出、链接与同版不同路径、多版本带后缀解释器、热缓存与同路径替换、Brew 单项失败和 Port 误命中。核验跨语言项目隔离、系统与指定版本、服务及非服务、启动组、RubyMine、停止失败和卸载后保留登记。本次没有运行脚本、Cargo、真实解释器、包管理器或应用，未做系统改动。实现和真实系统结果留待后审。
