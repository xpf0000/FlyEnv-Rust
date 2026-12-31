# Temporal CLI 双向核对

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。修订 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 是起点，执行对象是本轮未提交工作区。见[复现条件](../README.md)和[前审范围](../../../../reviews/governance-pre.md)。

## temporal-cli.navigation · G1–G3、L1 正式导航与行操作

原版要求为 Temporal CLI 独立入口，沿用 temporal.svg，四页，运行时网页按钮，七列与两项菜单。
当前行为为 Temporal CLI 独立入口，沿用 temporal.svg，四页，运行时网页按钮，七列与两项菜单。沿用项目统一的居中 20 点图标和 32 点点击框。

PARITY module.temporal-cli temporal-cli.navigation temporal-cli.navigation.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f Temporal CLI 的 21 对整窗包含服务、空表、运行、来源、配置和日志。七列表和两项菜单逐一对照。CLI 使用同一 Temporal 图标，独立导航、运行开关及浏览器按钮。

PARITY module.temporal-cli temporal-cli.navigation temporal-cli.navigation.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 检查服务表头、首行和错误行，再从运行回到停止。版本文字无选择动作，行菜单没有额外删除或克隆项。959 点收起，960 点展开并保留组内距，961 点取消内距。

## temporal-cli.discovery · G2、G4、L1 已装与缓存

原版要求为 按 temporal --version 探测 CLI，单独读取 temporal-cli 自定义目录，不把 temporal-server 当 CLI。
当前行为为 按 temporal --version 探测 CLI，单独读取 temporal-cli 自定义目录，不把 temporal-server 当 CLI。正式扫描将程序身份与缓存关联，别名与 PATH 使用原生受管文件。

PARITY module.temporal-cli temporal-cli.discovery temporal-cli.discovery.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 同一安装根的 temporal --version 首扫只探测两个有效程序和一个异常程序各一次。重开只重试异常程序，修好并再重开后三个均命中缓存。

PARITY module.temporal-cli temporal-cli.discovery temporal-cli.discovery.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 移除过期偏好后首个可用版本为 1.8.1，没有选中 1.7.3 或失效副本。备注及 localtemporalcli 经重开保留，可从 Bash 和 Zsh 解析并独立撤销。

## temporal-cli.sources · G5–G6、L1 Static 和卸载

原版要求为 仅 Static，temporal-cli-V.tar.gz 解至 temporal-cli/V/temporal，行名 Temporal-CLI-V，执行 --version。
当前行为为 仅 Static，temporal-cli-V.tar.gz 解至 temporal-cli/V/temporal，行名 Temporal-CLI-V，执行 --version。沿用受信来源、解压边界、程序身份和受管卸载凭据。外部安装不能据目录名物理删除。

PARITY module.temporal-cli temporal-cli.sources temporal-cli.sources.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 原版目录键 temporal-cli 得到 12 行。归档 temporal-cli-1.11.0.tar.gz 按正式入口发布 app/temporal-cli/1.11.0/temporal，首次选择的文件是 server/temporal-cli/temporal-cli-v1.11.0.conf。损坏包重取后的 SHA-256 为 ee09e808724092234551f530452f578e26622813b69815bb6af202f3dd7f31c2。

PARITY module.temporal-cli temporal-cli.sources temporal-cli.sources.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 重复目录查询未改缓存时间。取消保留完整归档并清除暂存，替换程序或删除确认不符不移除安装。核对传输调用，没有为成功路径新增摘要清单请求。

## temporal-cli.files · G9–G10、L2 配置与日志

原版要求为 按完整版本创建 temporal-cli-vV.conf 及默认副本，默认指向 data/dev.db，页面只读 start-out。
当前行为为 按完整版本创建 temporal-cli-vV.conf 及默认副本，默认指向 data/dev.db，页面只读 start-out。沿用文件身份、可访问目录及过期修订检查，越界或旧文档不落盘。

PARITY module.temporal-cli temporal-cli.files temporal-cli.files.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 首装正式页读回 server/temporal-cli/temporal-cli-v1.11.0.conf 的 headless=false。配置依版本隔离，默认数据库为 data/dev.db。页面只有 start-out，外部枚举仍有错误日志。

PARITY module.temporal-cli temporal-cli.files temporal-cli.files.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 另存至两处不改原文，用户取消覆盖留下 existing=old。保持配置不变时 PID 16776 未重启，实际改 http-port 后换成 16926，新监听为 [60318, 60436, 60320]。日志轮转后只操作新文件。

## TM4 · G8、L2–L3 开发服务与控制台

原版要求为 server start-dev 按首等号映射非空参数，保留顺序与布尔，运行时按配置首个 ui-port 行打开，回退 8233。
当前行为为 以 server start-dev 运行。首等号、不传空值、原参数顺序和布尔值由解析测试核对。真实程序读写同一份 SQLite。相对 db-filename 按校验过的模块数据根解析，卸载后保留原库。运行前沿用参数、目录与监听边界。点击依首个 ui-port 读取并回退 8233，端口与当前进程不符时采用本次有效监听，headless 不提供虚假 URL。

PARITY module.temporal-cli TM4 TM4.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 以 server start-dev 运行。首等号、不传空值、原参数顺序和布尔值由解析测试核对。真实程序读写同一份 SQLite。 以同一桌面根重开，79199 → 79465，客户端读回结果见 service.direct。

PARITY module.temporal-cli TM4 TM4.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 暂停私有进程 94268 达到 10 秒时，旧开关、端口 [57436, 57437, 57438] 与两份登记仍保留。恢复后重试才释放。另以外部占位触发两次失败，未终止占位进程。

## temporal-cli.consumers · G1、G8、G11、L3 服务消费者与依赖

原版要求为 自有 PID、托盘及组控，外部仍返回两路日志，供主服务引导的 CLI 调用不启动开发服务。
当前行为为 自有 PID、托盘及组控，外部仍返回两路日志，供主服务引导的 CLI 调用不启动开发服务。原版隐藏已有安装项会尝试停服。新版保留已监管进程、终端及任务，显隐只改变导航。

PARITY module.temporal-cli temporal-cli.consumers temporal-cli.consumers.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 组控按目标从进程 16670 切至 16776，托盘停止 16926。MCP 按 1.7.3 启动 10551 并重启为 10581，没有改写页面偏好。

PARITY module.temporal-cli temporal-cli.consumers temporal-cli.consumers.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 日志桥仍列出 start-out 和 start-error，MCP 与主服务引导不占用对方的 PID。隐藏模块、还原及隐藏分组期间仍为同一进程 28438。实际退出负责释放，未给显隐开关增加停服副作用。
