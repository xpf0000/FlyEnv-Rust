# 原版自定义工具与收藏文件调查

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围为 `tools.custom-links-and-legacy-preferences`，待独立前审。

原版 `Tools/store.ts` 在应用运行根读写 `app.tools.json`。`like` 按用户收藏顺序存工具 ID；`custom` 是 `{id, label, component, isCustom, type, index}` 的工具对象，其中 `component` 是链接。新增工具放在自定义列表首位，编辑沿用原 ID。`Tools/Index.vue` 在用户确认后删除工具并去掉关联收藏；侧栏和工具首页都用同一个目录解析收藏。`add.vue` 要求名称与链接非空，链接的打开由应用外部浏览器接口完成。

`node tests/parity/verify-original-custom-tools.cjs ../FlyEnv` 加载固定版真实 `AppToolStore` 与 Vue 响应式状态，在临时应用目录以原格式 `app.tools.json` 保存和重开。已有 Unicode 名称与两个收藏顺序读回；新增、重复收藏、按 ID 编辑及删除关联收藏通过。夹具将外部浏览器接口接到请求记录，只验证传递的 `https` 示例链接。文件读写使用真实本地文件，测试以受控等待模拟磁盘响应，观察到 `doAdd` 清掉忙态并结束时文件仍是旧值，实际写入随后发生。命令退出 0。

Rust 已有工具收藏在其私有 `tools/app.tools.json` 保留 `custom` 和未知字段。正式迁移需要显式从早期运行根选择、读入兼容文件，保留稳定 ID、顺序及未知项，并将旧内置 ID 对应到当前目录。自定义链接的实际打开、保存冲突、取消、删除与重开需走正常窗口验收。允许的链接及旧项保留方式须随独立前审核对。
