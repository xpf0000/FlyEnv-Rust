# FrankenPHP 首次迁移复盘

## 续接点

未查到更早的目标复盘。按[模块记录](../modules/frankenphp-service.md)、[前审](frankenphp-service-pre.md)、[后审](frankenphp-service-post.md)、可见会话和 Git 重建。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 7315700bef3dc359b74c63fcaa6499346855b4d7。覆盖至 5328ba22ec04c3f381ed8c6388768f03d57e3197，共 22 次提交。模块专属产品截止 9c0602a5，直接共享产品截止 30699dee。下次从 5328ba22 后新增事实及以下未决项续查。

未纳入未提交产品修改。开始时已有 AGENTS.md、迁移 Skill、单模块任务书改动和未跟踪的双向核对任务书，均保留。用户七轮功能反馈共八张图，另有包权限两次确认。原图仅见本会话，其他会话未知。已提交实测见[原生证据](../evidence/macos/frankenphp-native.md)、[默认配置](../evidence/macos/frankenphp-defaults.md)、[工具条](../evidence/macos/file-tools.md)及[增量后审](file-tools-post.md)。临时日志可核对但不作为永久附件。

## 首轮实现与漏验

以下 ID 省略 `frankenphp.`。cf8d25d4 按用户要求撤掉旧目标门禁，恢复延迟初始化和版本管理。本次没有复活已删除脚本。969b7f0c 和 d04a58e4 两次记录都保留未通过项。漏验发生在局部场景，不存在整模块已获通过的依据。

- **entry、discovery**。初版服务行有字段，但窄窗右侧列难以触达，环境控件侵入固定列，悬停菜单还缺打开目录。f808b42f、5f5a4b7f、a826c4f0 分别处理。保留 verify-franken-native.py 的 narrow 与 franken-finder.py，核对滚动后固定列、实际打开的目录。正常完整 banner 和重复扫描没覆盖 stdout 末尾 2.10、stderr 开头 .2。插入空格会把截断值带入缓存，5bb47c5a 修复拼接与失效。franken_cache 的跨进程反例比只查新建缓存更有区分力。
- **catalog、static、brew**。cccd8ee6 恢复部分目录错误的空态。首次从切页开始统计漏掉启动请求，franken-offline.py 从进程启动前计数，冷启、有效缓存、过期 503 分开。真实取消和缓存重试分开验证。86f8fe7d 覆盖指定 tap 预览和导出冲突。实包链路从两次授权到实际新增 9 项、升级 5 项，卸载已经生效但刷新因信任失败仍留旧行。保留收据、链接、终端与刷新四层证据，不凭旧行重试卸载。未实做升级和清理。
- **foreground-service、sites**。cccd8ee6 修正无 import 时仍注入站点等差异。保留去掉 import 后的真实请求、失败后原 PID 和独立消费者结果。1.12.2 偶发 139，四组 LLDB 对照未捕获首次异常。项目记忆 1f802d11 与 franken-ini.py 表明空 PHPRC 目录仍可能读宿主 INI。缺少崩溃时调用栈，不能将线程数、INI 或搜索行为定为原因。

## 七轮反馈与反例

7315700b 已要求验控件展开态、文件来源和生效值，已有 ConfigActionsReview 与 LogReader。实际断言多次停在按钮、输入框和准备好的内容。没有证据证明当时量过展开后的正文矩形。

