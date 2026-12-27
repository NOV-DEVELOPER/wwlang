# WW module install test

This project imports every starter module and exercises the non-interactive APIs. From the repository root, start the sample module server:

```powershell
python -m http.server 8765 --directory test-server
```

In another terminal, install and run the modules:

```powershell
$env:WW_MODULE_HOME = "$PWD\target\wwtest-modules"
wwpm -S http://127.0.0.1:8765/modules/
wwpm -Q
wwc wwtest/main.ww -o wwtest/wwtest.exe
.\wwtest\wwtest.exe
```

You can run `wwpm --init` instead of installing the server feed; it installs the same starter modules from the compiler's bundled source. The optional GUI, audio, and network calls in `main.ww` are commented out so the default run finishes without dialogs, beeps, or network waits. Uncomment them individually to try those integrations.

To exercise the native window and drawing functions, compile and run the separate short demo:

```powershell
wwc wwtest/graphics_demo.ww -o wwtest/graphics_demo.exe
.\wwtest\graphics_demo.exe
```
