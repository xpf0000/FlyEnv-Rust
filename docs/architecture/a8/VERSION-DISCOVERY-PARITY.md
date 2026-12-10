# 版本查询行为矩阵

A7 当时表现列保留 A8.0 调查基线，最后三列随各阶段验证更新。原版缩写 C 指 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c；表中相对原版的 util 指 src/fork/util，module 指 src/fork/module，main 指 src/main/core，render 指 src/render。验证列只标已实际运行的新版证据或已明确注明的原版断言；原版源码与原版 fixture 不能代替新版验收。扫描来源与探测命令互相独立。macOS 以外的实机结论均待验证。

|行为 ID|原版 SHA/路径/符号|调用链与效果|平台/模块|历史/测试|A7 当时表现|策略|新版位置|回归证据|行为状态|验证状态|
|---|---|---|---|---|---|---|---|---|---|---|
|D01|C util/Version.versionLocalFetch|custom → root/bin/sbin + 一层子目录|NG/RD|c1a4f9a7|NG 支持，RD 仅直接路径|ADAPT 公共候选枚举|platform/discovery.rs 与模块扫描|NG/RD 自定义嵌套，fixtures.log|ADAPTED|FIXTURE_VERIFIED macOS|
|D02|C versionLocalFetch、Dir.getSubDirAsync|AppDir 两层、系统目录一层、真实目录链接|Unix，管理目录跨平台|5a045ef0|NG 有部分固定位置，RD 无管理目录|ADAPT 深度和循环检查|platform/discovery.rs 与模块扫描|FlyEnv 两层与目录链接，fixtures.log|ADAPTED|FIXTURE_VERIFIED macOS|
|D03|C fetchBrewCellarDirs|brew/nanobrew → --cellar/--prefix/推导 + 备用根 → formula/version|macOS/Linux NG/RD|9f8dd196|NG 有部分动态根；RD 无|ADAPT 共用枚举|platform/discovery.rs 与模块扫描|真实 brew、备用 cellar fixture|ADAPTED|OS_VERIFIED macOS|
|D04|C versionLocalFetch、portinfo|/opt/local 属安装发现；port 在线标记按软件核验|macOS NG/RD|原版 portSearch|NG 有常规根，RD 缺失|ADAPT|platform/discovery.rs 与模块扫描|MacPorts 固定目录，仅源码核对|ADAPTED|NOT_RUN（已查源码，缺 MacPorts 安装样本）|
|D05|C versionLocalFetch、Fn.fetchPathByBin|which/where → 真实文件，首个 PATH 与安装根|跨平台 NG/RD|fa00b796|NG 有 canonical 与 PATH 判断，RD 将所有 PATH 行标为当前|ADAPT|platform/discovery.rs 与模块扫描|PATH 首项删除后切换，fixtures.log|ADAPTED|FIXTURE_VERIFIED macOS|
|D06|C util/Version.versionCheckBin、versionFilterSame|重复真实路径一次；坏链接/非文件排除|跨平台 NG/RD|232574ca|均 canonicalize + is_file|REUSE|platform/discovery.rs 与模块扫描|目录链接与坏链接 fixture|ADAPTED|FIXTURE_VERIFIED macOS|
|D07|C module/Nginx.allInstalledVersions|实际 -v，stderr/stdout，斜杠后数字|NG|817241a3|NG 严格检查 nginx/ 和退出成功|ADAPT 防误认|platform/discovery.rs 与模块扫描|真实 nginx / OpenResty 输出 fixture|ADAPTED|OS_VERIFIED macOS|
|D08|C module/Redis.allInstalledVersions|实际 -v，解析数字|RD|817241a3|用 --version，需同时限定解析结果|ADAPT 模块解析|platform/discovery.rs 与模块扫描|真实 redis -v、坏 v= fixture|ADAPTED|OS_VERIFIED macOS|
|D09|C util/Version.versionSort|分段数字降序|NG/RD|versionFixed|RD 按发现顺序|ADAPT 公共比较器|platform/discovery.rs 与模块扫描|70.10.1 > 70.9.1 fixture|ADAPTED|FIXTURE_VERIFIED macOS|
|D10|C render/core/Module/Module.applyInstalledVersions、resetCurrentVersion|保留原行、已选版本及运行态；失去选择时按条件选择有效项|NG/RD|a9c8714d|已存在 controller 和配置；退化验证待跑|ADAPT|core/Module|原版升级 fixture、InstalledProbe 独立选择与 [Nginx 安装后选择、重启及手动刷新](evidence/A8.5/python3-scripts-verify-workflow.py---screenshots-dir-SCREENSHOTS-run2.log)|ADAPTED|OS_VERIFIED macOS Nginx；Redis 见独立控制器测试|
|D11|C render/components/ServiceManager/setup、EXT/store|备注/alias 与路径关联；刷新不修改用户配置|NG/RD|4f02b8aa|NG 只读旧 wrapper，RD alias 空|ADAPT|platform/discovery.rs 与模块扫描|Redis wrapper fixture；Nginx GUI 保存备注后刷新并核对磁盘路径|ADAPTED|OS_VERIFIED macOS Nginx；Redis alias FIXTURE_VERIFIED|
|L01|C main/ServiceVersionManager.getCachedVersionsBatch|get-only 零 fork；已扫描空/未查可用 cache keys 判断|多模块|5e0463d9|TS controller 保存本页；Rust 公共 owner 缺|ADAPT 显式状态|registry::Entry.lists|A8.2/lists.log、scheduling.log|ADAPTED|FIXTURE_VERIFIED macOS arm64|
|L02|C getVersions、getVersionsBatch|遗漏 flags 批查、命中直接返回|多模块|5e0463d9|只有 scan route|ADAPT|InstalledQuery::run|A8.2/lists.log、scheduling.log|ADAPTED|FIXTURE_VERIFIED macOS arm64|
|L03|C module/Version.allInstalledVersions|批次内单模块失败隔离|多模块|5e0463d9|无公共批查|ADAPT 错误保留未知/旧列表|InstalledQuery 独立结果|A8.2/lists.log、scheduling.log|ADAPTED|FIXTURE_VERIFIED macOS arm64|
|L04|C render/core/Module/Module.fetchInstalled|同模块合并，fresh 等先前查询结束再扫描|UI|9a80af44、a9c8714d|UI scanQueue/freshQueue 可复用；其他消费者未共享|ADAPT|ListCache::query 和 UI controller|A8.2/lists.log、scheduling.log|ADAPTED|FIXTURE_VERIFIED macOS arm64|
|L05|C module/Base、render/core/Module/ModuleStaticItem|安装、卸载完成 → 静态标记与已安装列表各自重新查|NG|a9c8714d|包任务/刷新已分离，原生缓存失效待接入|ADAPT|Nginx transfer revision、ModuleStaticItem|A8.2/lists.log、scheduling.log；A8.5 Nginx 实包安装及卸载、GUI 安装标记|ADAPTED|OS_VERIFIED macOS arm64|
|L06|C render/App.vue、main/MCPTools|启动按显示模块扫描；MCP 选择只读或按需|所有|A7 scheduling|激活时加载，避免预扫 64 模块|ADAPT|lazy activation / load|A8.2/lists.log、scheduling.log|ADAPTED|FIXTURE_VERIFIED macOS arm64|
|P01|C util/BinVersionCache.getBinVersionFingerprint|realpath、size、mtime、Windows 小写|两模块|ed81b3b0|Unix 加 inode/ctime 等，仅内存|REUSE 更强指纹|platform/version_cache.rs、AppContext|[A8.3 测试及原始数据](GATE-A8.3.md)|SUPERSEDED|OS_VERIFIED macOS；Windows NOT_RUN|
|P02|C util/BinVersionCache.run|缓存命中验证结构，失败不写；跨模块专属结果可带复合字段|跨模块|b437993d、e771c376|缓存字符串，按规则和文件区分；需持久验证值和类型|ADAPT|platform/version_cache.rs、AppContext|[A8.3 测试及原始数据](GATE-A8.3.md)|ADAPTED|FIXTURE_VERIFIED macOS|
|P03|C main/BinVersionCachePersistence.load/save|schema/ready；重启读取原值跳过探测|两模块|8ed2dafc|进程结束后内存消失|ADAPT 数据根内原子存储|platform/version_cache.rs、AppContext|[A8.3 测试及原始数据](GATE-A8.3.md)|ADAPTED|OS_VERIFIED macOS；Windows NOT_RUN|
|P04|C main/BinVersionCacheStore.flush|debounce 2s，save 期间新增 revision，失败保留 dirty|两模块|53800878|无落盘|ADAPT|platform/version_cache.rs、AppContext|[A8.3 测试及原始数据](GATE-A8.3.md)|ADAPTED|FIXTURE_VERIFIED macOS|
|P05|C main/ForkManager.destroy|正常退出收取 flush|两模块|53800878|Admission 排空，缺少缓存 flush|ADAPT|platform/version_cache.rs、AppContext|[A8.3 测试及原始数据](GATE-A8.3.md)|ADAPTED|OS_VERIFIED macOS；Windows NOT_RUN|
|T01|C fork/TaskQueue、render/core/Module.fetchInstalled|限制并行并向界面结算超时|两模块|fa00b796|2 许可、30s 扫描与定长外部命令，剩余预算未传递|ADAPT|application/installed.rs、platform/scan.rs、discovery.rs 与两个模块|A8.4 实际双模块查询与命令组回收|ADAPTED|OS_VERIFIED macOS|
|X01|C module/Node、Node.win.allInstalledVersions|补 FNM/NVM 本地版本再去重|Node|平台分支|无 Node provider|DEFERRED Node 迁移|未来 Node|源码|DEFERRED|NOT_RUN|
|X02|C module/Java.allInstalledVersions|SDKMAN、macOS bundle、java -version|Java|38783b11|无 Java provider|DEFERRED Java 迁移|未来 Java|源码|DEFERRED|NOT_RUN|
|X03|C module/Php、Php.win|MacPorts 多 FPM／Windows CGI|PHP|d3728173|无 PHP provider|DEFERRED PHP 迁移|未来 PHP|源码|DEFERRED|NOT_RUN|
|X04|C module/Python.allInstalledVersions|Framework 根、多个 bin 布局、安装根合并|Python|当前源码|无 Python provider|DEFERRED Python 迁移|未来 Python|源码|DEFERRED|NOT_RUN|
|X05|C module/GoLang.allInstalledVersions|GVM、gofmt → 实际 go 指纹|Go|232574ca|无 Go provider|DEFERRED Go 迁移|未来 Go|源码|DEFERRED|NOT_RUN|

NG 表示 Nginx，RD 表示 Redis opt-in。A8.0 中的 MISSING 为后续验收的输入。原版回归日志和平台限制见 [原版调查](LEGACY-ALIGNMENT.md)。
