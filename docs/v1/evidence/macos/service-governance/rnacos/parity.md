# R-Nacos 双向核对

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。修订 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 是起点，执行对象是本轮未提交工作区。见[复现条件](../README.md)和[前审范围](../../../../reviews/governance-pre.md)。

## rnacos.navigation · G1–G3、R1 侧栏与服务页

原版要求为 R-Nacos 图标无内距，四页，运行时显示网页，日志内二级切换，服务七列与两项菜单。
当前行为为 R-Nacos 图标无内距，四页，运行时显示网页，日志内二级切换，服务七列与两项菜单。沿用项目统一的居中 20 点图标和 32 点点击框。

PARITY module.rnacos rnacos.navigation rnacos.navigation.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f R-Nacos 的 27 对整窗包含服务、空表、运行、来源、配置和日志。七列表和两项菜单逐一对照。宽形标志无填充。日志在卡头内切换，运行时带网页按钮。

PARITY module.rnacos rnacos.navigation rnacos.navigation.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 检查服务表头、首行和错误行，再从运行回到停止。版本文字无选择动作，行菜单没有额外删除或克隆项。959 点收起，960 点展开并保留组内距，961 点取消内距。

## rnacos.discovery · G2、G4、R1 已装与缓存

原版要求为 Cellar 查 r-nacos，运行 rnacos --version，识别大小写和可选 v，失败可重试。
当前行为为 Cellar 查 r-nacos，运行 rnacos --version，识别大小写和可选 v，失败可重试。正式扫描将程序身份与缓存关联，别名与 PATH 使用原生受管文件。

PARITY module.rnacos rnacos.discovery rnacos.discovery.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 同一安装根的 rnacos --version 首扫只探测两个有效程序和一个异常程序各一次。重开只重试异常程序，修好并再重开后三个均命中缓存。

PARITY module.rnacos rnacos.discovery rnacos.discovery.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 移除过期偏好后首个可用版本为 0.8.6，没有选中 0.7.10 或失效副本。备注及 localrnacos 经重开保留，可从 Bash 和 Zsh 解析并独立撤销。

## rnacos.sources · G5–G6、R1 Static 和卸载

原版要求为 以 r-nacos 查目录，rnacos-V.tgz 解至 rnacos/V/rnacos，显示 R-Nacos-V，macOS 处理隔离属性。
当前行为为 以 r-nacos 查目录，rnacos-V.tgz 解至 rnacos/V/rnacos，显示 R-Nacos-V，macOS 流式解压新建可执行文件，不继承缓存包的扩展属性。沿用受信来源、解压边界、程序身份和受管卸载凭据。外部安装不能据目录名物理删除。

PARITY module.rnacos rnacos.sources rnacos.sources.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 原版目录键 r-nacos 得到 4 行。归档 rnacos-0.8.10.tgz 按正式入口发布 app/rnacos/0.8.10/rnacos，首次选择的文件是 server/rnacos/rnacos.env。损坏包重取后的 SHA-256 为 2b54f4e4820738b9075b83f0d2671f92dca29087a41a98e155d02cd88e5221fd。

PARITY module.rnacos rnacos.sources rnacos.sources.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 重复目录查询未改缓存时间。取消保留完整归档并清除暂存，替换程序或删除确认不符不移除安装。核对传输调用，没有为成功路径新增摘要清单请求。

## rnacos.packages · G7、R1 Homebrew

原版要求为 列出 tap，缺失先加 r-nacos/r-nacos，再查 r-nacos，错误沿查询传播，无 MacPorts。
当前行为为 列出 tap，缺失先加 r-nacos/r-nacos，再查 r-nacos，错误沿查询传播，无 MacPorts。沿用第三方 tap 和管理器授权，拒绝时不执行写入。

PARITY module.rnacos rnacos.packages rnacos.packages.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 初次缺少 r-nacos/r-nacos 时先查 tap，确认后只写一次，再查 r-nacos 并按行安装。重进 PTY 仍能看到原任务。

