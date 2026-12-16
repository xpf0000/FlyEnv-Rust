# n8n macOS 原版行为及适配清单

固定 c39c72d 的 src/render/components/N8N 和 src/fork/module/N8N，依原版源码转写，细目按 N8N1–17 验收。

- Module.ts、aside.vue、Index.vue。ai 排序100、可隐藏，28px 含4px padding，服务、组、托盘及五个页签。安装检查，运行中提供 Dashboard。按首个有效赋值取协议、host、端口与路径，默认 http://127.0.0.1:5678/，通配主机转环回，路径补斜杠。涵盖 9dcc45be、043533fa 的 ai-coding-group-test。
- version.ts、Manager.vue、setup.ts。7 个固定候选加 PATH 首项，真实路径与版本缓存，--version 解析排序。npmjs registry 30s、代理、稳定三段数降序最新20，失败空及重试，单飞及精确安装标记。按原版三列和文档入口。npm install/uninstall -g n8n@版本，模块管理 PTY，离页重挂、取消回收、退出确认刷新，保护运行中版本。复用公共登录 PATH。MCP 生命周期/查询/安装声明与实际实现分开核实。
- index.ts、utils.ts、Logs.vue。配置初始化、带引号和等号的环境继承，以 argv 启动 n8n start，3 秒检查，pid 归属由现有监管器接管。保留 4ce79270、043533fa service-spawn-smoke 的启动语义，macOS 组停走公共监管。stop-process-list-cache-test 的 n8n 断言仅适用旧 Windows 路径。进程成功后仅在配置邮件密码且库缺失时异步探测本地健康并 setup owner，限自有存活监听，30 次、间隔 2 秒，失败不反转已启动结果，停止/退出取消。日志页当前版本 start-out 与公共日志操作，MCP start-out/error。
- Config.vue。缺失时初始化 BaseDir/n8n/n8n.env 与默认副本，两文件与 common 13 项按原顺序，原始代码、记忆、延迟转换、取消启用、保留注释、导入导出。确认重置涉及 database.sqlite 整库及旧 .n8n-user-management.json，准确提示工作流风险，限定有效目录、数据库身份及停止状态，不误删其它文件。以隔离副本测试。
- Users.vue。目录展示、选择器、扫描 ~/.n8n、外部变量、本应用配置、/var/lib/n8n、~/n8n 和 /home/*/.n8n，去重、只认数据库，0/1/多结果、应用选择、建目录及安全更新配置、列表刷新。区分加载/空/失败。姓名、邮箱、角色、禁用优先于待激活和正常。按角色菜单、改名、角色、启禁、重置密码、删除确认、新建必填与默认成员、邀请兼容、独立所有者密码同步、中文英文与忙态。数据请求响应与当前目录绑定，避免旧回复串写。
- database.ts。SQLite 离线管理，缺库拒建，参数化和 owner 保护，member/admin 限定，重复邮件与身份校验，UUID、时间及 bcrypt 10。删除实际仅删 user，无工作流转移承诺。密码重置与按配置邮箱的 owner 密码更新分开，后者还同步 n8n.env，部分失败明确披露。测试不读写真实账号。

## 原生实现及边界

- N8N1–5、17 由 src/modules/N8N/Module.tsx 接入公共安装表、服务控件和日志。crates/modules/n8n/src/discovery.rs 和 service.rs 复用版本指纹与独立进程组。配置重启保留上次有效启动计划，显式停止优先。日志页遵循原版只展示 start-out，另一日志留给接口。
- N8N6 由 bootstrap.rs 按当前实例监听归属发起，停止和实例更换撤销请求。N8N7–8 由 Manager、ManagerState 和 manager.rs 管理，复用 ManagedTask，页面只订阅会话。npm 安装和卸载交给包管理器，目录、环境与代理联调范围见实测。
- N8N9–10 由 Config、ConfigState、document.rs、env.rs 和 reset.rs 处理。重置整库的确认信息明确说明工作流及凭据的后果。绑定文件身份和配置版本，拒绝外部占用。仅在确认后由 SQLite 对停服留下的 WAL 做检查点，再锁库复验。
- N8N11–16 由 Users、UserState、UserDialog 和 users.rs、db.rs 实现。用户页选定 .n8n 时文件仍保留原版选择路径，启动子进程传父目录，避免 2.13.2 再拼一层。macOS 固定 /var 候选按 /private/var 验证。其他命名的目录保留原版离线语义，不能保证 n8n 自身运行时把它当成库目录。

见[后审](../reviews/n8n-post.md)和[验证证据](../evidence/macos/n8n.md)。只把实际覆盖的流程计入 macOS 进度。
