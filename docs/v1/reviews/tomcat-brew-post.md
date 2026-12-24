# Tomcat Homebrew 独立后审

tomcat-independent-post（/root/post）对 tomcat.brew 的 macOS arm64 结论为 APPROVED。按 tomcat-pre.md 冻结的范围核对原版 c39c72df、Rust 起点 75bc79e8、65bed120 与[用户决定](../approvals/module.tomcat-brew.json)。本轮读源码、现存测试回执、窗口截图及证据，未执行系统包变更或重跑业务。

- 原版 Tomcat/index.ts 从空集合起按 tomcat 及数字点编号搜索，portinfo 返回空。原版通用 brewSearch 捕获命令异常。按用户选择，Rust 仅向返回的名称集合查详情，错误提示保留。Module.tsx 仅接入 Brew 和独立静态列表。Tomcat 的 CatalogSpec 未声明 Port 或额外 tap。VersionedSearch 只用于 Tomcat，拒绝异族名称和非预期 tap，单项元数据缺失不影响已核实的结果。[共享测试](../evidence/macos/tomcat-brew-impact.md) coreL2 45/45，包括仅编号、空集合和搜索失败的实际命令断言。
- [旧系统实测](../evidence/macos/tomcat.md)和 brewtest 对应真实 tomcat@10 安装、跨页回连、10.1.63、取消卸载保留文件及确认后恢复 Install。searchOfficial 只读确认目前返回 tomcat、tomcat@9 和 tomcat@10。旧操作目标仍在集合，授权与系统写入路径未改。既有依赖升级影响按原记录保留，未以本轮模拟结果替代真实安卸。
- [增量实测](../evidence/macos/tomcat-brew.md)对照 uiResults 和测试脚本，排除热重载的 brewError。brewErrorFrozen 显示错误和空表，未运行 info 或写命令。brewNewMixed 验证批量失败逐项回查、缺失项无操作、预览取消、拒绝后旧 keg 保留、重试生成修订回执和刷新。brewGuardFrozen 中运行保护保留 PID 88484，手动停止后才有一条卸载命令，退出 7 后文件仍在。后三项均为真实窗口配合隔离命令端点，未实升系统配方。
- operation.rs 安装和卸载执行前以新搜索结果检查名称、版本和安装状态。PackageSources.ts 从列表已安装行取升级候选，upgrade.rs 对所选行核对 v2 元数据及指纹，升级执行前不另做 search。复核证据已分别说明两条路径。

仅签该行为，未签其他平台及整目标。

PARITY module.tomcat tomcat.brew tomcat-independent-post APPROVED b6830f0e3bc4e6010bde741d52dff8d2f700883140c7397c541114089b241767

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

versions.catalog TC16 核对 searchOfficial 三个配方、brewErrorFrozen 无详情查询、混合结果逐项回查。静态目录按模块约束过滤并排序，缺元数据不能安装。

packages.partial TC21 brewNewMixed 先批量失败再按名查询，缺失 @9 无可用安装动作，裸名和 @10 仍可操作，重扫恢复。

packages.trust TC22 注册未声明第三方 tap。已授权的 @10 安装切页保留 PTY，取消卸载文件仍在，确认后原行恢复 Install。

upgrade.preview TC23 同版本仅修订变化出现升级，取消无写入。隔离端点拒绝退出 7，重试生成 10.1.63_1 回执并撤下升级入口。

terminal.session TC35 ptyNew 4/4 与 termOwner 1/1 验证会话所有者、同键分离、退出和关闭回收。系统安装回连与隔离升级各有终态证据。
