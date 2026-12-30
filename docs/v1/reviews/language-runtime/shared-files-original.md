# Language 分类路径与文件消费者独立前审

固定原版 ../FlyEnv 的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。仅沿该树的正式入口、调用链、历史和回归脚本核对。没有读取 Native 的新清单、运行应用或执行测试。以下均为源码行为和待执行正反例，不是实测结论。主范围为 macOS。行号按 git show 固定提交计，组件路径省略 src/render/components/，后端模块路径以 src/fork/module/ 为根。

## 入口和适用范围

以各组件 Module.ts 中 moduleType 为 language、typeFlag 和动态 Index.vue 为准，排除 PHP、PHP-FPM。16 个模块全部有 ServiceManager/base.vue。Java 下 Maven 是第 17 个扫描目录偏好命名空间，有独立来源页。15 个模块挂 LanguageProjects/index.vue，12 个模块用通用项目编辑器新增及完整编辑，Flutter 仅新增登记走这套，另两种编辑器各只服务一个模块。每个带项目的消费者都有行级环境、日志、条件配置三入口，表中“有”包含这三项以及其正常项目登记和环境同步链。普通、专属和 SDK 表单的路径字段不同。项目行不要求是服务才显示文件菜单，配置入口要求 configPath.length > 0。各模块有入口不等于每种新建记录都具备配置项。

| 模块和偏好键 | 正式 Index.vue 行号，项目及服务导入 | 读取 setup 中 dirs 的后端 index.ts 行号 | 共享项目文件 | 项目路径及其他文件入口 |
| --- | --- | --- | --- | --- |
| Nodejs / node | 9–26，projects/index.vue 2–16 再包项目页 | Node 402 | 有 | 普通新增和编辑，另有模板目录、.npmrc、package.json |
| GoLang / golang | 9、37、41、43 | GoLang 96 | 有 | 普通新增和编辑，另有 Go 模板目录 |
| Python / python | 9、30、34、36 | Python 106 | 有 | 普通新增和编辑，另有 Python 模板目录 |
| Java / java | 9、46、51 | Java 73 | 有 | 普通新增和编辑，另有 Maven 子页 |
| Java 下 Maven / maven | Java 31–40、50 | Maven 67–69 | 无 | VersionManager/all.vue 标题里的目录按钮，与 Java 独立，不走 base |
| Gradle / gradle | 9–24、30 | Gradle 66 | 无 | 仅服务扫描目录和版本来源，没项目登记、项目环境或配置日志 |
| Bun / bun | 9、34、38 | Bun 63 | 有 | 普通新增和编辑 |
| Deno / deno | 9、33、37 | Deno 61 | 有 | 普通新增和编辑 |
| DotNet / dotnet | 9、29、33 | DotNet 181 | 有 | 普通新增和编辑 |
| Erlang / erlang | 9、33、37 | Erlang 55 | 有 | 普通新增和编辑 |
| Perl / perl | 9、34、38 | Perl 69 | 有 | 普通新增和编辑 |
| Ruby / ruby | 9、35、39 | Ruby 58 | 有 | 普通新增和编辑 |
| Rust / rust | 9、37、41 | Rust 27–29、124 | 有 | 普通新增和编辑，rustup 不是目录面板 |
| Zig / zig | 9、29、33 | Zig 65 | 有 | 普通新增和编辑 |
| RoadRunner / roadrunner | 9、31、35 | RoadRunner 195 | 有 | 专属目录、主配置和环境文件 |
| SwooleCli / swoole-cli | 9、31、35 | SwooleCli 228 | 有 | 专属目录、脚本、环境文件和配置列表 |
| Flutter / flutter | 9–46、52–60 | Flutter 39、71、127、746 | 有 | 普通新增登记，行编辑被 SDK 表单覆盖，另有 SDK 创建、General 和 Android |

LanguageProjects/index.vue 18–30、261–312、498–509 和 Project.ts 169–188、271–293 是公共路由。未激活且本模块三项时，锁替代添加和 header-actions，不屏蔽已有行的文件菜单。Flutter 的 hide-default-edit 只隐藏默认行编辑，项目页的加号与额外建工程按钮分开。Node 包装层只追加 package.json。别名定位、表格打开安装目录、复制目录、终端和 IDE 不是文件选择器。普通 VersionManager/index.vue 及 Brew、MacPorts、SDKMAN、静态来源没有此类新增面板，不将 podman 等其他页面的选择操作带入。

