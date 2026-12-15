# 原版 RustFS 视觉基准

在 macOS、原版已安装锁定 Electron/前端依赖情况下，从 FlyEnv-Rust 根目录运行。

```sh
python3 -B tests/parity/original-renderer/rustfs-probe.py \
  --original-checkout ../FlyEnv \
  --screenshots-dir /tmp/flyenv-rustfs-original-shots
```

`composer-probe.py` 用 `git archive` 读取固定原版提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 和相邻锁定依赖，临时原版源码与 Electron 用户态由共享探针清理。窗口运行实际 RustFS Index、Config、Logs Vue、共享服务/Static、Conf/Log、Monaco 和生产 Tailwind/CSS。通过原版 `Main.vue` 同款 Element Plus locale 选择，中文空表显示“暂无数据”。英文窗口逻辑 1200×800 浅色、中文 900×800 深色并使用原版折叠侧栏宽度，均是 2× 截图。外壳只保留模块布局祖先和侧栏宽度，截图内空白侧栏用来为模块测量定位。来源于 `ui-reference` 的主页骨架继续做外观参考。

每种语言有 14 张图。`service-stopped`、`service-custom-volume`、`service-running`、`version-static`、`config-code`、`config-common`、`config-common-lower`、`log`、`error-log-missing`、`error-log-empty`、`no-installation-default`、`no-installation-service`、`no-installation-config`、`no-installation-error-log`。探针在截图前关闭已验证动作生成的瞬态成功提示，避免跨页提示落入同态图。

`layout.jsonl` 记录每图的 CSS 像素、字体、颜色、控件以及数据单元状态，`requests.jsonl` 记录两个语言各自的有装/无装流程。路径、配置和目录选择均是隔离 fixture；遵循实际 Vue 的 localForage、变更草稿与 IPC 调用。选择不同 `bin` 探查独立目录，取消不会改变，运行/停止写入受控 fixture；代码模式与 Common 的 20 个真实字段及类型由原组件生成。控制台只记录浏览器请求 URL，安装目录只记录 Static 类型，单配置 Save 只写内存，没有真实 HTTP 请求、软件安装、磁盘日志或系统浏览器启动。独立 S3/Console 实机证据单独存档。

| 原版稳定态 | EN 1200 CSS px | ZH 900 CSS px |
| --- | --- | --- |
| 五段标签框 x/y/w/h | 294/20/372.4/38 | 79/20/334.1/38 |
| 主卡 x/y/w/h | 294/78/884/702 | 59/78/819/702 |
| Service 卡头高 | 59 | 59 |
| Service 表头高、七列宽 | 53.2，140/172/140/100/120/110/100 | 53.2，140/107/140/100/120/110/100 |
| 绿色 globe 实际图标 / 按钮 | 20×20 图形 / 36×26 实测按钮 | 20×20 图形 / 36×26 实测按钮 |
| Data Directory 文字行高、Edit 图标 | 24.5 / 14×14 | 24.5 / 14×14 |
| Configuration Common 卡片布局 | 3 列，每列约 265.3 | 2 列，每列 374.5 |
| 无日志 Monaco x/y/w/h | 303/87/866/615 | 68/87/801/615 |

`Config.vue` 直接挂 `Conf/index.vue` 和 `Conf/common.vue`。后者用 `grid grid-cols-2 gap-4 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5`，同一窗口宽度内保留组序和滚动，而图中路径的字符数量取决于 fixture。原版模板、共享组件、历史约束和目录映射见[独立前审](../../../../reviews/rustfs-pre.md)。
