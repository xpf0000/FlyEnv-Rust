# macOS 公共 Homebrew 检测与安装入口独立前审

2026-12-16，brew_pre。原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 工作树干净。FlyEnv-Rust 实现前基线为 `9fdaa1cfe773920b1411f19ea7e3fdbe137b8f50`，已含 OpenSearch 插件。独立提取开始时 HEAD 为 `dd12e27d`，OpenSearch 当时在工作树。先完成提取，再交换主清单。只查源码、历史、测试与既有证据，未编译，未运行任何安装命令。

用户在缺少 Homebrew 的机器进入版本管理并选择 Homebrew。验收要同时看到安装引导和可操作的链接、按钮。另以实际存在但不能调用的可执行文件区分故障页。以原版 `src/render/components/VersionManager` 为下表的 V，`src/render` 为 R，`src/main` 为 M。

| 行为 | 原版依据与验收 |
| --- | --- |
| HBS01 REUSE | V/index.vue、setup.ts、all.vue、setupAll.ts。保留版本卡头、原有来源顺序与选中值、外链、刷新。普通入口有自定义 items 时优先走静态表，有历史来源则使用，否则依次看默认 Static、可用 Homebrew、MacPorts、Homebrew。OpenSearch 的 render/Index.vue 只开放 Homebrew，旧 Static 主动转回。Java/Maven 与 PHP/Composer 的 all.vue 共用 BrewVM，静态专用的 llama.cpp 不出现此入口。 |
| HBS02 ADAPT | M/Application.ts、utils/CheckBrew.ts。启动与重查均按有效环境 which brew 取存在的绝对入口。未找到时清旧 Home 和 Cellar，记下错误，仅用架构默认位置查是否有可提示的 bin，arm 为 /opt/homebrew/bin/brew，Intel 为 /usr/local/Homebrew/bin/brew。有效入口带空格时以同一 bin、无 shell 并发查 --repo 和 --cellar，独立接收并 trim，错误优先取 cellar。复测非默认 PATH、坏链接、默认位置存在但不在 PATH、同次检测一项失败、成功后移除再查。 |
| HBS03 REUSE | V/brew/setup.ts 和 index.vue。envIndex 有效且 Cellar 非空才显示目录，即使 repo 失败仍允许读包。无 Cellar 且同时有 bin 和 error 才显示 brewErrorTips 诊断，保留路径及原错误换行，纯文本渲染，无安装按钮。其余缺失状态显示 noBrewFound。区分读取软件目录失败、升级清单警告、空表及工具不可用。缺包期间不取目录、不自动添加 tap。 |
| HBS04 REUSE | V/brew/index.vue、R/style/index.scss 的 .version-manager 和 .app-html-block、src/lang/{en,zh}/versionmanager.json。卡片 body 零内边距，提示区 p-5，pre 保留换行，蓝色链接 #4096ff。英语先 Homebrew 链接后缺失提示，中文先缺失提示后链接。两种语言均显示官网 https://brew.sh/ 和文档 https://flyenv.com/guide/getting-started.html#macos-1 ，中文文档增加 /zh 前缀，保留勿跳过 Homebrew-Core 的提醒。下方 mt-5 的主按钮用 base.install。点链接只打开相应链接，点按钮不触发父级操作。保留键盘焦点、明暗主题。 |
| HBS05 ADAPT | V/brew/setup.ts::installBrew、Controller.ts。共享 BrewSetup 拥有安装标记、终态与一个 PTY，重复安装和 homebrewUpgrade.busy 均挡住，反向升级、行操作与刷新也不能绕过。开始时先清 installEnd 再设 installing，等视图挂载后加载脚本。主包终端优先，安装终端、缺失/故障、正常表依次互斥。验证双击和另一个模块同时发起操作只产生一个任务。 |
| HBS06 ADAPT | 原版静态资源 static/sh/macOS/brew-install.sh 仅 zh，其他语言用 brew-install-en.sh。公共入口复制到 Cache、chmod 0755，终端在对应目录执行。采用 Rust 可信资源和私有可执行副本，主进程普通用户，限定脚本标识和语言，拒绝调用方脚本、路径、任意命令。两脚本先判断已安装。英文询问 Y/y 后执行官方安装器，中文先选官方或国内脚本，默认国内，再次确认后才进入需权限的步骤。拒绝、已有安装都可正常退出，不能据此显示安装成功。测试用隔离替身，不调用真实安装器或写系统配置。 |
| HBS07 ADAPT | R/util/XTerm.ts、M/core/NodePTY.ts。终端满高满宽、overflow-hidden、p-5，14px、用户代码字体、1.2 行高和主题。交互输入、粘贴、选中时 Ctrl+C 复制、无选中时交给终端、resize、重新聚焦。键入内容走敏感通道，不留监听或密码日志。切走只卸载显示，后台 PTY 继续，回到本模块或另一 Homebrew 页重挂同一会话，恢复已有输出，禁止重复执行。 |
| HBS08 ADAPT | V/{index,all}.vue 与 setup、setupAll。安装中的当前 Homebrew 页脚显示取消。操作结束保留终端，页脚变主按钮确认。取消停止自有进程并释放会话与监听，处理挂载前取消、无执行回包、重复取消、取消期间进程退出、旧回包晚到及应用退出。原 XTerm.stop 可令未完成 send 提前 resolve，旧回包不得把下一任务切换到结束。保留已发生的系统效果，回收失败报真实失败，不能自动重放。 |
| HBS09 ADAPT | 确认后销毁终端、重置状态、BrewSetup.checkBrew 与 reFetch。M/core/IPCHandler.ts 对 app-check-brewport 仅立即应答，异步检查依 M/Application.ts 的全局对象 watch 与 350ms 防抖、R/util/GlobalIPCOn.ts 更新 envIndex。V/brew/setup.ts 监听 checkBrew 从假到真才补取数据。复测成功后当前目录刷新与所有消费者重查、仍缺失、错误后重试、检查未结束切页和晚到状态。原版 send 默认不报告真实退出码且脚本末行打印结束，终端结束和管理器可用必须分别验证。 |
| HBS10 ADAPT | 独立消费者 plugins/{mysql,mariadb}-cluster/render/{Versions.vue,installationsController.ts} 和 fork/packages.ts 使用相同语言脚本、独立的事务身份与清理。两套插件各自 tests/{installations,packages}.test.ts 覆盖同一在途 Promise、拒绝并发包动作、不触发卸载、唯一脚本、语言、空参数与独立清理。可复用这些约束，保留独立 Controller。R/components/AI/Task/HomebrewInstall/index.ts 仅按 Cellar 显示状态。PHP Extension 同名 BrewSetup 是扩展目录。均不得因此自动发起系统安装。 |

