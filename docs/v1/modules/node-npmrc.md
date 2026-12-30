# macOS NodeJS 用户 .npmrc

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。入口在 src/render/components/Nodejs/{Index,Config}.vue 和 Module.ts，公共 Conf/{index,common,commonItem}.vue、Conf/setup.ts、ConfStore。迁移前 Rust Node 只有项目、服务与本轮新建。node_package.rs 的 user.npmrc 属于受控脚本环境，与这里的用户文件不同。

| ID | 原版行为与验收 |
|---|---|
| NCM1 | 第四标签 .npmrc 在 Version 和 New Project 之间。仅按需打开 Server.UserHome/.npmrc，与所选 Node、项目和环境覆盖无关。存在空文件能编辑，不存在显示原版缺失文案并禁用操作，不能自动创建。系统受限文件禁写，无提权。使用私有 HOME，验普通、缺失、空、链接、并发外改、错误恢复。 |
| NCM2 | Conf 原文与常用切换、模式按 node 保存，草稿共享。底部定位、保存及红点、导入、另存为，隐藏恢复默认、无外链。Cmd+S 与按钮同一路径。未改动不写。原版导入含隐藏项且超过 5 MiB 拒绝，另存为 conf，取消不改，导入只换编辑内容。核实普通保存对运行实例的影响，Node 项目不是独立 node 守护进程。 |
| NCM3 | 常用页无折叠组，响应式 2–5 列共 8 项，每项带提示、启用和下拉选择，禁用时不可选。顺序 registry、disturl、sass_binary_site、phantomjs_cdnurl、chromedriver_cdnurl、operadriver_cdnurl、electron_mirror、electron_builder_binaries_mirror。各含 npm、yarn、tencent、cnpm、taobao、npmMirror、huawei 及原版后缀。空文档也要初始化八项。 |
| NCM4 | 解析启用的等号行、注释和 CRLF，禁用移除、启用恢复或新增，任意原文与常用往返。原版普通项 500ms 防抖，registry 变更立即联动替换已知源并重算。检查未知源、重复键、关闭项重开、多次连续修改和立刻保存。原版未转义的全局正则、未知项与注释被改写和额外等号丢失是风险，迁移只修改目标字段与对应已知镜像，保留凭据和无关行。 |

历史 afb76cb4 已有七源。519fb0a0 扩为 8×7 选择、即时联动及追加，dc4e5407 修正 CRLF、草稿回写和字段刷新，1ef3d3ee 空配置首次常用初始化，ade8411f 切 IPC，70415963 仅局部常量。96a8f0bf 限制 macOS 受保护路径。固定版和历史 scripts 中未找到专用 .npmrc 回归。沿用公共配置的修订冲突保护、受限导入与旧模式恢复。f84aed13 要求明确成功回执，885e2c2b^:scripts/unix-generic-hosts-write-test.ts 81–117 保留普通私有写入及受保护目标拒绝。文档由 Node 独立持有，加载、保存、取消、确认拒绝和失败均释放忙状态，未提交内容不落盘。禁止外发或记录真实配置内容。

独立前审补记。缺失时仍能切模式，禁用四个文件操作。原文 ini，PWS-CONF-STORE.types.node 记忆，提示 600 ms。另存默认 apache-custom.conf，有新建目录和确认覆盖。macOS 导入用新文本作为编辑比较基线。原样保存跳过，修改后写回用户文件。磁盘冲突仍比较原目标修订。无对应运行的 Node 守护实例，不能重启用户项目。最后一项提示复用 electron_mirror。原版空文件八卡均未勾选，内部初值字面 npm，显示 npm。新启用对应原版 npm 选项完整 URL，避免将显示名当源写入。重复键从第一条回填并联改所有生效行，关闭后本次会话记住上次值。
