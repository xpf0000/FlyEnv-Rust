# Nginx 首次迁移复盘 · macOS arm64 · 2026-12-24

## 范围与截止点

未找到更早的 Nginx 专项复盘。从 `484e78f8` 后首个隔离实现 `507ac7ce`、桌面入口 `4cdddbd9` 回查直接相关的历史。按[独立前审](module.nginx-pre.md)冻结原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，本次单模块起点 `def1b833c7ae00cd2cd6a108125ec22c2a5e0468`，首次交付 `8ef31049`，最后产品修改 `9b6fae8d`，覆盖至 `43d6a12a0043655f2cbe46c2d14d3a88310a8397`。只覆盖可见反馈及可追溯历史。调试启动请求用于观察，Neo4j 和 ohmyrust 清理未计入 Nginx 行为。

- 已提交的实现、[首轮实测](../evidence/macos/module.nginx/final.md)、前后审与下表修正相互核对。起点已要求双向追溯和独立审查，也建议用新目录调试。只测隔离根不能推出正常升级行为。
- 未提交的 AGENTS.md、迁移技能、单模块任务书、未跟踪的双向任务书与前审四份摘要完全相同，作为背景保留，无待纳入的产品差异。项目记忆 `migration.data-root` 与 `migration.original-installations` 对应两次用户决定。
- 用户七张标注图来自本会话。仓库没有这组用户原图的完整可重放会话。以下区分历史截图、历史日志与本次新测，未运行旧程序或重拍原版。

## 按操作追踪

行为 ID 省略 `nginx.goal.` 前缀。原版路径相对上述固定提交。

| 动作与反馈顺序 | 为什么过了，何时修正 | 可区分的检查 |
| --- | --- | --- |
| 启动时日志不可写，用户明确取消原版 root 日志备份 | 原版 fork 启动前有备份路径。该项在交付前调整，`0ae767d1` 保留原文件并报具体原因。既有 PID 保护仍有效。 | [log-prepare](../evidence/macos/module.nginx/log-start.md) 检查只读失败、文件与运行中 PID 不变、恢复后重试。无需真实提权。 |
| 首次交付后默认配置不符、日志为空，继而确认共用全局根 | `d1c5e592` 还原部分模板，后审发现默认副本过期、站点与换行问题，`b8059a6b`、`cb105b69` 修复。首次交付的测试在私有根造文件再读回，未走原版 RunPath。旧根有内容时曾实测 No Logs。`32d035eb` 统一根、模板、干净重入与日志，`d10b40da` 复测。原版 `src/main/utils/RunPath.ts` 自 `05a55a2f` 已有 FLYENV_DATA_ROOT，按用户条件保留。 | [default-file、restore、read-log](../evidence/macos/module.nginx/alignment.md)。临时 HOME 并存两个旧根和私有哨兵，改默认先不写盘，保存核字节，再改磁盘重进。两份日志用不同标记，不能只看同一条 404。 |
| 图一清日志仍在右下角，随后指出没有动画 | 原版 Log/setup.ts 和 Conf/setup.ts 共用 MessageSuccess。Rust 早期 LogView 默认回调发 Log cleared，首轮脚本还等待该文本。`a478082f` 修正清空入口，`4d7cf37f` 验位置，静态终帧无法证明过渡。`c69c75e1` 加入动效，`f5464dd6` 验证。 | [clear-log](../evidence/macos/module.nginx/toast.md) 与 [动画](../evidence/macos/module.nginx/toast-motion.md)。保留 verify-nginx-log-errors.py --motion 的失败、重试和自动关闭检查。堆叠位移、减少动态效果此前只核过代码。 |
| 图二 Homebrew 多一排按钮，图三 MacPorts 提醒挤占列表 | Gate A2 起保留的固定公式入口与 `c89ba719` 行操作并存。原版 Nginx 未传常驻 footer，首轮只验行流程。MacPorts 成功时 stderr 的旧索引提醒来自工具，原版按 stdout 解析。用户要求隐藏。`dfe2ec11`、`8fd61559` 分别收回额外展示。 | [brew](../evidence/macos/module.nginx/brew-footer.md) 包管理器可用时核唯一行操作、四个底栏 ID 均为零，缺失时仍有引导。[port](../evidence/macos/module.nginx/port-notice.md) 核成功过期提醒消失、其他诊断保留。 |
| 图四保存配置又出现右下角路径，图五额外 Search、检查与重载 | `86a045a7` 的保存回调传路径，清日志修复没覆盖它。首轮 verify-nginx-default.py 要求 Saved 且主动点了多余的 reload。共享控件默认工具也没有按原版 Conf/tool.vue 逐项反查。`99191fd4` 统一提示，`ed55bffa` 对齐工具栏。 | [save](../evidence/macos/module.nginx/global-toast.md) 与[工具栏](../evidence/macos/module.nginx/config-toolbar.md)。真实保存与清空依次触发，各自只出一条顶部 Success。无三项额外控件，⌘F 另由原专项脚本覆盖。 |
| 图六错误图标的叉偏下 | 框居中仍可能有字体基线偏移，位置和动画检查均不能检出。`a18827a0` 改用 SVG，`acbbfddc` 留图。 | [图标](../evidence/macos/module.nginx/toast-icons.md)。自动量控件中心线，人工对比同尺寸、语言与主题的单行成功、双行错误、处理中图形及关闭符号。 |
| 最后一张图中两版都显示 Unmanaged | `34bf1ca9` 的私有安装收据规则沿用至 `8ef31049`，改根后仍把无收据当成禁止卸载。StaticVersions 与 `32d035eb` 的旧根脚本都要求错误结果。原版 src/fork/module/Nginx/index.ts 336–338 按 AppDir 识别。`9b6fae8d` 恢复正常操作，`43d6a12a` 记录同类入口，用户明确不追加确认后替换文件场景。 | [static-ui、uninstall](../evidence/macos/module.nginx/original-installations.md)。看得到已安装标记仍可能无法操作，必须核两行启用、取消无写入、确认后选中行恢复安装且另一行仍可用。不要据此授权删除 PATH 或 Homebrew 程序。 |

