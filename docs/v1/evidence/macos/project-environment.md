# macOS 项目文件与运行环境

先运行[固定源码回放](original/project-directory-env.md)，再按[环境前审](../../reviews/project-environment-pre.md)修改保存。三条路径均由原有 LanguageProjects 和项目操作锁持有。无新增后台进程。跨语言更新 .flyenv 串行，文件读写与运行服务启动彼此分离。

## E5 文件

- 应用在新增前先验证项目及许可，暂存可落盘的完整登记，再准备项目文件。首次使用系统版本写空文件，已绑定版本按安装根、bin、sbin 的顺序生成 zsh 导出。编辑沿用停止成功后保存、原先运行才恢复。完整表单重写当前绑定，备注或端口快编跳过，删除不动文件。文件错误通过 environmentError 提示，原版 macOS 路径仍允许独立的项目登记成功。受管目录、损坏文本、链接与冒名目录不写。主动保留手写空行，匹配完整 ID，并转义路径中的 shell 字面值。即使用户曾为其他项目选择同一目录也不执行文件内容。应用和文件不是跨文件事务，最后发布登记时若发生外部冲突，先写的项目文件仍可能存在。
- 4518f3a 的 `python3 tests/ui/verify-bun-deno.py` 使用两套 Bun 1.3.14、1.2.23 和 Deno 2.9.9、2.4.5，并指定两个预编译 ZIP。批次 vsOAhvjh 四窗通过。Bun HTTP 62135、62136，Deno HTTP 62905、62906。各自行创建后逐字核对 .flyenv、模拟外部删除、实际编辑、快编备注不改文件、同路径重选版本保留手写值和一条导出。重开、静态包安装移除、受管进程回收通过。Deno 的 Homebrew 使用隔离命令记录。
- [后审](../../reviews/project-file-generation-post.md)发现完整表单不能补文件、软链重定向和只读清单残留三项。新增断言后 `cargo test --offline --locked -p flyenv-core --lib language_projects` 11 过 3 败，修正后 14 过。原有进程在软链改向时继续存活，显式停止成功。应用 project_actions 5 项通过。两次协议检查分别验证 environmentError 与 fullEdit 的可选值及旧客户端。修正后主线 3e26133 在 GBt2lh1s 四个 AppKit 窗口以两份预编译归档复跑通过。Bun 端口 63522、63523，Deno 端口 63946、63947。首行文件外部删除后用完整编辑改备注，恢复字节与原值一致，原 PID 保持运行。第二行快编未改手写内容。独立核实见[运行环境后审](../../reviews/project-runtime-env-post.md)。另在 5m9a9kGx 实跑 verify-node-projects.py 四个窗口，绑定时保留手写行并追加一条导出，跨重开与旧记录修复无重复，筛选锁与设置跳转均通过。

## E7 启动

按照[独立前审](../../reviews/project-runtime-env-pre.md)先运行原版函数探针。原生首个新增用例因可选变量文件缺失而失败。修复后复用同一个按行解析器，普通命令和可见终端分别验证环境名称和语言环境。保留原生文件约束、绑定目录校验和前台进程监管。直接执行用户指定命令时不加载用户 shell 配置。没有接入真实终端交互或 sudo。

macOS arm64 隔离目录 Ruv9VHc1。Rust 1.100.1，`cargo test --locked --offline -p flyenv-core --lib` 41 项通过。以当前安装中的 Node 22.14.0 和 22.21.0、Bun 1.1.45 和 1.3.14、Deno 2.4.5 和 2.9.9 准备测试来源，按 [Node](node-foreground.md) 和 [Bun/Deno](bun-deno-backend.md) 的环境变量设置私有 HOME。执行 `cargo test --locked --offline -p flyenv-application --test node_running --test project_terminal -p flyenv-js-runtime --test projects -- --include-ignored --nocapture`，1、4、4 项分别通过。项目启动和 HTTP 使用真实进程，终端使用受控派发。命令实测保留字面变量、空格和等号，LC_ALL 与 LANG 均为 en_US.UTF-8。文件不存在时不读取隐藏的指定值，下一次启动重新读文件。core Clippy 通过。

## E6 目录授权及 zsh

[固定版本前审和隔离探针](../../reviews/project-shell-pre.md)先复现读失败丢旧记录、两个模块的新授权互相覆盖和删除一个项目时错误撤销另一个引用。原生使用数据根下的 project-shell 子目录保存授权记录、名单和脚本，按规范化的完整路径、模块和项目 ID 管理。新增登记前同步，编辑停止成功才发布，删除或改路径撤销对应引用。同步失败不推断授权，项目文件写失败不新增授权。清单发布失败回滚本次名单，已完成的独立文件步骤可保留。进程被强制杀死时的跨文件恢复尚未验证。

原版自动修改 .zshrc 并清理旧引用。依据任务书 7.1，默认根首次授权前提示会执行 .flyenv，确认只适用于提示中的目录。保留原版旧安装引用，不接管旧名单。路径指向其他数据根时只维护隔离名单及脚本，不改用户配置。显式覆盖指向默认根拒绝授权。脚本只读取对应根，限制精确目录、常规文件及链接数；使用独立函数名避免覆盖旧版。已授权目录内手写命令会在 zsh 进入时执行，用户应只授权可信目录。未使用真实账户的 .zshrc。

- `python3 tests/ui/verify-project-shell.py` 在 848c7e2 的 AppKit 批次 9qWPh3TO 使用独立 HOME、ZDOTDIR 和默认根选择。取消保留输入，无登记或文件写入。确认建立精确名单和一行 source，删除最后一项后名单清空，.flyenv 和公共脚本仍在。
- `cargo test --offline --locked -p flyenv-application --test project_shell` 真实私有 zsh 进入目标两次，子目录、兄弟目录、硬链接替换和撤销后均不进入。并发登记、重开重建名单、坏账本不清空、旧授权保留、混合行尾及 profile 写入失败回退通过。原生后审初次发现改目录失败仍保留原引用，以及确认目标在提交前变化未被拒绝。新增测试先 2 过 2 败，7ba2722 后 4 过。[独立复核](../../reviews/project-shell-post.md)
- 主线 7ba2722 在 macOS arm64 的 application 与 core 单测分别 18、41 过，node_projects、project_actions、project_shell 分别 6、5、4 过。cargo fmt、三个相关 crate 的 Clippy、架构运行时与负例通过。协议用例最初用临时目录别名充当确认目标，重验按规范路径拒绝。改传真实规范路径后 check-wire --write --self-test 通过。原生窗口未覆盖确认期间换目录。

原生 profile.rs 通过 include_str! 内嵌[项目 zsh 加载脚本](../../../../crates/core/src/language_projects/shell/loader.zsh)，该资源沿用原版 macOS 脚本并将名单限定为当前根。
