# Neo4j 首次迁移复盘

## 覆盖边界

未找到 module.neo4j 更早的复盘。按路径和提交重建，从 `e2239100` 后的原版调查 `b4cebf8b`、首次实现 `2914ef44`，经单目标 `92518ba5..d5f85d23` 到两轮反馈修正。产品截止 `68cbb20b1f2904d86097c12ec66a33b330cbc110`。原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。仅核对本次可见的会话、两张用户截图、Git、项目记忆和本机留存日志。未见待提交的 Neo4j 产品差异。已有 Skill、UI 基准、图标表、工具和 Homebrew 等改动保留，实窗使用当前工作区，不把这些改动作为历史要求或本轮成果。

## 为什么两次都漏掉同一个控件

原版 Neo4j/Index.vue 用小号 el-select。yarn.lock 对应 Element Plus 2.14.4。select.scss 的 caret 居中，is-reverse 旋转 180°，var.scss 给出 0.3s，默认 ease。两次反馈均要求恢复原有效果。[原版实拍](../evidence/macos/original/neo4j/README.md)和[首次后审](neo4j-post.md)已覆盖候选、选择、持久化和开合截屏。

1. **NEO1.ui.controls，静止位置。** 中文浅色三行，用户框出 Java 右侧箭头偏低。自 2914ef44 起，居中的容器中放了文本 ⌄。字体行盒居中，字形仍偏下。旧 verify-neo4j.py 确认候选顺序和绑定，frames 查八列和宽度，均未量图形。e96d9352 改为已有 ArrowDown.svg，[三行截图](../evidence/macos/neo4j/delta/java-arrow-zh.png)确认居中。该次打开和 Esc 测试只等候选出现。
2. **同一动作，展开和收回。** 用户随后给出原版展开图。首次后审明确写过“原生箭头打开时未翻转”，但 d5f85d23 的 ui.controls 以启动命中、菜单可见和缺 Java 跳转关闭，未要求这条差异单独处置。首修 SVG 仍无开合状态。既有 Skill 要求查控件默认样式和同状态交互，已有分段圆角探针只检查版本切换控件。旧规则没有对 Java 方向或时间维度设可执行条件。68cbb20b 接入逐行 onOpenChange 和原生动画值。静态截图只观测到端点，试调 transition 属性没有证明中间帧，据此不能推断 NSH 不支持过渡。[修正采样](../evidence/macos/neo4j/delta/README.md#neo1uicontrols--java-箭头开合)保留展开及 Esc 的读数。

## 同轮审查与有效反例

- **NEO1 / NEO2，固定列。** 800 点横滚后表头位置正确仍可能遮挡按钮。960 点从折叠手动展开，Java 触发器跨入 Service。只改层级未解决，87253859 按可见宽度裁剪。悬停又发现 Env 勾透到 Action，2111be14 复用裁剪。原 overlap 点启动、横滚开菜单继续保留。现在额外量启动三角左边和悬停时省略号前的空隙。
- **NEO4 / NEO5，走到真实结果。** 2914ef44 中普通读取可用，但 configTools 未传目标，Finder 走 read_target("") 被拒。只验编辑器读写无法发现这个分支。87253859 显式传 config。复开文件面板曾用不存在的输入，后改已存在的输入并核对目录和覆盖字节。只查旧库可重开也漏掉读文档会重建被移走的 data。在 f663bd2e 上追加移走后读取，首次因重建空目录而失败，a22d786d 后缺失、同名替换、链接拒绝，恢复才读取旧标记。[外部安装与旧库](../evidence/macos/neo4j-consumers.md)保留未认领根、双安装错停和独立离线建库反例。
- **NEO2 / NEO3 / NEO5 / NEO6。** f7c5a3a6 区分探测缓存与真实启动。f663bd2e 分开验证重复端口错误和同代 JVM 意外退出。72a217ea 先等空缓存刷新出 74 条再校验坏包恢复。依赖缺失、托盘、真实 PID、两端口及卸载留存沿用[增量记录](../evidence/macos/neo4j/delta/README.md)和[原实机](../evidence/macos/neo4j.md)。未用本轮夹具替代数据库或登录环境证据。

## 防错与复验

[专项脚本](../../../tests/ui/verify-neo4j-delta.py)的 frames 包含 arrow。1440×800 英文浅色 2×，两条支持行和一条警告行。取 134×24 点触发器内部像素，中心容差 1 点，核对两翼和尖端方向。打开、Esc、重开、点当前候选。[测试入口](../../../tests/ui/Neo4jArrowProbe.tsx)加载真实 App，在临时宿主观察首个以 180° 为目标的动画对象，四次约 100 ms 读值均须在端点之间，并检查参数、顺序和完成状态。早期尝试读取测试存储未取到样本，最终用测试内通知报告成功，未改业务代码。

macOS arm64 在隔离副本按文件替换，非历史整仓重建。以下反例均退出 1，当前版本 frames 退出 0。

| 替换范围 | 实际拒绝原因 |
| --- | --- |
| d5f85d23 JavaColumn，与 2914ef44 文件相同 | 局部纵坐标 24–32，中心比预期低 8.5 物理像素 |
| e96d9352 JavaColumn | 展开后尖端仍低于左翼 6.7 像素 |
| 68cbb20b 将 timing 临时替换为 set | 四张端点图均通过，缺中间值，未收到完成通知 |
| a22d786d 服务表 Index | 960 点启动三角被遮住 |
| 87253859 服务表 Index | 同宽悬停时 Env 透出 |

[验收门禁](../../../scripts/migration_acceptance.py)新增 Neo4jControls。原计划漏选的负例先红。变更后仅 module.neo4j 选中，module.clickhouse、plugin.kafka、tool.ImageCompress 均不选。缺回执、失败、仅运行 arrow 与显式目标摘要过期均拒绝。[门禁自测](../../../scripts/test-check-migration.py) 22 项、架构、默认及目标检查通过。旧八套结果不变，正式命令只追加[第九套回执](../evidence/macos/module.neo4j-probes.json)。本次提交仅含探针、门禁及其测试、回执、工作流与复盘。不重评历史 34 项。

```sh
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target" CARGO_INCREMENTAL=0
work=$(mktemp -d)
python3 scripts/check-migration.py --probe module.neo4j --only Neo4jControls --output "$work/probes.json"
python3 scripts/check-migration.py --target module.neo4j --self-test
```

需 ImageMagick、可由 java_home 找到的 JDK 21、2× 显示和正常动效。减少动态效果分支未实测。采样验证角度变化，不能判断每帧流畅度或完全证明动画对象与画面绑定，独立后审仍需对照同一行的原版动效。旧审所记弹层小三角差异继续保留，未获单独修复指令。用户原图和中间调试日志未入库，隔离复验保留可执行入口。下次从产品截止点之后及上述遗留项续接。
