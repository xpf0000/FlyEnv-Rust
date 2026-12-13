# macOS PHP 扩展

基线 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。先对照 [12 张原版实拍](../evidence/macos/original/php-extension/measurements.md)与 PHP/{VersionActions,List,Extends}.vue、Extension/{setup,Loaded/Operation,Homebrew/ExtensionPackage,Macports/setup}.ts、fork/module/{Php/LoadedExtensions,Php/index,Brew/index}.ts。历史 06df2f1e、84a1a1f5、9a80af44、a9c8714d、cbdebb26。原版三项通过见实拍记录。现有监管与私有 ini 保留。禁止自行构建或引入原版 macOS 没有的安装来源。

| ID | 入口与验收 |
|---|---|
| PHE1 | PHP 第 5 项、FPM 第 8 项扩展。80% 右抽屉，55 点标题，左侧整块关闭，遮罩不关。两个右侧按钮嵌套本行 php.ini、定位 php-config --extension-dir。MacPorts 使用带数字后缀的 php-config，缺失或目录查询失败独立显示红色禁用与提示，不影响 Loaded。每次初始 Loaded，优先按活动 BrewCellar 判 Homebrew，其次 MacPorts，再次非系统有 php-config 时原版 Default 空页。无 php-config 的静态包只显示 Loaded。 |
| PHE2 | 仅后端按已验证的 FPM 行、当前受管身份定位配对 CLI 与私有 ini，在 CLI 父目录用独立参数 -c ini -r 执行固定脚本，30 秒超时。合并 get_loaded_extensions() 和 Zend，逐行匹配 FLYENV_LOADED_EXTENSIONS=，忽略启动噪声。拒绝缺标记、非数组、非字符串或空白名。trim、小写去重排序。只读，无开关。验真实两个版本、坏输出和错误退出。 |
| PHE3 | 按 bin 共享不可变快照与在途请求，同版本不同路径隔离，离页重开复用。强刷时已有在途只补一次，不发布旧结果。失败保留旧行与告警，可重试。单向包含搜索，表头搜索 188×26。两列均分，表头和行高 53.2，名称额外内缩 24，绿勾 18。原版 scripts/php-loaded-extensions-test.ts。 |
| PHE4 | Homebrew 只接 shivammathur/extensions，按主次版本发现。先查 tap，缺失时显式确认后才添加。拒绝与失败保留手动重试且不影响 Loaded。扩展目录和来源按 bin 复用，刷新重读目录及当前来源。MacPorts 用 port search --name --line php84- 等，排除 lang www。按目录实际 .so 置顶且保持同组顺序，区别包管理器已装。名称映射 pecl_http、phalcon3/4/5，MacPorts 还处理 tideways_xhprof、postgresql、mysql。来源搜索双向包含。操作列宽 190/150。复制扩展配置，Xdebug 使用 zend_extension 并单独提供模板。 |
| PHE5 | Brew 安装和升级在共享操作中持有互斥直到后处理结束。安装复制，升级仅在预览时已有 .so 才复制，清理和预览时未装 .so 的升级均不复制。使用 extensions 终端视图，保留旧版选项与失败通知沿用 BU。按 bin 读取 installedOnly 快照，沿用升级清理和精确停服策略。确认 prefix/opt/rack 真实位置在 Cellar/rack 内，递归 .so 末项原子复制至扩展目录，独立报告复制失败，不重放成功的包命令，刷新目录、列表和升级信息。不自动改 ini。核对 homebrew-extension-package-test、homebrew-upgrade-controller-test。 |
| PHE6 | MacPorts 用既有 PTY 安装、跨页重挂、取消、结束确认。仅成功后更新该行 ini，按 extendPre 处理 Xdebug 并刷新。两个包来源的已装删除均确认后移除指定扩展库，不卸载包或改 ini。不得误删外部路径、其他安装或运行映射。 |

### PHE6 实现前复核

复拍原版 [Macports 运行、切源、重挂和确认](../evidence/macos/original/php-extension/measurements.md)。追踪 PHP/Extends.vue、Extension/{setup,Macports/setup}.ts、XTerm.stop、fork/module/Php/index.ts 的 extensionIni 与 unInstallExtends、port-cmd.sh 和 helper-go/utils/whitelist_test.go。复核 59682a0b、ade8411f、238bed95、96a8f0bf。

- 沿用共享受管 PTY，模块、所选 FPM 与包名共同确定任务。界面只重挂，进程树结束、成功后的本地处理和各自刷新完成才释放。处理中抽屉内没有额外状态标题，终端四周 20 点，页脚 69 点。失败保留错误，完成等用户确认，取消等待进程树退出。仅 MacPorts 来源在运行和待确认期间禁用本页刷新。
- 原版取消 YAML 后仍请求 extensionIni，且 fork 自动写入分支把 xdebug.so 和无后缀的 xdebug 比较，生成普通 extension。按前审采用目录中的 extendPre 标记。仅退出 0、未取消且实际目标库存在时更新指定私有 ini，使用文件锁和版本复验。已有设置保留，防重复。Xdebug 自动模板没有复制模板的段头。包成功而库或写入失败要单列错误。沿用 PHB6 的受管 clean、install 和最小权限约束。
- 原版两来源的删除按钮都调用 unInstallExtends。只确认删除当前目录中对应的已识别库，复验目录、包、库文件身份，拒绝链接、切换版本后的失效点击及越界路径。不得执行卸载命令、退出服务、改 ini 或覆盖同名包的其他库。系统目录无写权限时报告真实错误，旧版特权 Helper 未接入。