## 面板公共层及取消

- src/render/util/NodeFn.ts 27–35、198–205 经 App-Node-FN 调 src/main/core/AppNodeFn.ts 441–451。Electron 的主窗口接收原 options，结果原样返回。以下“目录”表示 openDirectory、createDirectory、showHiddenFiles，“文件”表示 openFile、showHiddenFiles。打开面板不传多选、起始目录或扩展过滤。选择首个路径，canceled 或返回空数组立即结束，已填写内容不变。另存独有覆盖确认与过滤，取消或缺 filePath 不写。选择本身不提交登记、启服务或同意信任，扫描目录是改变数组后即保存的例外。
- 最小共用正例为每种实际调用者单独打开面板，核标题所处页面、目录或文件类型、显示隐藏项、能否新建目录，选择带空格和非 ASCII 的隐藏目标。反例分别在有原值时取消、模拟空结果，再重开成功。观察字段、目录和文件内容、消息及请求次数，只允许本次选择的目标变化。取消是正常终态，原版未给通用面板设置自动重试、额外权限或全局最近路径写入。系统自己记住的路径与应用偏好分别核验。

## 扫描目录和持久化

1. 16 个服务页各自经 ServiceManager/base.vue 5–27、230–232 的左侧 FolderAdd 和独立刷新，setup.ts 67–71、132–145、199–207 传 typeFlag。首次 fetchInstalled(true)，刷新或变更后令 installedFetched=false 再 fetchInstalled(true)。正在获取时刷新禁用。Java 下 Maven 经 VersionManager/all.vue 6–19、173–184 的标题按钮，位于来源切换之外，在非本地来源也能打开。setupAll.ts 139–179 变更后只标记 maven 本地数据失效，刷新其安装并 finally 结束获取，不切来源。手动刷新才按当前来源分派。local/setup.ts 48–73 本地手动刷新忙时返回，空列表获取，不传 true。
2. 两条路共用 ServiceManager/customPath.vue 2–51、68–131，宽 600、只读有序行，加号追加、文件夹按索引替换、垃圾桶按索引删除。未传 index 与 index 为 0 有区别。无人工输入、额外保存按钮、排序或去重。对 setup[flag].dirs 做深监听，发生变化置 changed，nextTick 回写同一键、调用 appStore.saveConfig() 并清本模块 installedFetched。取消不改变数据。卸载弹窗时只要变过就 callback(true)，外层才触发重扫。即使先加后删回到原数组，changed 也没重置。并非关窗统一提交，也没有等待落盘成功才刷新。
3. src/render/store/app.ts 289–311 序列化 setup 等偏好，发 application:save-preference。src/main/Application.ts 917–926 交给 configManager.setConfig 并同步菜单、托盘、代理与全局配置。src/main/core/IPCHandler.ts 1030–1032 只回执，前端未对单行写入提供失败重试或事务回滚。勿把回执解释为已验证落盘，更不能将其他配置字段当作该面板要改的业务内容。
4. src/render/core/Module/Module.ts 29、114–125、210–305 在获取时快照整个 setup，按模块取安装列表。未就绪时只有传 true 才调 DataDirectoryStartup.ts 9–29 的共享 retryInFlight，完成后可再试。并发在途请求合并，fresh 单独追加一次，普通关窗没有 fresh 标记。60 秒超时解除监听及忙态，旧回包不再应用。普通成功刷新还可能走当前选择与备注清理，并非逐条编辑目录时删备注。ServiceManager/EXT/index.vue 41–45 的删除分支仅 Windows，EXT/store.ts 337–365 的按 bin 子串移除目录不应归给 macOS。
5. 最小正例为 17 个偏好键分别加、换第 0 项、加重复项、删指定项，核变化后关窗前的偏好与失效标记、关窗一轮重扫、重开恢复及传到对应后端的目录。Java 和 Maven 交叉，Maven 另从非本地来源打开。最小反例为取消、空结果、只看即关、先加后删、无效目录、在途关窗、超时后重试与旧回包。检查其他模块、项目许可、项目 .flyenv 与磁盘安装均不被目录操作删除。保留现有数据保护，防止将探测失败误作用户确认移除。


