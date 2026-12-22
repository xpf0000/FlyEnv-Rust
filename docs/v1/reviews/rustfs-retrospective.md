# RustFS 首次迁移复盘

## 续接边界

未找到更早的 module.rustfs 复盘。按路径历史、项目记忆和[迁移记录](../modules/rustfs.md)重建，覆盖基点 2914ef44、调查 564dce45、早期实现 c1132ebe 至本轮开始时产品截止 **14dad9ba8f6396ec06cc1851fcd945e9701b0645**。其间单目标增量起点 c4e5cba7，首次正式关闭 58398a9c。原版固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。可见用户反馈一轮两图，返修一次。没有证据表明返修后复发。

已提交依据见[早期实机](../evidence/macos/rustfs.md)、[增量和返修截图](../evidence/macos/rustfs-delta.md)、[前审](rustfs-pre.md)、[后审](rustfs-post.md)。本轮未纳入未提交产品变更。工作区原有 Skill、基准、工具、Homebrew、主题及图标表等差异保留，正例在该工作区运行。用户原图仅见本会话，临时失败日志不作为长期附件，其他会话未知。以下探针、门禁、自测、回执增项及说明属于本次复盘，不改变产品或历史验收结论。

## 一轮反馈里的两个状态

1. **RFS1/RFS5，服务页悬停控制台**。原版 Rustfs/Index.vue 仅运行时显示绿色 20px 地球，图形有 10px 左边距。c1132ebe 将该间距置于 36×26 按钮内部。前审记下了间距，未区分控件之间的间隔与内部对齐。58398a9c 的 RFS.console.browser 能查到点击产生的连接和登录页，仍允许图形偏右。14dad9ba 换用已有 IconButton 的 success 样式，去掉内部偏移。
2. **RFS1/RFS2，版本管理悬停 Static 旁主页**。原版 VersionManager/index.vue 图形也是 20px。517b9161 在显示来源时单独把按钮压至 24×32，RustFS 无标题且有 Static，恰好命中。旧 verify-shared-tables.py 只比较标签与按钮的纵向中心，24 点宽同样通过。14dad9ba 移除共享宽度覆盖并补尺寸断言。两处统一 32×32 是用户要求同规格后选用的公共默认值，原版未规定该点击区域。

当时已有按层核对尺寸和同状态实拍的要求。RFS.ui.frame 检查列数，RFS.ui.controls 检查固定列、字标和字段数量，RFS.ui.extras 检查页签等显隐。八套探针没有同时测两个悬停背景和图形，后审也未记录这种量测。没有依据将原因归为未点击真实入口。返修增加了真实服务 icons 脚本，但未被目标门禁选中。

## 交付前反复出现的误判

- 可见不等于完整。RFS1 的 Common 长字段有可访问名称仍被截断，单缩 gap 未解决，a1e579b2 在卡宽小于 270 且键长至少 22 时缩内边距，复测 800/1200/1440。地球按钮再次暴露了只验外层的问题。长文案仍需按[修前与修后](../evidence/macos/rustfs-delta.md)人工比对。
- 路径和监听都需要核实实际对象。RFS4 旧路径可跟随替换软链，测试一度把环境安装总数写死，重开仍占用旧 provider。a666d213 以自建路径、释放后重开和 dev/inode 验证。RFS5 预览版 TLS 已监听仍返回 503，保留同连接 HTTPS 就绪检查。fcbf11b2 用占端口及真实进程退出验证同代只报一次，脚本包装改变可执行身份的结果已排除。8f4bc1c9 补浏览器配对和登录页。以上沿用原实测，本轮未重跑服务。
- RFS2/6 遇到限流后按重置时间复测，卷标记按磁盘纠正为 .rustfs.sys。宿主重建、工具链优先级错误均按失败处理再复跑。保留 RFS3 导入另存原文件不变及取消对照。旧字符串首次绑定前的实体替换仍不可追溯，坏缓存重取到取消的边界不扩大。

## 防错和验证

[单目标门禁](../migration/README.md#单目标验收)只给 module.rustfs 增加 RustFSControls。复用 [icons 实窗步骤](../../../tests/ui/verify-rustfs-delta.py)，在[独立 App 宿主](../../../tests/ui/RustFSControlsProbe.tsx)提供一行安装和同 bin 运行状态，实际进入服务与版本管理、悬停和截图。无真实下载、进程或浏览器。2× 中文浅色分别检查点击区、64×64 像素背景、约 30 像素图形直径和双轴偏差不超过 1 像素。颜色、主题、图案及提示语的完整性仍需独立看图。

macOS arm64 用 git archive 提取 58398a9c 的 App.tsx、src、assets、plugins、contracts，隔离副本加载同一夹具与当前 NSH 宿主。首次漏取插件和契约导致导入失败，补齐后重跑，未将构建错误计为检出。

| 1451 点窗口输入 | 本轮实测 |
| --- | --- |
| 交付版两处均保留 | 服务 36×26 被拒 |
| 仅将旧服务按钮改为 size-8，保留内部左距 | 尺寸通过，横向墨迹 27–56，相对中心向右 10 物理像素，被拒 |
| 仅替换为 14dad9ba 的 RustFS/Module.tsx | 服务通过，版本 24×32 被拒 |
| 当前实现 | 1451、800 两个入口共四态通过 |

用 `python3 scripts/check-migration.py --plan` 分别核对 module.rustfs 和 module.minio。旧回执实际报 missing probe。自测另拒绝错误命令、非零退出、摘要过期，覆盖六个选择样本。复跑用 `python3 scripts/check-migration.py --probe module.rustfs --only RustFSControls --output /tmp/rustfs-controls.json`。本轮[正式回执](../evidence/macos/module.rustfs-probes.json)只新增该项，其余八项沿用。全局和目标 --self-test 各 26 项、check-architecture.py 通过。经 App 导入的 tsc 仍报 Neo4j/Module.tsx:76 的既有 TS2339。仅覆盖 macOS arm64 指定缩放及主题，本轮没有重新验收其他平台或业务。
