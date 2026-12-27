# WW repository handoff

This file records the project state and the work that remains. Read it with `README.md` before changing the language or packaging flow.

## Project state

- Rust workspace crates: `wwlang` (lexer, parser, AST, Rust codegen), `wwc` (compiler CLI), and `wwpm` (module installer). `ww` (REPL) and `wwr` (runtime packager) do not exist yet.
- `wwc` translates WW to Rust source and invokes `rustc`. The output is a native executable, but compilation requires a Rust toolchain on `PATH`; this is not a direct WW machine-code backend.
- The 38 listed keywords are recognized. The implemented language slice includes imports, functions, objects, enums, arrays, control flow, exceptions, defer, and a limited async executor. Semantic/type checking is still shallow. WW parameters default to integers unless a module declares supported parameter types; return types are inferred with limited rules.
- `wwpm --init` embeds and installs the 14 files in `stdlib/`. The HTTP directory feed is `test-server/modules/`, with those same 14 source modules plus `hud.ww` used by an import example. Keep every matching starter module byte-for-byte synchronized when editing one.
- `graphics` and `window` wrap basic Win32/GDI host calls. Their public functions are WW source; small OS primitives are emitted by `wwlang` codegen. Non-Windows window/drawing calls currently return `false`.
- The NSIS script is `installer/wwlang.nsi`. It installs `wwc.exe` and `wwpm.exe` per user, adds its install directory to the HKCU user `Path`, broadcasts the environment update, and removes its own Path entry when uninstalled. `dist/` is ignored; rebuild the installer to regenerate `dist/WW-Setup-0.1.0.exe`. Rust is not bundled.
- `wwtest/main.ww` exercises non-interactive APIs. `wwtest/graphics_demo.ww` opens a short-lived native window and exercises GDI drawing.

## Verified on Windows

- `cargo test --workspace`: 20 tests passed (1 `wwc`, 16 `wwlang`, 3 `wwpm`).
- `cargo fmt --all -- --check` passed.
- `cargo build --workspace --release` and `makensis installer/wwlang.nsi` succeeded.
- `wwtest/main.ww` was installed from the local HTTP feed, compiled, and run. The graphics demo also compiled and ran.
- NSIS silent install/uninstall smoke check confirmed the install folder is added to and removed from user `Path`.
- The default `%LOCALAPPDATA%\WW\modules` directory was cleared after tests. No modules are installed by default; the user intends to install them.

Useful commands:

```powershell
cargo test --workspace
cargo fmt --all -- --check
cargo build --workspace --release
makensis installer/wwlang.nsi
python -m http.server 8765 --directory test-server
```

For an end-to-end feed check, set `WW_MODULE_HOME` to a temporary directory, run `wwpm -S http://127.0.0.1:8765/modules/`, compile `wwtest/main.ww`, then remove the temporary directory. The compiler also accepts `WW_MODULE_HOME` and `WW_MODULE_PATH` for import resolution.

## Work still needed

### Language and compiler

1. Add a real semantic analysis pass with symbol scopes, duplicate/undefined name errors, object member checks, and reliable expression/return typing. Current codegen inference is not a substitute for semantic analysis.
2. Define and implement typed function return syntax and consistent parameter types for user code. Fix arrays/indexing and object/member semantics beyond codegen shortcuts.
3. Improve compilation diagnostics with source spans for semantic/backend errors. Add tests for the new rules and negative cases.
4. Replace the Rust-source backend if the native backend requirement remains strict, or make `rustc` a deliberate documented/runtime dependency with a stable discovery and error path.
5. Implement `.wwc` project options beyond the current `main`, `name`, and `output` settings, including version and icon metadata where supported.

### Modules and runtime host

1. Decide the supported contract and platform matrix for every module. Current APIs are a useful first slice, not complete game-development libraries.
2. Expand `graphics`/`window`: current GDI calls use immediate `GetDC` drawing and do not provide a retained frame buffer, repaint handling, vsync, resize events, text/font controls, image loading, alpha, or accelerated rendering. Add reliable paint lifecycle and input/event handling.
3. Expand `audio`: current support is a short beep and synchronous WAV playback/stop, with no mixer, streaming, volume, or concurrent playback.
4. Improve error reporting for `file`, `network`, and `os`; several host helpers collapse failures to `false` or an empty string. Review recursive directory removal and path behavior.
5. Add useful tests for module edge cases and OS-specific behavior. Keep APIs/policies in installable `.ww` files and host support small.
6. Add packages only when the runtime actually implements them; avoid no-op APIs advertised as complete.

### Package manager and distribution

1. Add module metadata/manifests, versions, dependency resolution, update behavior, install rollback, and integrity checks. Current `wwpm` has URL/file/directory/archive installation, list, remove, and starter initialization only.
2. Ensure installation does not rely on shell utilities without a clear error/fallback; archive and HTTP behavior currently depends on `curl`/`tar` availability.
3. Implement and package the separate REPL (`ww`) and runtime packaging tool (`wwr`) if those original executable requirements still stand.
4. Decide whether the installer should bundle a Rust compiler or require a preinstalled `rustc`. The current NSIS installer only installs WW executables and a prompt shortcut.
5. Add versioning and an installer build/release process. The current installer is a local per-user Windows package only.

## Git / GitHub note

The GitHub repository is `https://github.com/NOV-DEVELOPER/wwlang`, default branch `main`. The Git CLI credential was unavailable during the first push, so the project tree and later installer PATH fix were published through the connected GitHub integration. Local `master` and remote `main` contain the same tracked source state but have different commit histories. Before the next CLI push, sign in and reconcile/fetch the remote; do not force-push or overwrite `main`.

The currently published GitHub commit after the installer PATH fix is `94fa6da55b7cb2c31a91de7f2895962bb88dcef0`.
