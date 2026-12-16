# macOS 插件市场独立视觉后审

审查人 market_visual。审查基线为 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `src/render/components/Setup/Plugins/{index.vue,controller.ts}`，对照 FlyEnv-Rust `15c7a3a9` 工作树的 `src/modules/Setup/{Index.tsx,Plugins/}`、[PH12–14](plugin-host-pre.md) 和 [宿主清单](../modules/plugin-host.md)。本次只读核对既有截图、源代码和测试记录，未另启 NSH。

**结论为部分通过。** 两种窗口的市场主布局、官方锁定态、空目录及已装操作后的卡片位置符合原版。PH14 的重启兜底缺少真实接线，PH13 的忙状态与授权流程仍需补测。此结论不覆盖外部包执行或插件热加载。

## 逐组核对

逐张查看 [20 张原生窗口](../evidence/macos/plugin-market/) 对应的双倍分辨率原图，并在 [原版截图集](../evidence/macos/original/plugin-market/shots/) 选择同分辨率参照。每组都含英文浅色 1200×800 和中文深色 900×800。原版探针保留侧栏占位，原生窗口显示实际侧栏，以下只比较设置内容区。文件名按 `plugin-market-` 后的部分列出。

| 原生状态 | 对照与结论 |
| --- | --- |
| official-empty、locked | 原版同名。标题、介绍、三个分段和刷新按钮在英文下分两行，中文下同一行。空态盒子、说明和重查按钮居中。四张官方卡片保留首字渐变、版本、作者、描述及 ID 回退、已装标记、锁和不兼容禁用。按锁定图头像左缘向内取纵列，英文 x=370pt、中文 x=138pt，首个头像顶端分别为 266、212pt，两版一致。第四个头像原版 654、600pt，原生 656、602pt。头像高度均为 48pt。 |
| installed、enabled、disabled、removed | 原版 installed 对照前两种，另两种同名。开关、状态圆点、停用透明度和卸载位置一致。移除 Local Clock 后保留 Theme Preview。原版探针先升级至 2.1.0，原生保留本地 2.0.0，版本文案无法逐字验收。原生额外在列表末尾折叠本地诊断入口，未挤占首行。 |
| sources-empty、sources-submit、sources-button | 原版 sources-empty、sources。警告、添加框、已配置源、第三方目录顺序一致，空态插图可见。回车和点击均得到单条源、已清空输入和首个插件。原版使用 example.invalid 且已授权，原生用本地回环源且未授权，按钮颜色和锁属于不同状态。原版 third-party 滚至页底，原生没有对应截图，第二张卡片的完整可见性待验。 |
| license | 原生图为确认后已进入许可证页，原版 license-confirm 尚在确认框。只验去向。原版英文确认键是 OK，原生通用 AlertDialog 使用 Confirm。 |

`tests/ui/verify-plugin-market.py` 的窗口日志记录每种语言 13 次本地目录读取，未请求安装包。脚本核对锁定安装取消与确认、刷新、开关写盘、取消卸载、确认卸载后保留另一插件、两种添加源方式及移除。截图不能单独证明这些副作用。

## 待修与复验

1. **高，PH14，阻止热同步完整验收。** 原版 `c3afd872` 对安装、切换、卸载三个入口限定仅在同步失败时调用 askRestart，`043533fa:scripts/plugin-market-ui-test.ts` 对三个分支有明确断言。当前 `Setup/Index.tsx` 只传 licenses，`Plugins/Index.tsx` 需要可选的 nav.restart 才弹确认。宿主 `crates/application/src/plugins/changes.rs` 两条提交路径均返回 true，控制器测试模拟 false 只能证明信号更新。应随真实运行时接入验证三种操作提交后同步失败时弹一次确认，取消保留提示和已提交状态，确认才重启，成功时不弹窗。
2. **中，PH13–14，忙反馈不完整。** 原版 el-switch、源添加和删除均绑定 loading。当前 Cards 的安装和卸载有旋转图标，Toggle 与 Sources 的添加、删除仅禁用。复验时延迟响应，匹配原版 disabling、source-adding、source-removing，检查无重复提交及结束后恢复。原版 refresh 失败也会触发 ElMessage.error，原生 refresh 只设置页内错误。需比较 refresh-error、source-error、install-error 的可见性和恢复。
3. **低，PH12–13，外观细节。** 浅色卡片和空态阴影较弱，深色输入框、刷新按钮与卡片同色，原版更深。已装开关略靠上，操作按钮水平留白较小。当前窗口未见标题或操作被遮挡。保留原生控件时可按原版按钮 padding、开关行高和主题表面继续校正。

授权后的官方更新、第三方信任确认与同源复用、安装中、混合来源、已装空态、重启提示及失败分支尚无对应的原生同状态截图。后续沿用 `tests/parity/plugin-market/captures.cjs` 的顺序与隔离数据，补齐这些状态后再判定完整视觉通过。

## 2026-12-16 16:00 复拍复核

本节更新首审中已变化的结论。复查同窗口规格的最新截图及代码，[20 项 SHA-256](../evidence/macos/plugin-market/sha256.txt) 全部匹配。两种语言中，installed 与 enabled、sources-button 与 sources-submit 各自逐字节相同。日志仍为每种语言 13 次本地目录读取、零安装包请求。

- **PH13 偏好与运行状态。** [中文深色](../evidence/macos/plugin-market/zh-900-dark-plugin-market-enabled.png) 现显示“已保存启用偏好 · 当前无法运行”，[英文浅色](../evidence/macos/plugin-market/en-1200-light-plugin-market-enabled.png) 显示“Enabled in settings · Execution unavailable”。两者均使用灰色圆点，文字单行可见，开关与卸载仍可辨认。关闭后恢复禁用标签和淡化卡片。这是宿主尚未执行插件时的明确差异，真实启用后仍需复核原版绿色启用标签。
- **PH13 许可确认文案已修正。** `Plugins/Index.tsx` 和窗口脚本均使用英文 OK、中文确定。两种确认操作都到达许可证页。现存 license 图只覆盖跳转后页面，确认框外观仍待复拍。
- **PH13–14 忙反馈已有实现。** `Cards.tsx` 在忙时于开关上方插入 Spinner，`Sources.tsx` 在添加、删除按钮内绑定 sourceBusy 并禁用重复操作。静止截图没有这些中间帧，仍需延时观察开关是否移位、动画与操作恢复，不将其计作已验收。
- **整体仍为部分通过。** 首审其余未验项保留，尤其是 PH14 的真实热同步失败与重启确认、授权后操作、错误恢复及同状态滚动对照。
