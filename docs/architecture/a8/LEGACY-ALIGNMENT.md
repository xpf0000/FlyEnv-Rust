# A8.0 已安装版本查询调查

原版参照为 FlyEnv master 的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，原版工作树干净。新版起点为 b1120addd7738d4a38a7bac81f7640d8bc43efa9。以下路径如以 src/fork、src/main、src/render 开头，均相对于该原版提交。A7 调度调查主要覆盖许可、指纹与合并，本次从消费者追到每次调用的软件及持久化 owner。

## 从消费者到文件

- src/render/App.vue 初始化可见服务子集，过滤 allService 和 showItem，同时调用每个模块的 fetchInstalled。无可见模块直接结束。Aside/Index.vue 将侧栏状态投影给 tray，tray/store/app.ts 接收展示态。托盘无需为每个条目重新发起扫描。新版按用户激活加载，首个 Nginx 列表与后续切页是应比较的入口。
- src/render/core/Module/Module.ts 将 setup 和模块 ID 交给 app-fork:version。插件走自己的 IPC。重复请求共享等待者，包操作要求 fresh 时等旧查询结束再查。前端 60 秒超时恢复可重试。applyInstalledVersions 过滤被排除的 local7Z，按 path/version 找回原行并保存 run/running。resetCurrentVersion 针对非 PHP，在当前不可用时选首个可用项。Homebrew 升级可要求保留当前项等设置。ServiceManager/setup.ts 读取备注、当前路径和版本，EXT/store.ts 处理 alias。
- src/main/core/IPCHandler.ts 把 UI 的版本批量结果同步到 ServiceVersionManager.updateCache。MCPTools 选 getCachedVersionsBatch、getVersions、getVersionsBatch，MCPContextResolver 也按需取版本。缓存只在主进程内存，空数组在 JS 为真；只读缺失对调用者也返回 []，getCacheKeys 仍可区分。refresh 只刷新目标 keys，未指定目标时使用枚举全集。MCP 安装后 refresh 再 notifyRenderer。本轮不迁移这些消费者，但公共查询需支持它们的访问模式。
- src/fork/module/Version/index.ts 清除每轮 versionDirCache，按 flag 延迟 import 模块。各已提交模块 Promise 失败单独变为 []，成功项回填 typeFlag。循环内的 import 本身不在该 catch 内。src/fork/module/Base/index.ts 处理安装后实际检查 row.bin/row.zip，通用扫描实现在 Fn.ts 导出的 util/Version.ts。ModuleStaticItem 安装任务与标记更新、ModuleHomebrewItem 的 package controller、ModuleMacportsItem 和 ModuleSdkmanItem 的终端操作各有自己的包状态与刷新。不要用版本号推断某个特定静态包已安装。
- versionLocalFetch 在 Unix 从 /、/opt、/opt/local、/usr、自定义目录和 which 返回的实际二进制目录扫描一层，从 AppDir 及匹配 Cellar 的 formula/version 根扫描两层。Windows 使用自定义、where.exe（60 秒）和 AppDir，名称含 .exe。每层优先模块提供的相对位置，再按根、bin、sbin 查找，找到即结束该目录。getSubDirAsync 接受目录及可解析目录链接。versionCheckBin 走 realpath 并检查普通文件，以 realpath 去重。fetchPathByBin向上查找 bin/sbin 决定安装根，其他布局使用父目录。versionSort 按数字分段降序。PATH 默认命中与“由 PATH 扫描发现”的来源含义不同。
- fetchBrewCellarDirs 合并配置、/usr/local、/opt/homebrew、/opt/nanobrew、/opt/nanobrew/prefix、~/.nanobrew、Linux 系统及用户 .linuxbrew 根；另查 which -a brew/nanobrew、已知 brew/nb/nanobrew 命令，按 --cellar、--prefix 和命令路径推导 Cellar，保留存在的目录。versionLocalFetch 筛选含模块 searchName 的 formula。brewInfoJson 属在线包信息，部分模块用 BrewFormula.ts 按收据确认 tap 并拆批重试。portSearch 单独生成在线 port 安装标记。Nginx/Redis 的 /opt/local 由公共扫描覆盖，PHP 才显式调用 versionMacportsFetch 枚举带版本后缀的 FPM。PATH.win.ts 负责系统 PATH 快照、比较与写入，Linux.ts 只判断 DEB；两者不是额外的 Nginx/Redis 候选列表。两模块扫描未发现基于 CPU 架构的版本行过滤。
- Nginx 与 Redis 的 allInstalledVersions 均经 TaskQueue 按 CPU 核数调度命令，使用实际 binary 的 -v，合并 stdout、stderr 并规范 CRLF。Nginx 表达式匹配斜杠后 2–5 段数字，Redis 匹配等号或空白后同样的数字。每模块分别处理 num、enable、error 后排序。原版失败时 version 可为 undefined，而 enable 判断只与 null 比较。新版应验证软件身份和有效输出，保留其他成功行，禁止以失败结果创建可运行安装项。原版这两处未传单命令 timeout，UI 超时本身不能证明 worker 命令已回收。

