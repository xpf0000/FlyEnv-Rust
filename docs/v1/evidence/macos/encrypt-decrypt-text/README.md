# EncryptDecryptText macOS arm64 evidence

Target `EncryptDecryptText`, behaviors `ENC-01`–`ENC-08`. Fixed original FlyEnv commit `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`. New implementation uses the registered Tools routes and normal Tools page entry.

## Original page and production entry

Wide-window follow-up for `ENC-08`. The original Vue grid fills its content area, with two equal columns and a 12-point gap from 1280 points. The original renderer fixture applied a 280-point left inset at 1280, so its measured 331-point cards describe only that capture. The earlier NSH screenshots below predate the correction. In the macOS debug window, the old layout reproduced 331-point cards with 272 points of unused space on each side at a 1519-point viewport. The registered desktop regression now asserts both content edges, equal widths and the 12-point gap at 1280 and 1519 points, and checks vertical stacking at 800. Both `python3 tests/ui/verify-tools-encrypt-decrypt-text.py` and `nsh test tests/ui/EncryptDecryptText.test.tsx --target macos` passed on macOS arm64.

- Pinned original renderer run: `python3 tests/parity/original-renderer/tools-encryption-probe.py`, exit 0. It asserted the original plaintext, default key, default ciphertext and decrypted plaintext before capturing the page.
- [Original 800 px Chinese dark](original-tools-encrypt-decrypt-original-800-zh-dark.png) has vertically stacked cards. [Original 1280 px English light](original-tools-encrypt-decrypt-original-1280-en-light.png) has adjacent cards. The capture log records actual card coordinates and dimensions in [renderer.log](renderer.log).
- The initial desktop-entry screenshots are [800 px Chinese dark](encrypt-decrypt-app-800-zh-dark.png) and [1280 px Chinese dark](encrypt-decrypt-app-1280-zh-dark.png). They record the original defaults through the registered module route before the wide-window correction. [800 px English light](encrypt-decrypt-ui-fixture-800-en-light.png), [1280 px English light](encrypt-decrypt-ui-fixture-1280-en-light.png), and [800 px Chinese dark failure state](encrypt-decrypt-ui-fixture-800-zh-dark.png) are mock-client component captures. `nsh test tests/ui/EncryptDecryptText.test.tsx --target macos` asserts the error banner, clears stale output, confirms retry dispatch, checks the bilingual title, and checks card positions and widths. Registered Rust route behavior is covered separately by the production wire test.
- `python3 tests/ui/verify-tools-encrypt-decrypt-text.py --screenshots-dir docs/v1/evidence/macos/encrypt-decrypt-text` exited 0 after the final target layout change. It opened the normal desktop entry, enabled Tools in an isolated visibility fixture, and used production routes to encrypt and decrypt the exact Unicode/newline/NUL text with all four algorithms. It also checked randomized salt output, secret clearing, 800/1280 layout and captured the default state. `nsh test App.tsx --target macos` passed the additional app entry smoke check. The component fixture remains separate for deterministic failure/retry UI checks.

## CryptoJS compatibility

Node CryptoJS 4.2 used passphrase mode with fixed salt bytes `0001020304050607`, passphrase `my secret key` and exact plaintext `"  中文🙂\n\u0000x  "`. The resulting OpenSSL salted Base64 vectors are:

| Algorithm | Base64 ciphertext |
| --- | --- |
| AES | `U2FsdGVkX18AAQIDBAUGB1hAkyGPHKrABhmAbhYr4Im0hqDjfKl8vzUBpSd9Fip/` |
| TripleDES | `U2FsdGVkX18AAQIDBAUGB6W5nEn8u+9K4fLj9XiHb/+iZR/Y6pf27w==` |
| Rabbit | `U2FsdGVkX18AAQIDBAUGB1iZohjIDVI5ji7A+R3zQWOw` |
| RC4 | `U2FsdGVkX18AAQIDBAUGBzJxZQlDeSMRXgO020RcbeRi` |

The Rust unit test compares these vectors and their exact round trips. The registered wire test also runs all four algorithms with the same Unicode/newline/NUL input, then checks the original input bytes after decryption. The target unit tests also cover empty input and secret, malformed AES padding, partial final CBC blocks, UTF-16-code-unit Base64 parsing and wrong RC4 secret behavior. The production wire asserts distinct ciphertexts for consecutive identical encryption requests.

## Commands and results

| Check | Result |
| --- | --- |
| `cargo test --locked -p flyenv-tools --lib encrypt_decrypt_text -- --nocapture` | 4 passed |
| `cargo test --locked -p flyenv-application --test wire serialize_bridge_contracts -- --nocapture` | 1 passed, includes all four production operation round trips |
| `python3 scripts/check-wire.py --write --self-test` | Passed, 81 DTOs/enums and 547 module methods matched; drift cases rejected |
| `python3 scripts/check-architecture.py` | Passed |
| `nsh check` | Passed |
| `nsh test tests/ui/EncryptDecryptText.test.tsx --target macos` | 1 passed, mocked UI fixture for interaction/layout/failure states and bilingual title |
| `nsh test App.tsx --target macos` | Passed normal app build and entry smoke check |
| `rustfmt --edition 2024 --check` on the three changed Rust files | Passed after formatting only the target files |

Rust checks use rustup 1.100.1 because the system Rust 1.86 cannot build this NSH app. The toolchain's `rust-objcopy` emits a missing `libLLVM.dylib` warning while stripping debug information. The test commands complete successfully. An initial original-renderer capture attempt exposed a missing fixture-adapter copy in the new capture wrapper. The wrapper was corrected and the later capture completed both original viewports. The initial harness failure is preserved in [failure.log](failure.log).

Windows and Linux are outside this macOS V1 Goal. No external system software, account data or persistent user data was accessed.
