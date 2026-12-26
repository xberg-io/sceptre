---
title: "Changelog"
description: Release history for sceptre.
---

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.11.1] - 2026-12-26

### Added

- `adopt_ort_environment` hands Sceptre an ONNX Runtime environment that the host application already built. ONNX
  Runtime allows one environment per process, so a host with its own global thread pool can now share it. Sceptre's
  sessions then run on that pool and start no threads of their own.

## [0.11.0] - 2026-12-16

### Removed

- Intel macOS (`x86_64-apple-darwin`) is no longer supported: the last x86_64 macOS ONNX Runtime is 1.23.2 and
  Sceptre moves to ONNX Runtime 1.24 or newer. The CLI proxy and the plugin launcher refuse to start on Intel macOS
  instead of fetching a missing archive. macOS releases target Apple Silicon only.

### Security

- Update `serde_json` to 1.0.157, fixing three RustSec advisories in JSON parsing: `RawValue` map deserialization
  skipped validation, deeply nested input could overflow the stack, and a `bool` map key could produce a non-UTF-8
  error message.

### Changed

- Update `rmcp` to 3.15 and `tract-onnx` to 0.23.11, and refresh the lockfile, replacing yanked `serde`, `sha2` and
  `pin-project-lite` releases.

### Removed

- Intel macOS (`x86_64-apple-darwin`) is no longer supported: Apple Silicon (`aarch64-apple-darwin`) is the only macOS target, and `scripts/package-release.sh` rejects the Intel triple.

## [0.10.5] - 2026-11-27

### Changed

- Bump `rmcp` to 3.12 and disable its default `chrono` feature (RUSTSEC-2026-0543). `chrono` remains in the tree via `hf-hub` under `download`.

## [0.10.4] - 2026-11-26

0.10.2 and 0.10.3 were tagged but never published: 0.10.3's release binaries failed to build. 0.10.4 ships
their changes.

### Added

- Expose `preload_ort_runtime()` on native `ort` builds. With Sceptre's `ort-dynamic` feature,
  it loads the caller-selected path and returns `true`. The preload call does not read
  `ORT_DYLIB_PATH`.
  Linked builds return `false` without loading a library.

### Fixed

- Remove the unused `toml` workspace dependency and the `homepage` keys that repeat `repository`; Cargo 1.100
  warns about both and the release build denies warnings.

## [0.10.3] - 2026-11-26

0.10.2 was tagged but never published: its release stopped at the version gate. 0.10.3 ships the 0.10.2
changes below.

### Fixed

- The `sceptre` workspace dependency pin follows the workspace version again, so the release version gate passes.

### Changed

- Refresh Rust and Python lock files (zerocopy 0.8.66).

## [0.10.2] - 2026-11-25

### Added

- The CLI is published to npm as `@xberg-io/sceptre-cli`, with the binary in per-platform packages
  (linux x64 and arm64, macOS arm64, Windows x64) installed as optional dependencies, so `npx` works without
  access to GitHub.
- `server.json` and an MCP Registry publish job for the MCP server.

### Changed

- The plugin MCP launcher runs a cached or PATH binary, then the exact pinned npm package, and downloads the
  release archive only as a last resort.
- Minimum supported versions raised: Rust 1.99.
- Refresh Rust dependencies, including rmcp 3.11, toml 1.2 and tract-onnx 0.23.10.

### Security

- Update `url` to 2.5.9 (RUSTSEC-2026-0592, stack overflow on nested `blob:` URLs).

## [0.10.1] - 2026-11-01

### Fixed

- Remove the unused OpenCode SDK dependency from coding-agent plugin packages while retaining bundled skills
  and integrations.

## [0.10.0] - 2026-10-31

### Changed

- Allow compatible ONNX Runtime Rust binding updates from `2.0.0-rc.15` instead of
  requiring that exact release; the lockfile retains the latest published rc.15.
- Require Candle 0.11.1 and resolve zip 9.2.0, removing the three temporary zip advisory exceptions.
- Refresh Python development, model-export and corpus tooling.

- Refresh compatible Rust dependencies and require rmcp 3.8 for MCP support.

