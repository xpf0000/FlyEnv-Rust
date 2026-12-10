# Nginx、Redis 软件包行操作接入前审

Reviewer visual。对照的固定原版为 c39c72d，入口在各模块的 Index.vue、fork/module/{Nginx,Redis}/index.ts，以及 VersionManager/brew 和 port 的 setup.ts、index.vue。MongoDB 工作包建立通用行操作契约，两项模块接入须分别验收。

| 模块 | Homebrew | MacPorts | 模块所有权 |
| --- | --- | --- | --- |
| Nginx | 固定 nginx 查询 brew info，不搜索版本族、不添加 tap。已有 Nginx 固定公式底栏支持版本、安装、卸载和独立 shell，接入表行时需保持已有终端能恢复，同一包变更互斥。 | ^nginx[0-9]*$，摘要包含 High-performance HTTP(S) server。原版按 /opt/local/sbin 下的名称判断已装。新版查询真实 installed 与 active，再将用户操作绑定到选中行。 | Unix 的托管 Static、独立下载和镜像与系统 Homebrew/MacPorts 是不同所有者。升级前对运行实例的精确关联、停服、确认及错误传播另验。 |
| Redis | 基本公式 redis 加已搜索 redis@数字点分版本，不添加 tap；保留完整 tap/name 及实际版本，拒绝无效记录。 | ^redis[0-9]*$，摘要须含 Redis is an open source, advanced key-value store. 原版检查 /opt/local/bin 下同名加 -server。 | 包变更后重扫已安装项及对应目录，保留有效的明确选择。运行中 Redis、Commander、major 数据和认证资源各有所有者，未批准停止的安装操作不得宣传为升级流程。 |

共用的验收应覆盖来源合并读取、已缓存的行失效、MacPorts inactive 版、未知或尚未取得的安装状态、用户取消、离开后继续、同一任务恢复、非零退出与独立回读失败。使用固定路径和结构化参数识别操作；对系统前缀清理及卸载可能涉及依赖的命令显示完整确认。受控前缀至少各验证一次安装、卸载和清理失败，系统目录只读。每个模块应当显式声明可执行的行操作，并在现有共享 PTY 准入锁下验证。MongoDB 的缺 tap 处理只对声明了官方 tap 的模块适用。
