# 原版 Hash Text 工具调查

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围为 `tools.hash-text`。独立前审 reviewer 为 `hash_text_pre_review`。原版在 Crypto 分类显示一个多行输入、一个共同摘要格式选择和八行结果。各行可复制当前格式的摘要。空输入仍计算摘要，格式默认为十六进制。历史 `94291e9d` 修复工具不能滚动，需保留原版有效最小窗口范围内各行结果的可达性。

`node tests/parity/verify-original-hash-text.cjs ../FlyEnv` 加载固定版实际 Vue store 与 CryptoJS，退出 0。空字符串及含中文和 CRLF 的输入覆盖八种算法、四种编码，共 64 个结果，另校验真实 store 传给剪贴板适配器的 Base64url 文本及反馈键。七种算法与 Node `crypto` 实际摘要逐项一致。标为 `SHA3` 的原版行与 OpenSSL 3.6.5 `dgst -keccak-512` 的两份向量逐字一致，同输入下与 Node `sha3-512` 结果不同。Base64url 去掉填充，二进制每字节固定八位。

独立核对路径为 `HashText/Module.ts` 注册顺序、`index.vue` 模板、`store.ts` 纯文本算法与复制调用链、`94291e9d` 的滚动修复，以及对应原版回归夹具。复跑 `node tests/parity/verify-original-hash-text.cjs ../FlyEnv`，退出码 0，输出确认 8 算法 × 4 编码和 Keccak-512 向量一致。独立预期与主调查无阻断性遗漏，前审通过。实现时须保留空串即时计算、`text` 输入字节身份、SHA3 的历史 Keccak-512 算法身份、所有行共用格式选择、每行复制当前结果，以及原版英文标签和 Crypto 分类顺序；UI 须保持 textarea 自动扩展和自动聚焦、紧凑算法前缀/复制后缀、容器滚动。实际系统剪贴板和正常窗口仍需作为实现后的 macOS 验收，不能以本原版 fixture 代替。

正式接入验收应固定输入字节和每行算法身份，覆盖 UTF-8、空输入、换行、四种编码、系统剪贴板及原版最小宽度和常规窗口。历史 `SHA3` 标签保留原版显示，算法结果使用 Keccak-512。
