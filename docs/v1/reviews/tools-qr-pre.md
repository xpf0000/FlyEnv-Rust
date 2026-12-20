# QR1–4 前审

独立 reviewer /root/pre（隔离上下文）从 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 AppTool.ts、Tools/Index.vue、QRCodeGenerator、NodeFn、AppNodeFn 独立提取后与主清单核对通过。中风险，NEW 四项。原版 0dcb9869 引入，94291e9d 修滚动，afe9faff 改 Promise，41722017 rows 数字。路径历史及 git log -S useQRCode 测试路径未发现专测。Wifi、Host 和 Http Serve 独立。

- QR1 复用 Images 首位、无平台过滤、树/卡搜索、收藏及原图标，离开销毁输入。
- QR2 保留英文标签、双语标题、四级选择及两色 active-change，包括透明度、外点保留和清空回退。原版隔离 Tools 实拍卡高478，标签140，行32+18，图192，间距12。
- QR3 页面持有最新请求，卸载清理计时器并忽略迟到，Rust 纯计算。原版空串不更新、空白和超容拒绝后仍能下载旧结果，改为失效禁存。
- QR4 原版在确认后读取图，改为点击时冻结可见输入，保存期间互斥，原生面板取消无副作用。reviewer 修正了失败路径判断，macOS 写错返回 code 1 仍 resolve 导致错误 reveal。改用受控 media snapshot，写成功才 reveal，定位失败保留文件。无常驻任务。
