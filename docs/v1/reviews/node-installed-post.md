# Node 已安装运行时独立后审

Reviewer visual。行为编号 `node.installed-runtimes`。**macOS arm64 正常入口的安装列表、备注/明确选择、重开、部分失败诊断与修复通过。** 对照[独立前审](node-installed-pre.md)和[生产入口证据](../evidence/macos/node-installed.md)。

- 原版私有环境的真实两个 Node 在没有 current 链接时仍列出两项。新版先扫描，已安装不自动写 current。独立运行 tests/ui/verify-node-installed.py：3 个带隔离偏好的正常 App.tsx 进程；两份真实 22.23.3/22.14.0 置于 fnm/nvm 目录，故意使目录名中的版本与真实输出不同。首入均未选，选中较低版本、给另一行记备注，返回或重开后读到原结果。错误偏好文件和失效程序可在同页显示并重试；删除自定义目录后只更新相应条目。窄窗详情的实际来源、路径、备注与关闭操作可见。实看宽/窄原生截图，同版本的不同实际路径仍能区分，选中标志与 PATH 中的 Env 标记分别显示。
- 在 4c2c2a8 的独立代码快照运行 cargo test --locked -p flyenv-application --test node_installations；外层 1/1、两个 fresh/reopen 子进程均执行，不被默认 ignored 的 fixture 名称误导。核对按实际 bin 去重、真实 -v、共享文件身份缓存、两次进程读取后未再运行无变化的探测、冷入口未创建 Redis/Nginx 目录。应用内偏好写入和调用者可用于运行的授权各自验证。
- Node 首段没有将普通 node 解释器当成常驻服务。Redis Commander 在原版 RedisCommanderPanel 期待明确可用的 Node；mysql-cluster/mariadb-cluster 的 DbGate 辅助逻辑则在旧选择失效时可以借用本次可用运行时，不修改设置。两条下游策略要分别实现、验证。全局 npm、fnm/nvm 安装或默认切换、旧环境写入、项目运行和 Windows/Linux 实机都超出这次后审。
