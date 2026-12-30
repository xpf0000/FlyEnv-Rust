# macOS PHP 扩展

基线 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。先对照 [12 张原版实拍](../evidence/macos/original/php-extension/measurements.md)与 PHP/{VersionActions,List,Extends}.vue、Extension/{setup,Loaded/Operation,Homebrew/ExtensionPackage,Macports/setup}.ts、fork/module/{Php/LoadedExtensions,Php/index,Brew/index}.ts。历史 06df2f1e、84a1a1f5、9a80af44、a9c8714d、cbdebb26。原版三项通过见实拍记录。现有监管与私有 ini 保留。禁止自行构建或引入原版 macOS 没有的安装来源。

| ID | 入口与验收 |
|---|---|
| PHE1 | PHP 第 5 项、FPM 第 8 项扩展。80% 右抽屉，55 点标题，左侧整块关闭，遮罩不关。两个右侧按钮嵌套本行 php.ini、定位 php-config --extension-dir。MacPorts 使用带数字后缀的 php-config，缺失或目录查询失败独立显示红色禁用与提示，不影响 Loaded。每次初始 Loaded，优先按活动 BrewCellar 判 Homebrew，其次 MacPorts，再次非系统有 php-config 时原版 Default 空页。无 php-config 的静态包只显示 Loaded。 |
| PHE2 | 仅后端按已验证的 FPM 行、当前受管身份定位配对 CLI 与私有 ini，在 CLI 父目录用独立参数 -c ini -r 执行固定脚本，30 秒超时。合并 get_loaded_extensions() 和 Zend，逐行匹配 FLYENV_LOADED_EXTENSIONS=，忽略启动噪声。拒绝缺标记、非数组、非字符串或空白名。trim、小写去重排序。只读，无开关。验真实两个版本、坏输出和错误退出。 |
| PHE3 | 按 bin 共享不可变快照与在途请求，同版本不同路径隔离，离页重开复用。强刷时已有在途只补一次，不发布旧结果。失败保留旧行与告警，可重试。单向包含搜索，表头搜索 188×26。两列均分，表头和行高 53.2，名称额外内缩 24，绿勾 18。原版 scripts/php-loaded-extensions-test.ts。 |
| PHE4 | Homebrew 只接 shivammathur/extensions，按主次版本发现。先查 tap，缺失时显式确认后才添加。拒绝与失败保留手动重试且不影响 Loaded。扩展目录和来源按 bin 复用，刷新重读目录及当前来源。MacPorts 用 port search --name --line php84- 等，排除 lang www。按目录实际 .so 置顶且保持同组顺序，区别包管理器已装。名称映射 pecl_http、phalcon3/4/5，MacPorts 还处理 tideways_xhprof、postgresql、mysql。来源搜索双向包含。操作列宽 190/150。复制扩展配置，Xdebug 使用 zend_extension 并单独提供模板。 |
| PHE5 | Brew 安装和升级在共享操作中持有互斥直到后处理结束。按用户要求，PHP 扩展安装在同一 PTY 用一条 `brew trust shivammathur/extensions && brew install --formula --verbose <扩展>`，确认框和终端均显示完整命令。信任覆盖该 tap 现有及未来配方，失败不安装、不复制。查询、升级、清理和 MacPorts 不执行信任。安装复制，升级仅在预览时已有 .so 才复制，清理和预览时未装 .so 的升级均不复制。使用 extensions 终端视图，保留旧版选项与失败通知沿用 BU。按 bin 读取 installedOnly 快照，沿用升级清理和精确停服策略。确认 prefix/opt/rack 真实位置在 Cellar/rack 内，递归 .so 末项原子复制至扩展目录，独立报告复制失败，不重放成功的包命令，刷新目录、列表和升级信息。不自动改 ini。核对 homebrew-extension-package-test、homebrew-upgrade-controller-test。 |
| PHE6 | MacPorts 用既有 PTY 安装、跨页重挂、取消、结束确认。仅成功后更新该行 ini，按 extendPre 处理 Xdebug 并刷新。两个包来源的已装删除均确认后移除指定扩展库，不卸载包或改 ini。不得误删外部路径、其他安装或运行映射。 |

### PHE6 实现前复核

