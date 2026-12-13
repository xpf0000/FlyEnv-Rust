# macOS NodeJS 版本管理

固定 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。查 src/render/components/Nodejs/{Index.vue,List.vue,Module.ts,setup.ts,node.ts,default,fnm,nvm}、ServiceManager、ServiceActionStore、src/fork/module/{Node/index.ts,Tool/path.ts}、EnvSync、XTerm 与 NodePTY。以[34 张真实原版组件截图、尺寸及 IPC](../evidence/macos/original/node-versions/measurements.md)和 ui-reference 公共外壳为准。迁移前已接 Node 扫描、服务、项目、用户配置和新建，版本页未接。沿用已装批量扫描、版本缓存、命令环境、终端监管及有效的 macOS 最小尺寸。

| ID | 行为与验收 |
|---|---|
| NV1 | 第三标签 Version，之后 .npmrc 和 New Project。顶部 FlyEnv、fnm、nvm，右刷新。currentNodeTool 缺省 default，切换记忆，搜索、列表、任务独立。初始并行检查两个管理器，接口失败各自收敛。共同 allVersion 非空结果内存复用并落盘一小时，刷新仅当前本地和对应工具。 |
| NV2 | 原版 nodejs.org/dist/ 解析数字版本，降序且大于 7，arm64 默认段远程大于 15。已装优先，去掉重复，双向包含搜索，可清空。表头与行 59，前三列平分，操作宽 140。当前勾、已装勾、可切换 hover、进度与逐行转圈。已安装版本 hover 黄且提示延迟 600 ms，点击复制导出 PATH 或 fnm/nvm use，成功提示。复制采用真实 vX 路径。 |
| NV3 | FlyEnv 从 AppDir/nodejs/vX/bin/node 取本地。保留历史只读来源，安装及移除受当前应用所有权限制。node-vX-darwin-arm64.tar.xz 预编译包，校验官方摘要。缓存命中、损坏重取、失败清理、按版本互斥与并行、进度和重试。只删除指定受管版本，不能影响运行项目。成功同步并使已装扫描失效。 |
| NV4 | 自管安装首次仅在 env/node 不存在时请命令环境设 PATH。当前勾可取消，其余已装悬停切换。原版写 vX 而部分读取假定 vX/bin，兼容两种布局并回读真实绑定。遵循已有 shell 授权及重试策略，不覆盖用户或其他工具的绑定。落盘后刷新失败分开显示。 |
| NV5 | fnm --version 与 nvm --version 各自探测，缺失显示链接和官方、Homebrew、MacPorts，按可用性禁用。官网安装脚本与包管理器只通过原版集成，显式确认，真实系统变更不在测试中自动执行。fnm ls 取 default，nvm ls 取 default 前列表和别名。保留目录扫描、FNM_DIR、NVM_DIR 与 fnm env --shell zsh 的适用回退，不在每个启动扫描里执行管理器。 |
| NV6 | fnm default、nvm alias default 与两工具的 install、uninstall。终端置空 PREFIX，nvm 加载用户脚本，安装和卸载传代理。运行时禁止同段重复与刷新，切页重挂同一个 PTY，完成后确定才退回列表并刷新，取消先中断并回收。刷新失败不撤销成功。只调用原版管理器，不处理软件编译问题。 |

任务由 Node 模块持有，远端与本地读取独立，管理器分段和每个下载保留所有者、进度及终态。视图销毁释放显示，退出回收。历史 b11a40b9、00c7fd8f、74d73871（#586 忽略 200 中间帧）、00e7263f、c42eb829、55af3804、c7eebce2、88db2fd1、eda10004。59f3ac08、0f40e5e6、6fe1e4df 要求环境失效、profile 分离和失败回执。885e2c2b^:scripts 下 node-tray-issues-test.ts 29–51 核对两工具探测隔离与展示，tool-shell-profiles-test.ts 82–129 覆盖 bash/zsh 同步、偏好、重复、缺失、单侧失败可修复，env-sync-coordinator-test.ts 351 验证 clean，xterm-input-cleanup-test.ts 58–84 覆盖保密和回收。仅实现及执行 macOS 范围。

前审增补。默认段下载时本地刷新不撤销下载。fnm/nvm 在手动刷新、确认与取消时复核工具，兼顾同时安装。检测中不误报缺失，缺失时初始为官方且各自记住来源。三段未装行仍可点击复制，只禁用安装提示和黄字。仅 FlyEnv 当前勾可切换。原版只按版本目录删且不验官方摘要，迁移按受管身份删除并检查发布方摘要。环境设置失败保留已安装版本。管理器安装也传代理，完成立即重检。版本装卸结束立即失效并刷新已装表，确认才刷新本段，切默认无需重扫。原版 NVM_DIR 探测与 UserHome/.nvm 执行可能指向不同实例，迁移对准探测的真实实例。原版 MacPorts 含停用 libuuid 的跨包副作用，不能无提示执行。保留真实退出码和清理回执。
