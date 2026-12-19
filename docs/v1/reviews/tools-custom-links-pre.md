# 原版自定义工具与收藏文件调查

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围为 `tools.custom-links-and-legacy-preferences`。

原版 `Tools/store.ts` 在应用运行根读写 `app.tools.json`。`like` 按用户收藏顺序存工具 ID；`custom` 是 `{id, label, component, isCustom, type, index}` 的工具对象，其中 `component` 是链接。新增工具放在自定义列表首位，编辑沿用原 ID。`Tools/Index.vue` 在用户确认后删除工具并去掉关联收藏；侧栏和工具首页都用同一个目录解析收藏。`add.vue` 要求名称与链接非空，链接的打开由应用外部浏览器接口完成。

`node tests/parity/verify-original-custom-tools.cjs ../FlyEnv` 加载固定版真实 `AppToolStore` 与 Vue 响应式状态，在临时应用目录以原格式 `app.tools.json` 保存和重开。已有 Unicode 名称与两个收藏顺序读回；新增、重复收藏、按 ID 编辑及删除关联收藏通过。夹具将外部浏览器接口接到请求记录，只验证传递的 `https` 示例链接。文件读写使用真实本地文件，测试以受控等待模拟磁盘响应，观察到 `doAdd` 清掉忙态并结束时文件仍是旧值，实际写入随后发生。命令退出 0。

Rust 已有工具收藏在其私有 `tools/app.tools.json` 保留 `custom` 和未知字段。正式迁移需要显式从早期运行根选择、读入兼容文件，保留稳定 ID、顺序及未知项，并将旧内置 ID 对应到当前目录。自定义链接的实际打开、保存冲突、取消、删除与重开需走正常窗口验收。允许的链接及旧项保留方式须随独立前审核对。

## 旧数据独立前审

独立 reviewer 从固定原版的 `ServerManager.ts`、`RunPath.ts`、`Tools/store.ts`、`Tools/Index.vue`、`Tools/add.vue` 和 `util/Index.ts` 确认用户文件是运行根的 `server/app.tools.json`。macOS 默认检查 `~/Library/PhpWebStudy` 与 `~/Library/FlyEnv`，隔离运行可用 `FLYENV_DATA_ROOT`。`1665386d` 已包含收藏去重和删除联动，`29c4fc5e` 确立同名文件及按 ID 编辑、前插，`e3a3d0ff` 引入外部打开。原版自定义 ID 由 `uuid()` 生成，为 32 位 ASCII 字母数字。

Reviewer 独立执行原版存储夹具，并执行固定 `Index.vue` 的首页、侧栏及收藏计算段，使用 38 个实际注册定义。原夹具里的 `UrlParse` 是不显示的未知 ID，实际 ID 为 `url-parse`。现已注册的五个原版 ID 均直接保留。原版按记录顺序显示可解析收藏，未知项继续留在磁盘。新导入入口需要保留这一差异。

导入由 Tools 持有目标文件及锁。AppKit 选择绝对路径，Rust 仅读取新版数据根之外的副本。现有项目保持顺序并优先处理同 ID，缺失项目按原副本顺序追加。无效自定义字段或重复自定义 ID 拒绝整份副本。现有同 ID 指向不同链接时，预览标明跳过，且跳过该链接的来源收藏。预览绑定源内容和目标修订，取消或离开无需回收后台任务。确认以一次原子写为终态，重复导入相同内容没有可新增项目。来源文件的其他字段仍保留在副本，当前目标文件的其他字段随原字面值保留。
