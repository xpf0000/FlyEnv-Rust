# Tomcat 数据目录独立后审

2026-12-24，tomcat-independent-post（/root/post）。仅复核 macOS arm64 的 tomcat.base。对照[独立前审](tomcat-pre.md)、固定原版 c39c72df、Rust 起点 75bc79e8 至 45ab3531 及工作区中断测试。审查本机保留的原始输出和测试源码，本轮未重复运行应用。

## 行为与授权

- 原版 Tomcat/setup.ts 通过一次初始化读取 flyenv-tomcat-server-root，按完整 bin 覆盖，缺省按主版本共享。Index.vue 在没有 bin 时不存选择。fork/module/Tomcat/index.ts 以 conf/server.xml 为完成标记，最后复制该文件。
- [目录授权](../approvals/module.tomcat-base.json)允许对明确选择的外部目录建立归属。[旧映射决定](../approvals/module.tomcat-base-mapping.json)与前审目标、行为、范围及清单引文一致，用户明确要求“沿用现有选择器，每套安装重新选一次，保留旧文件”。不从旧 IndexedDB 的 startup.sh 键自动授予访问权，不清除旧映射或旧文件。本项未授权其他路径或其他模块。
- 凭据独立保存在私有 bases.json，以已验证的 catalina.sh 为键。未覆盖时使用 profiles/tomcat主版本。Rust 读取时同步校验映射，启动生成计划前解析 base，无须等待异步数据库。授权完成前校验目录、必要子目录及安装，成功后才写映射。失效凭据报错避免改写同名替换目录。原版复制可覆盖同名文件，Rust 仅新建缺失项，保留手写内容。
- 核对 Module.tsx 的 BasePath、原生 choose_service_data_directory、base.rs、documents.rs 与 service.rs。选择绑定发起时的 bin，已卸载组件不回填，迟到的初读不会覆盖已选路径。无 bin 的面板结果丢弃。配置、日志与启动时站点发布沿用解析出的目录，MCP 只列路径时不触发初始化。相同主版本的不同 bin 使用独立键、取消和无效安装不写凭据，跨安装晚回执按源码核对，未模拟并发改名。

## 观测与边界

- [历史实机](../evidence/macos/tomcat.md)与[原独立后审](tomcat-post.md)对应 0962e780。/tmp/tomcat-goal.ArlO5c/picker2 的 55543 前台 AppKit 两次取消后均无登记文件，确认后校验所选路径、bin 映射和 server.xml。后台驱动退出 18 不计成功。fg2 的 2/2 另验重开、外部目录提供 Selected base、切回及同名替换拒绝，替换目录仍空。guard 的 5/5 含跨安装删除保护与只读列举。未将这些分段认作单次面板全流程。
- [中断补验](../evidence/macos/tomcat-base.md)对应 baseT 的 interrupted_base_keeps_previous_choice_until_retry，1/1。web.xml 同名目录阻塞时 server.xml 未发布，原映射字节未变，重建模块仍读取旧路径。移除冲突后重选，原 context.xml、先前复制文件的修改时间及旧目录 server.xml 保留，旧 revision 写新目标被拒。已有完成标记时再选未补回删除的 web.xml。该例经 Rust 正式接口，未操作用户真实数据库。

tomcat.base 的映射与中断问题已解决，APPROVED。结论限本项，不计为安装迁移、运行时全部故障或整目标通过。

PARITY module.tomcat tomcat.base tomcat-independent-post APPROVED 4725ea517a2c3dd987d5e59310e45f8309904c73ccedc7e4c838c3aaaa9f4f6e

### 2026-12-24 · 服务监测接入的影响复核

tomcat-independent-post（/root/post）复核 cc14ae39 后的 Module.tsx。ownedServiceControls 接管侧栏、组控及状态监测，过渡中拒绝组控，停止超时后仍能从侧栏发起停止。Tomcat 工具栏 BasePath、bin 绑定、选择器、凭据和按主版本取默认目录均未改。入口仍使用相同的 scan 与 refreshStatus 初始化及自有启动组目标。服务端取消 HEAD，显式重试停止时重新核验 PID，无新目录写入逻辑。noheadT 的外部目录与 TLS 用例通过，同轮双版本访问日志刷新等待失败，改为停机后核对的 nohead2 单例通过。既有 picker2 与 baseT 的目录结论仍适用。本项 APPROVED，原摘要前缀 bc58a8179fc3，已按门禁刷新唯一签名。未重跑业务，未签收服务过渡或静态安装。

2026-12-24，tomcat-independent-post 复核 documents.rs 的 access_log_date。仅 site: 分支调用，四位年份和两位日期解析失败时返回 false，月份与闰年规则未改。目录凭据、初始化及 bin 映射未变，沿用 picker2 和 baseT。本项续签，前次摘要前缀 9856f7311c29，未重跑业务。

2026-12-24，tomcat-independent-post 复核 ddadf01a 后的 Module.tsx。仅服务表状态副本隐藏 Tomcat exited 诊断，未改后台状态。目录选择、按 bin 登记和初始化不读取该表格错误字段，原目录证据有效。本项续签，旧摘要前缀 05d2fa552a53。未重跑业务或签收退出交互。

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

core.scope TC03 picker2 与 baseT 中选定目录绑定安装，初始化受阻后旧选择仍在。重试保留手写文件，目录归属未推广到其他模块。
