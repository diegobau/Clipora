# Windows PoC verification record

This record separates deterministic checks from interactive and hardware tests. The committed benchmark protocol and sample script measure only the processes attributable to the launched Clipora instance. Summed working sets may double-count shared pages; private bytes are a separate measure. The two-point sample omits subprocesses that start or exit between snapshots and is not ETW or a long-duration benchmark.

Run the script against a release process with the UI open, then after closing the main window while leaving the tray resident:

~~~powershell
.\scripts\Measure-Clipora.ps1 -RootProcessId <clipora-process-id> -Seconds 20
~~~

Before wider claims, verify mixed-DPI and negative-origin screens; virtual desktop layouts with display gaps; exclusion of Clipora windows; copy/alpha in representative apps; external file drag; global hotkey collision; compositor behavior; and repeated passes under a native handle/leak profiler. The PoC does not implement window capture, general clipboard monitoring, automatic telemetry, a Linux/macOS backend or a release installer.
