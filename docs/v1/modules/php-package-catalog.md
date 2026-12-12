# PHP 系统包目录与变更

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。先对照 [14 张实拍](../evidence/macos/original/php-catalog/measurements.md)、[PHT6](php-entry.md) 和 [BU1–8](homebrew-upgrade.md)。主审读取 fork/module/Php/index.ts:718–747、fork/util/Version.ts、BrewFormula.ts、VersionManager/{setup,brew/setup,brew/FormulaConflict,port/setup}.ts、macOS port-cmd 两脚本，对比 MongoDB 的必选 tap 和 Python 的伴随包。历史 d3728173、b25a5312 和 043533fa 的 brew-formula-conflict、brew-formula-tap-installed、brew-info-json-fallback 测试（885e2c2b 删除）。仅 macOS，按下表适配。

| ID | 行为与回归 |
|---|---|
| PHB1 | PHP 与 PHP-FPM 的 Version 共用本次会话 LibUse.php 和目录。默认 Static，按原版顺序展示 Homebrew、MacPorts、官网。顶栏选择独立。首次加载合并，显式刷新重查，退出后同时重新发现本模块安装及来源，跨页任务保留，全局 PTY 恢复、未知与取消见 BU7–8。 |
| PHB2 | 初次空目录未设置 phpBrewInitiated 时请求 shivammathur/php，同时立即读取基本列表。回调含错误均记录尝试，新增返回 2 才重读，原版并发读取中 fetchData 会跳过，适配为等旧查询结束再查。保留明确确认和持久化边界，不自动修改本机 tap。缺 tap 仍能读 Core，拒绝与失败可手动重试。 |
| PHB3 | 固定 php 和 shivammathur/php/php，另查两族 @数字点 变体。仅允许 Core 与声明的 tap。查 info 前把裸名补成 homebrew/core/，按 tap 与 full_name 去重，输出保留 full_name，稳定版本数值降序。按选中绝对 brew 的参数数组执行，搜索失败仍查固定项，批量失败逐个回退，部分失败保留好行，升级只读已安装。 |
| PHB4 | 仅已装时单次解析活动 brew Cellar。按 linked_keg、同 rack 的 opt 真实目标、所有已装版本优先级读取 INSTALL_RECEIPT.json 来源。可识别且均不符才排除，缺失或损坏无可用来源时保留原始安装状态。禁止越界读取。相同末段不同全名，仅未装行显示黄色来源提示与禁用安装，库名保留命令复制。提交在后端复验冲突，升级沿用较严身份检查和跨系列警告。 |
| PHB5 | MacPorts 限 php 加可选数字、lang www 和 PHP: Hypertext Preprocessor。安装标记看 /opt/local/bin/包名 是否存在，不比较版本。数字降序，四列，绿勾，不显示 active 说明。命令依次含主包、-fpm、-mysql、-apache2handler、-iconv。clean 后 install 或 uninstall --follow-dependents。仅 php52–56 安装按包传原版 configure.compiler=macports-clang-10。 |
| PHB6 | 区分复制命令和实际执行。复制用 brew 或 sudo port 的原版文本。执行使用已确认的绝对管理器与受管 PTY，自定义测试前缀无提权，沿用既有代理与最小权限边界。原版 sudo 脚本还会按架构先强制停用无关 libuuid，复制文本不含此步骤。保留已有不额外改动其他系统包、失败即停的实现，不创建 0777 脚本，不自行构建。复测升降序、同名来源变化、失效旧行、失败退出、跨入口刷新与命令参数。 |
