# Bun 与 Deno

依据固定原版 c39c72d 的[独立前审与历史回归](../reviews/bun-deno-pre.md)，仅 macOS。两项以原版语言项目为进程单位，不添加独立运行时服务或命令预设。

| 行为 | 迁移与验收 |
| --- | --- |
| BD1 | 按注册信息复用侧栏、托盘和项目 → 服务 → 版本管理。初始项目，跨页保留页签。核对空态、不可用、长目录、运行与忙态、键鼠焦点、中英文和主题。 |
| BD2 | 服务仅为版本表。各模块独立目录和备注。按真实路径去重，Bun 数字段与 Deno 自身版本行分别解析，错误仍可定位。复用应用级环境、DirectoryBatch 和安装列表，跨进程按程序身份复用，替换与探测错误强制重验。表格选择与项目绑定独立。 |
| BD3 | 原版目录与 GitHub 预编译 zip。Bun 提升子目录并在程序目录运行 completions，失败只警告。Deno 直接解包，另有 Homebrew 精确检索，不显示 MacPorts。逐项核对可执行权限和扩展属性。每模块的 Transfer 持有进度、取消、完成及退出回收，跨页可查。目录按模块和架构缓存，命中重验磁盘。安装后刷新失败保留安装，确认移除时核对收据和活跃项目。 |
| BD4 | 复用按模块持久化的项目、三项授权限制、搜索排序、快编、目录登记、系统或指定版、.flyenv 合并和 shell hook。验证执行文件与命令、三种环境、日志、配置、主端口和附加端口、链接、终端与 IDE。按项目核实 PID、启停、退出回收、重开与停止失败后的原值保留，备注免重启，批量按主端口去重。交互 sudo 仅显式终端。 |
| BD5 | 启动组按项目身份与路径复核。MCP 仅软件查询和安装，无独立运行时生命周期。代码工具在 Node、Bun、Deno 间依次解析 JS / TS。三项实际消费各自核验。 |

测试在独立数据根和 HOME 进行，使用程序副本、临时目录及回环 HTTP。未验证的共享能力和原数据兼容单列记录。

## 服务表与项目列表补审

[公共行前审](../reviews/project-and-service-rows-pre.md)同时覆盖 service.installed-table 与 language.project-rows。服务表按真实运行状态和整行悬停显示图标，保留键盘聚焦和按真实路径选中。项目列表按路径、链接、端口、版本、备注、服务和操作七列对照，空态保留表头。快编草稿按项目 ID 和 revision 保存，提交失败保留草稿，停止失败不续启。排序按完整集合与项目 ID，过滤后的索引不作身份。外部动作只允许原版已有目标。首轮差异和实测见[普通窗口](../evidence/macos/bun-deno-window.md)。

### language.project-editor

PE1–PE5 的[固定原版交互和尺寸](../reviews/project-edit-pre.md)与[真实窗口验证](../evidence/macos/project-editor.md)覆盖普通项目表单。运行中编辑仍遵循登记修订与停止失败不覆盖。仅改变备注保留受管进程。另验外部 PID、sudo、目录环境与用户授权。

### 项目新增的许可边界

L1–L4 见[前审](../reviews/project-license-pre.md)。逐语言区分三项和第四项，搜索不改变限制，锁打开许可证，返回可继续编辑。失活保留所有记录，移除至两条恢复新增。许可存储故障不得默认为有效，也不得影响普通编辑。核对[六个模块的 Rust 结果](../evidence/macos/project-license-authority.md)和[AppKit 交互](../evidence/macos/project-license-window.md)。

### 项目环境

E5 与 E7 分别验[项目文件与运行环境](../evidence/macos/project-environment.md)。完整编辑可恢复已删除的 .flyenv，快编只在绑定变化时处理，项目列表不可写时不生成孤立行。启动器只读取项目所选的输入模式。E6 按[目录和 zsh 前审](../reviews/project-shell-pre.md)另验，不得由目录登记直接推断 shell 授权。
