# CLIProxyAPI 独立前置审查 · macOS

只读依据 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，删除脚本前 043533fa。未看迁移实现及主清单，未启动程序、操作账号、联网或验证实际效果。下列为应验项。

- CPA1 注册。src/render/components/CliProxyAPI/Module.ts、aside.vue、core/ASide.ts、core/type.ts 及 fork/BaseManager.ts、module/Version/index.ts。ai 分组，asideIndex 1，cliproxyapi 标识，CLIProxyAPI 显名，服务和托盘。侧栏 SVG 28 内边距 3、run 高亮、选中路由 /cliproxyapi、隐藏配置。开关阻止跳页，匹配当前 path+version，初始化、任一忙、待选择、待安装分别提示。覆盖可见模块组启停、非交互自启和托盘同步。89f834c4 切 ServiceSwitch。043533fa:scripts/ai-coding-group-test.ts 明确断言 ai。
- CPA2 布局和入口。Index.vue → core/Module.ts，默认服务，未选当前版本时 checkVersion 进入版本管理（76efe62c），有当前时按模块保留会话 tab。顺序服务、版本管理、配置文件、环境变量、日志，按选中挂载。按 style/index.scss 226–362 和 light/dark.scss 转 soft-index-panel main-right-panel、mt-3 分段、main-block。主区内边距 8/14/0，分段间距 2、内边距 4、圆角 8，按钮高 28、字 12、内边距 4/12，选中主题底白字，内容 padding 20/8/20/0，卡头 14/12，配置体 8。验中英明暗、hover/禁用、原版最小宽及常规宽同状态。
- CPA3 扫描。fork/module/CliProxyAPI/index.ts allInstalledVersions 与 Fn。macOS 按 cliproxyapi 目录和自定义 dirs 同扫 cli-proxy-api、cliproxyapi，去重后队列执行 --help，匹配 Version: 后 2–5 段数值，num 取修正规范版前两段拼接，失败保留 error 并禁用，公共排序。测双命名、软链重复、空格路径、异常帮助、换版本、刷新与缓存。
- CPA4 ServiceManager/index.vue 共用自定义目录、刷新、版本选择、路径打开/异常、备注、PATH、忙态、启动/停止/重启。专属 tool-left 在任一已安装版本 run 时出现（区别于当前版本开关），http.svg 20×20、ml-[10px]、#01cc74、点击阻止冒泡（38347f3f）。每次点击再读 BaseDir/cliproxyapi/config.yaml 顶层 port，文件或值缺失回退 8317，外开 http://127.0.0.1:<port>/management.html，忽略 host 和 TLS。验非当前运行、端口修改、注释/嵌套、非法输入安全处理和停后消失。
- CPA5 VersionManager/index.vue 版本来源 Static、Homebrew（brewInfoJson 的 cliproxyapi），禁 MacPorts，链接 https://github.com/router-for-me/CLIProxyAPI/releases 。_fetchOnlineVersion('cliproxyapi')，CLIProxyAPI-<v>，Cache/cliproxyapi-<v>.tgz，AppDir/cliproxyapi/<v>/cli-proxy-api，分别检测已下载、已安装。公共安装后 macOS binXattrFix（416f6c7b）。验来源切换、刷新、下载缓存与失败、安装/卸载和重扫、跨页任务，复用公共包管理器，不自行构建。
- CPA6 Config.vue、Env.vue 打开时本页文件缺失才 initConfig 后刷新，启动前必调。BaseDir/cliproxyapi 下缺 config.yaml 时按 Lang === 'zh' 复制 static/tmpl/cliproxyapi.zh.yaml，否则 cliproxyapi.yaml，同写 config.default.yaml 并报告初始化开始/成功。已有配置单缺 default 不补。独立缺 cliproxyapi.env 时写 fork 中 Git、PostgreSQL、对象存储三组完整注释样例。验不同先后顺序、重入、切语言不覆盖已有主配置与 env、失败传播。真实验证隔离 HOME 与 auth-dir，模板 auth-dir 指向用户家目录。
- CPA7 Conf/index.vue、setup.ts。纯文件无常用设置，yaml/yaml 与 env/ini。配置默认内容来自当前语言模板，环境页默认按钮显示但禁用。帮助分别 https://help.router-for.me/configuration/basic.html 与 https://help.router-for.me/configuration/storage/git.html 。验打开、脏点、快捷保存、恢复默认草稿、加载/另存自定义、取消、文件不可用禁用。变更写入成功才按当前服务运行状态延迟约 800ms 重启，忙/停不重启，重试有界、期间再保存需跟进。原版 getDefault 更新 config 后 saveConfig 有等值短路风险，验实际落盘。
- CPA8 环境解析。ba2e0d70 引入 env 并切 serviceStartSpawn。整行 trim、忽略空和 # 开头、首个等号位置须大于零，左右不再 trim，余下等号/空值/行尾注释/引号照留，重复末项胜，覆盖同步环境，不经 shell。验 CRLF、多等号、空值及无效行，合成数据避免凭证进入诊断。
- CPA9 生命周期。fork/util/ServiceStart.ts、module/Base/index.ts。选定 bin 加独立参数 -config 和绝对配置路径，cwd 默认 bin 所在目录，cliproxyapi/cliproxyapi.pid，启动清旧 PID，等待 500ms，双日志追加。原版进程关键字 cli-proxy-api，迁移保留受管进程身份和监管。验错误早退、旧 PID、重启、停后回收及无关进程不受影响。043533fa:scripts/service-spawn-smoke.ts 登记版本 6.9.45，断言启动 3 秒后 PID 活、无新增 start-*.sh、停止后每 500ms 最多 20 次确认退出。
- CPA10 Logs.vue、Log/index.vue、tool.vue。module-config > app-base-el-card，卡头日志/错误日志分段默认 out，铺满主体、底部打开/刷新/清空。当前版本 trim 去空格，cliproxyapi-<v>-start-{out,error}.log，未选路径空。验换版、切流、缺文件禁用、清空只影响当前文件、离页清理。
- CPA11 公共对外契约。c9264299 修正 getLogFiles 仅返回给定版本 start-out、start-error，无版本空数组，避免枚举目录；getConfigFiles 无版本依赖，顺序 config、config.default、env。main/core/mcpToolMetadata.ts 列入生命周期、查询、安装。验注册和公共接口文件映射一致，未接公共宿主项单列未验。

