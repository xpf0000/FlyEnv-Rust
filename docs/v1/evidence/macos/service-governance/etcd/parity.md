# etcd 双向核对

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。修订 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 是起点，执行对象是本轮未提交工作区。见[复现条件](../README.md)和[前审范围](../../../../reviews/governance-pre.md)。

## etcd.navigation · G1–G3、E1 侧栏与服务页

原版要求为 侧栏与标题为 etcd，日志和错误日志分成两个一级页，无运行网页按钮，七列和两项菜单。
当前行为为 侧栏与标题为 etcd，日志和错误日志分成两个一级页，无运行网页按钮，七列和两项菜单。

PARITY module.etcd etcd.navigation etcd.navigation.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f etcd 的 27 对整窗包含服务、空表、运行、来源、配置和日志。七列表和两项菜单逐一对照。错误日志为独立第 5 页。运行和停止的工具栏均无网页入口。

PARITY module.etcd etcd.navigation etcd.navigation.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 检查服务表头、首行和错误行，再从运行回到停止。版本文字无选择动作，行菜单没有额外删除或克隆项。959 点收起，960 点展开并保留组内距，961 点取消内距。

## etcd.discovery · G2、G4、E1 已装与缓存

原版要求为 etcd --version 取 etcd Version 后的数字，按真实 bin 去重、降序，保留错误行和有效选择。
当前行为为 etcd --version 取 etcd Version 后的数字，按真实 bin 去重、降序，保留错误行和有效选择。正式扫描将程序身份与缓存关联，别名与 PATH 使用原生受管文件。

PARITY module.etcd etcd.discovery etcd.discovery.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 同一安装根的 etcd --version 首扫只探测两个有效程序和一个异常程序各一次。重开只重试异常程序，修好并再重开后三个均命中缓存。

PARITY module.etcd etcd.discovery etcd.discovery.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 移除过期偏好后首个可用版本为 3.7.1，没有选中 3.6.14 或失效副本。备注及 localetcd 经重开保留，可从 Bash 和 Zsh 解析并独立撤销。

## etcd.sources · G5–G6、E1 Static 和卸载

原版要求为 按 etcd 查列表，etcd-V.zip 解包后提升子目录，目标 etcd/V/etcd，显示 etcd-V。
当前行为为 按 etcd 查列表，etcd-V.zip 解包后提升子目录，目标 etcd/V/etcd，显示 etcd-V。沿用受信来源、解压边界、程序身份和受管卸载凭据。外部安装不能据目录名物理删除。

PARITY module.etcd etcd.sources etcd.sources.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 原版目录键 etcd 得到 3 行。归档 etcd-3.7.5.zip 按正式入口发布 app/etcd/3.7.5/etcd，首次选择的文件是 server/etcd/etcd.yaml。损坏包重取后的 SHA-256 为 a081a6600666139ead6de9b0bc60e05781d59735f910e48c1bd447a4e530f7e1。

PARITY module.etcd etcd.sources etcd.sources.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 重复目录查询未改缓存时间。取消保留完整归档并清除暂存，替换程序或删除确认不符不移除安装。核对传输调用，没有为成功路径新增摘要清单请求。

## etcd.packages · G7、E1 Homebrew

原版要求为 查 etcd 配方，支持命令复制和页内终端，无专属 tap 或 MacPorts 页签。
当前行为为 查 etcd 配方，支持命令复制和页内终端，无专属 tap 或 MacPorts 页签。沿用已有包管理器授权和身份核实。

PARITY module.etcd etcd.packages etcd.packages.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f Brew 页复制 brew install etcd，PTY 在切页后重连。安装后重新取数，取消卸载保留已装项，再确认才移除。

PARITY module.etcd etcd.packages etcd.packages.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 调用记录没有 tap 添加，窗口没有 MacPorts。共享升级预览遇到同稳定版不同修订时仍显示目标并要求确认。

## etcd.files · G9–G10、E2 配置和两个日志页

原版要求为 无版本也可初始化共享 etcd.yaml 及 .default，按版本区分 start-out、start-error。
当前行为为 无版本也可初始化共享 etcd.yaml 及 .default，按版本区分 start-out、start-error。沿用文件身份、可访问目录及过期修订检查，越界或旧文档不落盘。

PARITY module.etcd etcd.files etcd.files.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 首装正式页读回 server/etcd/etcd.yaml 的 etcd-flyenv-test。无选择仍能初始化共享 YAML。相邻版本各自的两路日志与配置分开。

PARITY module.etcd etcd.files etcd.files.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 另存至两处不改原文，用户取消覆盖留下 existing=old。保持配置不变时 PID 3555 未重启，实际改 listen-client-urls 后换成 3698，新监听为 [58945, 58863]。日志轮转后只操作新文件。

## etcd.server-lifecycle · G8、E2 服务与成员数据

原版要求为 在 bin 目录以 --config-file 启动，模板监听所有接口并通告回环地址，TERM 最多 10 秒。
当前行为为 程序所在目录用 --config-file，客户端及节点端口归属同一进程。TERM 后旧成员仍可读。保留原文通配模板和回环通告，启动快照限回环，以端口归属及健康响应确认就绪。

PARITY module.etcd etcd.server-lifecycle etcd.server-lifecycle.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 程序所在目录用 --config-file，客户端及节点端口归属同一进程。TERM 后旧成员仍可读。 以同一桌面根重开，85211 → 85384，客户端读回结果见 service.direct。

PARITY module.etcd etcd.server-lifecycle etcd.server-lifecycle.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 暂停私有进程 89024 达到 10 秒时，旧开关、端口 [56741, 56742] 与两份登记仍保留。恢复后重试才释放。另以外部占位触发两次失败，未终止占位进程。

## etcd.consumers · G1、G8、G11、E2 组控与外部入口

原版要求为 侧栏、托盘、组按目标独占启停，外部返回两份共享配置及选中版本两个日志路径。
当前行为为 侧栏、托盘、组按目标独占启停，外部返回两份共享配置及选中版本两个日志路径。原版隐藏已有安装项会尝试停服。新版保留已监管进程、终端及任务，显隐只改变导航。

PARITY module.etcd etcd.consumers etcd.consumers.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 组控按目标从进程 3442 切至 3555，托盘停止 3698。MCP 按 3.6.14 启动 9823 并重启为 9981，没有改写页面偏好。

PARITY module.etcd etcd.consumers etcd.consumers.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 隐藏模块、还原及隐藏分组期间仍为同一进程 27168。实际退出负责释放，未给显隐开关增加停服副作用。