## 可保留的做法

- [selection](../evidence/macos/module.nginx/selection.md) 在 `31724d8a` 后增加退出期间同路径换版，首次失败才暴露单凭路径的不足，`a6faa02d` 复测身份及偏好 mtime。把变化放在两次真实启动之间。
- [switch 与缓存](../evidence/macos/module.nginx/switch-cache.md) 用在途请求跨过轮询，检查失败后重试。缓存命中同时验证 0 次归档抓取、传输 0 字节及解包前 100%，保留独立计数对照。未重新测性能。

## 本次新增保护与实测

本次只改[专项脚本](../../../tests/ui/verify-nginx-legacy.py)、[门禁](../../../scripts/migration_acceptance.py)、[负例](../../../scripts/test-check-migration.py)、[开发手册](../../DEVELOPMENT.md)及回执、复核记录。单独本地提交，用本文件的首次 Git 提交定位。未改产品代码，未重开或重判旧验收。

- `python3 scripts/check-migration.py --plan` 分别检查 module.nginx 和 module.apache。原计划中的 StaticVersions 只验证组件输入。新增 NginxUpgrade 只选中 Nginx。`--probe module.nginx --only NginxUpgrade` 在临时目录试跑，最终另跑并仅追加[正式回执](../evidence/macos/module.nginx-probes.json)。沿用原十项，独立[后审](module.nginx-final-post.md)复核关联摘要。缺项、失败、命令错误、摘要过期分别有门禁反例。`python3 scripts/check-migration.py --self-test` 41 项通过，`--target module.nginx` 通过。
- macOS arm64，1200 × 800，App.tsx，`python3 -E -B tests/ui/verify-nginx-legacy.py --upgrade` 通过。临时 HOME 使用版本探测脚本，不启动服务。以两个临时脚本副本作对照，访问日志混入错误标记，界面仍有访问标记但互斥断言失败。另一副本在保存提示关闭后跳过 log-clear，等待第二条提示 5 秒失败。正常输入通过。它们是人工反例，不证明旧程序曾串读。临时失败日志未入库。
- `python3 -B tests/ui/verify-nginx-legacy.py <临时目录> --catalog` 另跑本机真实服务与在线目录。首次看到 Install 时另一行仍禁用，StaticController 并行刷新目录和安装列表，忙状态尚未释放。改为最多等 15 秒，仍要求第二行可操作且文案为 Uninstall，重测通过。两行使用同一可执行文件的副本，只证明目录隔离。真实版本选择见[既有证据](../evidence/macos/module.nginx/lifecycle.md)。

## 下次续接

从产品截止 `43d6a12a` 后的新增反馈、未解决项和复发问题继续，排除本次纯复盘改动。PID 提示截图只能证明当时拒绝启动，缺进程属主及可访问性证据，不能断定误报。若复现，核对 service.rs 的前缀、PID 与属主再判断。保留有界日志和无特权重读等[已知差异](../evidence/macos/module.nginx/alignment.md)。在线目录版本变化需要重新选取可用的两行。离线门禁未覆盖在线卸载、真实双版本、动画逐帧或字形像素。未重跑其他模块、发行包、Windows、Linux。
