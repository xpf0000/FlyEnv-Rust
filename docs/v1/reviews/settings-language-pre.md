# 设置语言的前置调查

行为 `settings.language-selection`。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，macOS。此记录包含主代理调查和实机证据，独立前审待完成。

- `Setup/Common.vue` 挂载 `Setup/LangSet/index.vue`。后者从 `src/lang/catalog.ts` 和 `LangSetup` 提供预装与自定义语言列表、重新扫描与打开语言目录。原版目录包含 34 个内置键，涵盖 `zh`、`zhhant`、`pt`、`pt-br`；正规化保留具体键并支持传统中文区域别名。`LanguageRepository` 读取清单、支持英文本地回退，验证语言目录身份及自定义元数据。
- `src/render/core/LanguageService.ts` 通过生产 IPC 准备语言和组件语言，确认本次请求仍为最新后提交。收到成功应答后，渲染层才更新翻译和组件语言；失败从 `LangSet` 通知。`LanguageCoordinator` 管理准备令牌、失效时间、持久化、原生菜单刷新和进程间通知，原版主进程对磁盘失败的完整回滚仍需独立核对。
- 历史 `7196f85c` 与 `746b42ec` 引入协调提交及内置和自定义包接入。`885e2c2b` 删除旧脚本。本轮从其父提交 `043533fa41973ca81e9bb3863a99314fb637bbe3` 的干净临时归档运行 `tsx scripts/language-{coordinator,repository,main-integration}-test.ts` 三个脚本，均退出 0。覆盖过期和迟到令牌、自定义发现、落单读取、无效输入及主 IPC 接线；原版测试中的持久化为受控依赖。
- 原生 `src/lang/index.ts` 目前提供 `en` 与 `zh-CN`，`src/store/Preferences.ts` 在桥接 `settings.save` 前即应用选择。签名包 `9fcd5da` 的隔离设置实测保存被拒后界面变为中文，磁盘保留英文，恢复文件并重开回到英文。正常保存三个外观设置及重开通过。已有并发保存队列、设置持久化及主题存储需要随对应变更验证。[签名包证据](../evidence/macos/packaged-onboarding-9fcd5da.md)
