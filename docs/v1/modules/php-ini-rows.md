# macOS PHP 行日志和禁用函数

固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，接续 [PHT5](php-entry.md)。主审读取 PHP/{VersionActions,List,ErrorLog,Logs,DisableFunction,Config}.vue、fork/module/Php/index.ts:207 与 749、render/util/IniParse.ts、Log/setup.ts 和 macOS 模板。复查 03f53646、04e7f0a3、96a8f0bf、41722017 与[原版日志实拍](../evidence/macos/original/php-service/measurements.md)。仅 macOS。

| ID | 范围与验收 |
|---|---|
| PHI1 | PHP 和 FPM 各行 Error Log 用 phpBin 或 path 的独立 ini，实际读取 PHP 段 error_log，其次全局，不以 FPM 日志替代。无设置对应无文件且操作禁用。FPM 独有 FPM Log、Slow Log，分别为 var/log/php-fpm.log、var/log/php-fpm-slow.log。沿用按 bin 哈希的私有目录和当前安装指纹。保留私有日志权限，拒绝通过 ini 任意读取或清空外部文件。原版 IPC 接收路径，适配为 Rust 从对应 ini 解析。 |
| PHI2 | 每个日志 75% 右抽屉，禁点遮罩关闭。存在的空文件和缺失状态区分，重开、轮转、Finder、刷新、清空确认与文件身份、600ms 提示。视图离开清观察，不能提权重试。 |
| PHI3 | 双入口 Disable Functions 为 75% 抽屉，含独立 php.ini 与保存。169 项初始候选，app-php-disablefunctions 用户候选跨版本持久化。已勾按 ini 顺序置顶，含候选外项，其余按候选顺序。搜索 trim 小写双向包含。新建前插，编辑不改序，删除确认。区分大小写，首字符英文字母或下划线，后续可用数字。拒绝空、无效、重复。候选外项不可编辑删除，失败不改候选，改候选不改当前勾选。 |
| PHI4 | 按行实际 ini 读取 PHP 段优先、其次全局 disable_functions，逗号拆分 trim 去空。仅保存时重读，按勾选顺序逗号连接，空值保留指令。更新相应有效指令或在 PHP 段插入，必要时补段。保留其他段、相似键、注释和原换行，避免原版 IniParse.set 宽正则误写。按当前文档身份和 revision 拒绝覆盖并发改动。成功不关抽屉、不触发重启。区分源码编辑的重启策略。旧数据候选迁移随旧数据副本验证。 |