## 项目表单的选择入口

| 消费者和原版行号 | 选择成功的作用 | 最小反例及重试 |
| --- | --- | --- |
| 通用新增和编辑，LanguageProjects/ProjectEdit.vue 38–57、76–106、473–521 | 目录填 path。服务切到文件模式后运行文件打开文件面板，写 runFile 并总是将 path 改为父目录。runFile 观察器仅在原命令为空时填 ./文件名。直接输入运行文件会触发观察器，自动改目录是选择回调。 | 预置命令后选不同目录的文件，命令保留。取消两次面板、取消抽屉不保存。非服务不出现后述仅服务字段。 |
| 通用环境，ProjectEdit.vue 203–211、482–505 | 服务的环境模式设为文件。点击实际只调 chooseRoot('envFile')，第二参数默认 false，所以原版打开目录面板并把目录路径写入 envFile。文本框可以手填文件。 | 独立验目录面板和手填文件。不能根据字段名称假定按钮打开文件，也不能把这个缺陷扩展到专属表单。运行时目录读失败跳过，原版问题单独记录。 |
| 通用配置、日志、PID，ProjectEdit.vue 233–249、282–298、319–339、507–569、571–606 | 这三类都是文件面板。配置、日志逐行加空项、按索引删，选中只写当前行 path，原 name 为空才用 basename。PID 只写 pidPath，不改工作目录。有效表单深拷贝返回。 | 两行同名、替换首行、用户已改名称、取消空结果、PID 取消。未提供可选项不新增阻断。仅选择不创建文件、不清日志、不读写或删除 PID。 |
| RoadRunner/ProjectEdit.vue 315–319、360–418、431–493、504–528 与 RoadRunner/project.ts 24、128–151 | 目录选择与手动路径变化触发探测，按 .rr.yaml、.rr.yml、rr.yaml、rr.yml、rr.json 顺序。新增命中设 existing 并取消受管标志。配置面板只给 existing、php-worker、fileserver，主配置与环境都选文件。选择主配置后提取端口、更新生成值。第 114–117 行加号可独立触发 createConfigFile，保存时也会调用。只有 php-worker 和 fileserver 可生成缺失配置。已有配置只按逻辑改端口及受管 php-worker 命令，再同步到配置列表。 | existing 缺文件不得套模板。custom 与 laravel-octane 不出现主配置选择。取消选择不写，保存链写入失败提示并复位 running 可再保存。加号直接调用不经过此 catch。单验点击加号后取消编辑，文件可能已创建或更新。模板写在 callback 之前，后续停服失败不代表模板已回滚。外部文件风险需单独记录。 |
| SwooleCli/ProjectEdit.vue 322–325、347–465、472–499 | 目录选定后新增按 bin/hyperf.php、artisan、easyswoole、server.php 探测。编辑保留已有预设。native 和 php-script 显示脚本文件选择，仅缺目录时用脚本父目录。环境和多行配置各用文件面板。存在的已知配置按路径去重追加。 | 已有目录不得被选择脚本覆盖，非脚本预设不得套用运行文件回填。已有配置名保留。取消不写，异常后复位。两种专属编辑均锁为服务命令，不显示通用日志和 PID 选择器，仍有项目行日志菜单。 |

通用登记与 SDK 创建应分别覆盖。Flutter 的普通加号仍经过 Project.ts 169–176、271–293。行编辑由 Flutter/Index.vue 16–29 接走，不能把普通编辑器的运行文件等字段认作它的编辑功能。

## 读取、保存、导入、另存和日志

