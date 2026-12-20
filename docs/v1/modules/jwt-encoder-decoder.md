# JWT 编码/解码 · macOS arm64

**COMPLETE — JWT 编码/解码 macOS V1**。3 项 VERIFIED，13/13 PASSED，前后审通过，无开放项。Windows、Linux 未验。仅在命中变更时按证据索引选例复测。

目标 tool.jwt-encoder-decoder，对应 /tools#jwt-encoder-decoder。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，仓库起点 c47380e61e56c59b76833fce0cd2a9ac86232ad4，冻结实现 313e95b60b31d9032f9050d0351d94caf3638ea2。入场已有 Tools 外框等未提交改动，提交只取 JWT 增量。NEW 3，CLOSED / DELTA 各 0。

- J1 复用 Tools 页面、过滤、收藏和标题。原版 core/AppTool.ts 以 index 升序，Tools/Index.vue 按平台和分组筛选。JWT 无平台过滤，Crypto index 4，排在四项之后，其他工具沿用既有相对顺序。仅收藏 ID 随共享偏好落盘。
- J2 模块会话保存编辑内容，退出即释放。JS 保持原始键序和数字语义，编码继承 #650 紧凑化。Tools 私有 jwtSign 由 RustCrypto HMAC 和 base64 完成，合法快照中的最后一次签名可在输入错误时继续传递。
- J3 jwtRead 按原文还原两段，回传 JS 校验对象，按 token 的 alg 或下拉回退重算签名。签错仍展示内容，解析失败清空。none 仅检查空签名，不证明来源，不检查 claims。只用于本地调试。每次传递捕获签名和密钥，解码以最新代次为准。无后台服务、文件转换、长任务、权限、安装或托盘能力。

[清单](../migration/jwt-encoder-decoder.json) · [前审](../reviews/jwt-encoder-decoder-pre.md) · [后审](../reviews/jwt-encoder-decoder-post.md) · [命令、截图和检查限制](../evidence/macos/jwt-encoder-decoder/README.md)
