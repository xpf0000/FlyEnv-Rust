# 原版 Code Library 调查

**历史记录。2026-12-19 用户已取消该工具，相关新版实现及专用测试已移除。**

固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Code Library 属于 Code 分类，按语言管理分组和未分组片段。`setup.ts` 使用 localForage 键 `flyenv-code-library`，保存语言显隐、当前语言与分组、片段 ID、原始代码和转换字段。`content.vue`、`groupContent.vue` 与 `groupChange.vue` 负责筛选、批量移动和删除。进入语言时优先选择未分组片段，随后查找同语言的第一个分组。组内和未分组视图要复用同一数据。

用携带空用户资料及会话目录的原版 Chromium，在实际 IndexedDB 上运行 `tests/parity/verify-original-code-library.cjs`。将 `FLYENV_CODE_LIBRARY_PROBE_HOME` 指向新建的 `0700` 目录，`FLYENV_ORIGINAL_REPO` 指向原版仓库，用原版 Electron 启动该脚本，再沿用同一目录并添加 `--reopen`。固定实际 store、Vue、localForage 处理读写，确认和输入框使用受控适配器。已验证恢复带 Unicode 的片段，选择未分组片段，分组及片段置顶，删除取消、确认删除与组绑定，新增名称去除首尾空白。重新加载和第二个独立 Electron 进程均读回同一份资料。两次命令退出 0，临时 IndexedDB 已清理。

三次分开的变更在同一轮 800 ms 延迟内引发三次持久化请求。原版深度监听调用 `clearTimeout(timer)` 后没有保存新定时器句柄。一次受控资料读取失败触发默认语言，再次调用初始化没有重试，IndexedDB 旧数据仍在。迁移应覆盖安全的显式旧资料导入、读取失败重试、快速编辑后保存最后版本、关窗和重开，以及批量操作和不执行片段。该范围待独立前审。