| 消费者 | 文件身份、控件与过滤 | 最小正反例 |
| --- | --- | --- |
| 15 个项目页的配置，LanguageProjects/index.vue 307–313，ConfigViewer.vue 2–23、40–65，Conf/drawer.vue | 75% 无标题抽屉，按 configPath 顺序以 name 为标签、path 为值，初选首项，切换或挂载时检查存在再刷新。原文模式，定位、保存、禁用的默认恢复、加载和另存。fileExt 取整个路径 split('.') 的末段，空值回退 ini。无点的非空路径原样成末段，不能假定总能得扩展名。 | 两项不同扩展名切换，核首项、改动点、Cmd+S、加载和另存筛选跟随文件。空配置列表无入口，默认恢复不能发额外请求，切到缺失文件不能将旧内容写入新目标。 |
| 15 个项目页的环境，LanguageProjects/index.vue 295–298、498–509，config.vue 2–46、57–74 | 入口固定取 join(item.path, '.flyenv')，无须有服务或绑定。75% 抽屉有返回关闭导航与完整路径，直接用 ConfSetup，定位、保存、加载、另存，无默认恢复。fileExt 固定 ps1，macOS 也如此。 | 同项目另配 run envFile 自定义文本、令其与 .flyenv 内容不同，确认环境菜单只操作 .flyenv。缺失时不因点菜单创建或自动启用，另存筛选与配置类型分开。 |
| 仅 Nodejs 的 .npmrc，Nodejs/Index.vue 13、33，Config.vue 2–31、203–264，Conf/index.vue 4–59 | 目标 UserHome/.npmrc，fileExt 为 conf，原文与常用设置双模式，明确隐藏默认恢复。常用表单写入同一编辑值。此页未给 Conf/commonItem 的 isDir 或 isFile 开关配置文件选择。 | 从 Node 项目与全局 npm 配置分别打开，检查互不串文件，原文与表单转换、导入后修改保存、取消另存。未找到 .npmrc 时不能仅打开就创建。 |
| 15 个项目页的日志，LanguageProjects/index.vue 303–306，LogViewer.vue 2–15、38–55，Log/setup.ts 16–129、144–172，Log/tool.vue 3–16 | 75% 无标题，先 BaseDir/module-customer/下的项目 ID 加 -out.log、-error.log，再接 logPath。初选输出。只读整文件，定位、刷新、清空。存在时读完才替换 FileWatcher，变化重读，卸载 close。缺文件工具禁用。macOS 清空写空串，成功清显示并提示，失败报错，不经 Windows 写权限分支。 | 切换两条实际日志及缺失项，追加后核只更新选中项，刷新、清空失败重试并核其他文件不变，关闭后监听归零。源码未在切换到缺失项时显式回收旧监听，迟到读取也无世代判断，须单验。无另存、加载或搜索工具按钮。 |

三种配置编辑共享 Conf/setup.ts。不要将“加载”、保存到原目标、另存新目标与日志清空合并验证。

1. 第 78–128、240–295、343–362 行，缺文件、空路径及 Unix 下 /etc、/private/etc、/opt/local 本身或其子路径禁用。定位走 showItemInFolder，挂载和禁用变化触发读取，Monaco 以 ini 为缺省语言。保存快捷键 CtrlCmd+S，比较编辑值和 config，禁用或相同直接返回。保存成功才更新基准、清改动点和提示。第 134–180 行 800 毫秒重启逻辑另有 module.isService、当前安装、运行及忙态前提，不是重试写文件，也不是按项目 ID 无条件重启。
2. 第 315–336 行加载自选文件，文件面板后先 stat，严格大于 5 × 1024 × 1024 字节提示 fileBigErr，等于可继续，未限制普通文件打开或另存为同一上限。加载后先比较再把 config 改为导入内容并重设编辑器。立即原样保存会因相等跳过，修改后才写原目标。改动点还受模型事件影响。最小样本为导入异文、立即保存核落盘未改、再编辑保存只改原文件，并验取消、上界、超界和重新选择。
3. 第 201–223 行另存默认 apache-custom.conf，过滤器名 Config File，扩展按三种调用者上表传入。properties 为 showHiddenFiles、createDirectory、showOverwriteConfirmation。取消或无路径不写。成功写当前编辑值及提示，不切原目标、不用另存结果更新原基准或清原改动点。正例先编辑后另存再保存，分别比较两处文件。反例取消、拒绝覆盖、无写权限后重新选择，不重放旧写入。
4. src/render/util/NodeFn.ts 280–305、src/main/core/AppNodeFn.ts 610–618、700–763、src/fork/module/Host/UnixHosts.ts 77–88。普通 UTF-8 读失败可回空串，严格读才拒绝。stat 失败路径在访问 stats 前未充分判空。通用 Unix 写禁止系统 hosts，写入只有 true 才成功，其余 reject。macOS 没有 Windows 的 EACCES/EPERM 辅助写入重试。Conf 的保存和另存只接成功回调，没有专用自动重试或失败回滚承诺。手动重试前应验证原文及草稿保留、无虚假成功，不能把读失败当成安全覆盖依据。


