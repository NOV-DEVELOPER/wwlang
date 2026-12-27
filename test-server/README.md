# Local WWPM test feed

The `modules` directory serves source modules for WWPM. It includes all starter modules (`math`, `geometry`, `random`, `physics`, `animation`, `file`, `os`, `gui`, `audio`, `input`, `time`, `network`, `graphics`, and `window`) plus `hud` for the earlier import example.

From the repository root, start the local server:

```powershell
python -m http.server 8765 --directory test-server
```

In another terminal, install the feed into an isolated module home and compile the full sample:

```powershell
$env:WW_MODULE_HOME = "$PWD\target\wwtest-modules"
wwpm -S http://127.0.0.1:8765/modules/
wwpm -Q
wwc wwtest/main.ww -o wwtest/wwtest.exe
.\wwtest\wwtest.exe
```

`wwpm --init` can be used instead of the feed install to populate that module home with the starter modules bundled with WWPM. The `wwtest` project imports all modules and safely exercises their non-interactive APIs. It includes optional GUI, audio, and network checks as comments.

For the small single-file install check, install `hud` and run:

```powershell
wwpm -S http://127.0.0.1:8765/modules/hud.ww
wwc examples/installed_import.ww -o target/installed_import.exe
target/installed_import.exe
```

The sample prints `health: 75`.
