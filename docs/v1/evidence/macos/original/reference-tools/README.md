# 原版 Tools 实拍

使用 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的源码和已安装依赖，在 macOS 15.0.1（24A348）arm64、Electron 39.8.10 的隔离窗口中运行原版 Tools 父容器、工具注册、Vue 页面、共享 SCSS、语言运行时和 Element Plus 语言加载器。系统侧栏保留原版宽度，占位区域为空。

```sh
python3 -B tests/parity/original-renderer/reference-tools-probe.py \
  --original-checkout ../FlyEnv \
  --screenshots-dir docs/v1/evidence/macos/original/reference-tools
```

| 主窗口 | 主题与语言 | 系统侧栏 | 工具内目录 | 工具主区域 |
| --- | --- | --- | --- | --- |
| 1200×800 | 浅色，英文 | 280 | 展开 | x563 y85，594×686 |
| 800×600 | 深色，中文 | 45 | 折叠 | x88 y85，669×486 |
| 1200×800 | 浅色，越南文 Git | 280 | 展开 | x563 y85，594×686 |

全部采用 2× 缩放。精确尺寸、滚动位置和字体信息见 [layout.jsonl](layout.jsonl)。

- HTTP 全分类、WebDav 搜索及无匹配恢复。搜索框为 548×30 和 623×30。
- MIME 初始表格、JPEG 双向查询及查询失败后的空数据。下拉框为 528×32 和 603×32。渲染器通过隔离边界接收原版依赖 `mime-types` 3.0.2 和 `mime-db` 1.54.0 提供的 1015 种 MIME 类型和 1239 种文件扩展名。夹具检查同一个渲染器离开再返回时复用已加载数据。
- Git 英、越文正文和中文标题加英文回退。复制单行后显示成功提示及两秒勾号。首个双行代码块高 64，复制按钮 30×24。
- Regex 原版九张表和正文末尾两个参考链接。脚本断言传给浏览器边界的准确 URL。

18 张 PNG 由探针成功后写入。剪贴板、外部浏览器和偏好文件调用由专用夹具记录，原版应用数据与系统剪贴板均隔离。
