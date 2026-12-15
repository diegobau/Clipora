# Licensing and distribution boundaries

**Policy:** Clipora is independent and its name is provisional. ShareX is a behavioral reference only; do not copy or ship its source, binaries or artwork. Original Clipora code is offered under the [MIT license](../LICENSE); this does not relicense third-party works. Dependency and release review remain required.

## ShareX

The [pinned repository](https://github.com/ShareX/ShareX/tree/9a806cad31da045b8d474f406a2ddc20280a86df) includes GPLv3 text in `LICENSE.txt`; sampled file headers (e.g. `ShareX/Program.cs`, `HotkeyManager.cs`, `TaskManager.cs`) use wording referencing GPL version 3 and “version 2 or later.” Record the exact text for any candidate file and get clarification when the notices and top-level terms are ambiguous. Do not infer GPL-2.0-only or blanket relicensing permission from these headers.

If a derivative with ShareX code is distributed, evaluate the applicable GPL terms for the covered whole, preserve notices and attribution, mark modifications as required, provide the applicable license text and make Corresponding Source available under a compliant distribution method. Source can include build/installation scripts needed to recreate the distributed work; installation information may apply in GPLv3 User Product cases. A GitHub link alone is not always sufficient to provide exact corresponding source. “Free of charge” does not make a distribution exempt. Renaming does not remove obligations. License rights also do not grant use of trademarks.

Separate processes, plugins or dynamic linkage are not automatic license clearance; consider the actual integration and what is conveyed. If deliberate code reuse becomes valuable, document precise files, commit, notices, combined work, distribution boundary, and obligations before adopting it. Read the [GPLv3 text](https://www.gnu.org/licenses/gpl-3.0.en.html); this engineering record is not legal advice.

## Observed upstream notices (not the new product bill of materials)

| Snapshot notices under `Licenses/` | Indicative terms | Verification still needed |
| --- | --- | --- |
| Avalonia, CommunityToolkit.Mvvm, FluentFTP, Microsoft.Data.Sqlite, Newtonsoft.Json, SkiaSharp, Vortice, ONNX Runtime DirectML | MIT-form notices | Exact package versions, attribution, native assets and third-party notices. Microsoft.Data.Sqlite wrapper terms do not establish terms for all native provider packages. |
| ZXing.Net and PaddleOCR | Apache-2.0 notices | License/NOTICE, any modified-file obligations and independent model weight/dictionary terms. |
| SSH.NET | BSD-style notice | Exact SPDX expression, bundled and transitive components. |
| FFmpeg | GPL text in the upstream notice | Do not infer the license for any build solely from the notice. Identify binary/source tag, configuration, codec options, linked libs, corresponding source and redistribution terms. |
| ShareX | GPLv3 text | File notices, project-level intent, artwork, third-party resources and trademarks. |

Upstream uses both native recording and an FFmpeg path; the clone contains downloader source and a notice, which do not prove binary provenance or release contents. FFmpeg builds may have different terms depending on options and bundled codecs; builds marked nonfree are not a redistribution plan. No FFmpeg, OCR weights, icons or native binaries are approved for reuse in this phase.

## Release gate

1. Resolve exact direct/transitive dependencies and dependency licenses for each actual distribution target (installer and portable, per architecture). Record package/artifact hash, upstream revision, SPDX identifier and notice location. Include OS/runtime redistribution, models, fonts, icons, codecs and manually shipped binaries; do not count only NuGet crates.
2. Generate an SBOM from the resolved release and compare it with the packaged file list. Review unresolved, custom or copyleft licenses before any inclusion. Review vulnerability advisories for the resolved versions.
3. Ship the product license, required notices/attributions and any applicable source/offers with the release; retain the artifact-to-source mapping and signing evidence. Verify GitHub uploads do not expose secrets or test captures.
4. Perform a separate name/logo clearance and obtain publication authorization. Keep a local copy of compliance evidence for each release.

Treat a PoC dependency manifest as input to, not evidence of passing, the release gate. Review Windows and future platform native assets independently.

Original Clipora code: Copyright (c) 2026 Digital Tres. See the [third-party notices](../THIRD_PARTY_NOTICES.md) and complete the release gate before redistribution.
