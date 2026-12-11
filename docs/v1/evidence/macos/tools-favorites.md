# 工具箱侧栏收藏实测

macOS arm64，普通 `App.tsx` 入口，1200×800pt 英文浅色窗口。固定原版 `Tools/Index.vue` 会按已存 ID 顺序在左侧添加 Favorites，随后显示原工具分类。当前工具从任一入口打开时，原生对应项有选中态；切换到其他工具及移除收藏后状态同步。搜索继续筛选首页结果，左树保持可导航。旧数据中暂时不可用的工具 ID 继续保存在原顺序，没有可执行入口。

使用 7c9a1df 已编译的同机正常宿主、`a06ccf8` 的 URL 复制实现与本次 Tools TSX，执行 `python3 tests/ui/verify-tools.py --screenshots-dir OUTPUT`。第一进程收藏 Base64，切换 URL／URI 页面，分别从分类和收藏打开，再收藏 URL Parser。退出后在私有偏好中插入旧 ID `previous-tool`，第二进程恢复两个可用收藏原顺序，核对两个入口的选择，分别取消后两项从左树与首页同步消失，文件仅留下旧 ID。两个窗口退出 0，借用的构建工作树四个源文件已逐字恢复。TypeScript `--noEmit`、静态架构和 `git diff --check` 通过。

- Base64 首次尚未收藏，左树直接显示按原版序号排列的分类项。[窗口](tools/tools-base64.png)
- URI 已有 Base64 收藏，左树仍保留 Converter 里的同名入口。[窗口](tools/tools-uri.png)
- URL 同态显示收藏，两个查询项的名称和值分别可选、可复制。[窗口](tools/tools-url.png)
