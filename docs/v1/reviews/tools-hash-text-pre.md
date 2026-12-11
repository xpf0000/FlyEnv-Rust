# 原版 Hash Text 工具调查

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围为 `tools.hash-text`，待独立前审。原版在 Crypto 分类显示一个多行输入、一个共同摘要格式选择和八行结果。各行可复制当前格式的摘要。空输入仍计算摘要，格式默认为十六进制。历史 `94291e9d` 修复工具不能滚动，需保留窄窗下各行结果的可达性。

`node tests/parity/verify-original-hash-text.cjs ../FlyEnv` 加载固定版实际 Vue store 与 CryptoJS，退出 0。空字符串及含中文和 CRLF 的输入覆盖八种算法、四种编码，共 64 个结果，另校验真实 store 传给剪贴板适配器的 Base64url 文本及反馈键。七种算法与 Node `crypto` 实际摘要逐项一致。标为 `SHA3` 的原版行与 OpenSSL 3.6.5 `dgst -keccak-512` 的两份向量逐字一致，同输入下与 Node `sha3-512` 结果不同。Base64url 去掉填充，二进制每字节固定八位。

正式接入验收应固定输入字节和每行算法身份，覆盖 UTF-8、空输入、换行、四种编码、系统剪贴板及宽窄窗口。历史 `SHA3` 标签的兼容显示需随独立前审核对。