复拍原版 [Macports 运行、切源、重挂和确认](../evidence/macos/original/php-extension/measurements.md)。追踪 PHP/Extends.vue、Extension/{setup,Macports/setup}.ts、XTerm.stop、fork/module/Php/index.ts 的 extensionIni 与 unInstallExtends、port-cmd.sh 和 helper-go/utils/whitelist_test.go。复核 59682a0b、ade8411f、238bed95、96a8f0bf。

- 沿用共享受管 PTY，模块、所选 FPM 与包名共同确定任务。界面只重挂，进程树结束、成功后的本地处理和各自刷新完成才释放。处理中抽屉内没有额外状态标题，终端四周 20 点，页脚 69 点。失败保留错误，完成等用户确认，取消等待进程树退出。仅 MacPorts 来源在运行和待确认期间禁用本页刷新。
- 原版取消 YAML 后仍请求 extensionIni，且 fork 自动写入分支把 xdebug.so 和无后缀的 xdebug 比较，生成普通 extension。按前审采用目录中的 extendPre 标记。仅退出 0、未取消且实际目标库存在时更新指定私有 ini，使用文件锁和版本复验。已有设置保留，防重复。Xdebug 自动模板没有复制模板的段头。包成功而库或写入失败要单列错误。沿用 PHB6 的受管 clean、install 和最小权限约束。
- 原版两来源的删除按钮都调用 unInstallExtends。只确认删除当前目录中对应的已识别库，复验目录、包、库文件身份，拒绝链接、切换版本后的失效点击及越界路径。不得执行卸载命令、退出服务、改 ini 或覆盖同名包的其他库。系统目录无写权限时报告真实错误，旧版特权 Helper 未接入。

2026-12-26 PHE5（Rust 793c0b0 含在途修改）。原版 PHP/Extension/Homebrew/setup.ts 与 9a80af44、a9c8714d 没有安装前整仓信任，差异依据是用户指定的依赖信任和 `&&`。macOS arm64 上 `cargo test -p flyenv-application --test php_extensions` 对应测试通过，覆盖信任及安装分别失败、回显、重试与复制。隔离 `tests/ui/verify-php-extensions.py --fpm <8.4.23 的 php-fpm> --screenshots-dir <临时目录>` 通过，验证确认框、终端、重挂、安装和清理。未在系统 Homebrew 实际授信。并测 php_packages 在第 98 行仍要求版本页直接安装前重查冲突，使用 HEAD 的旧夹具也失败，未变更该路径。

2026-12-26 PHE4/PHE5（Rust 793c0b0 含在途修改）。原版 c39c72df 的 Brew/index.ts 未映射 phpredis，ExtensionPackage.ts 保留库文件原名，Homebrew/setup.ts 重读目录后按 soname 精确匹配。按用户反馈补齐 Homebrew 的 phpredis → redis.so，保留公式名、目录判断与已加载列表的独立语义。macOS arm64 上 PHP 8.7 的 php-config --extension-dir 内 redis.so 与 phpredis@8.7/6.3.0_2/redis.so 经 cmp 确认一致。开发窗口修正前仍有安装按钮，修正后直接显示已安装、复制和删除，未重装。运行 `cargo test -p flyenv-php extension_packages` 四项及 `cargo test -p flyenv-application --test php_extensions` 通过。

### 2026-12-26 扩展抽屉提示与 php.ini 开关

原版 c39c72df 的 Homebrew 和 Macports 表提供复制与删除，Loaded 只读。用户明确要求新增开关。对照 Php.win/ExtensionConfig.ts 的全局指令匹配和现有 PHP 文档保存，Rust 793c0b0 在途版本通过当前 bin 的 documentTarget、readConfig、saveConfig 处理版本绑定与修订冲突。有未保存草稿时不覆盖。仅已安装包显示开关，勾选表示文件存在，开关表示全局加载指令，CLI 实际加载仍独立刷新。停用移除匹配的全局项，不删文件或配套配置，不改局部段，不自动重启服务。扩展及上层配置抽屉挂载 MessageLayer modal，关闭提示保留抽屉。

macOS arm64 运行 node --experimental-transform-types tests/architecture/php-extensions.mjs、nsh check、nsh test tests/ui/PhpExtensionTable.test.tsx --target macos（4 项）和隔离 verify-php-extensions.py（PHP 8.4.23）通过。核对复制成功提示在抽屉上方，启用写入 extension=redis.so，停用后文件逐字节还原。真实 PHP 8.7 仅查看开关，不更改用户配置。