- Cover release packaging, CLI publication dry-runs, Python typechecking, feature resolution, and changelog
  synchronization with offline Bats contracts; pin and verify the shared helper library in CI (#20).

- Run the repository tasks with mise instead of go-task: `mise run <task>` replaces `task <task>`
  under the same task names, and task arguments are positional (`mise run version:set X.Y.Z`,
  `mise run release:package <triple>`). `Taskfile.yaml` and `.task/` are gone.

## [0.9.0] - 2026-10-28

### Changed

- Upgrade the ONNX Runtime Rust bindings to exactly `2.0.0-rc.15`. Applications using
  `ort_environment()` with a direct `ort` dependency must also select rc.15. The bundled
  native runtime remains ONNX Runtime 1.31.0.
- Use published Sceptre 0.8.2 as the release-benchmark comparator, retaining the existing
  quality, throughput, memory and artifact-identity gates.

## [0.8.2] - 2026-10-26

### Added

- Expose `ort_environment()` so applications using ONNX Runtime directly can share
  Sceptre's retained environment with model sessions and runtime probes.

### Changed

- Update the MCP server dependencies and pure-Rust ONNX backend.
- Use the released dependency lockfile in Cargo CLI installation examples.
- Document Candle's existing Rust 1.94 requirement on AArch64 targets with `fp16`.

## [0.8.1] - 2026-10-15

### Fixed

- Restore complete CLI and crates.io releases after a Windows smoke check incorrectly
  rejected escaped compiler paths.
- Correct Hermes package metadata and include Cursor marketplace artifacts in the
  coding-agent plugin distribution.

### Security

- Update `quinn-proto` to 0.11.19, resolving three denial-of-service advisories in
  the locked HTTP/3 dependency graph.

## [0.8.0] - 2026-10-14

### Added

- Native coding-agent plugins for eleven runtimes, marketplace indexes, and six public
  skills with bundled reference resources. Release archives include plugin checksums,
  publishing metadata, and an SBOM.
- Prebuilt CLI binaries now include the MCP server. Release checks initialize the
  server and discover its tools through JSON-RPC using the packaged executable.
- `task version:set -- X.Y.Z` synchronizes workspace and plugin versions and regenerates
  the runtime bundles and public skills.

### Changed

- Upgrade the ONNX Runtime Rust bindings from `ort` 2.0.0-rc.13 and pin them to exactly
  2.0.0-rc.14 so future prereleases cannot silently change the required APIs.
  Retain one runtime environment for model sessions and environment probes so multiple
  models and readers can run in the same process ([ADR 0046](https://github.com/xberg-io/sceptre/blob/main/adrs/0046-retained-ort-environment.md)).
- Remove the detection and engine complexity exceptions through behavior-preserving
  helper extraction.

### Fixed

- Update the locked rustls dependency to 0.23.46, resolving four security advisories
  reported by the release dependency audit.
- Restore compiler-runtime linking for bundled ONNX Runtime on macOS, which the ort-sys
  upgrade removed ([ADR 0047](https://github.com/xberg-io/sceptre/blob/main/adrs/0047-macos-bundled-ort-compiler-runtime.md)).

## [0.7.3] - 2026-10-09

### Fixed

- The candle ONNX loader now passes Clippy on Rust 1.98 (`chunks_exact_to_as_chunks`), which
  was failing every candle CI leg.
- Built-in OCR models now resolve through immutable Hugging Face commit revisions instead
  of mutable branch names. Cached artifacts are SHA-256 verified on every use; corrupt
  entries are evicted and repaired from the pinned revision when network access is available,
  while offline callers fail closed rather than loading unverified bytes.

## [0.7.2] - 2026-08-21

### Fixed

- Detection results now preserve left-to-right reading order within a text row while
  keeping vertically distinct rows separate, including layouts where one region is
  substantially taller than its neighbors.
- The workspace now passes Clippy on Rust 1.98 after adopting the slice-array APIs
  recommended by the new `chunks_exact_to_as_chunks` lint.

## [0.7.1] - 2026-08-21

### Fixed

- **A detected region misclassified as a free (rotated) quad no longer jumps to the end of
  the page.** `group_boxes` splits detection boxes into "horizontal" (line-grouped) and
  "free" (rotated) lists purely by a slope test, and `map_grouped_to_regions` concatenated
  them horizontal-then-free unconditionally. A region that landed in the free bucket on a
  borderline slope call — a short or punctuation-adjacent word, which a couple of pixels of
  corner noise is enough to flip — was emitted after every horizontal line on the page, no
  matter where it actually sat. Detected regions are now stable-sorted into top-to-bottom,
  left-to-right reading order after the split, so a misclassified word lands back where it
  belongs instead of at the end of the region list.

## [0.7.0] - 2026-08-20

### Changed

- **`width_ths` now defaults to `1.0`, up from EasyOCR's `0.5`.** Two same-line detection
  boxes merge when the gap between them is smaller than `width_ths` times the box height,
  so the old default split letter-spaced headings, wide-tracked all-caps and generously
  kerned scanned body text into one box per word. Raising it assembles those into whole
  lines. Callers that set `width_ths` explicitly are unaffected; callers relying on the
  default will see fewer, longer line boxes.

  Measured two ways, which agree. Over the seven scanned fixtures, scoring recognized
  words and one-word lines: `0.5` 12959/596, `1.0` 12945/501, `1.5` 12894/471, `2.0`
  12868/443, `3.0` 12862/402 — so `1.0` buys a 16% cut in one-word lines for 0.11% of
  words, and the marginal cost per one-word line removed then jumps from `0.15` to
  `1.70`. `1.0` is the knee.

  The upper bound comes from the CJK golden fixtures, scored against the authoritative
  EasyOCR reference. `korean.png` is a two-column sign: at `1.5` and above the columns
  merge across the gutter (six lines collapse to four, then three) and the distance
  degrades from `2O5Km` to `25Km`, losing a digit. At `3.0` `chinese.jpg` additionally
  merges `W` and `Yuyuan Rd`. `1.0` is the highest value that keeps all three CJK
  goldens, and there `korean.png` matches the EasyOCR reference exactly.

- **The benchmark `--assert` speed gate is now self-referential and host-scoped.** It required
  sceptre's warm/batch wall time to beat EasyOCR's by 2.0×; it now requires sceptre's own warm
  throughput to stay within 10% of the figure the committed baseline published for the same host.
  The old floor had both defects [ADR 0042](https://github.com/xberg-io/sceptre/blob/main/adrs/0042-host-scoped-benchmark-floors.md) found in
  the peak-RSS floor it deliberately left open: it was host-dependent, because on this corpus the
  two engines do near-identical CPU work (core-seconds ratio 1.064×) and essentially all of
  sceptre's advantage is parallel scaling (5.92 effective cores against 3.23), which an 8-core
  runner caps; and it was coupled to EasyOCR, so a faster reference release tripped a gate whose
  message said sceptre regressed. `warm_speedup` remains a reported figure. See
  [ADR 0043](https://github.com/xberg-io/sceptre/blob/main/adrs/0043-host-scoped-self-referential-speed-floor.md).
- The published benchmark baseline was re-measured on `runner-medium` with 0.6.0, replacing a
  0.4.0 Darwin/arm64 one. Headline figures fall (warm speedup 2.28× → 1.95×, peak-RSS ratio
  3.8× → 1.4×) because the CI host is smaller and slower, not because sceptre regressed; quality
  is unchanged and still ahead of EasyOCR. The rendered tables now name the runner class.

### Fixed

- GitHub releases carry their changelog section as the release body. `publish.yaml` passed a
  literal `Release <tag>` placeholder and the finalize step has no notes input, so every release
  through 0.6.0 published with an empty body.

## [0.6.0] - 2026-08-08

### Added

- **An opt-in megapixel budget for detection.** `DetectionConfig::max_megapixels` (default
  `None`, plus `--max-megapixels`) bounds the padded CRAFT input's _area_, composing with
  `canvas_size` and `mag_ratio` as a minimum. Peak memory tracks area, not the longest side:
  fitted over 91 (image, canvas) points, `RSS_MB ≈ 1063 × megapixels + 326` at R² 0.984 against
  0.847 for a longest-side fit, and two images sharing a longest side can differ 2× in area. On a
  3630×2777 page peak RSS goes 6230 MB unset → 2234 MB at `2.0` → 838 MB at `0.5`. The
  `canvas_size` default stays at 2560 deliberately — see
  [ADR 0041](https://github.com/xberg-io/sceptre/blob/main/adrs/0041-detection-megapixel-budget.md).
- **Opt-in whole-page orientation detection.** `DetectionConfig::detect_orientation` (default
  `false`, plus a CLI flag and an MCP parameter) probes a page at 0°/90°/180°/270° by running a
  reduced-canvas CRAFT pass in each rotation and scoring region- and link-head activation, then
  detects and recognizes the winning rotation and maps the output quads back to the caller's
  frame. On the six known-rotated corpus images this takes token-F1 from ~0.00 to 0.911 and CER
  from 0.858 to 0.134. The default stays `false` because the scorer false-positives on five
  upright images (four dense tables/receipts plus `kannada.png`), where a wrong rotation is a
  total loss rather than a degradation — see
  [ADR 0037](https://github.com/xberg-io/sceptre/blob/main/adrs/0037-opt-in-whole-page-orientation-pre-pass.md) for the measured before/after
  tables and the false-positive analysis.
- **The orientation pre-pass no longer rotates upright pages.** A rotation is applied only when the
  combined region+link score and the link-only score independently select the same one, each
  clearing `orientation_margin`. The two CRAFT heads fail in opposite directions — the region head
  responds to stroke density rather than glyph orientation and drifts on dense tables and receipts,
  while the link head discriminates orientation but is noisy on photographed scenes — so a rotation
  one proposes and the other refuses is the signature of a false positive. Over the 23
  orientation-labeled corpus images this goes from 18/23 to **23/23**: all five wrong rotations are
  dropped, all six correcting rotations are kept, and no new false positive appears. No extra CRAFT
  pass and no new config field. `detect_orientation` still defaults to `false`. See
  [ADR 0038](https://github.com/xberg-io/sceptre/blob/main/adrs/0038-orientation-requires-two-agreeing-scores.md).
- **Opt-in CTC beam-search decoding.** `RecognitionConfig::decoder` accepts `Decoder::BeamSearch`,
  a faithful port of EasyOCR's `ctcBeamSearch` (`recognize/beam.rs`), reusing the greedy path's
  probability matrix and `custom_mean` confidence so confidence stays comparable across decoders.
  Greedy remains the default: measured against the tier-2 golden corpus, beam search is a mixed,
  net-negative change (one win, two regressions, Σdelta −0.138 over 8 images), and the pattern —
  dropping a character mid-word rather than substituting one — does not improve with a wider
  beam. `Decoder::WordBeamSearch` remains a config error; it needs per-language dictionaries and
  word segmentation sceptre does not have. See
  [ADR 0036](https://github.com/xberg-io/sceptre/blob/main/adrs/0036-opt-in-ctc-beam-search-decoding.md).
- Benchmark quality metrics gained a CJK bigram tokenizer (word-level F1 now scores CJK text on
  overlapping character pairs instead of treating a whole line as one token), line-level
  detection precision/recall/F1, and a reading-order score (anchor longest-increasing-subsequence
  over exactly-once tokens), ported from xberg's `benchmark-harness` quality module.
- The benchmark harness reports R-7 percentiles (p95, p99) with sample-count suppression — a
  percentile computed from fewer than 20 (p95) or 100 (p99) samples is reported as absent rather
  than as the maximum wearing a statistical label — plus CPU core-seconds per run (summed
  user+system time from `/usr/bin/time`, not sampled) and, per corpus image, the `corpus.lock.json`
  sha256 that image was fetched against, so a report cites exactly which corpus snapshot it
  measured.
- The benchmark comparison report carries a `schema_version`, and `validate_report` rejects a
  malformed report before it is written to disk instead of failing whoever reads it back later.
- The corpus-mean quality gate was replaced with per-image guardrails: `derive_guardrails` builds
  a floor per labeled image from a baseline run (ported from xberg's `split_benchmark.rs`
  boundary guardrails), and `--assert --guardrails` fails on the specific image that regressed
  instead of on a bimodal corpus average that can hide a large per-image regression behind an
  unrelated improvement.
- A PDF rasterization dev script, `task python:rasterize`, for turning a PDF page into a raster
  image ahead of benchmarking or fixture generation.
- A backend × accelerator benchmark matrix: `crates/sceptre/tests/backend_matrix.rs` runs one
  `#[ignore]`d test per backend/accelerator pairing at a fixed `canvas_size` so legs are
  comparable, aggregated into `benchmarks/published/backends.json` and a new `Benchmarks` CI
  workflow that also re-homes the criterion microbenchmarks and the EasyOCR head-to-head jobs.
  This is a liveness/throughput measurement, not a correctness bar — `backend_agreement.rs`
  remains the only correctness gate for every backend/accelerator pairing. See
  [ADR 0035](https://github.com/xberg-io/sceptre/blob/main/adrs/0035-backend-accelerator-benchmark-matrix.md).
- **The `candle` backend runs.** `--backend candle` (feature `candle`) executes CRAFT and the gen2
  recognizers with no ONNX Runtime at all. It does not interpret the ONNX graph: the two networks
  are written out against `candle_nn` and their weights are read from the initializers of the same
  ONNX files the other backends load, so there is no new model artifact, no change to the registry
  or its sha256 pins, and no `protoc` build dependency. Validated against `ort` at the tensor level
  (within `1e-4` over the shapes the export pipeline checks) and end to end (exact sorted
  word-multiset equality on `english.png` and `cyrillic.png`). See
  [ADR 0031](https://github.com/xberg-io/sceptre/blob/main/adrs/0031-hand-written-candle-networks.md).
- **GPU execution on the `candle` backend**, via the `candle-metal` and `candle-cuda` features and
  `--accelerator metal` / `--accelerator cuda`. This reaches a GPU without provisioning a
  provider-specific ONNX Runtime build. Metal is validated against `ort` on real hardware; neither
  path is exercised in CI, which has no GPU runner.
- `Accelerator::Metal`, and `Backend::hardware_accelerators()` / `Backend::supports()` reporting
  which accelerators each backend can run on.
- **`run --timings` now reports the stage breakdown in the `--format json` payload**, not only as a
  human line on stderr. A single image gains a `timings` key alongside `lines`; a batch, whose
  payload is an array, is wrapped in a `{ "images", "timings" }` envelope. Times are milliseconds:
  `setup_ms` (model load + decode), `detect_ms`, `recognize_ms`, `total_ms`.

### Changed

- **The benchmark's peak-RSS gate now measures sceptre, not a ratio against EasyOCR.** The old
  floor divided EasyOCR's max-over-batches by sceptre's, each taken independently, so it could
  publish a quotient of two measurements that never co-occurred — and because peak RSS is
  dominated by the CRAFT detector _both_ engines run, the ratio tends toward 1 as pages grow,
  making it a gate on corpus image sizes. It is replaced by an absolute ceiling on sceptre's own
  warm peak RSS against the committed baseline for the same `(os, arch, runner_label)`; every way
  of failing to evaluate it is a breach that names the host, because "unmeasurable" must not read
  as "fine". The cross-engine ratio survives as a _reported_ figure, now a per-image median over
  correctly paired records rather than a quotient of two corpus maxima, and the published table
  names the statistic. Published artifacts move to `schema_version` 2. See
  [ADR 0042](https://github.com/xberg-io/sceptre/blob/main/adrs/0042-host-scoped-benchmark-floors.md).
- **Models are hosted under the `xberg-io` Hugging Face org.** The nine ONNX repos moved from
  `sceptre-ocr/<model>` to `xberg-io/sceptre-<model>`, consolidating them with the rest of the
  stack's model artifacts. The exports are byte-identical and every sha256 pin is unchanged, so
  download verification is unaffected; the on-disk hub cache directory changes name with the repo
  id, so the first run after upgrading re-downloads once. Hugging Face serves redirects from the
  old ids, so 0.2.0–0.4.0 keep resolving models. The `sceptre-` prefix keeps
  [ADR 0011](https://github.com/xberg-io/sceptre/blob/main/adrs/0011-repointable-registry-owner.md)'s `registry_owner` override a pure
  owner-segment swap. See [ADR 0040](https://github.com/xberg-io/sceptre/blob/main/adrs/0040-models-hosted-under-the-xberg-io-hf-org.md).
- **Accelerator validation is a per-backend table** instead of a test for `ort`. `ort` takes
  `coreml`, `directml`, `cuda`; `candle` takes `metal`, `cuda`; `tract` remains CPU-only. `cuda` is
  shared because it names hardware rather than an execution provider, while `coreml` and `metal`
  stay distinct — same Apple GPU, different frameworks and different numerics — and a wrong pairing
  is rejected with the equivalent for your backend named in the error. Amends
  [ADR 0029](https://github.com/xberg-io/sceptre/blob/main/adrs/0029-cli-provisioning-default-and-runtime-scoped-parity.md); see
  [ADR 0032](https://github.com/xberg-io/sceptre/blob/main/adrs/0032-per-backend-accelerator-support.md).
- `runtime_info_for` (and `sceptre env`) no longer reports a fixed `cpu` for the `candle` backend.
  It resolves the device that would actually be opened, and reports the accelerator as undetermined
  when the backend is not compiled in, rather than naming a run that cannot happen.
- **The project moved to the `xberg-io` organisation.** The repository is now
  `github.com/xberg-io/sceptre` and the documentation is served from
  `https://docs.sceptre.xberg.io` on the shared Xberg theme, replacing the
  `goldziher.github.io/sceptre` project path. The old repository URL redirects; the old
  documentation URLs do not. Crate names, the CLI binary name and the public API are unchanged. See
  [ADR 0033](https://github.com/xberg-io/sceptre/blob/main/adrs/0033-org-migration-docs-domain-and-shared-theme.md).
- **The test fixture corpus moved to the `test_documents` git submodule**, matching the
  `xberg`/`xberg-enterprise` idiom (a plain submodule plus a `TEST_DOCUMENTS_DIR` env var with a
  repo-relative fallback), replacing the images and transcripts vendored directly into
  `crates/sceptre/tests/data/`. `task setup` now fetches the corpus
  (`python3 test_documents/scripts/fetch_corpus.py --include 'images/**'`); a missing or unfetched
  corpus skips the tests that need it rather than substituting a different image. See
  [ADR 0034](https://github.com/xberg-io/sceptre/blob/main/adrs/0034-test-documents-corpus-via-content-addressed-fetch.md).

### Fixed

- **The backend agreement tests now actually run in CI.** `backend_agreement.rs` no-ops without
  `SCEPTRE_REQUIRE_MODELS`, and that variable was set only on the parity job — so the test that
  [ADR 0035](https://github.com/xberg-io/sceptre/blob/main/adrs/0035-backend-accelerator-benchmark-matrix.md) calls the only correctness bar for
  every backend/accelerator pairing was compiled, never executed, and enforced on developer
  machines alone. `ort`, `tract` and `candle` do agree.
- **Benchmark reports were being discarded by their own validator.** `validate_report` range-checked
  every aggregate statistic against [0, 1] while passing the metric's name, so `count` failed for
  any metric with more than one sample; because the harness validates before writing, a complete
  40-image run produced no artifact at all. Peak RSS and CPU core-seconds were also silently `null`
  on Linux CI, where GNU `time` is absent and the fallback said nothing. Ratio asides rendered with
  no decimals, so a 1.08× ratio published as "~1× lower".
- **Rotated text boxes now match OpenCV's geometry.** `imageproc`'s `min_area_rect` snapped every
  rectangle corner outward with a per-corner `floor`/`ceil`; OpenCV's `minAreaRect`/`boxPoints`,
  which EasyOCR uses, never does. Axis-aligned boxes were unaffected — they already matched
  bit-for-bit — but a rotated box inflated by up to ~1px per corner in heat-map space and ~2px
  after the `x2` scale-up, enough to flip borderline line merges: `french.jpg`'s `LOUVRE` box came
  out at slope 0.129 against cv2's 0.096, just over `slope_ths`, splitting one reference line into
  two. Replaced with in-crate rotating calipers over `imageproc`'s (unaffected) convex hull,
  keeping corners in `f64` with a single final cast, and testing every hull edge including the
  closing one that `imageproc`'s `windows(2)` scan omits. Line recall, precision and F1 are now
  **1.000 on all eight parity images** (`french.jpg` from 0.833/0.625, `english.png` from
  1.000/0.923), with `word_f1` unchanged everywhere. See
  [ADR 0039](https://github.com/xberg-io/sceptre/blob/main/adrs/0039-opencv-faithful-min-area-rect.md).
- `wide` moved off the yanked 1.6.0.
- **Beam-search decoding was nondeterministic**: the same crop could recognize to different text
  across runs of the same binary. Beam pruning and the final labeling-selection step both broke
  ties over a `HashMap`, whose per-instance random hash seed made iteration order — and so which
  tied entry a `sort_by`/`max_by` landed on — vary run to run for identical input. Fixed by a
  total order over `(total mass, labeling)` that breaks every float tie on the labeling itself,
  used by both the pruning sort and the final selection.

### Notes

- `candle` is **not** the fast backend. Measured on a local Apple Silicon machine at the default
  canvas ([ADR 0031](https://github.com/xberg-io/sceptre/blob/main/adrs/0031-hand-written-candle-networks.md)), its CPU path is ~10× slower than
  `ort` on the CPU and Metal ~3–4× slower. **That ratio is host-dependent, not a property of the
  backend**: the same comparison on a `macos-latest` runner, where the whole machine is roughly an
  order of magnitude slower, narrows to ~2× and ~1× because `ort`'s multithreading has fewer cores
  to exploit while `candle`'s kernels do not. Either way the ordering holds — choose `candle` for
  what it removes, the ONNX Runtime dependency and its provisioning matrix, not for speed. It is
  excluded from the published benchmark drift gate.
- `candle` is not a pure-Rust backend: `candle-core` 0.10+ pulls `tokenizers`, which compiles
  oniguruma from C. `tract` remains the pure-Rust path. The 0.11 pin is deliberate — 0.9.x
  miscomputes one of CRAFT's convolutions.

### Breaking

- `Accelerator` gains a `Metal` variant, so exhaustive matches on it need a new arm.

## [0.4.0] - 2026-08-07

### Changed

- **`cargo install sceptre-cli` now produces a self-contained binary.** The CLI's default features
  are `["ort-bundled", "download"]` instead of `["ort-dynamic", "download"]`, so the documented
  install path no longer requires a system `libonnxruntime`. To keep loading ONNX Runtime at runtime,
  install with `cargo install sceptre-cli --features ort-dynamic` — that override is additive and
  needs no `--no-default-features`. On targets with no prebuilt ONNX Runtime (Intel macOS, musl,
  armv7, riscv64, FreeBSD) the default now fails at build time; use `--features ort-dynamic` or
  `--no-default-features --features tract,download`.
- `deny.toml` audits every feature (`all-features = true`); previously only the default graph was
  checked, so the `ort-bundled` dependency tree had never been reviewed.
- The benchmark corpus is vendored into the repository instead of resolved from a Git-LFS submodule,
  so tests and benchmarks no longer need a submodule checkout. `bench::load_corpus_image` now fails
  loudly on a missing fixture instead of silently substituting a stand-in image, which could make a
  benchmark measure the wrong picture and still look healthy. The images and their transcripts are
  excluded from the published crate — only the Python benchmark tooling reads them.

### Added

- `model.accelerator` / `--accelerator` selects the execution provider (`cpu`, `auto`, `coreml`,
  `directml`, `cuda`), with the `ort-coreml`, `ort-directml`, and `ort-cuda` features. An explicitly
  requested provider that cannot register is a hard error rather than a silent fall back to CPU.
- `sceptre env` reports the runtime behind a result — sceptre and ONNX Runtime versions, provisioning
  strategy, requested and registered accelerator, architecture, and the model digests.
- `sceptre models download --all` (and `models list --all`) covers every language, so pre-seeding a
  cache no longer needs eight `--lang` flags.
- A `tract` feature on the CLI. `--backend tract` was previously accepted but never compiled in.
- CI verifies the real `cargo install` paths end to end, runs parity per execution provider, and
  uploads the reports it used to discard.
- Published benchmark numbers are now generated, not transcribed. `task python:publish` distils a
  measured run into the committed `benchmarks/published/latest.json` — headline figures plus the
  sceptre, ONNX Runtime, EasyOCR and torch versions that produced them — and regenerates the tables
  in the README and on the docs site from it. A report carrying no provenance block is refused
  rather than published, and `task python:publish:check` fails CI when the committed tables drift
  from the artifact. See ADR 0030.

### Fixed

- The cache fast path no longer returns unreadable or zero-length artifacts, and a SHA-256 mismatch
  now evicts the artifact and its backing blob so a corrupt download self-heals instead of being
  served from cache forever.
- The published speed figures were measured on an unrecorded machine with an older harness and
  overstated the advantage: re-measured with full provenance, sceptre is ~2.3× faster warm and
  ~2.4× faster cold than EasyOCR, not the ~2.8× and ~4.4× previously claimed. The peak-RSS
  advantage (~3×) is unchanged. Numeric claims now live only in the generated table, so the
  surrounding prose can no longer drift away from a measurement.
- The golden parity fixtures were regenerated and now carry the `metadata` provenance block that
  the format has always documented; the committed ones predated it and recorded neither the
  EasyOCR/torch version nor the sceptre commit behind them. Every EasyOCR reference side reproduced
  byte-identically. `example.json` lost five low-confidence lines and gained two, because it
  predated the 0.1.1 change that made `recognition.filter_ths` actually filter.
- `task python:benchmark`'s flags (`--group`, `--limit`, `--repeats`, `--baseline`, `--assert`)
  reach the module instead of being silently dropped.

## [0.3.0] - 2026-08-04

### Added

- Filesystem-free model provisioning through `ModelDescriptor`, `model_descriptors`,
  `ModelArtifact::Bytes`, and the SHA-256-verifying `VerifiedModelProvider`.
- Paired `model.detector_path` and `model.recognizer_path` configuration for mobile or other
  host-managed local model assets.
- Eager, reusable model initialization through `Reader::warm_up` and
  `ReaderBuilder::build_warmed`.

### Changed

- `ModelProvider` now resolves `ModelArtifact::{Path, Bytes}` instead of paths only; initialized
  detector and recognizer plans are serialized, cached, and release their source provider.
- Browser WASM uses sequential crop and decoding loops without a Rayon worker pool, and the pure-Rust
  backend is aligned to tract 0.23.4.

## [0.2.0] - 2026-08-03

### Added

- Telugu (`telugu_g2`) and Kannada (`kannada_g2`) gen2 recognizers, completing EasyOCR's full
  eight-model gen2 recognizer family. Select them with `--lang telugu` / `--lang kannada`.
- A first-party `.pth -> ONNX` model export pipeline (`sceptre_rs_tools.export`) that converts
  EasyOCR's CRAFT and gen2 CRNN weights to the ONNX artifacts the library loads.
- Full pure-Rust `tract` pipeline: the recognizers run under `tract` (the export replaces gen2's
  `AdaptiveAvgPool` with an equivalent `ReduceMean`, which upstream exports lack), and CRAFT runs on a
  fixed square canvas under `tract`, with a cross-backend test asserting `tract` recognizes the same
  words as `ort`.

### Changed

- Model source is now first-party: the registry points at the [`sceptre-ocr`](https://huggingface.co/sceptre-ocr)
  Hugging Face org instead of `itextresearch`, with fresh sha256 pins for our own exports.

## [0.1.1] - 2026-08-03

### Added

- Exposed the crate version as `sceptre::VERSION` for adapters and diagnostics.

### Fixed

- Detection and recognition preprocessing now borrow their source pixels, copy axis-aligned crops
  by row, reuse immutable recognizer/CTC state, and bypass parallel dispatch for singleton batches,
  reducing warm-path allocations and scheduling overhead without changing OCR output.
- Each `Reader` now owns its configured Rayon worker pool instead of attempting to initialize the
  process-global pool, so readers with different thread budgets remain isolated and embedding
  Sceptre cannot override an application's Rayon configuration.
- `recognition.filter_ths` now validates its range and removes recognition results below the
  configured confidence threshold instead of being accepted without affecting output; its default
  is now `0.1`, which improves the measured DocLayNet and TextOCR quality without regressing the
  receipt and scanned-PDF fixtures.
- The Hugging Face cache root now falls back to `%USERPROFILE%` when `$HOME` is unset, so
  `sceptre models` works on Windows instead of failing to locate the cache.

## [0.1.0] - 2026-08-01

### Added

- CRAFT text detection and gen2 CRNN recognition with CTC decoding, running over ONNX — a
  from-scratch Rust reimplementation of EasyOCR's pipeline.
- Validated EasyOCR parity across six scripts: English, Latin, Chinese (simplified), Japanese,
  Korean, and Cyrillic.
- Two inference backends behind one seam: native ONNX Runtime (`ort`) and pure-Rust `tract` for
  WASM / Android targets.
- Rust library API centered on a single `Reader` handle, configured through a backend-agnostic
  `OcrConfig`.
- `sceptre` CLI with `run`, `detect`, `models`, `mcp`, and `completions` subcommands, including
  multi-image batch mode (models load once) and multi-language recognition.
- MCP server exposing a `readtext` tool for agent integrations.
- Offline-first model provisioning: models download from Hugging Face on first use, cache locally,
  and are sha256-verified on download — every run thereafter reads the cache with no network.

[Unreleased]: https://github.com/xberg-io/sceptre/compare/v0.8.2...HEAD
[0.8.2]: https://github.com/xberg-io/sceptre/compare/v0.8.1...v0.8.2
[0.8.0]: https://github.com/xberg-io/sceptre/compare/v0.7.3...v0.8.0
[0.7.3]: https://github.com/xberg-io/sceptre/compare/v0.7.2...v0.7.3
[0.7.2]: https://github.com/xberg-io/sceptre/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/xberg-io/sceptre/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/xberg-io/sceptre/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/xberg-io/sceptre/compare/v0.4.0...v0.6.0
[0.4.0]: https://github.com/xberg-io/sceptre/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/xberg-io/sceptre/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/xberg-io/sceptre/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/xberg-io/sceptre/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/xberg-io/sceptre/releases/tag/v0.1.0
