# JWT 前审
/root/pre 独立只读调查 c39c72df 后核实 J1–J3，通过。4ab3ef83 引入，639b1525 #650 修复压紧两段，70415963 调整样式。历史 test/spec 搜索未见 JWT 断言。旧 Vue Store 会话保留，el-alert 关闭跟随错误/结果分支，重挂重置。增加立即传递、旧 token + 当前 secret 和分支重开测试。

- tool.jwt-encoder-decoder.J1 复用 Crypto 入口、会话存储与响应式卡片，验证关闭提示、重开与布局。
- tool.jwt-encoder-decoder.J2 原样保留编辑文本，切换算法才回写。非法对象保留最后有效 JWT。
- tool.jwt-encoder-decoder.J3 按原始 JSON 验签，alg 优先、缺省回退。签错保留输出，解析失败清空。异步操作按快照传递。
