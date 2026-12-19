# Code Library macOS evidence

## Scope

The focused probe covers the 800 and 1200 point macOS main-window widths. It creates a language group and a snippet, reads `tools/code-library.json`, then starts a second app process and checks the saved group and snippet.

## Attempts

- `python3 -B tests/ui/verify-tools-code-library.py --width 1200` was started on December 19, 2026. The app did not reach the first `live_window` readiness boundary within the harness wait and the process was interrupted. No success claim is made.
- `cargo test --locked -p flyenv-tools --lib` was attempted on December 19, 2026. The local Rust 1.86.0 toolchain rejected locked dependencies requiring Rust 1.87 through 1.89. Dependencies were not upgraded.
- `python3 scripts/check-wire.py --write` regenerated `src/modules/Tools/Wire.ts` and then reached the same Rust toolchain failure in the application wire test.

## Current implementation

The bridge stores Code Library data independently in `tools/code-library.json`, validates language, group and item references, and uses revision-checked atomic private configuration writes. The TSX page exposes language selection, language visibility settings, groups, grouped and ungrouped snippets, edit, delete and move-to-top actions.

The migration remains `IN_PROGRESS` until the native macOS probe and post-review pass.
