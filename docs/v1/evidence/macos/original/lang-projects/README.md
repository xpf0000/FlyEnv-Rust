# Node、Python、Go 原版项目页对照

原版提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。在 macOS arm64 上从 FlyEnv-Rust 根目录执行以下命令。

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tests/parity/original-renderer/lang-projects-probe.py \
  --screenshots-dir docs/v1/evidence/macos/original/lang-projects
```

探针复用 `composer-probe.py` 的 git archive、Vite 和隔离 Electron 会话，挂载原版 `src/render/components/{Nodejs,Python,GoLang}/Index.vue` 的第一个标签、原版 LanguageProjects 列表、排序和编辑组件，以及 Node 的 package.json 抽屉。侧栏只保留原版宽度。未挂载的其他标签、项目存储、已安装版本、文件和检查更新结果使用内存数据。首次尝试被通用 IPC 占位阻断，调整探针的 IPC 别名后重跑通过。此次验证覆盖组件渲染和事件，不验证真实安装、持久化、网络或服务启动。

`original-{en,zh}-{node,python,golang}-{list,quick,menu,edit,sort}.png` 依次记录两行列表、双击版本格并展开版本、水平滚动到右端悬停更多、打开首行编辑、打开排序滑杆。Node 另有 `add`、`ports`、`package`，分别为新增默认值、附加端口菜单、package.json 脚本和依赖。英文浅色 1200×800，中文深色 900×800，均为 2 倍屏。36 张截图逐张核对尺寸和同名日志记录。右侧区域以外的空白是保留的侧栏。

`lang-projects-renderer.log` 每行由状态名和 JSON 数组组成。每个元素记录首个 CSS 类名或标签名、截取至 52 字符的文字、x、y、宽、高、字号和文字颜色。坐标单位为 CSS 像素。两种窗口下表格实际宽 940，七列依次宽 80、300、100、160、80、110、110，首行 y 约 191.2，高约 49.2。两种尺寸都需横向滚动查看最右操作列。编辑抽屉宽 550，顶部导航高 55。排序浮层 98×265，滑轨高 200。package.json 抽屉占窗口宽度 75%。