## 历史与适配

- 对 V/brew/setup.ts、M/utils/CheckBrew.ts、static/sh/macOS 和 R/util/XTerm.ts 查 git log、全历史 -S，读过 0c3fd689 的语言分流、4f02b8aa 的升级互斥、a9c8714d 的 PATH 和共享终端修复、0304251e 的注释变更、966a44b6 的敏感输入与停止清理。现有 scripts/homebrew-upgrade-query-failure-test.ts 的检测夹具用其他平台环境验证同一入口，移植到 macOS 只沿用其同一 bin、空格、无 shell 与部分失败断言。scripts/homebrew-upgrade-{controller,transport,ui}-test.ts 覆盖相邻操作，不能证明缺失安装链完整。
- 885e2c2b 删除前的 043533fa 中，scripts/xterm-input-cleanup-test.ts 断言键盘输入不进入日志、无应答写不留回调和敏感 key、停止后即使执行没回包也释放。scripts/helper-terminal-pty-test.ts 保留字面输入和真实退出码语义，scripts/brew-info-json-fallback-test.ts 只约束包信息读取。未找到直接覆盖公共缺失页安装全流程的旧脚本。
- 当前 Rust catalog::locate 还查 HOMEBREW_PREFIX 等位置。保留已验证的发现优化时要区分发现文件与 PATH 可执行，禁止把另一安装的 Cellar 当作当前操作目标。原版 makeRepoSafe 是发布检测结果之后独立执行的全局 Git 配置写入，失败只警告。此入口不自动写用户全局信任配置。安装工作交由原集成的包管理器。
- 对照 [原版 OpenSearch 双语窗口](../evidence/macos/original/opensearch-plugin/README.md) 与 [现有视觉复核](opensearch-plugin-visual.md)。缺失页有同态基准。故障、执行、切页恢复和确认尚需隔离实窗补验。限定有效宽度至少 800，重点覆盖公共组件、真实 PTY 与直接消费者，不重复无关模块完整生命周期。

## 主清单复核

已核对[主清单](../modules/brew-setup.md)，采用 HBS01–10 全表，差异处理如下。

- HBS01–04 保留共享来源与提示层级。复用 Rust 的环境缓存及 shellenv 快速路径，仍以当前有效入口的 Cellar 判定可用。找到程序但 Cellar 输出为空且无错误时，原版可能回落到安装页，主清单明确给出路径与诊断，避免重复安装。目录查询失败独立显示，保留可用的旧表。
- HBS05–08 共用包操作准入、终端及生命周期。以嵌入原版固定脚本直接交给 /bin/zsh 替代共享副本，保留 PTY 标准输入供交互，避免由可改写文件决定执行内容。验证应覆盖拒绝确认、取消、恢复、两种语言及关闭后无残留，不执行真实提权或安装。
- HBS09–10 用 Rust 真实重查结果刷新已访问目录，保留独立集群终端与 AI 查询边界。确认前保留输出，重查失败禁止误报成功。按接入范围验证普通版和组合版。

**独立前审通过。** 实现正确性、原生窗口、失败场景及实机结果由后审分别复核。未运行原版或迁移版测试。
