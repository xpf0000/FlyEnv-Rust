# 工具箱侧栏收藏实测

macOS arm64，普通 `App.tsx` 入口，1200×800pt 英文浅色窗口。固定原版 `Tools/Index.vue` 会按已存 ID 顺序在左侧添加 Favorites，随后显示原工具分类。当前工具从任一入口打开时，原生对应项有选中态；切换到其他工具及移除收藏后状态同步。搜索继续筛选首页结果，左树保持可导航。旧数据中暂时不可用的工具 ID 继续保存在原顺序，没有可执行入口。

使用 7c9a1df 已编译的同机正常宿主、`a06ccf8` 的 URL 复制实现与本次 Tools TSX，执行 `python3 tests/ui/verify-tools.py --screenshots-dir OUTPUT`。第一进程收藏 Base64，切换 URL／URI 页面，分别从分类和收藏打开，再收藏 URL Parser。退出后在私有偏好中插入旧 ID `previous-tool`，第二进程恢复两个可用收藏原顺序，核对两个入口的选择，分别取消后两项从左树与首页同步消失，文件仅留下旧 ID。两个窗口退出 0，借用的构建工作树四个源文件已逐字恢复。TypeScript `--noEmit`、静态架构和 `git diff --check` 通过。

- Base64 首次尚未收藏，左树直接显示按原版序号排列的分类项。[窗口](tools/tools-base64.png)
- URI 已有 Base64 收藏，左树仍保留 Converter 里的同名入口。[窗口](tools/tools-uri.png)
- URL 同态显示收藏，两个查询项的名称和值分别可选、可复制。[窗口](tools/tools-url.png)

## 2026-12-19 撤项回归

用户明确取消 CodeLibrary、CodePlay、SiteSucker。移除已有 CodeLibrary 专用前后端实现、桥接口、词条、专用测试与导入工具；原版登记保留 N/A。原数据文件不参与删除。

- macOS arm64，`cargo test --locked -p flyenv-tools --lib` 14 项通过（包括并行 JSON 工作包的三项转换测试）。已撤路由、旧版导入及未知 ID 保留均覆盖。
- `python3 -B scripts/check-wire.py --write --self-test`、`python3 -B scripts/check-architecture.py --runtime --self-test`、`python3 -B scripts/check-migration.py --self-test` 退出 0。TypeScript `../FlyEnv/node_modules/.bin/tsc --noEmit -p tsconfig.json` 退出 0。
- `PATH="$HOME/.cargo/bin:$PATH" python3 -B tests/ui/verify-tools.py` 首次等待 nav-tools 失败，侧栏变长后未滚动到工具箱。测试入口加侧栏滚动后，两次正常 1200×800 AppKit 窗口均通过。既有收藏、撤项 ID 不出现在首页或侧栏、最后一个有效收藏取消后空分类消失，存储仍保留原有未知及撤项 ID。
- 独立 reviewer code_library_review 审核当前删除 diff，PASS。原版用户自定义链接使用 UUID；人为构造与已撤原版 ID 重合的自定义链接仍作为普通用户链接处理。
