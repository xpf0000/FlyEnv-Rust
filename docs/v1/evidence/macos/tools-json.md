# JSON Converter macOS evidence

## Scope and baseline

- Original source pin: `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`.
- Product scope: macOS desktop. Windows and Linux are outside this migration.
- Original behavior review: [tools-json-pre.md](../../reviews/tools-json-pre.md).
- Implementation work: Rust JSON conversion and generation, native splitter preference, TSX page, module registration, and focused UI/native coverage.

## Verification

- macOS arm64, fixed-original probe: `FLYENV_JSON_PROBE_HOME="$probe_home" "$electron_bin" --user-data-dir="$probe_home" "$PWD/tests/parity/verify-original-json-tool.cjs"` passed. It validates parsing, URL handling, recursive sorting, empty/scalar edge cases, and all eight original code-generation targets against the pinned source and WASM.
- macOS arm64, `PATH="$HOME/.cargo/bin:$PATH" cargo test --locked -p flyenv-tools --lib json_converter`: passed, 3 tests. The generator fixture asserts original signatures for TypeScript, Go Struct, Go BSON, Java, Kotlin, Rust, MySQL, and JSDoc.
- macOS arm64, `PATH="$HOME/.cargo/bin:$PATH" nsh test tests/ui/JsonConverter.test.tsx --target macos` passed at 800 and 1200 points. The fixture verifies both editable panes, recursive sorting and its reset after new input, export of edited output, tab isolation, empty import, and ignoring stale conversions.
- The NSH standalone TypeScript compiler passed `--noEmit -p tsconfig.json`.
- The original screenshot command is `python3 tests/parity/original-renderer/tools-json-probe.py --screenshots-dir <output>`. It mounts the fixed FlyEnv Tools and JSON Vue components with the original Monaco editor and styles. Only the enclosing desktop shell and system ports use fixture adapters. The 800- and 1200-point captures show the same nested sample in English light appearance.
- `PATH="$HOME/.cargo/bin:$PATH" python3 -B tests/ui/verify-tools-json.py --screenshots-dir /tmp/flyenv-json-converter-evidence` exited 0. At both 800 and 1200 points the normal app showed the two editors and complete output toolbar, applied sorting and reset it on a format change, restored per-tab output, and handled actual AppKit Open and Save cancellations. The Open panel loaded a JSON file and an empty file. The Save panel wrote the manually edited output byte for byte, the app displayed its success notice, and accessibility confirmed Finder selected the exact private export.
- The [checked-in paired captures](tools-json/) are `original-tools-json-{800,1200}-en-light-json.png` and `json-converter-{800,1200}-en-light-json.png` in the same output directory. Both sets show the same input JSON, four-space generated output and first tab. The native screenshots show the production app shell, and the original probe reserves its width while mounting the original Tools shell. The screenshot scripts generate both sets on demand.
- Independent [post-review](../../reviews/tools-json-post.md): changes required.

## Deliberate adaptations under review

- The original output layer treats valid JSON `0` and `false` as empty and emits its parse-failure tip. The migrated converter serializes them as valid JSON scalars. Clearing an input resets its result instead of repeating its previous parsed value. Both cases have focused regression coverage.
- The original TOML integer path yields a JavaScript `BigInt` that fails during JSON deep-copy serialization. The Rust implementation keeps TOML integers as signed or unsigned JSON numbers and emits valid JSON. This is an intentional error-path correction.
- The original UI persists splitter width in `localStorage` under the misspelled key `PWS-JSON-LeftStle`. The migration stores the equivalent width through the existing Rust private tools preference route, avoiding browser-local persistence in NSH.
- The JSON-specific native Open panel uses the original file type list. Save captures the output when the panel is opened and suggests an extension for the chosen output language. AppKit owns the destination and overwrite confirmation. The NSH SaveDialog uses AppKit defaults for hidden files. The original Electron dialog explicitly enables them.
- The NSH editor supplies syntax colors, line numbers, and code folding through the shared theme and native editor. The original uses Monaco with its own colors, minimap and format-on-paste support. The production Tools header and catalog are shared with the other tools. At the app minimum width, splitter bounds are calculated from the actual available content area.

## 2026-12-19 Goal closure

The three post-review findings were resolved and verified on macOS arm64, Apple M1. The independent pre-review and post-review are recorded in [tools-json-pre.md](../../reviews/tools-json-pre.md) and [tools-json-post.md](../../reviews/tools-json-post.md). Post-review approved the target with no blocker or high-priority findings.