## 项目环境和目录许可

- LanguageProjects/setup.ts 6–17 每模块缓存一份对象，首次分别调用 initDirs 与 fetchProject。Project.ts 234–269 的 flyenv-<模块>-projects 分模块保存，读取合并在途请求，失败置 fetched=false 并释放占用，后续可重读。Project.ts 295–318 的 flyenv-projects-dirs 是跨模块的单个 localForage 键，各模块各有内存 allDirs 快照。首次已有列表就会同步允许目录，没列表直接返回，读取失败清内存、返回失败。这里没有每模块独立的 shell 许可文件。扫描偏好 setup[flag].dirs 与此无关。
- 普通新增含两个专属项目编辑器和 Flutter 普通加号。Project.ts 271–293 先准备项目，再等待 setDirEnv 成功才插首行并保存。完整编辑 179–215 先确认停止成功，再替换、保存、异步同步环境，原先运行的再启动，不等待环境同步成功。注意 RoadRunner 在返回编辑结果前可能已写文件。index.vue 579–608 快编只有版本可执行文件改变或模块为 RoadRunner、Swoole CLI 才调用 setDirEnv。普通仅改备注或端口一般不重写 .flyenv。原版用 path 首匹配，重名目录有串项风险。
- Project.ts 347–372、434–485 的 macOS 顺序为检查数据目录，按需同步 RoadRunner 主配置端口，再更新 .flyenv。首次无绑定写空文件，有绑定收集实际存在的 binPath、其 bin 和 sbin，以 zsh 头和包含 #FlyEnv-ID-<id> 的 PATH 导出写入。旧文件 trim 后滤空行和包含该标记的行，保留其他行，按绑定追加导出，系统版本移除自己的导出。原版 Unix 新文件绑定候选全失效时不写，旧文件仍可能删掉旧行。Unix 分支使用普通读取，写异常提示后继续目录阶段。Windows 分支 373–433 有严格读取和无候选失败检查，不能宣称 macOS 已同样实现。
- Project.ts 486–538 追加从未包含的路径，保存目录列表、再读和同步，随后启动 shell 初始化。Tools/ShellInitController.ts 34–96 合并在途初始化、复位终态、重复警告去重。目录同步返回失败或初始化无结果时只移除这次新增的路径、再保存并同步，返回失败。不能据此推断所有异常都会回滚已写 .flyenv 或已经登记的编辑。Project.ts 319–344 删除先确认并成功停止，再删行、保存及移除目录列表中的首个匹配并重同步，没有删除用户目录、原始配置或 .flyenv。共享目录多引用、编辑迁移旧目录、异步跨页回写均应作为风险单验。
- Tool/init.ts 7–42 将 Unix 目录按换行写 dirname(AppDir)/bin/.flyenv.dir，部署 BaseDir/shell/flyenv.sh，macOS 对 .zshrc 处理旧加载行并避免重复 source。static/sh/macOS/fly-env.sh 48–81 规范化绝对目录，在初始化和 chpwd 时精确匹配 PWD，有 .flyenv 才 source。LanguageProject/index.ts 117–149 的服务环境另读 envVarType 指定文本或 envFile，读取失败跳过，保留值中等号并剥首尾引号。Swoole CLI 另按运行时旁 php.ini 和 cacert.pem 补未设置的变量，不推及其他模块。
- 最小正例为不同语言分别登记系统版和绑定版，核三份数据及落盘顺序，重复初始化仅一条加载行，项目目录、相邻目录、子目录分别进入。快编备注、端口、版本和完整编辑各比较 .flyenv、环境文件及 PID。反例为数据目录取消后重试、环境读写失败、目录同步失败、shell 失败、已有允许项、停止失败与同目录多 ID。失败前已完成写入逐个保留证据，不能以最终失败推断没有任何副作用。保持既有信任、文件、PID 和数据保护，原版潜在丢失或误覆盖不是放宽保护的依据。

