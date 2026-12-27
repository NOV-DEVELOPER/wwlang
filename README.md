# WW

WW is a small programming language and Rust-based toolchain aimed at game projects. Its core syntax and compiler are separate from the optional modules that provide file, OS, GUI, audio, input, timing, and networking APIs.

## Build and use

```text
cargo build --workspace
wwpm --init
wwpm -Q
wwc examples/native_modules.ww -o game.exe
makensis installer/wwlang.nsi
```

The NSIS installer adds its per-user install directory to `PATH`, so `wwc` and `wwpm` are available in new terminals. `wwc` emits a native executable through the Rust compiler (`rustc` must be installed and on `PATH`). Source imports are compiled into the resulting executable, so running it does not require WW to be installed. `.wwc` project files can set `main`, `name`, and `output`; other settings are currently ignored.

## Modules

The language core has no game APIs. `wwpm --init` installs a starter set of source modules under `%LOCALAPPDATA%\WW\modules` (or `WW_MODULE_HOME`): `math`, `geometry`, `random`, `physics`, `animation`, `file`, `os`, `gui`, `audio`, `input`, `time`, `network`, `graphics`, and `window`. These APIs are ordinary `.ww` files. For example:

```ww
import file;

file.write_text("save.txt", "level=1");
```

Small host primitives for OS access live in the generated executable; high-level module APIs and their behavior live in the installable WW source. `wwc` searches project `modules` directories and installed module paths (`WW_MODULE_PATH`, then the user module directory). `wwpm` accepts HTTP(S) URLs for individual files, directories, and supported archives, and supports `-Q` to list and `-R <name>` to remove modules.

The starter APIs include integer helpers in `math`, coordinate and overlap checks in `geometry`, deterministic seeded values in `random`, movement/drag helpers in `physics`, and frame/progress helpers in `animation`. `file` includes existence, read/write/append/copy/rename/remove, directory, fallback-read, and write-if-missing helpers. `os` exposes the platform, working directory, environment, command-line arguments, and exit. `gui` provides dialogs; `window` provides a native window and event polling; `graphics` draws rectangles, lines, and text with GDI; `audio` plays WAVs or a short tone; `input` checks virtual-key state; `time` provides a millisecond clock and sleep; `network` fetches text or checks a TCP endpoint. The server feed also includes a tiny `hud` module used by `examples/installed_import.ww`.

For a full install test, see [`test-server/README.md`](test-server/README.md) and [`wwtest/README.md`](wwtest/README.md).

## Language support

The lexer recognizes the complete 38-keyword set, including all boolean and logical keywords. The current parser/backend support imports, objects with fields and methods, enums, aliases, arrays, functions, conditionals, loops, exclusive-end ranges, switch cases, break/continue, throw/try/catch, defer, and async/await with a small executor. WW function parameters currently default to integers; source modules can use explicit `name: type` parameters for `int`, `float`, `bool`, and `string`.

## Current limits

This is an early compiler implementation. Windowing and drawing use basic Win32/GDI primitives on Windows; non-Windows builds compile with window and drawing calls returning `false` until a platform backend is added. This is immediate-mode 2D drawing, not an accelerated renderer. The separate interactive REPL and `wwr` packaging engine are not implemented. Native compilation currently uses Rust as a backend, rather than a direct machine-code generator, so compiling games requires `rustc` on `PATH`.

## Architecture decision

The shared `wwlang` crate owns lexing, parsing, and code generation. `wwc`, `wwpm`, and the other command-line tools remain separate executables. Installable libraries are WW source, while generated native programs include only the low-level host support required by this implementation. Module APIs can evolve independently of the language core.
