# SystemEnv 后审

/root/post 独立对照 c39c72df、572ac32b..41234cba、工作树外框、八对截图、Rust 与 AppKit 日志，增量复核 a90e6447 和更新后的探针。APPROVED，ENV01–06 无开放项。

- ENV03 初次 Finder 证据不足。AXDocument 在对照实验为 nil，改用专用新建目录窗口名和选中项，实测通过。不能由此单独证明完整路径，绝对路径由 Rust 白名单与正式请求限定。
- ENV04 编辑器拦截 Esc，显式按确认框、查找、抽屉顺序处理。真实替换、取消组合输入、Esc 销毁与重开通过。
- ENV05 保存期间草稿可继续编辑。仅当当前草稿仍等于提交文本才显示成功。连续保存通过，迟到提示分支由代码审查确认。
- ENV06 旧字段拒绝不能代替系统保护。新增实际系统路径只读单测通过，结合界面禁用、系统文件不变和隔离写拒绝断言。
- 原版渲染隔离外框和工具集合，NSH 保留真实应用导航。高亮、行号、当前行、只读滚动条、警告图标和面板存在原生差异，未见关键内容错位。详见[证据](../evidence/macos/system-env/README.md)。

覆盖 tool.SystemEnv.ENV01 入口、tool.SystemEnv.ENV02 候选、tool.SystemEnv.ENV03 定位、tool.SystemEnv.ENV04 抽屉、tool.SystemEnv.ENV05 保存、tool.SystemEnv.ENV06 文件边界。
