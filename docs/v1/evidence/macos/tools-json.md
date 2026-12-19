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

## Current status

`IN_PROGRESS`. The fixed-original probe, focused Rust and UI tests, and the normal AppKit workflows at 800 and 1200 points passed. The independent post-review found same-format output, integer key order and the explicit 720-point splitter preference still need work. Drag-and-relaunch and localized dark appearance remain unverified.
