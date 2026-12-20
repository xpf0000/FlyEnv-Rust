# 文件信息独立前审

Reviewer `/root/pre`。原版 `../FlyEnv` master 干净，HEAD `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。新版 main `6beb34b62580daaabc7f3f4196b1e746e5edd054` 已有工具箱及其他未提交修改，按当前工作树核对共享入口。先独立读源和历史并发出发现，再接收 FI01–05。本文只报告源码前审，不代替运行验收。

## 从正式窗口进入

- 原版 `src/render/components/Main.vue` 提供语言环境、全局侧栏和路由。全局侧栏展开 280、折叠 45，`Tools/{Module.ts,aside.vue}` 的 30 点图标和标题进入 /tools。另有 `FloatBtn/index.vue → Tools/flowButton.vue` 打开 90% 抽屉，关闭保留组件。新版沿用侧栏正常入口，不把抽屉生命周期作为切换工具的预期。
- `src/render/core/AppTool.ts` 按 index 排序，`Tools/FileInfo/Module.ts` 为 Development、FileInfo、3、fileinfo.svg。工具箱 `Index.vue` 卡片内 12，目录 240 可折至 0，树行 30、图标 15。右侧内距 16，折叠、首页、搜索、添加依次排列。首页收藏和全部工具网格按窗口为 2/3/4/5 列，间隔 16，图标 30。目录、首页、搜索和收藏共用选择。标题行 55，text-xl 后间隔 8 接 like 插槽，空心 20、实心 24。store 持久化收藏和自定义项，文件路径和结果属于页面实例。
- 新版 `src/modules/Tools/Module.tsx` 继承窄窗低于 1000 初始收起目录、搜索过滤卡片和已有工具子集。FI01 放在 regex-tester 后符合当前子集，原版还有 RequestTime、SSLMake 等 index 2。核验 800/1200 时需对齐两层侧栏、语言、主题和滚动位置，检查星标、首页返回及重新进入。

## 独立行为与异常

依据 `Tools/FileInfo/Index.vue`、`src/render/style/{index,light,dark}.scss`、`src/render/util/{NodeFn,Index}.ts`、`static/preload/preload.js`、`src/main/core/AppNodeFn.ts`。

- FI02 独立纵滚区 FileInfoDroper 全域接收首个文件，含结果区，阻止默认和冒泡，通过 webUtils 取路径。整屏内居中宽高 70% 的点击区，虚线 2、圆角 10、上传图 100、间距 20，深色 #ccc 边白字，浅色用主题。中英文提示，openFile 单选，取消或空不动。watch 同一路径不触发。
- FI03 有路径即保留上方选择区并追加可选文本结果，内距上下 40 左右 12。路径标题，带边框的纵向两列，右标签空。先 stat 跟随链接，大小以 1024 进位、两位去尾零、0 Bytes，右列原值。create/change/access/modify 分别取 birthtime、ctime、atime、mtime，本地 formatISO 至秒带时区，右列原始毫秒可带小数。目录仍有属性。缺失路径时旧 fs_stat 在检查 err 前序列化 stats 并调用方法，可能抛错。
- FI04 属性显示后原版并行启动五个流，成功逐项更新，读错对应项空。MD5、SHA-1、SHA-256、SHA-512 小写十六进制，SHA-512-Base64 编码原始摘要。各跨两列，SHA-512 显式折行。用空文件、多块二进制和带空格中文路径对照系统输出，核对完整复制、源内容不变，读取可能更新访问时间。
- FI05 全部结算后原版每帧下移 60 至底，可回滚重选。卸载解除拖拽监听、取消滚动帧。原版未取消流，跨路径可能混用旧值，且全局 selector 可能滚错实例。需覆盖 A 慢 B 快、卸载重开、失败后重选和取消不覆盖。

## 历史与复核结论

git log 按目录及 -S getFileHash、fs_getFileHash 回查并读 diff。15da3b12 从 shell 改 IPC 流式读，滚底改按剩余距离向下取整。608cd61a 加入 SHA-512 两种输出。当前 test/spec 与全历史同类路径 -G 'getFileHash|FileInfoDroper' 未见专属断言，未运行原版测试。

主清单 FI01–05 覆盖上述行为。接受同路径失败重试、缺失报错清旧、非普通文件保留可用属性并避免阻塞、单次分块读取同时更新四种摘要并复用 SHA-512、同源读取失败五项空、代次隔离与 Rust 任务取消回收。独立成功的 stat 应保留。前审通过，实机交互、同状态图和系统结果由后审核实。

清单索引按上文顺序为 tool.FileInfo.FI01、tool.FileInfo.FI02、tool.FileInfo.FI03、tool.FileInfo.FI04、tool.FileInfo.FI05。
