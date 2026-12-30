# Third-Party Notices

The Vela compiler (`vela`) has no external Rust dependencies.

The companion tools (`vela-lsp` and `vela-studio`) bundle or link the following direct third-party components. Transitive dependencies carry their respective licenses in `Cargo.lock` and `ide/web/package-lock.json`.

## Vela Studio Frontend (`ide/web`, embedded into `vela-studio`)

| Package | Version | License |
|---|---|---|
| `@codemirror/autocomplete` | 6.20.3 | MIT |
| `@codemirror/commands` | 6.11.0 | MIT |
| `@codemirror/language` | 6.12.4 | MIT |
| `@codemirror/lint` | 6.9.7 | MIT |
| `@codemirror/search` | 6.7.2 | MIT |
| `@codemirror/state` | 6.7.4 | MIT |
| `@codemirror/view` | 6.43.11 | MIT |
| `@fontsource/inter` | 5.3.0 | OFL-1.1 |
| `@fontsource/jetbrains-mono` | 5.3.0 | OFL-1.1 |
| `@xterm/addon-fit` | 0.11.0 | MIT |
| `@xterm/addon-web-links` | 0.12.0 | MIT |
| `@xterm/xterm` | 6.0.0 | MIT |

## Vela Studio & LSP Rust Crates (`ide/server`, `ide/lsp`, `ide/wasm`)

| Crate | Version | License |
|---|---|---|
| `axum` | 0.8.9 | MIT |
| `tokio` | 1.53.1 | MIT |
| `portable-pty` | 0.9.0 | MIT |
| `rust-embed` | 8.12.0 | MIT |
| `getrandom` | 0.4.3 | MIT OR Apache-2.0 |
| `serde` | 1.0.228 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.145 | MIT OR Apache-2.0 |
| `libc` | 0.2.177 | MIT OR Apache-2.0 |