## 冻结后核差

对照 main.md 六条依序覆盖 CPA1–2、CPA3–4、CPA5、CPA6–7、CPA8–9、CPA10–11。无额外独立页面或安装源遗漏。主清单明确指纹缓存、冲突处理、494c7bfa 语言同步、真实验证限现有二进制及隔离回环，均纳入。补充以下验收细节，以本文 CPA 条目为准。

1. CPA1–4 验侧栏按当前 path+version，管理图标按任一 run。覆盖开关禁用原因与点击不跳页、无当前版跳版本管理、备注和 PATH、重新读取顶层端口。原版 num 拼接前两段，公共模型有差异时核实排序和显示。
2. CPA6–7 环境页默认按钮可见但禁用，配置页恢复后验证真正保存。验有变更且写成功时当前运行服务才延迟重启及重试。模板 auth-dir 要隔离。
3. CPA8–9 排除等号在首位的行，保留空值和内联注释。默认工作目录为可执行文件父目录，双流追加，旧 PID 不得误报。监管差异须记录。补验 3 秒存活、无新增启动脚本、停止后约 10 秒内退出，缺真实二进制时留待验。
4. CPA10–11 切版本与清空互不串流，生命周期/查询/安装三个公共能力和文件名顺序分别核查。公共能力待验项不可据声明直接判通过。

此核差只比较两份清单，未作实现及视觉验收。
