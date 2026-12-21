# PostgreSQL · COMPLETE — macOS V1

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust d5928595 → 6703eda1 → 6aefda20 → 0e144daa（冻结生产代码）。macOS arm64。3 项行为 VERIFIED，19 项断言 PASSED，开放项 0。仅本模块，后续无活动工作包。

| 工作包 | 本轮结果 | 责任与验收 |
| --- | --- | --- |
| [postgresql.service-profiles](../migration/postgresql.json) | DELTA，S01–09 | PostgresModule 监管单一前台实例，按 bin 选择，按主版本保留数据库。沿用已关闭的软件源、历史停止和配置窗口证据。新增外部目录、启动组、PATH/别名、MCP 运行身份。 |
| [postgresql.pgadmin-companion](../migration/pgadmin.json) | DELTA，P01–06 | Panel 持有私有部署、登记、日志和联停。沿用双版本与登记证据，补系统 Python 兼容、联网首装、默认浏览器及单停。 |
| [postgresql.pgvector](../migration/postgresql/pgvector.json) | NEW，V01–04 | macOS 行菜单，任务按安装绑定，关闭抽屉可接回，确认、失败、取消和退出由托管终端回收。 |

[证据及复拍命令](../evidence/macos/postgresql-goal/README.md) · [独立前审](../reviews/postgresql-goal-pre.md) · [独立后审](../reviews/postgresql-goal-post.md)

## 数据边界

自选外部目录仅允许来自原生面板的真实路径，记录设备与 inode。已有库须为当前用户私有、同格式，具备 root 角色、postgres 数据库以及受支持的配置。拒绝链接、恢复模式、重定向、执行钩子、ALTER SYSTEM 覆盖等不受管场景。空目录初始化使用 C/UTF8，外部失败保留部分文件，复位不删除数据。断开的外置盘可复位。旧版配置和日志目录分裂已统一。运行目录、pgAdmin 与 MCP 按真实实例，编辑器按所选行。不同 major 独立保留，无自动 pg_upgrade。系统包只读，扩展安装验证使用隔离前缀。Windows、Linux 及其他架构未验。

## 服务和日志入口修订

e97a192c 按用户截图回对 c39c72df。服务栏跟随选中安装，点击路径打开文件夹，停机后用编辑图标切换，首次启动自动初始化。运行时禁止更换。「数据文件夹」为普通文字。[服务行菜单](../evidence/macos/postgresql-goal/README.md#服务行菜单复验)只列 PATH、别名和 macOS 扩展。运行时点击绿色地球打开 pgAdmin。按用户要求移除数据详情与诊断界面，保留后端联停和桥接兼容。顶层「日志」只显示所选库 pg.log。以[窗口复验](../evidence/macos/postgresql-goal/README.md#服务栏与日志复验)覆盖较早的入口描述。

## 版本管理与服务报错

dbe74d35 接入全局错误 Toast、Homebrew 可用版本降序与页内终端、MacPorts 安装勾选。普通行按用户参考图为 55.2 pt。系统源仅查阅和取消预览，安装卸载使用隔离管理器。见[双源和冲突实测](../evidence/macos/postgresql-goal/README.md#版本表与启动错误)。

## pgAdmin 首次安装

首次安装的[窗口信息 Toast](../evidence/macos/postgresql-goal/README.md#安装提示复验)可关闭，关闭后继续安装，轮询不重复弹出。完成、失败或销毁只撤下当前任务的提示。pgAdmin 打开失败使用统一错误 Toast。WebPanel 以参数接入消息渠道，其他模块沿用原行为。
