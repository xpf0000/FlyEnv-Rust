# Redis 常用配置独立前审

行为编号 `redis.common-fields`。独立前审 visual。

原版固定在 c39c72d。Redis/Config.vue 将配置页的六个常用项映射到当前选中版本的 redis-<major>.conf 和 redis-<major>-default.conf。空选没有文件名。控件的后备值如下，配置已写出的值优先。

| 指令 | 控件后备值 | 原版操作与正式验收 |
| --- | --- | --- |
| port | 6379 | 有效端口按所选 major 保存。用临时非特权端口从实际连接验证。 |
| timeout | 0 | 原版 macOS 新模板为 300。切默认后读模板的 300。 |
| maxclients | 10000 | 正整数。通过受管 Redis 回读实际生效值。 |
| databases | 16 | 正整数。用实际 Redis 选择库验证。 |
| requirepass | 空 | 带空格、引号、等号、分号、井号的合成字符串应作为一个值。未支持认证探活的后端应明确拒绝非空值，保留原稿和进程。 |
| maxmemory | 0 | 核实数字和 Redis 容量单位。允许 0，未知或超出支持范围时报错。 |

历史中 84c12ba4、dc4e5407、b2428d09、1ef3d3ee、ade8411f 均改变了读写/路径/草稿处理。最近的 4d6bb6e0 合并词条。b8607b93 引入按 major 的配置归属。平台模板可在 static/tmpl/{macOS,Linux,Windows}/redis.conf 对照。旧 Rust 验证实例 config::parse 只将 port、timeout 转为可变运行参数，同时限制回环、关闭持久化。正式模式另验 macOS 已实现的 RDB/AOF 和常用项。

**独立执行。** 在 macOS 用原版已安装的 @vue/compiler-sfc 编译固定 Config.vue 的 script setup、通过真实 Vue ref/watch/nextTick 调用 onTypeChange 和修改项。文件适配器不接个人配置；编辑器接收器只记录内存草稿。原版采用 500 ms debounce。合成文件依次含一条注释 port、两条活动 port 和一条被注释的 maxmemory。界面取第一个活动 port；改值后它将三条 port 一并重写，同时删除了原来注释的 maxmemory。requirepass 的合成值中首个等号和分号在读回时丢失。此结果解释了新版需要修正的行为，验收不能用简单正则替换来判断完整性。

**实施裁定。** 保留六项、原顺序、启用状态、文稿切换与默认的用户意图。对有效重复标量取最终活动行，单次编辑只改该行；关闭项时移除对应活动项，保留原注释。保护其他行、空行、EOL、带引号的值和暂不支持的表达式。草稿改动和导入/恢复默认只有显式保存才写入。校验同内容不同 major 的 revision 与晚到操作，认证失败文案避免回显值。产品支持、旧 harness 支持与真实 Redis 执行分列验收，Linux/Windows 模板阅读不代替实机服务测试。
