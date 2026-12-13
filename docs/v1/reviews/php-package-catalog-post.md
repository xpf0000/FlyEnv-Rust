# PHP 系统包后审

独立 reviewer php_catalog_post 依据[原版与清单](../modules/php-package-catalog.md)核查 PHB1、PHB2、PHB3、PHB4、PHB5、PHB6。另由 php_entry_post 独立复验 PHB2、PHB4 修复通过，php_table_visual 核实英文窗口。[执行证据](../evidence/macos/php-versions.md)

- PHB1、PHB3 的共享查询、基本行、部分失败与单项回退通过。PHP 和 PHP-FPM 跨页后每源搜索一次。
- PHB2 已确认缺 tap 时，Core 全部信息失败会丢失添加入口，已补单项及多项红测，修复后保留诊断及手动添加。主动取消与超时仍返回错误。实际窗口拒绝、重开和手动重试已通过。
- PHB4 仅依赖列表中另一个来源会漏掉真实安装。补充缺 tap 状态和 Core 信息缺失两种情况，用已核实的安装收据拦截，提交前重新检查。
- PHB5、PHB6 受控 PTY、四伴随包和失败停止通过。实装标记依据本机路径，只实际跑了匹配本机状态的分支。系统写入、提权、完整深色截图和剪贴板另验。
- 表头横差不超过 0.5 点，首行 y190 对照 191。第一次复核发现冲突提示过宽、命令字体与静态勾选图标偏小，已按原版 245 点、12/18、命令等宽、18 点图标调整。原版 MacPorts 图悬停已装 php84，当前夹具为未安装 php56。未将异态图计为通过。
