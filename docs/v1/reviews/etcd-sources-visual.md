# Etcd 版本管理视觉复核

独立审查人 `etcd_visual`。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，原生版本 `ddf4374f1efe8d961f747a5158b00f46be4c0b0d`。复核 [E1 至 E4](etcd-sources-pre.md) 中的 Static 列表与删除弹窗。**需要修正删除确认的危险提示和取消行为**。本次不裁决 Homebrew 操作或包管理器行为。

## 同状态对照

两个窗口都是 macOS arm64、英文、浅色、1200 × 800，截图 2400 × 1600。原版左边 280 点留空以复用已有渲染环境，比较右侧模块与完整窗口中的弹窗。新版五张原生截图逐张以 `cmp` 核对提交内容。以下坐标为逻辑点，原版用 [DOM 读数](../evidence/macos/original/etcd/etcd-sources-renderer.log)，原生版用截图色带边界估测。

| 状态 | 原版 | 原生版 ddf4374 | 结论 |
| --- | --- | --- | --- |
| 初次打开 | [Static](../evidence/macos/original/etcd/original-etcd-versions-catalog.png) | [Static](../evidence/macos/etcd/etcd-versions-catalog.png) | 同样五页、Static 和 Homebrew 两个来源、发布页与刷新入口。原版卡片起点 (294,88)，新版约 (294,78)。首行 y=207 与 196，均为 59 点高，版本顺序一致。新版分段较高、表头字重较轻。 |
| 首行已安装 | [3.7.4](../evidence/macos/original/etcd/original-etcd-versions-installed.png) | [3.7.4](../evidence/macos/etcd/etcd-versions-installed.png) | 首行绿勾和 Uninstall，其余 3.6.17、3.5.36 仍可安装。新版指针留在首行，有悬停底色。 |
| 选择卸载 | [手动处理](../evidence/macos/original/etcd/original-etcd-versions-manual.png) | [手动处理](../evidence/macos/etcd/etcd-versions-manual.png) | 皆宽 600，原版 y=120、有右上关闭按钮和橙色 Force Delete，新版 y≈315、缺关闭图标、强制删除与取消同色。原版 OK 对应新版 Confirm。 |
| 输入小写 | [禁止删除](../evidence/macos/original/etcd/original-etcd-versions-wrong-phrase.png) | [禁止删除](../evidence/macos/etcd/etcd-versions-wrong-phrase.png) | 均禁用确认，原版标题改为 Force Delete、按钮为浅红。新版仍为 Attention 和浅蓝按钮，缺少原版关于链接和列表记录的警告句。 |
| 精确输入 | [允许确认](../evidence/macos/original/etcd/original-etcd-versions-confirmed.png) | [允许确认](../evidence/macos/etcd/etcd-versions-confirmed.png) | 原版第二层位置 (300,120)，高 280.5，路径粗体、按钮红色。新版居中，路径红色、按钮蓝色。两版都有备注 Release test，原版留在下层，新版在同一层可见。 |

## 交互与处置

- 原版 `63e1377a` 在 `src/render/components/ServiceManager/delDialog.vue` 引入受管目录检查和第二层确认。原版 `scripts/version-delete-ui-test.ts` 的中英文断言要求警告说明整个目录会被删除，明确说明删除范围超出链接和列表记录。当前新版 `src/components/ServiceManager/ManagedRemoval.tsx` 缺这一句，危险操作的视觉层级也需恢复。建议保留可见备注及完整路径，补齐原版两种语言的警告、标题、危险色和关闭方式。
- 实测原版第二层取消后第一层仍在。输对后取消，再次打开确认字段为空。第二层遮罩禁用关闭，错误大小写按 Enter 无效。当前原生取消调用 `finish()` 退出整个流程，需退回第一层并清空文字。复验应覆盖前后空格、回车、点击遮罩、取消重入、输入焦点以及最终只执行一次。原版历史脚本的断言经阅读核对，以下复跑使用专用探针。
- 原版目录和备注为隔离状态输入。沿用原版 `Etcd/Index.vue → VersionManager/index.vue → static/index.vue → ModuleStaticItem.runCommand → staticVersionDel → delDialog.vue`，用隔离适配器提供安装状态、目录检查和备注。卸载按钮点击后原版重新获取列表，初次探针缺 `fetchStatic` 失败，补上只读数据回填后完成两次采集。确认按钮只断言 enabled，原版未触发删除。未验证原版联网、真实文件操作、窄窗、中文深色、复制或 Homebrew 行。新版文件层实测见 [ddf4374 记录](../evidence/macos/etcd-sources.md)。

最终原版复跑退出 0，使用现有依赖，Electron 窗口离屏、禁止外部网络与实际写操作。复现使用以下命令。

```sh
python3 tests/parity/verify-original-renderer.py --views etcd-sources \
  --original-checkout ../FlyEnv --screenshots-dir "$(mktemp -d)"
```
