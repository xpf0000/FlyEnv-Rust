# NodeJS 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## node.runtime-entry

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/Index.vue)

PARITY module.node node.runtime-entry node.runtime-entry.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 侧栏 NodeJS 进入项目、服务、版本、.npmrc 与新建。隐藏主窗口后经典托盘以 NodeJS 名称启停对应项目，实测目录、环境及 PID。

PARITY module.node node.runtime-entry node.runtime-entry.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 项目开关无须把条目当作运行时守护进程。两个真实项目可绑定不同 Node，进入不同页签未改另一个项目的选择。

## node.runtime-installations

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.node node.runtime-installations node.runtime-installations.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d node-installed 在窗口扫描到 v24.14.0 和 v22.14.0，原选择保留，旧备注可改并在重开后读回。

PARITY module.node node.runtime-installations node.runtime-installations.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 破损偏好时不以空值覆盖，恢复后可重读。窄窗中菜单仍可达，坏行有诊断和备注但没有可用的 PATH 凭据。

## node.installed-runtimes

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Node/index.ts)

PARITY module.node node.installed-runtimes node.installed-runtimes.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d node_installations 在独立进程区分 fnm、nvm、自定义目录和链接目标。路径带 v999 标签的两个安装以实际输出 72.4.1 与 72.3.9 为准。

PARITY module.node node.installed-runtimes node.installed-runtimes.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 重开复用已核验版本。runtime_cache 对两个受控可执行文件更换其中一份后，累计探测次数分别是 2 和 1，未触发管理器安装。

## node.package-manifest

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/projects/package.vue)

PARITY module.node node.package-manifest node.package-manifest.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在项目行菜单打开 package.json，项目路径对应当前登记，脚本在依赖之前。清单顺序与混合内容由 API 和实窗分别复核。

PARITY module.node node.package-manifest node.package-manifest.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缺文件与坏文件显示各自的错误，修复后可重试。没有把另一路径的清单或系统级脚本当成项目内容。

## node.package-scripts

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/projects/scripts/index.vue)

PARITY module.node node.package-scripts node.package-scripts.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d npm 11.9.0、10.9.0，yarn 1.22.22 和 pnpm 10.28.1 在两个绑定项目内执行脚本，回报工作目录、实际 Node 与包管理器。

PARITY module.node node.package-scripts node.package-scripts.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 复挂时进程不变，明确再运行才有新 PID。非零退出可见，陈旧声明被拒。沿用受管 PTY 的参数隔离与回收，不向外部终端注入脚本文本。

## NPD1

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/projects/package.vue)

PARITY module.node NPD1 NPD1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d node-package 的项目菜单进入右侧 package.json 抽屉，脚本和 @example/pkg、example-dev 依赖同处当前项目路径下，关闭后可以再打开。

PARITY module.node NPD1 NPD1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 失败内容不继承上一份文件。另用 node-updates 在阻塞查询中关闭、切到另一个项目，迟到结果没有污染新抽屉。

## NPD2

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/projects/scripts/index.vue)

PARITY module.node NPD2 NPD2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 脚本名与命令按登记顺序读取，点击命令后系统剪贴板读到 node fixtures/check.js。三种运行按钮分别启动相应的真实管理器。

PARITY module.node NPD2 NPD2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 复制动作不修改清单。脚本声明在打开后变化时运行请求被拒，受管会话结束后无遗留安装目录。

## NPD3

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/projects/dependencies/index.vue)

PARITY module.node NPD3 NPD3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 中英文窗口均按 dependencies、devDependencies 顺序显示。只选择有更新的项，部分选中时全选框为 mixed，包名入口使用 npmjs 地址。

PARITY module.node NPD3 NPD3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 相同包名在普通组和开发组的身份分开。禁选项不会进入保存请求，没有生成锁文件或 node_modules。

## NPD4

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Node/index.ts)

PARITY module.node NPD4 NPD4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 原版 npm-check-updates 18.3.1 的隔离探针录得峰值 8 和缺包 8 次请求。Native 用注册表适配，核对绑定目录、项目配置、scope 和版本范围。

PARITY module.node NPD4 NPD4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗加载后自动查询两个目标，手动重试各增一次。闭窗后旧轮次无权写回，独立项目不复用上一份失效建议。未使用用户真实凭据。

## NPD5

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/projects/dependencies/index.vue)

PARITY module.node NPD5 NPD5.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗保存前取消时原文件未动。确认后对照两空格 JSON，选中项改变，未选内容与 lock 原字节保留。

PARITY module.node NPD5 NPD5.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 外部修改导致修订冲突。跨组同名时仅写选中组，避免原版普通组优先导致写入未选字段，保留已有数据保护。

## NPD6

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/projects/dependencies/index.vue)

PARITY module.node NPD6 NPD6.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 阻塞本地元数据请求时检查中控件不可重复操作，结束后允许刷新。保存后显示剩余建议。

PARITY module.node NPD6 NPD6.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 受控失败后保留当前清单，关闭并换项目后旧轮响应不出现在新表。服务器只收到夹具明确列出的请求。

## NCM1

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/Index.vue)

PARITY module.node NCM1 NCM1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 中英文实窗在一次性用户家目录的 .npmrc 往返原文和常用设置，原样保存前后文件 inode 和修改时间保持不变。

PARITY module.node NCM1 NCM1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缺失与空文件单独进入，不读取其他账户配置。没有恢复默认模板操作，旧修订不能替换后来写入的文件。

## NCM2

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Conf/setup.ts)

PARITY module.node NCM2 NCM2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 原文工具栏直接保存及 Cmd+S 均回读磁盘。真实 AppKit 打开导入后用另存生成 apache-custom.conf，比较相同及不同目录内容。

