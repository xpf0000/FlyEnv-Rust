# Flutter 独立复审 · macOS

对照 [前审](flutter-pre.md)、[清单](../modules/flutter.md) 和 [实测](../evidence/macos/flutter.md)。仍在进行。

flt_post 检查 SDK 探测、命令、卸载和绑定后发现三项 P1，随后参与修复。flt_recheck 未参与实现，重新核对修改与定向测试，确认以下三项闭合。

1. General、Quick 和 Doctor 使用 SDK 期间可被版本管理移除。现在按可执行路径持有租约，取得后核对路径和回执，仅阻止该版本卸载。项目创建与编辑也持有租约。项目常驻服务沿用原运行时保护。
2. 受管 SDK 原地 upgrade 或 channel-switch 会使回执或渠道归属失真。此处有意限制，提示改走版本管理，外部 SDK 保留原操作，失败也刷新详情和安装列表。
3. 旧项目绑定只核对启动器。现在保留探测时相同的元数据快照，项目启动前复核，版本文件单独变化也拒绝旧绑定。

flt_recheck 对照官方模板另报两项 P1。创建时原版附加配置会删除模板必需依赖，新实现将用户选择叠加到新模板上，编辑仍支持主动移除。macOS 的 AppInfo.xcconfig 纳入快照与修订校验，iOS 和 macOS 不覆盖其他 ID，保留 RunnerTests 后缀。文件回归及官方 package 测试已通过，待独立复核。与原版一样，存在 YAML 内容变化时会重新序列化 pubspec，可能改变注释和格式。

flt_recheck 再次核对创建叠加、AppInfo 和注册重试，确认两个项目 P1 已闭合。继续检查官方 3.41.9 的 create_base.dart 时发现复用 Android 规则会改变 Apple 已有的大小写和连字符，且把模板驼峰改成下划线。现留空或未修改时沿用原值，非法输入给出警告，覆盖 com.Example.my-App 与 test_app。flt_visual 复查确认 Apple ID 分支已纠正。Android 未修改的 ID 也保留。

flt_visual 独立检查双语 28 张窗口与 14 张抽屉流程图。核对五卡、272 点详情栏、命令中心、服务和版本表、项目行、520/620 点抽屉及预览。实测 960 点展开侧栏时 Doctor 和 Detected Value 被裁剪，改为受可用宽度约束的命令间距与横向表格。编辑页名称、组织、包名按原图缩到 156 点，创建页保留全宽。测试环境设置 en_US.UTF-8 以免继承无效的 C.UTF-8。实机 SDK 与原版探针的来源、路径和设备数据不同。深色卡片沿用 NSH 主题，Doctor 标题及渠道切换位置仍有约 6–10 点差异。

960 窗口复核后修正了横向表格的垂直高度。按 49 点表头、每行 49 点和空表 60 点保留位置。复拍几何断言及下半屏实测见[证据](../evidence/macos/flutter.md)。未对真实设备、用户 SDK 的原地升级及所有插件模板作端到端验收。