## 第二层缓存

Worker 的 BinVersionCacheAccess 在 realpath/stat 后取规范路径，路径统一斜杠，Windows 小写，比较 size 和 mtimeMs。客户端 2000 ms 请求超时按 miss 降级；命中值还必须过调用方 validator，loader 失败或无效值不 set。缓存用于已安装探测，不能覆盖实时服务检查。原版未将解析规则写入键，未在读取结果后重验文件。新版保留 A7 的解析器隔离、Unix dev/ino/ctime 和探测后重验。FrankenPHP 返回 version/php/caddy，Composer 与 PureFtpd 可读取文件而非运行 --version；GoLang 等需指纹实际运行的二进制。

主进程 ForkManager 拥有 BinVersionCacheBridge → BinVersionCacheStore → ElectronStoreBinVersionCachePersistence。schemaVersion=1，entry.value 是可序列化值；每项写入增加 revision，重置默认 2000 ms debounce。get/set/flush 等待 ready，flush 单路 save、按快照 revision 清 dirty，期间新增 revision 则循环再写。保存失败保留内存，等待后续 flush 或写入触发重试。ForkManager.destroy 在清理过程中等待 flush；缓存失败不能撤销已完成的安装。新版仅使用自己数据根。

## 专属规则及后续责任

- Node/Node.win 在公共 node[-.exe] 的 -v 结果之外合并 allInstalled 的 FNM/NVM 安装；平台实现与重复项处理不同。Java 非 Windows 查 SDKMAN candidates/java、/Library/Java/JavaVirtualMachines 和 Contents/Home/bin/java，调用 -version。Sdkman 模块的在线候选与本地 Java 发现是两条路径。
- PHP Unix 查 php-fpm 及 MacPorts 的各后缀版本，Windows 入口是 php-cgi.exe。Python Unix 加 MacPorts Framework 版本根、libexec/bin/python 与 bin/python3，并以 path 合并，优先可解析项。GoLang 非 Windows 加入 GVM_ROOT 或 ~/.gvm 下版本目录，从 gofmt 定位 go 探测。以上由各语言模块未来迁移负责，不能作为 Redis 的通用规则。
- Brew、MacPorts、Sdkman 的完整安装管理动作、托盘和 MCP 仅核查输入和刷新边界。原版完整应用启动及真实包管理写操作本次未运行，避免触碰用户应用数据。

## 历史与可复现测试

git log、git log -S、blame 和 git show 的定位记录见 [history](evidence/A8.0/legacy-history.log)。4b7a1747 定义协议，8ed2dafc 建 store，ed81b3b0 加 validator，817241a3 接公共 probe，b437993d/e771c376 扩展专属和文件型 probe，232574ca 检查真正被运行文件和模块自定义目录，53800878 加入“第一次保存等待中新增另一条 entry”断言。9f8dd196 扩展多 Cellar；d3728173 对同名不同 tap 的 PHP 配方作区分。4f02b8aa、9a80af44、a9c8714d 保留升级后用户设置并要求 fresh 请求。

在独立 git archive 下运行原始 tsx 脚本，共用原版已有 node_modules，采用临时 FLYENV_POC_HOME。53800878 版本 suite 退出 0，包含 schema、mtime/size、未到期无保存、flush、并发 revision、IPC 超时、无效值和 Windows 拼写 fixture。043533fa41973ca81e9bb3863a99314fb637bbe3 是删除提交 885e2c2b 之前最后包含该文件的提交，实际退出 1，原因是脚本要求 Application.ts 同行出现 await this.forkManager?.destroy()。断言出现在缓存行为测试之后，是源码结构检查。保留失败，不据此推断缓存读写失败。当前原版两个升级查询/刷新 fixture 均退出 0。原始输出见 [缓存修复](evidence/A8.0/legacy-53800878-cache.log)、[删除前快照](evidence/A8.0/legacy-bin-version-cache-test.log)、[升级刷新](evidence/A8.0/legacy-homebrew-upgrade-refresh-test.log)、[目录查询失败](evidence/A8.0/legacy-homebrew-upgrade-query-failure-test.log)。这些脚本没有运行真实原版 GUI、Windows 或 Linux。当前 release workflow 中的 helper-version-sync 检查 Helper 版本，不是已安装软件探测测试。