1. **logs、entry，卡片和空白**。d04a58e4 的 logs() 先由 PHP 请求写入 marker，查找后又关闭才看文本。它能验证通道，无法证明无请求时有启动输出。后审也记下无选择不建编辑器，却未挡住与 Logs.vue 常驻卡片的差异。e8b51260 修正单选组、缩略图、未选状态。首轮量到左缩进偏 11，中文确认框误用英文后更正。反例为未选择、文件缺失、零字节、追加四态，另给其他版本、错误流和运行日志各写不同标记。
2. **logs，再次要求对齐旧版**。首次现场两端 1.12.2 文件都为零，后来原版同版本 fd 1 已有 4096 字节，撤回只由其他版本解释截图的推断。1c31dc34 同机同二进制追加到文件，旧 Native 两线程为零，注释该行后 4096 字节。旧指令来自起点文件，cf8d25d4 已换新模板，旧主文件仍可保留。startup-logs 必须在会产生提示的环境实跑，不能把 4096 当成通用预期。继续禁止混读运行日志填空。
3. **config，默认配置**。初版只查首次主副本一致，default_text 仍调用初始化，重进可能显示缓存。主文件外删后点默认会重建文件。9c0602a5 改成被动读取，清洁重进重读，保留脏稿。反例覆盖打开后换副本、缺副本、删主文件后只读、显式保存且副本 mtime 不变。旧测试从产品模板生成预期，模板一起出错仍会放行。
4. **config、logs，统一工具按钮**。原版查找由 Monaco 提供，常驻连体搜索刷新是用户后续要求。47e2f7cb 统一显隐和位置，保留脏稿确认。Node 回归先测到 y=719，修正留白后通过原断言。搜索测试只量底栏与命中数，工具能点开时仍可能遮掉正文。
5. **config，搜索挤走正文**。旧容器显式 flex 默认横排，搜索占用正文宽度。修前读取编辑器位置得到 null，未量到确切位移。d0655d2c 改右上角绝对定位。反例从常用设置打开查找，比较开关前后正文和缩略图，再查内容。
6. **logs，同一问题跨页再现**。配置已改，日志仍在底部占位，修前正文高度 481 降至 432。f7a9f7e3 共用浮层。第一次追加后正文变了，匹配仍为 20，外部值更新时重新提交原生查询后为 21。静态单次命中测不到此问题。
7. **logs，移除第二行并默认跟随**。路径与复制全文原为不同控件。30699dee 按用户新要求移除路径、复制和跟随开关，高度由 86 降至 50。普通 Log/setup.ts 未见显式置底，按 AppLog/log.vue 跟随尾部，上翻暂停，回底恢复。只看首屏无法排除强制回底。

## 本次防错与验证

复盘代码 bea651d2，本文和[验收入口](../migration/README.md#单目标验收)另提交。没有产品变更。macOS arm64 上执行以下检查。

- 原来 FileSearchRefresh 只可单跑。现在 ConfigActionsReview 和 LogReader 分别执行同一组配置、日志断言。测试、夹具、共享搜索实现及各自正文组件进入摘要。修前反例沿用临时 find-before、log-before、follow-before 的失败及已提交后审，未重建旧宿主。新套件分别 2、6 项通过，独立入口 2 项通过。
- `python3 scripts/check-migration.py --probe module.frankenphp --only FrankenPHPFiles --only ConfigActionsReview --only LogReader --output "$TMPDIR/franken-retro.json"` 可复测。本轮分两次指定临时输出。新专项用冻结原版两份模板的完整 SHA，注释变化也要求复核。真实 App.tsx 跑英文默认配置、中文长日志和轮转。首轮夹具仅有版本查询，保存超时，补模拟 adapt、validate，禁止 run。240 次匹配追加至 280，上翻再追加，等到 561 行并稳定后仍在首行，回底后跟到尾标 360。没有模拟服务成功。
- `--plan` 对照 module.frankenphp 和 tool.ImageCompress。专项仅前者选中。自测用临时副本启用 num_threads 2 被拒，缺项、错命令、失败与过期摘要均拒绝。默认检查首次确实拦住旧 ConfigActionsReview 回执。另跑两项无目标参数公共套件，独立结果相同。按 migration_parity.py 的严格复算更新七份登记回执的两项摘要，/root/post 独立核对 67 个联动摘要，仅续摘要，保留原结论、引文和审查角色。专项临时回执未写入历史验收。迁移门禁 43 项、nsh check、架构检查及 diff 检查通过。

仍为 **PARTIAL**。entry、discovery、catalog、static、brew 进行中，其余四项阻塞。另有焦点与图标、非标准版本、提权日志、配置预检顺序、Host 旧字段与模板兼容、启动保护差异待核实。未重跑实包、服务、站点、打包版或其他平台。当前实窗夹具不能证明真实引擎兼容，也不替代同输入、版本、语言、主题、窗口大小的视觉后审。