PARITY module.node NCM2 NCM2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 导入和另存取消都不改源。覆盖请求拒绝时保留同名内容，明确接受后才替换。磁盘已更新时表单草稿不会静默覆盖。

## NCM3

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/Config.vue)

PARITY module.node NCM3 NCM3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d node-npmrc 逐项遍历八类注册表及镜像的 56 个组合，实窗检查常用设置每个复选框、名称、开关和下拉可用性。

PARITY module.node NCM3 NCM3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未启用的配置不跟随改写，注释掉的 phantomjs 保留原文。重复键、未知行、行尾空白与行尾注释分别有断言。

## NCM4

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/Config.vue)

PARITY module.node NCM4 NCM4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d registry 选择 taobao 后相应五项显示一致，切回原文看到更新，显式保存前磁盘仍是最初内容。

PARITY module.node NCM4 NCM4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 开关变更后立即保存不等待 500ms 仍正确删除 electron_mirror，重启用能恢复之前选择，不重写其它配置。

## NV1

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/node.ts)

PARITY module.node NV1 NV1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Node 版本页 FlyEnv、fnm、nvm 切换后重开选中 nvm。真实 node.catalog 本轮得到 528 项，控制数据覆盖主版本边界和倒序。

PARITY module.node NV1 NV1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 源内搜索和返回保留状态。未安装的管理器显示安装入口，不因切换工具改变当前 Node 或把 fnm 数据展示到 nvm。

## NV2

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/default/index.vue)

PARITY module.node NV2 NV2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Apple Silicon 的远程表排除 14.21.3，管理器来源仍可见该版本。v20.18.1 过滤后切源再返回，原过滤保持，清空后恢复。

PARITY module.node NV2 NV2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 悬停操作与设为当前分开。node-versions 检查 fnm use、nvm use 和带空格路径的导出命令，复制不执行版本切换。

## NV3

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Node/index.ts)

PARITY module.node NV3 NV3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 官方 tar.xz 校验后发布到 nodejs/v24.14.0，分别运行 node、npm、npx、corepack。重装产生新的身份，按新凭据可以移除。

PARITY module.node NV3 NV3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 22.14.0 取消时 24 仍独立完成。占用发布目录保留 foreign，重复请求返回忙，旧回执或仍绑定环境时拒绝卸载。

## NV4

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/default/setup.ts)

PARITY module.node NV4 NV4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 第一份官方安装后受管链接指向 24.14.0。再装 22.14.0 不抢占，手动切到 22、清除、切回 24，每步都读取目标路径。

PARITY module.node NV4 NV4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 取消卸载保留安装及备注。删除非当前行后 24 的链接仍有效，未写宿主 .bashrc 或 .zshrc。

## NV5

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/fnm/setup.ts)

PARITY module.node NV5 NV5.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d fnm 与 nvm 缺失状态在两种语言切换官方脚本和包来源。官方入口由私有脚本捕获安装目标，另用现有真实管理器读取版本。

PARITY module.node NV5 NV5.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 点击来源本身不启动安装，执行须经用户操作。测试没有在用户机器安装或覆盖任一管理器。

## NV6

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/nvm/setup.ts)

PARITY module.node NV6 NV6.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两个管理器各经过受管终端的安装命令、默认命令、离页返回与取消。node_tools 校验各自的代理、前缀和 nvm 初始化上下文。

PARITY module.node NV6 NV6.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 同一版本的安装脚本在复挂后计数仍为一次。切默认不继承仅装卸时的应用代理，终端关闭后对应任务不继续。

## LCR1

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/new.vue)

PARITY module.node LCR1 LCR1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 独立 Node、Go、Python 创建页和站点创建菜单的搜索与分段选择回放通过，返回语言页保留同一查询。

PARITY module.node LCR1 LCR1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 只切换入口和取消表单不产生站点或项目记录。不同语言不共用创建命令和终端所有权。

## LCR2

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/nodejs.vue)

PARITY module.node LCR2 LCR2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d language-templates 比较原版分组和顺序，Node 13、Go 10、Python 13，默认版本 * 显示 latest，窗口使用两列模板卡片。

PARITY module.node LCR2 LCR2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 大小写和反向子串筛选后清除能找回模板。不是该语言的命令或版本不会混入返回列表。

## LCR3

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/nodejsCreate.vue)

PARITY module.node LCR3 LCR3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 三个入口的创建表单都从真实安装表取得默认运行时和 latest。可选择系统命令，目录操作使用显示隐藏项且允许创建的原生面板。

PARITY module.node LCR3 LCR3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 默认选择不变更全局软件路径。模板中止不增加登记，控制终端检查指定路径和系统 PATH 两种传参。

## LCR4

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/project.ts)

PARITY module.node LCR4 LCR4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d language_create 用真实 PTY 与可计数的本地命令验证各模板，活动会话可按语言重新取得，结束后才有目标目录的打开授权。

PARITY module.node LCR4 LCR4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未完成、不属于本次命令的目录和过期会话不能直接打开。相同语言重入不重复生成，无关终端不随该会话一起回收。

## LCR5

[独立前审](../../../../reviews/language-runtime/node-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Host/CreateProject/version_nodejs.ts)

PARITY module.node LCR5 LCR5.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Node 的 13 个模板用受控 npm 与 npx 核对调用顺序。选定 node pack 时 PATH、npm_config_prefix 和 npm_config_cache 指向隔离目录。

PARITY module.node LCR5 LCR5.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 系统分支保留原有 prefix/cache，创建任务使用应用代理 3999，不采用父环境 3128。未向真实项目下载模板依赖。
