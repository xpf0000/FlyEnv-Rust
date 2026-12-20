# WiFi 二维码 · 独立前审

/root/pre 在收到主清单前独立调查 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，交换后核实 WQ1–4 通过。凭证与文件按高风险处理。9b1cf6a3 起点无此入口，原版 master 干净，新版 main ahead 23 已有 Tools、主题、测试及文档等工作区修改。只提交目标差量。

- WQ1 AppTool.ts glob → Tools/Index.vue → WifiQRCodeGenerator/Module.ts，Images 1 在普通 QR 后，同图标，无平台过滤。继承目录、搜索、卡片、收藏和标题，页面重开清空。
- WQ2 index.vue 按原序保留英文标签、密码眼睛与切换保值、隐藏、两组可筛选 17/2 项。useQRCode.ts 五字符转义、不裁剪、nopass 忽略隐藏、匿名优先。PEAP 必选第二阶段，None 合法。非 PEAP 未选原拼 PH2:undefined，改省略。密码字段重建恢复掩码。
- WQ3 复用双色实时 RGBA、M、1024、192 预览。原 watch 无效时仍可保存旧凭证，改立即隐藏结果和下载。页面拥有 queryTool 代次，卸载取消计时并丢弃迟到结果。超容可恢复。
- WQ4 NodeFn → AppNodeFn 写完再定位，复用 saveToolQr 单次不可变快照、系统创建/覆盖/取消、受控写入、错误释放重试。没有长期任务、服务、版本、网络接入、账号或配置链。只持久化收藏与明确导出。

git log -- 组件目录及 -S useWifiQRCode --all，0dcb9869 引入，3e7b8558 / 860ed2b9 多语言，ade8411f IPC，afe9faff 修复 Promise 成功后定位及拒写提示。未找到历史 WiFi 专测。原版共享样式 index/light/dark.scss、Element Plus form-item 与实际窗口度量作为基准。

WQ3.5 增量前审 /root/pre 核实连续调色不应卸载预览。相同内容和纠错级别允许保图，更新期间禁存，凭证变化立即撤图。