PARITY module.rnacos rnacos.packages rnacos.packages.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 拒绝时无 tap 写命令，没有越过依赖提前安装。窗口无 MacPorts，也没有 Consul 的 tap 或命令。

## rnacos.files · G9–G10、R2 配置与日志

原版要求为 配置页按语言创建 rnacos.env，恢复取独立静态模板，默认日志与错误日志在同一页切换。
当前行为为 配置页按语言创建 rnacos.env，恢复取独立静态模板，默认日志与错误日志在同一页切换。沿用文件身份、可访问目录及过期修订检查，越界或旧文档不落盘。

PARITY module.rnacos rnacos.files rnacos.files.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 首装正式页读回 server/rnacos/rnacos.env 的 RNACOS_DATA_DIR。按语言初始化，恢复读独立模板。日志输出和错误分两路。

PARITY module.rnacos rnacos.files rnacos.files.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 另存至两处不改原文，用户取消覆盖留下 existing=old。保持配置不变时 PID 10831 未重启，实际改 RNACOS_HTTP_PORT 后换成 10976，新监听为 [59930, 59641, 59642]。日志轮转后只操作新文件。

## rnacos.server-lifecycle · G8、R2 直接启动与持久数据

原版要求为 无 env 也传 -e，不先初始化配置，首等号拆环境，强制数据目录，存活 1.5 秒，INT 停止。
当前行为为 首次无 env 直接以 -e 和私有快照启动，不创建用户配置。首等号拆分、数据根覆盖及 1.5 秒等待由启动逻辑核对。沿用受限环境、回环端口与实际监听检查，避免把敏感环境或未核实的目录带给子进程。

PARITY module.rnacos rnacos.server-lifecycle rnacos.server-lifecycle.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 首次无 env 直接以 -e 和私有快照启动，不创建用户配置。首等号拆分、数据根覆盖及 1.5 秒等待由启动逻辑核对。 以同一桌面根重开，84883 → 85029，客户端读回结果见 service.direct。

PARITY module.rnacos rnacos.server-lifecycle rnacos.server-lifecycle.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 暂停私有进程 89420 达到 10 秒时，旧开关、端口 [56777, 56778, 56779] 与两份登记仍保留。恢复后重试才释放。另以外部占位触发两次失败，未终止占位进程。

## rnacos.web · R3 页内网页按钮

原版要求为 运行时读 rnacos.conf 的 RNACOS_HTTP_CONSOLE_PORT，支持引号，回退 10848，回环 /rnacos/。
当前行为为 运行时读 rnacos.conf 的 RNACOS_HTTP_CONSOLE_PORT，支持引号，回退 10848，回环 /rnacos/。运行态沿用进程归属验证，配置目标不属于运行实例的 Web 监听时采用该实例的控制台端口。

PARITY module.rnacos rnacos.web rnacos.web.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f rnacos.conf 的带引号首条端口、缺失值与非法范围分别测试，默认 URL 为 http://127.0.0.1:10848/rnacos/。启动环境仍读取 rnacos.env。

PARITY module.rnacos rnacos.web rnacos.web.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 运行行切换后重新核对目标。未把其他程序的端口作为启动成功的依据，未运行时不展示面板入口。

## rnacos.consumers · G1、G8、G11、R3 组控与外部入口

原版要求为 组控按显隐和请求版本执行，外部配置名 R-Nacos Env，日志独立枚举 rnacos-*.log。
当前行为为 组控按显隐和请求版本执行，外部配置名 R-Nacos Env，日志独立枚举 rnacos-*.log。原版隐藏已有安装项会尝试停服。新版保留已监管进程、终端及任务，显隐只改变导航。

PARITY module.rnacos rnacos.consumers rnacos.consumers.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 组控按目标从进程 10748 切至 10831，托盘停止 10976。MCP 按 0.8.6 启动 10081 并重启为 10111，没有改写页面偏好。

PARITY module.rnacos rnacos.consumers rnacos.consumers.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 隐藏模块、还原及隐藏分组期间仍为同一进程 27705。实际退出负责释放，未给显隐开关增加停服副作用。
