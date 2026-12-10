# Node 已安装运行时与明确选择独立前审

Reviewer visual。行为编号 `node.installed-runtimes`。固定 FlyEnv c39c72d，核对 Nodejs/Module.ts、Index.vue、List.vue、default/fnm/nvm 的 setup、Nodejs/projects、LanguageProjects、叉进程 Node、Node.win、LanguageProject，以及 Redis Commander 和 DbGate 消费者。**批准首段**的真实安装扫描、应用内明确选择和只读运行时查询，可复用 discover/ScanPermit、共享 VersionCache 和版本偏好 provider。应用内选择、原版环境 PATH 当前版本和项目绑定均可不同。

| 原版行为 | 当前子段准入 |
| --- | --- |
| Unix Node.allInstalledVersions 由 versionLocalFetch 在用户 dirs 和已有发现来源找 node，去重，通过队列调用可执行文件 -v，保留错误/enable，最后按版本排序。额外读取 FNM_DIR/node-versions/v*/installation/bin/node 和 NVM_DIR/versions/node/v*/bin/node；旧逻辑会直接相信这些目录名。Windows 查 node.exe，Node.win.allInstalled 的附加列表为空，版本页仅 FlyEnv。 | 普通现存来源、用户目录、FlyEnv AppDir/nodejs/v*/bin，以及 Unix 的 fnm/nvm 应进入同一次受限扫描。按操作系统/env 限定原信任域；fnm 无显式环境变量时原版还尝试 fnm env。目录名用于候选定位，显示和执行授权须以文件身份及真实 -v 为准。测试重名/别名、目录名与版本不符、坏二进制、部分失败、触发并发、刷新/取消、缓存失效。 |
| Node.localVersion('default') 单列 FlyEnv 私有安装，区分本地列表和当前 env/node 链接。Nodejs/default 调用 ServiceActionStore.updatePath，原版会调整环境；fnm/nvm 另有安装与切换逻辑。Nodejs/Index 默认项目页，另有 Service、Version、.npmrc 和新建项目。Node 侧栏开关属于 LanguageProjects，不代表 node 本身是常驻服务器。 | 明确选择可落在 nodePreferences.get/save 的私有偏好，不能把扫描第一项持久化为选择。用户目录/注释等写失败保留旧值，迟到扫描或写入按 session 处理，缺失和替换后的旧 bin 不授权命令。模块注册按真实已接能力显示，PATH、工具安装、项目生命周期分别验收。 |
| RedisCommander/DbGate 从已选节点附近寻找 npm-cli.js 或 npm 并向自己的目录安装依赖。插件读 Node 模块的已安装快照、可触发隐藏模块的冷扫描，失效时选可用运行时，不改变原有偏好。LanguageProject 的 binBin 属于每个项目，启动终端时把其父目录放在该项目环境最前面；Nodejs/projects/scripts 的 npm/yarn/pnpm 与 packageJsonUpdate 是各自操作。Config.vue 指向 UserHome/.npmrc，独立于节点版本。 | 运行时查询可以遵循已验证的明确选择，再采用能运行的安装作为本次消费者候选。调用者不改变导航、选择、全局 npm、项目或系统环境。项目另验显式路径、包管理器、真实命令/退出及工作目录。普通 Node 扫描与版本选择不能据此记为 Commander 已安装、全局包检查/更改、.npmrc 或项目管理已完成。 |

历史追溯使用 2897056a 的 fork 拆分、00e7263f 的 fnm/nvm/FlyEnv 探测与列表改动、36e08db5 的 language 模块注册，以及插件 mysql-cluster 和 mariadb-cluster 的 dbgateNode.test.ts。验证范围限定每个模块实际行为，不能将同提交其他变更计入本段。

**独立实测，macOS arm64。** 仅在临时根内运行固定原版 Node/index.ts 的 localVersion 和 allInstalled，复用两份真实只读 node，MacPorts 22.14.0 和 Homebrew node@22 22.23.3。原版首轮按版本倒序返回两项、current 为空；仅在临时 env/node 建立指向较低版私有 bin 的链接后，原版返回 current=22.14.0。对两个私有 FNM/NVM 布局，原版均返回正确的相对 bin。单测进程只向临时 fork 注入测试的 FNM_DIR/NVM_DIR，无需读取个人工具配置；未运行 npm 或项目脚本。

在同一 pin 的原版仓库运行 node --experimental-transform-types --test plugins/{mysql-cluster,mariadb-cluster}/tests/dbgateNode.test.ts，4/4 通过，覆盖隐蔽模块冷扫描、请求合并、失败可重试、过期选择的可用节点回退且保留设置。node --experimental-transform-types scripts/language-project-ports-test.ts 通过，覆盖独立项目表单、端口、持久化和 PID 契约。新增产品须以自己的真实二进制、隔离数据根与跨进程重开验收。Windows/Linux 真实路径和进程仍待对应平台实测。
