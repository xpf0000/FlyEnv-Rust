# EncryptDecryptText

Target-only recovery record for the text encryption and decryption tool in Tools/Crypto.

- Original source is fixed at `../FlyEnv` commit `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`.
- Stable behaviors `ENC-01` through `ENC-08` are VERIFIED for macOS arm64.
- AES, TripleDES, Rabbit and RC4 preserve CryptoJS 4.2 password-mode OpenSSL salted Base64 compatibility. Fixed-salt vectors include Chinese, emoji, newline, NUL and leading/trailing spaces.
- Production UI and routes are limited to the existing Tools module. No shared infrastructure or other tool is part of this target.
- Local UI error adaptation displays an encryption failure and allows retry. Decryption retains original empty-output behavior for malformed or wrong-secret results.
- Normal-entry, original renderer, wire, unit, UI and architecture evidence is indexed in [the macOS evidence record](../evidence/macos/encrypt-decrypt-text/README.md). The target behavior ledger is [encrypt-decrypt-text.json](../migration/tools-encrypt-decrypt-text/encrypt-decrypt-text.json).
- Current implementation checkpoint is recorded in the migration ledger. Run the listed target checks only when a relevant source, dependency, test or runtime change invalidates their evidence.