## 其他独立消费者

1. Nodejs、GoLang、Python 的 CreateProject.vue 第 8 行分别引入 Host/CreateProject 下 nodejs.vue、go/index.vue、python/index.vue。选模板才进入 nodejsCreate.vue、go/create.vue、python/create.vue。macOS 三份是独立实现，均在 21–30、157–172 使用目录面板，loading 或 created 时不再打开。输入使用 :value 而非 v-model，表单实际目录取选择结果。Host/CreateProject/project.ts 32–83 分别存内存 NodeJS、Go、Python 表单。选目录不自动创建工程、登记服务或写扫描偏好。约 179–252 才经确认建终端任务，显式取消等待停止再销毁并复位可重试。卸载在运行期与主动停止分开，完成确认打开原目录。每种模板各验取消选择、重开、在途关闭恢复、显式取消后再做、成功打开正确目录，且不串另两种表单。
2. Nodejs/projects/index.vue 2–16、package.vue 42–58 读取项目目录的 package.json，缺失或解析失败返回空对象。dependencies/index.vue 104–115、167–197 重新读取后按已选项替换 dependencies 与 devDependencies，只更新有可用版本的键，JSON 两空格写回。按钮成功后触发重读，异常结束更新忙态。无共享配置导入、另存面板。验选一项及未选项、缺文件、坏 JSON 和写失败，再检查已变更的更新候选是否能重查。
3. Flutter/General.vue 258–394、497、681–688 中 Pub Tools、Build、分析测试的 Browse 共用一个 projectDir。AndroidToolchain.vue 336、635–664 的项目目录是另一份状态，可独立打开和运行、打包。均走目录面板，页面选择不修改扫描偏好或许可，不因选择就执行 SDK 命令。应验 General 子页共享、Android 隔离、取消保留原值、无目录不执行和再次选择。
4. Flutter/CreateProject.vue 68–76、228–275、330–363、385–400、475–549 的输出目录是目录面板，Firebase 和应用图标各有 android、ios、web、windows、linux、macos 六个文件槽。EditProject.vue 45、220–249、304–305、367–373、452–461、493–548 读取现有项目，路径只读，不提供输出目录替换，重复使用同样六平台的两组文件入口，分别维护字段。与普通登记及模板路径互不替代。Flutter/project.ts 343–391、490–513、577–657 处理图标配置与 Firebase 各平台复制，缺源文件给警告，原版复制允许覆盖。核每种表单独立填两个槽，取消不改其他键，预览不执行，保存失败可再试，保留既有防覆盖保护。
5. Flutter 的 SDK 创建勾选 addToProjects 默认 true，有成功结果且含 projectPath 时先登记为非服务并保存，再异步 setDirEnv，另有 allDirs 未包含便追加、保存和同步的分支。取消勾选不登记。SDK 编辑成功按路径查首项，更新运行时三字段、保存、再异步更新项目环境。失败不应冒报成功。分别核勾选、取消、创建成功后环境失败、同目录两项和再次保存次数，不能套普通登记“环境成功才插入”的时序。

## 历史与断言边界

原版历史 eee73d52 对应两类专属编辑器，d62527fd 对应 Flutter。42dce943 对应新增等待目录就绪与 shell 阶段，f84aed13 涉及文件 IPC 失败终态、严格读取和项目停止检查，96a8f0bf 限制 Unix 通用写入。scripts/renderer-operation-boundaries-test.ts 430–469 能追溯项目环境与目录步骤，scripts/shell-init-test.ts 66–111 核对独立 profile 失败、macOS 范围及幂等。它们无法证明每个原生面板已打开、命中准确文件或每个消费者均能取消与重试。上述逐消费者的最小样本仍需配对窗口状态、实际路径、文件前后内容及调用次数。