### 2026-12-26 安装与启用分列及 Redis 依赖

Rust 793c0b0c 含在途修改，原版 c39c72df。前审对照 06df2f1e、84a1a1f5 和 scripts/php-loaded-extensions-test.ts，保留所选 CLI 读取 PHP 与 Zend 模块、按 bin 强刷和私有 ini-scan。按用户要求把 Homebrew、MacPorts 表的文件勾选和 php.ini 开关分列，未安装不显示开关。沿用当前抽屉保存与刷新生命周期，无新后台任务。

本机 PHP 8.7.0_1 仅写 redis.so 时先报缺 igbinary，补齐后又报缺 msgpack。只在同系列 Homebrew phpredis 的安装收据列出对应 tap 依赖且 opt 库存在时，启用时在 Redis 前写入缺少的加载行。停用移除带专属标记的行，保留手写依赖。不导入全局 conf.d，不在读配置时改写旧 ini。旧配置需关开一次。

macOS arm64 实窗以独立 FLYENV_POC_HOME 复制旧 ini，关闭后再打开 phpredis，切到已加载搜索 redis 见勾选，再关闭与启用前逐字节一致。独立后审首轮指出临时目录初始化失败，改为先初始化再复制后通过。nsh check、PhpExtensionTable.test.tsx（4 项）、node --experimental-transform-types tests/architecture/php-extensions.mjs、cargo test -p flyenv-php --lib（38 通过，4 忽略）、Clippy、check-wire --write --self-test 和 check-architecture 通过。ohmyrust doctor、audit、deps 返回 0。check-migration 仍报 ConfigActionsReview 探针变更。未验证非标准 Cellar、其他 PHP 系列或运行中 FPM 重启。

### 2026-12-26 Homebrew PHP 8.6 Redis 加载路径

Rust 793c0b0c 含在途修改。原版 c39c72df 的复制仍用库文件名，Loaded 保留 84a1a1f5 的真实 CLI 结果。本机 8.6.1 私有 ini 已加载两个依赖，但默认在 lib/php/20261112 查找 redis.so，php-config --extension-dir 则指向 pecl/20261112。依用户报告修正 Homebrew phpredis 开关，显式启用时引用当前安装判定所用目录内的绝对路径，不改全局 extension_dir。保留旧相对行识别、复制及原保存和刷新流程，不在打开时写文件。旧配置关开一次即可更新。

macOS arm64 以临时 FLYENV_POC_HOME 和原 ini 副本实窗复测，关闭再启用后搜索 redis 有勾选，停用后逐字节还原。node --experimental-transform-types tests/architecture/php-extensions.mjs、nsh check 和 check-architecture 通过。未测自定义 Homebrew 前缀及运行中 FPM 重启。

### 2026-12-26 Homebrew 全部扩展使用绝对路径

Rust 793c0b0c 含在途修改，原版 c39c72df。前审核对 Homebrew/setup.ts、ExtensionPackage.ts 与 Rust approval.rs。按用户要求将上一节仅 phpredis 的写入规则扩展到全部 Homebrew 扩展。开关使用当前 PHP 的 php-config 扩展目录和已安装文件名，普通扩展写 extension，Zend 写 zend_extension。修复旧 Xdebug 写法时也使用绝对路径。路径缺失或无法安全写入时保留原文件。保留已配置的相对路径，停用再启用后更新。复制、模板、安装复制库文件、MacPorts 及原保存刷新流程不变。

macOS arm64 上运行 node --experimental-transform-types tests/architecture/php-extensions.mjs，覆盖 pecl_http 映射、空格和分号、旧配置、Zend 与 MacPorts。使用生成的临时配置在 PHP 8.6.1 加载 igbinary、msgpack、redis 成功。nsh check、check-architecture 与 git diff --check 通过。Xdebug 使用隔离测试目录验证写入与还原，未运行真实 Xdebug 二进制。

独立后审未发现阻塞。python3 -B tests/ui/verify-php-extensions.py 使用 PHP 8.4.23 与隔离 Homebrew 夹具完成实窗回归，Xdebug 和 phpredis 开关、复制、升级与清理通过。
