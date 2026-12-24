<img src=".github/banner.svg" alt="Ember: photo library and non-destructive RAW editor" width="100%">

<sub>Banner: a crop of Ansel Adams’ public-domain photograph, from a historical LightCraft capture. [Image provenance](assets/ATTRIBUTION.md).</sub>

# Ember

Photo library & non-destructive RAW editor, maintained by **Orthic Labs**. Ember is based on [LightCraft](https://github.com/storytold/lightcraft) by ArtCraft Team and the LightCraft contributors. This fork adds our React/Tauri desktop app, RightKit integration, Ember branding, the `photo-ai` OpenRouter assessment crate and an iOS & iPadOS slice (`ios/`), plus video, AV1 and denoise crates and engine changes; the original Rust engine, egui app, CLI and web host come from upstream LightCraft.

> **Development status:** no desktop artifact is qualified for release yet. React/Tauri targets macOS & Windows; [CI restoration](docs/ci-restoration.md) & [local AI delivery](docs/local-ai-delivery.md) track remaining qualification gates.

## Workspace

- **Library:** grid, bottom filmstrip, folders/albums, search, ratings, flags & metadata.
- **Develop:** left navigation & right editing panels, history, presets, crop, tone/color controls & masks. Rust processing stays authoritative; UI commands use shared engine contracts.
- **Import/export:** supported RAW & raster formats, XMP interoperability & LRCAT catalog import into an Ember library. Originals remain separate from non-destructive edits.
- **Automation:** engine commands, CLI/MCP & native control/hidden QA. [Control protocol](docs/control-protocol.md) documents interfaces.

React/Tauri targets **macOS & Windows**. Existing egui, Linux, web/WASM & CLI hosts remain in source. Format support & implementation gaps are tracked in [ROADMAP](ROADMAP.md) & [parity tracker](docs/parity.md); feature availability is not proof of reference editor parity.

<details>
<summary>Historical upstream editor screenshot</summary>

This capture shows LightCraft before Ember branding, not Ember’s React/Tauri workspace. See [showcase provenance](docs/showcase/README.md).

![Historical LightCraft Develop view showing Ansel Adams’ public-domain photograph, The Tetons and the Snake River](docs/images/hero-tetons.jpg)

</details>

## Auto, masks & AI

- **Local editing:** deterministic [Auto tone](docs/auto-tone.md), measured [noise reduction](docs/noise-reduction.md) & sample-photo [look targets](docs/look-targets.md).
- **Culling & faces:** cancellable background analysis, paged review & explicit undoable acceptance. Face detection uses a separately downloaded YuNet model on Ember’s CPU ONNX interpreter. Face/eye & similarity weights remain unqualified; see [culling evaluation](docs/culling-evaluation.md) & [local AI delivery](docs/local-ai-delivery.md).
- **Denoise & masks:** no model weights are bundled. The default build offers no denoise model downloads; Object masks can download MobileSAM on request; the optional `rawnind-model` Cargo feature can download pinned RawNIND weights (GPL-3.0) when a release’s model policy permits it ([denoise](docs/denoise.md)). [SAM 3 masking](docs/ai-masks.md) requires separately acquired weights under Meta’s licence.
- **Experiments:** CLI [OpenRouter assessment](crates/photo-ai/README.md) is opt-in & read-only; proposals never apply edits or delete/reject photos. No provider winner is validated. [Personal Auto](docs/personal-auto-evaluation.md) remains unqualified, a learned [Auto decision model](docs/auto-decision-model.md) is planned & ChatGPT-plan OAuth is deferred.


## Development & qualification

Ember’s React/Tauri workspace is maintained in this fork; no React/Tauri PR has been submitted to upstream LightCraft. Source integration is pinned to upstream 0.7.0 (revision `25ef65c8`); upstream has released later versions, most recently 0.23.0 on 13 December 2026. See [integration record](docs/upstream-integration-2026-10-12.md) for the pinned revision & remaining work.

The build workflows, scripts and `xtask` were removed on 25 October 2026; the repository currently has no working build route. `.rightgit.json` still names the former CI lanes.

## Quick start

Rust workspace uses internal `lightcraft-*` crate/binary names for source & command compatibility. React source lives in `apps/lightcraft-desktop/web`; Tauri host lives in `apps/lightcraft-desktop`. RightKit versions are pinned by manifests & lockfiles; declarations alone do not establish integrated capabilities.

Install pinned frontend tooling & dependencies from the lockfile:

```sh
corepack pnpm install --frozen-lockfile
```

There is no supported build command at present. [docs/releasing.md](docs/releasing.md) describes the upstream release pipeline, which runs only for `storytold/lightcraft`. [AGENTS.md](AGENTS.md) defines contribution & original-implementation rules.

## Documentation

[iOS & iPadOS architecture proposal](docs/ios-architecture.md) scopes native mobile editing, personal iCloud sync & later shared collections. A local-first V1 slice was built on 19 October 2026; sync and shared collections remain planned.

- [Branding & existing library/preferences compatibility](docs/branding.md)
- [Fork strategy & selective upstream absorption](docs/fork-strategy.md)
- [LRCAT catalog import](docs/lightroom-catalog-import.md)
- [XMP interoperability](docs/xmp-interop.md)
- [Library shortcuts](docs/library-shortcuts.md)
- [MCP](docs/mcp.md) & [native control protocol](docs/control-protocol.md)
- [Contributor credits](docs/contributors.md)

## Licence & attribution

Upstream LightCraft is Copyright (c) 2026 ArtCraft Team and the LightCraft contributors, licensed under the MIT License or the Apache License, Version 2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)). Ember fork changes & original Ember artwork are Copyright (c) 2026 Orthic Labs. ArtCraft marks are removed from this fork; ArtCraft Team retains ownership of its trademarks. Preserve [NOTICE](NOTICE), contributor provenance & [asset attribution](assets/ATTRIBUTION.md).

Code is **MIT OR Apache-2.0**, except `crates/segment` & `crates/fetch`, which are **Apache-2.0 only**; SAM model weights have separate terms & are not distributed here. Inter uses SIL OFL 1.1. Ember is independently maintained by Orthic Labs.

---

<picture><source media="(prefers-color-scheme: dark)" srcset=".github/orthic-labs-mark.svg"><img src=".github/orthic-labs-mark-light.svg" alt="Orthic Labs" width="22" style="max-width:100%;height:auto"></picture> **[Orthic Labs](https://orthiclabs.com)** · [github.com/Orthic-Labs](https://github.com/Orthic-Labs) · More: [Legion](https://github.com/Orthic-Labs/legion) · [SellRight](https://github.com/Orthic-Labs/sellright) · [SwiftRight](https://github.com/Orthic-Labs/swiftright) · [RightKit](https://github.com/Orthic-Labs/rightkit) · [RustRight](https://github.com/bogusyogi/rustright)