- Same-format PHP, YAML, XML and PList routes now call their formatters. `PATH="$HOME/.cargo/bin:$PATH" cargo test --locked -p flyenv-tools --lib` passed all 18 tests, including same-format formatter and semantic round-trip assertions.
- Descending and ascending sorting put canonical JavaScript integer-index properties first in numeric ascending order, then sort ordinary keys in the requested direction. Nested values and array order are covered by the Rust test. The real wire route test checks descending order and PHP same-format output. `PATH="$HOME/.cargo/bin:$PATH" python3 scripts/check-wire.py --write --self-test` passed its five bridge-contract tests and drift fixtures.
- Split persistence reports `hasSavedWidth` through Rust and the typed wire contract. The default and explicitly saved `720` cases are distinct. `nsh test tests/ui/JsonConverter.test.tsx --target macos` passed 3 of 3 tests at 800 and 1200 points, including saving 720.
- `PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:$PATH" nsh check` passed. `PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:$PATH" python3 scripts/check-architecture.py --runtime --self-test` passed. `python3 -B -m py_compile tests/ui/verify-tools-json.py` passed.
- `PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:$PATH" python3 -B tests/ui/verify-tools-json.py --screenshots-dir /tmp/flyenv-json-converter-goal` exited 0. Normal Tools navigation at 800 and 1200 points verified both panes, tabs, sort and format controls, AppKit open/save cancellation, populated and empty file import, byte-exact edited export, Finder selection, saving splitter width 720 to the isolated preference file, and relaunch readback at both window widths.
- The [800- and 1200-point production captures](tools-json/) were refreshed from this run and inspected alongside the fixed-original captures. Windows and Linux are outside the macOS V1 acceptance platform. A signed package was not needed because the changes use the existing Rust tools preference route and do not alter packaging, permissions, application identity, or runtime loading.

## 2026-12-19 Select popup visual fix

The user reported that the JSON output-format menu rendered as unstyled text over the editor. The page had supplied a custom Select trigger without styling the popup, search field or option rows. Added the same themed popup treatment used by the adjacent Tools Select controls, plus an accessible search field. The current debug host hot-reloaded the change.

- `PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH" nsh check` passed.
- `PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH" nsh test tests/ui/JsonConverter.test.tsx --target macos` passed 3 of 3 tests at 800 and 1200 points. Both test widths open the format selector, verify its accessible search field and JSON Minify option, then close it with Escape.
- `PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH" python3 -B tests/ui/verify-tools-json.py --screenshots-dir /tmp/flyenv-json-select-style-fix` exited 0. The existing real AppKit import/export, tab, sorting and 720-point save/reopen flows passed at 800 and 1200 points. Menu-open captures were inspected and stored as [`800-point`](tools-json/json-converter-800-target-open-en-light.png) and [`1200-point`](tools-json/json-converter-1200-target-open-en-light.png) evidence.
- The independent targeted post-review is recorded in [tools-json-post.md](../../reviews/tools-json-post.md) and passed. It confirmed the popup classes match the existing themed Tools Select, both menu-open screenshots are fully visible, and the tests exercise open, close, and choosing an option.

The initial `nsh check` attempt selected system Rust 1.86 and failed its toolchain compatibility check. Re-running with the installed stable Rust 1.100.1 passed. No goal-relevant test remains open.

`VERIFIED` — `tools.json-converter` only. This closes the JSON Parse goal and does not change the status of other Tools targets.


## 2026-12-19 JSON Minify output display fix

The user reported that JSON Minify left the output pane apparently empty while the input remained visible. The converter had returned the minified string, but the output editor retained a stale selection/viewport when its controlled content changed. The output editor now remounts when switching into or out of JSON Minify, resetting its selection and viewport to the start of the new output.

- `PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH" nsh check` passed.
- `PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH" nsh test tests/ui/JsonConverter.test.tsx --target macos` passed 3 of 3 tests at 800 and 1200 points. The format-switch regression starts with distinct pretty-printed input, chooses JSON Minify, verifies the editor value and unchanged input, edits the remounted output, then restores JSON.
- `PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH" python3 -B tests/ui/verify-tools-json.py --screenshots-dir /tmp/flyenv-json-minify-final` exited 0. The real AppKit workflow passed at both window sizes, including minify switching, tabs, sorting, import/export, and splitter save/reopen. The minified result is visible in the [800-point](tools-json/json-converter-800-minified-en-light.png) and [1200-point](tools-json/json-converter-1200-minified-en-light.png) captures.
- `git diff --check` and `python3 -B scripts/check-migration.py --self-test` passed.
- The output editor remount resets its cursor and scroll position on JSON Minify transitions. The regression confirms the editor remains enabled and editable after remounting. Independent targeted post-review is recorded in [tools-json-post.md](../../reviews/tools-json-post.md) and passed.
