# MongoDB 软件包来源独立前审

Reviewer visual。基线 c39c72d 的 MongoDB/Index.vue、fork/module/Mongodb/index.ts、VersionManager/{index,setup,brew,port,static}、fork/module/Brew/index.ts 和 fork/util/Version.ts。准入 macOS/Linux 的已安装包管理器版本库、可信公式行和受管操作。Windows 专属静态安装另有发布目录、可信下载及 mongosh 生命周期，必须单列交付。[数据库首段](mongodb-pre.md) · [公共来源审查](version-sources-pre.md)

| 原版 | 迁移及验收 |
| --- | --- |
| 正常导航 | MongoDB 传入社区下载官网。没有明确当前版本时进入第二项 Version；Module 的当前选择与安装扫描结果分开。macOS 显示 Homebrew、MacPorts 和官网；Linux 仅 Homebrew；Windows 显示 MongoDB 标题、官网、静态内容。无 Mongo 的 SDKMAN 来源。原始来源由模块会话的选择和已检测的环境决定，切页应保留。 |
| Homebrew 发现 | 首次 Brew 入口用 brew tap 查询是否已有 mongodb/brew；缺少时才添加，原版返回 2 时再取目录，已有时返回 1。brew/setup 另将 mongodbBrewInitiated 写入设置。搜索限定 mongodb-(community 或 enterprise)，可有 @点分数字版本；用 brew info 的 full_name、stable、installed、linked keg 识别实际行。同一个 base 包来自不同 tap 时须保存来源身份。不能把 mongosh、database-tools 或名称近似的第三方条目当作服务器。 |
| MacPorts | 执行 port search --name --line --regex ^mongodb[0-9]*$，还要求描述含 high-performance, schema-free, document-oriented。原版用 /opt/local/bin 或 sbin 的 mongod 粗略检查安装；新版应查每个端口的 installed 与 active 记录，保留失活版与查询失败。安装及卸载前还有清理命令，卸载 --follow-dependents 会影响依赖，实际操作必须明确目标并获得已有任务系统的确认。 |
| 缓存与任务 | 固定模块声明提供可执行策略，UI 不提供 shell 或 tap 地址。复用应用级环境探测、每模块来源缓存、同源请求合并、显式刷新、部分失败可见、卸载监听和退出取消。A 的迟到输出不能写入 B 的列表。真实系统只读；实际写操作用受控子进程/临时前缀验参数、非零退出、重复与重新读回。原版的更新提示、镜像与忽略项、停服务后升级及保留用户设置，比基础安装/卸载更广，不能随目录一并标完。 |
| Windows Static | Base 的静态 Mongo 目录包含 mongodb-<版本>/bin/mongod.exe 和旧的 mongodb-win32-x86_64-windows-<版本>/bin/mongod.exe。下载缓存与安装标记各自判断；原版解压并展开单层目录，另安装 mongosh 2.5.2。Unix 不应暴露这个 Windows 发布表。 |

真实 macOS 只读复查。brew tap 已列 mongodb/brew。原版 search 的相同参数返回八个完整名称，两族各含未版本化和 @7.0、@8.0、@8.3。brew list --formula --versions 显示 mongodb-community 8.2.9、mongodb-community@7.0 7.0.34。该机 brew info --json --formula 明确拒绝未受信任的已有 tap，属于元数据读取失败，不能当作空目录或把 list 的结果充作可安装全目录。不得改用户 brew trust。MacPorts 查询得到 mongodb 6.0.7，installed 明确未安装。原版 homebrew-package-runner-test.ts 和 homebrew-upgrade-admission-test.ts 已在固定源码运行，通过 PTY 参数/退出和准入断言。历史 a9c8714d、d57ffddf、4f02b8aa、d3728173 对应共享终端、明确升级授权/保留设置以及 tap 身份；defd79ab 记录扫描优化。
