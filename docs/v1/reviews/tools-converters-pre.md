# 工具箱、Base64 与 URL 前审

参考固定原版 c39c72d。`Tools/Index.vue` 由实际登记的工具和自定义链接组成。分类树、搜索、首页、收藏与深色均使用同一个目录状态。`Tools/store.ts` 在应用根的 `app.tools.json` 保存 `like` 和 `custom`，收藏顺序与 ID 要保留，删除自定义工具会去掉关联收藏。工具分别注册并按平台筛选。首段先提供正式注册、检索、收藏和两件实际工具；自定义链接、悬浮入口与其余工具持续迁移。

| 原版参考 | 验收 |
| --- | --- |
| `Base64StringConverter/index.vue`、`store.ts`、`src/render/util/Base64.ts` | 独立的标准及 URL 安全开关、Unicode 文本、数据 URI、标准空白、URL 安全填充和规范编码拒绝。输入改变后立即更新，输出可复制。无效输入清空之前结果。 |
| `URLParse/index.vue`、`store.ts` | 使用 WHATWG 绝对 URL 解析，并显示协议、凭据、主机、端口、路径与原查询。查询键解码，空值保留，重复键按最后一项显示且顺序保持初次插入。用户只能按操作复制，解析自身不访问网络。 |
| 94291e9d 的工具滚动修复 | 窄窗和长输入仍能到达工具结果和复制动作，滚动位于业务面板。 |

`node --experimental-transform-types tests/parity/verify-original-tool-converters.mjs` 在 macOS arm64 调用原版的实际 Base64 工具，另核实 URL 组件使用的 WHATWG 字段和查询行为。夹具只用临时示例字符串，未打开外部 URL，也没有读取用户工具配置。
