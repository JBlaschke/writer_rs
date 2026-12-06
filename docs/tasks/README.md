# Task board

Each file in this directory is one unit of work sized for a single agent. Read
[`../../PLAN.md`](../../PLAN.md) §3, §4 and §6 first, then your task file, then the spec
sections it lists. Specs in `../spec/` are contracts: implement them, do not reinterpret them.
Research notes in `../research/` are reference material for the "Verified API hints".

## How to pick up a task
1. Check the status table below and the dependency column. Dependencies normally
   must be **done** (merged to `main`). The user authorized
   stacked feature PRs on 2026-10-26: a completed, locally checked dependency
   branch may be used while CI and merging proceed independently.
2. Tell the coordinator (or set the status to `in progress (<handle>)` in a tiny PR when the
   coordinator asks for that).
3. Branch `task/Txx-slug`. Edit only the files your task owns (PLAN.md §3.2 is the map);
   additive changes elsewhere must be called out in the PR. Integration files (`src/pipeline/mod.rs`,
   `src/cli/mod.rs`, the frontend stubs) are replaced body-only, never restructured.
4. Done means: every acceptance criterion has a test or a documented manual check,
   `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
   `cargo test`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass, and the PR
   description lists any criterion you could not meet.

## Status

Generated from PLAN.md §5 (titles shortened); PLAN.md is authoritative.

| ID | Task | Milestone | Size | Depends on | Status |
|---|---|---|---|---|---|
| T00 | Repository scaffold, pinned dependencies, CI, vendoring, module skeleton | M0 | M | — | done (PR #1) |
| T01 | Core IR, config, errors, asset registry, l10n, CodeAttrs, frontend stubs, fixtures | M0 | L | T00 | done (PR #2) |
| T03 | typst compiler embedding: World, fonts, packages, compile, renditions, MathML | M0 | L | T01 | done (PR #3) |
| T04 | DOCX package core: ZIP, parts, styles, numbering, builders, reference merge, validator | M0 | L | T01 | done (PR #4) |
| T10 | Front matter → DocMeta and config overrides | M1 | S | T01 | done (PR #5) |
| T11 | Markdown foundations: comrak options, attributes, recovery, directives, colon pre-pass | M1 | M | T01 | done (PR #5) |
| T12 | comrak AST → IR walker | M1 | L | T10, T11, T14 | done (PR #6) |
| T13 | HTML emitter and syntect highlighting | M1 | L | T01 | done (PR #7) |
| T14 | Asset emitter with versioned serve URLs | M1 | S | T01 | done (PR #5) |
| T15 | Theme chain, document template, context, helpers, styles | M1 | M | T03, T13, T14 | done (PR #8) |
| T16 | Pipeline and CLI tree with stubs, `build` + `dump`, example, e2e snapshots | M1 | M | T03, T10, T12, T13, T14, T15, T17 | done (PR #9) |
| T17 | Resolve pass: labels, numbering, references, footnotes, TOC | M1 | M | T01 | done (PR #7) |
| T18 | Notebook frontend | M1 | L | T12, T13, T30, T40 | done (PR #17) |
| T19 | Default HTML theme v1 | M1 | M | T15, T16 | done (PR #11) |
| T1A | Math in HTML (KaTeX, MathML, image routes) | M1 | M | T03, T15, T16, T30 | done (PR #14) |
| T1B | References/citations syntax and `:::include` | M1 | M | T12, T16, T18 | done (PR #18) |
| T1C | `writer check` with Markdown and notebook lints | M1 | S | T16, T1B | done (PR #19) |
| T20 | File watcher and the document watch set | M2 | M | T16 | done (PR #21) |
| T21 | Dev server: routes, events, per-view state | M2 | M | T16 | done (PR #22) |
| T22 | Live-reload client | M2 | M | T00 | done (PR #16) |
| T23 | `serve` CLI, session runtime, integration tests | M2 | S | T1A, T20, T21, T22, T25 | done (PR #24) |
| T24 | Pages view | M2 | M | T21, T23, T32 | done (PR #28) |
| T25 | Headless-browser smoke tests (opt-in) | M2 | M | T16 | done (PR #23) |
| T30 | IR → typst emitter with source map | M3 | L | T01, T03, T17 | done (PR #13) |
| T31 | `@writer/doc` typst package | M3 | M | T03 | done (PR #12) |
| T32 | PDF pipeline, diagnostics, `dump --typst`, reproducibility, numbering oracle | M3 | L | T03, T16, T30, T31, T50 | done (PR #26) |
| T33 | Math corpus through mitex, `check` pre-flight | M3 | S | T1A, T1C, T32, T42 | done (PR #31) |
| T34 | BYO typst template and `--to typst` export | M3 | M | T1B, T32 | done (PR #33) |
| T40 | DOCX body, bookmarks and internal links | M4 | L | T04, T13, T17 | done (PR #15) |
| T41 | DOCX tables, figures, captions, TOC, bibliography; `--to docx` | M4 | L | T16, T40 | done (PR #20) |
| T42 | DOCX math (OMML, numbered equations, image fallback) | M4 | M | T03, T1A, T41, T51 | done (PR #30) |
| T43 | Reference documents and the DOCX validation suite | M4 | M | T41, T42 | done (PR #32) |
| T50 | typst-syntax → IR walker (structured subset) | M5 | L | T01, T17, T30 | done (PR #25) |
| T51 | typst math → LaTeX converter and the symbol table | M5 | L | T01 | done (PR #29) |
| T52 | typst documents end to end, round-trip golden | M5 | M | T1A, T23, T24, T32, T42, T50, T51 | ready for review |
| T53 | `#include` of `.md`/`.ipynb` from typst | M5 | M | T18, T1B, T30, T52 | ready for review |
| T60 | IR → LaTeX emitter | M6 | L | T13, T17, T18, T1A, T32, T50, T51 | ready for review |
| T61 | LaTeX template mechanism, preamble, assets, `--to latex` | M6 | M | T60 | done |
| T70 | Citations (hayagriva) and the resolve hook | M7 | M | T16, T17, T1B | done |
| T71 | `check`: typst and per-target lints | M7 | S | T1C, T33, T41, T42, T52, T61 | done |
| T72 | `init` scaffold and the `eject` family | M7 | M | T16, T31, T43, T61, T70 | done |
| T73 | Diagnostics quality | M7 | S | T16, T21, T22, T32 | done |
| T74 | User documentation | M7 | M | T53, T61, T71, T72, T73 | done |
| T75 | Release builds and site | M7 | S | T16 | ready for review |
| T76 | *Stretch:* code and CSV includes | M7 | S | T1B | todo |
| T77 | *Stretch:* Chrome print engine | M7 | M | T16 | todo |
| T78 | *Stretch:* typst HTML export web view | M7 | M | T52 | todo |
| T79 | *Stretch:* SCSS themes and minijinja 3 | M7 | M | T19 | todo |
| T80 | Design layer: schema, merge, resolution, `dump --design`, `eject theme --design` | M8 | L | T16, T71, T72 | done (PR #53) |
| T81 | HTML design tokens and fonts | M8 | M | T80 | done (PR #54) |
| T82 | Typst `writer-design` input, `writer-doc` defaults, design fonts | M8 | M | T80 | done (PR #55) |
| T83 | DOCX generated styles and section from the design | M8 | M | T80 | done (PR #56) |
| T84 | Typst emitter `writer-div`, package 0.2.0 | M8 | S | T80, T82 | done (PR #57) |
| T85 | Named paragraph styles in HTML, Typst and DOCX | M8 | M | T81, T83, T84 | done (PR #58) |
| T86 | Page furniture: HTML | M8 | M | T85 | done (PR #59) |
| T87 | Page furniture: DOCX | M8 | M | T85 | done (PR #60) |
| T88 | Page furniture: Typst | M8 | M | T85 | done (PR #61) |
| T89 | Design guide and `examples/letter/` | M8 | M | T86, T87, T88 | done |
| T91 | Page background image (`[design.page.background]`) in HTML, Typst and DOCX | M8 | M | T86, T87, T88 | done (PR #66) |
| T92 | Design styles restyle writer's Word definitions in place; `design-style-unused` exempts them | M8 | S | T85, T89 | done (PR #65) |
| T90 | Furniture image `gap` | M8 | S | T89 | done (PR #64) |
| T93 | `@writer/doc` 0.4.0: the package version wherever it is named; no behaviour change | M8 | S | T90, T91, T92 | done (PR #88) |
| T94 | Vocabulary styles in the PDF (`design.typ`), `title-block`, design tokens, starter template in override order | M8 | M | T92, T93 | done (PR #88) |
| T95 | Guide: named styles in the PDF, the PDF template as a list of overrides | M8 | S | T94 | done (PR #88) |
| T96 | Font line metrics (`lines`) in the Typst design input and in exports | M8 | S | T92, T95 | done (PR #89) |
| T97 | `@writer/doc` 0.5.0: the package version wherever it is named; no behaviour change | M8 | S | T96 | done (PR #89) |
| T98 | `@writer/doc` 0.5.0: Word's line boxes and one rule for the space between blocks in the PDF | M8 | M | T96, T97 | done (PR #89) |
| T99 | HTML: vocabulary styles, a div's spaces as its edges, empty table cells | M8 | S | T98 | done (PR #89) |
| T100 | Word: a styled div is one block (decision D1) | M8 | S | T99 | done (PR #89) |
| T101 | Guide: one spacing model in Word, the PDF and HTML | M8 | S | T98, T99, T100 | done (PR #89) |
| T102 | Cross-format measurement harness | M9 | M | T101 | done (PR #90) |
| T103 | Word record, the remainder (run by the owner) | M9 | M | T101 | done (`claude/m9-defaults`) |
| T104 | HTML paragraph rule: alignment on the document, margins under `:where()` | M9 | S | T101 | done (PR #90) |
| T105 | Built-in defaults layer behind a switch (`APPLIED` empty) | M9 | L | T101 | done (PR #90) |
| T106 | Bundled line metrics and a missing-family warning | M9 | M | T103, T105 | done (`claude/m9-defaults`) |
| T107 | `@writer/doc` 0.6.0: the package version wherever it is named; no behaviour change | M9 | S | T101 | done (PR #90) |
| T108 | Body text, fonts, page and colours: the first switch | M9 | L | T102, T104, T105, T106, T123 | done (`claude/m9-defaults`) |
| T109 | Headings, title block and contents | M9 | M | T108 | done (`claude/m9-defaults`) |
| T110 | Captions, figures and images | M9 | M | T109, T120 | done (`claude/m9-defaults`) |
| T111 | Links and colour palette | M9 | M | T110 | done (`claude/m9-defaults`) |
| T112 | Lists, quotes, rules and definitions | M9 | M | T103, T111 | done (`claude/m9-defaults`) |
| T113 | Code, math, callouts and notebook cells | M9 | L | T103, T112 | done (`claude/m9-defaults`) |
| T114 | Tables | M9 | M | T103, T113 | done (`claude/m9-defaults`) |
| T115 | Footnotes and bibliography | M9 | L | T103, T114 | done (`claude/m9-defaults`) |
| T116 | Furniture, page numbers and page background | M9 | M | T115 | done (`claude/m9-defaults`) |
| T117 | Div-class styles, weights and keep rules | M9 | M | T116 | done (`claude/m9-defaults`) |
| T118 | Language, hyphenation, widows and inline details | M9 | M | T103, T117 | done (`claude/m9-defaults`) |
| T119 | HTML print: forced breaks and line-edge compensation | M9 | S | T118 | done (`claude/m9-defaults`) |
| T120 | LaTeX consumes the design | M9 | M | T108 | done (`claude/m9-defaults`) |
| T121 | Guard test: no presentational literals outside the defaults | M9 | S | T119, T120 | done (`claude/m9-defaults`) |
| T122 | Guide: one set of defaults | M9 | S | T119, T120 | done (`claude/m9-defaults`) |
| T123 | `@writer/doc` 0.7.0: the package version wherever it is named; no behaviour change | M9 | S | T107 | done (`claude/m9-defaults`) |

## Order of execution (waves, computed from the dependency column)

| wave | tasks | parallelism |
|---|---|---|
| 0 | T00 | 1 |
| 1 | T01, T22 | 2 |
| 2 | T03, T04, T10, T11, T13, T14, T17, T51 | 8 |
| 3 | T12, T15, T30, T31, T40 | 5 |
| 4 | T16, T18, T50 | 3 |
| 5 | T19, T1A, T1B, T20, T21, T25, T32, T41, T75, T77 | 10 |
| 6 | T1C, T23, T34, T42, T60, T70, T73, T76, T79 | 9 |
| 7 | T24, T33, T43, T61 | 4 |
| 8 | T52, T72 | 2 |
| 9 | T53, T71, T78 | 3 |
| 10 | T74, T80 | 2 |
| 11 | T81, T82, T83 | 3 |
| 12 | T84 | 1 |
| 13 | T85 | 1 |
| 14 | T86, T87, T88 | 3 |
| 15 | T89, T91 | 2 |
| 16 | T92 | 1 |
| 16 | T90 | 1 |
| 17 | T93 | 1 |
| 18 | T94 | 1 |
| 19 | T95 | 1 |
| 20 | T96 | 1 |
| 21 | T97 | 1 |
| 22 | T98 | 1 |
| 23 | T99 | 1 |
| 24 | T100 | 1 |
| 25 | T101 | 1 |
| 26 | T102, T103, T104, T105, T107 | 5 |
| 27 | T106, T123 | 2 |
| 28 | T108 | 1 |
| 29 | T109, T120 | 2 |
| 30 | T110 | 1 |
| 31 | T111 | 1 |
| 32 | T112 | 1 |
| 33 | T113 | 1 |
| 34 | T114 | 1 |
| 35 | T115 | 1 |
| 36 | T116 | 1 |
| 37 | T117 | 1 |
| 38 | T118 | 1 |
| 39 | T119 | 1 |
| 40 | T121, T122 | 2 |

## Coordinator notes (2026-10-24)
- T00 merged in [PR #1](https://github.com/JBlaschke/writer_rs/pull/1); all CI
  passed. T01 starts from that merged main commit (`2de291d`).
- T01 merged in [PR #2](https://github.com/JBlaschke/writer_rs/pull/2); all CI
  passed. T03 starts from that merged main commit (`2c9ad24`).
- T03 merged in [PR #3](https://github.com/JBlaschke/writer_rs/pull/3); all CI
  passed. T04 starts from that merged main commit (`bdcd3f0`).
- T04 merged in [PR #4](https://github.com/JBlaschke/writer_rs/pull/4); all CI
  passed. T10, T11 and T14 start from that merged main commit (`4711b50`).
  Their only dependency is the merged T01. T12 waits until this batch merges.
- T10/T11/T14 merged in [PR #5](https://github.com/JBlaschke/writer_rs/pull/5);
  all CI passed. T12 starts from that merged main commit (`cf331a0`). Its three
  dependencies are done; helper contracts and serve cache choices remain recorded
  in the specs and affected briefs.
- T12 merged in [PR #6](https://github.com/JBlaschke/writer_rs/pull/6); all CI
  passed. T13 and T17 start from that merged main commit (`f6852ff`). Their
  dependency T01 is done; reference/include parsing stays with T1B and the CLI T16.
- T13/T17 pass local formatting, Clippy, rustdoc, 550 debug and 549 release
  tests. [PR #7](https://github.com/JBlaschke/writer_rs/pull/7) merged on
  2026-10-26 (`c2b1cf5`). Reference syntax/includes, citation rendering and CLI
  integration retain their task owners.
- The user authorized continuing without CI/merge waits on 2026-10-26. T15
  starts from completed T13/T17 (`9b315d0`) on `codex/theme-rendering`; open its
  PR against `codex/html-and-resolution` while PR #7 is open, or against `main`
  after that dependency merges. Each feature keeps its own PR and merge order.
- T15 passes local formatting, Clippy, rustdoc, 645 debug and 644 release tests.
  Its 25 theme and 23 page-rendering tests cover the lifted APIs and new context
  snapshot. CI/merge proceeds independently; T16 follows on this implementation.
- T15 merged in [PR #8](https://github.com/JBlaschke/writer_rs/pull/8) after CI
  passed (`7ed1de7`). T16 started from T15 (`647fce5`) on
  `codex/build-and-dump`; its PR #9 now targets `main`.
- T16 passes local formatting, Clippy, rustdoc, 733 debug and 732 release
  tests. The basic example builds a standalone HTML file; site/build/dump, world
  lifecycle and 36 new reviewed snapshots pass. T19 follows on this implementation.
- T16 passed CI and merged in PR #9 (`ed9d4d2`). T19 started from completed
  T16 (`22723f2`) on `codex/default-html-theme`.
- Windows CI repairs in PRs #8/#9 guard the Unix-only test helper, box build
  errors and compare CSL paths by components. The first two repairs passed
  734 local debug tests; the path assertions then passed all 26 pipeline tests.
- T19 passes formatting, Clippy, rustdoc, 768 debug and 767 release tests.
  Its 34 new tests cover stylesheet/token/README contracts and the CLI showcase.
  Entries total 13,402 bytes; templates and snapshots are unchanged. In-app
  browser checks cover light/dark, narrow layouts and forced print rules;
  Chrome's paginated print preview remains unverified.
- T19 passed CI in PR #10 and merged into its feature-branch base. The
  follow-up [PR #11](https://github.com/JBlaschke/writer_rs/pull/11) brought it
  onto `main` (`4c0fe16`). T31 started independently from merged T16, depends
  only on completed T03 and records its existing spec in a new task brief.
- Future feature PRs target `main`, including those developed on checked,
  unmerged dependencies. Their descriptions list the dependencies and merge
  order; feature commits or branch comparisons keep reviews focused while
  dependencies remain open. CI waits still do not block implementation.
- T31 passes local formatting, Clippy, rustdoc, 759 debug and 758 release tests.
  Eighteen compiler-backed tests and seven new package helper tests cover the
  bundled document template, numbering/oracle, locales, listings, cells and
  safe ejection. The basic HTML example still builds; PDF/eject CLI wiring
  remains with T32/T72. Its only task dependency, T03, is merged.
- T31 passed CI and merged in [PR #12](https://github.com/JBlaschke/writer_rs/pull/12)
  (`b533020`). Its integration with T19 passes all 793 local debug tests.
  T30 starts from that merged `main` on `codex/typst-emitter` (2026-10-27),
  with its frozen contracts recorded in a new brief. CI waits still do not
  block subsequent feature branches.
- T30 passes formatting, Clippy, rustdoc, 835 debug and 834 release tests.
  Its 32 integration tests on Unix (31 on Windows), ten shared math unit
  tests and reviewed sample snapshot cover complete source emission,
  fragments, split files, source maps, escaping and collision-safe names.
  Source asset paths handle symlink aliases; Virtual/Export remain pure.
  T1A follows on the checked T30 implementation while CI runs.
- T30 is open in [PR #13](https://github.com/JBlaschke/writer_rs/pull/13)
  (`1ea66e3`). T1A starts from that checked feature on `codex/html-math`;
  merge T30 first. Its other dependencies are merged. Both PRs target `main`.
- T1A passes formatting, Clippy, rustdoc, 868 debug and 867 release tests.
  Ten converter unit tests, 23 integration tests and five reviewed snapshots
  cover the 37-equation corpus and all HTML math routes. In-app browser QA
  confirms all 12 Markdown equations render, SVG images remain readable in
  dark mode and MathML ink no longer causes vertical scrollbars. Light/print
  style checks reset the image filter; the basic example builds at 687.6 kB.
- Local implementation started on 2026-10-25 with T00. Local acceptance results and timings
  are in [`../dev/build-times.md`](../dev/build-times.md); the local status does not mean
  the changes are merged or that the three-OS CI matrix has run.
- T30 and T1A passed CI and merged in PRs #13/#14 (`49341bd`/`223fd42`).
  T40 starts from merged `main` on `codex/docx-body`. Its existing frozen
  contract is recorded in a new brief; subsequent feature PRs continue while
  CI runs and all target `main`.
- T40 passes formatting, Clippy, 891 debug and 890 release tests. Nineteen
  integration tests, four helper tests and 99 reviewed package/readback
  snapshots cover the body contracts; generated DOCX packages validate.
  Its only dependencies are merged. T22 is being prepared independently
  while T40 checks/CI proceed; each feature keeps its own PR against `main`.
- T40 is open in [PR #15](https://github.com/JBlaschke/writer_rs/pull/15)
  (`d757100`). T22 follows on that checked commit on
  `codex/live-reload-client`, preserving merge order T40 then T22. Its client,
  mock server and browser QA work independently of the future Rust server.
- T22 passes formatting, Clippy, rustdoc, 891 debug and 890 release tests,
  JavaScript/Python syntax checks and 19 mock/Chrome browser checks. The
  client preserves reading position, unchanged math/images and per-view
  state; QA covers reload/reconnect paths and scripts loaded in the head.
  Real-server and actual pages checks remain with T23/T24.
- T40/T22 passed CI and merged in PRs #15/#16 (`94ad41b`/`43a1ed8`).
  T18 was developed on checked T22 (`b2e7905`); that tree matches merged
  `main`, so its PR has no pending merge dependency.
- T18 passes formatting, Clippy, rustdoc, 981 debug and 980 release tests.
  Sixteen parser tests, 26 notebook integration tests and 21 reviewed
  snapshots cover saved outputs, options, metadata, tables, attachments,
  selection and cross-cell notes. Fifteen browser checks cover the saved
  example in light/dark and narrow layouts. A small notebook theme fix
  contains wide-table scrolling without clipping desktop output prompts.
  T1B follows while CI runs; each milestone keeps its own PR against `main`.
- T18 is open in [PR #17](https://github.com/JBlaschke/writer_rs/pull/17)
  (`b523e05`). T1B starts from that checked feature on
  `codex/references-and-includes`; merge T18 first while both PRs target
  `main`. Its scanner/include brief records the additive context contracts.
- T1B passes formatting, Clippy, rustdoc, 1,028 debug and 1,027 release
  tests. Fourteen scanner unit tests, four frontend integration tests and
  26 include tests on Unix cover syntax, metadata, scoped notes, mixed-file
  recursion and located failures. Twenty-one new/updated snapshots are
  reviewed; two obsolete cycle diagnostic snapshots are removed. Nineteen
  Chrome checks cover the mixed example's images, links and three scoped
  notes in light/dark and narrow layouts. T18 must merge before T1B.
- T1B is open in [PR #18](https://github.com/JBlaschke/writer_rs/pull/18).
  Its CI repair (`9ec2dc4`) preserves original Windows include-path bytes
  and redacts notebook asset origins. All 604 focused local tests, formatting
  and Clippy pass; the remote matrix is rerunning independently.
- T1C passes formatting, Clippy, rustdoc, 1,064 debug and 1,063 release
  tests. Eleven library tests, four CLI unit tests and 16 subprocess tests
  cover severity/exit/quiet/JSON behavior, located failures, compatibility
  checks and no output writes. Twenty-six reviewed snapshots cover all 18
  Markdown and eight notebook fixtures. The three examples check cleanly;
  basic HTML remains 687.6 kB. It includes the checked T1B CI repair.
  Both inherited PRs remain open: merge T18, then T1B, then T1C.
- T1C is open in [PR #19](https://github.com/JBlaschke/writer_rs/pull/19)
  (`e1d5acb`). T41 starts from that checked feature on
  `codex/docx-rich-content`. Merge #17, then #18, then #19 before T41;
  all milestone PRs target main and CI does not block implementation.
- T18/T1B/T1C passed CI and merged in PRs #17/#18/#19. Main is
  `91ed669`; its tree matches checked T1C, including the PR #18 CI repair.
  T41 rebases onto that merged main and has no pending merge dependency.
- T41 passes formatting, Clippy, rustdoc, 1,115 debug and 1,114 release
  tests. Five image unit tests and 46 new integration tests cover rich
  figures/captions, SEQ resets, editable tables, images/DPI/conversions,
  TOC/bibliography, notes/bookmarks, target wiring and output safety.
  All 63 new/updated snapshots are reviewed; successful packages validate
  and read back independently. Basic/mixed DOCX builds are 9.5/47.6 kB;
  HTML remains 687.6/111.6 kB. T42 math warnings remain explicit.
- T41 is open in [PR #20](https://github.com/JBlaschke/writer_rs/pull/20)
  (`80a97fc`). T20 follows on that checked feature on `codex/build-watch`;
  merge T41 first. Each milestone targets main while CI runs independently.
- The T40 brief closes the previous `scripts/waves.py` missing-definition
  error. The audit now passes for written briefs; several later task briefs
  are still being written. Finish those definitions before
  using this script to dispatch subsequent waves. T00 has no dependencies.
- Tasks may run on local branches `task/Txx-slug` in separate git worktrees merged into `main`
  by the coordinator, or as pull requests against `origin` (github.com/JBlaschke/writer_rs).
  When there is no PR, "PR description" means the commit message body (template below).
- The coordinator updates the status table after merging; task agents do not edit this file.
- The coordinator recomputes the wave table from the task files' *Depends on* lines before each
  wave (`python3 scripts/waves.py` once T00 adds it; the rule is "no task depends on a task in
  its own wave").
- Contract changes (`src/ir.rs`, `Cargo.toml`, `docs/spec/*`) go through the coordinator and are
  recorded as "Contract change (coordinator, <date>)" boxes in the spec and under "Amendments" in
  the affected task files.
- Measured build/test times live in `docs/dev/build-times.md` (T00 writes it) so that slow
  compiler-backed tests are not mistaken for regressions.

## PR description template

```
Task: Txx — <title>
Spec sections implemented: …
Lifted from presenter_rs: <files> (adaptations: …)
Acceptance criteria: [x] … [x] … [ ] <not met: reason>
Files outside my ownership touched (additive): …
Manual checks performed: …
```

- T20 passes formatting, Clippy, rustdoc, 1,182 debug and 1,181 release
  tests. Real backend, library-loop and CLI subprocess tests cover recovery,
  debouncing, target subsets, output suppression and Windows directory guards.
  The release suite was rerun after desktop crash recovery; source and tests
  survived unchanged. T21 follows while CI runs, with one PR per milestone.

- T20 is open in [PR #21](https://github.com/JBlaschke/writer_rs/pull/21)
  (`722cf8e`). T21 starts on `codex/dev-server` from that checked milestone.
  Merge #20, then #21, then T21; all PRs target main and CI proceeds
  independently of implementation.

- T21 passes formatting, Clippy, rustdoc, 1,235 debug and 1,234 release tests.
  Nineteen real HTTP/SSE tests and 34 module tests cover the routes, state,
  ranges/cache, per-view protocol, Host checks and bounded shutdown. The
  pages shell is complete; compilation/client remains T24. Full validation
  also hardens the inherited watch-loop harness against concurrent startup
  contention without changing deadlines or production behavior.

- T21 is open in [PR #22](https://github.com/JBlaschke/writer_rs/pull/22)
  (`bbbd82c`). T25 starts on `codex/browser-smoke` from that checked feature.
  Merge #20, #21, then #22 before T25; all PRs target main while CI runs.

- T41 passed CI and merged in [PR #20](https://github.com/JBlaschke/writer_rs/pull/20)
  (`9a7d9d3`). T25 keeps the checked T20/T21 dependency commits while their
  PRs remain open; pending merge order is #21, then #22, then T25.

- T25 passes formatting, Clippy, default/feature rustdoc, 1,235 debug and
  1,234 release tests. All 28 feature client units and six browser/helper
  tests pass with required Chrome 156.0.8078.48; the standalone document
  renders math, highlighted code, images and fonts without browser errors.
  The native driver stays opt-in; T23 real-server integration follows.

- T25 is open in [PR #23](https://github.com/JBlaschke/writer_rs/pull/23)
  (`800103f`). T23 starts on `codex/serve-cli` from that checked feature.
  Merge #21, #22, then #23 before T23; all PRs target main while CI runs.
  The brief/spec record its private session module and shared watcher seams.

- T23 passes formatting, Clippy, default/feature rustdoc, 1,283 debug and
  1,282 release tests. All 32 launcher/session units, 16 real CLI tests and
  nine real-server Chrome cases pass; pixel-level anchors, selective updates,
  recovery/reconnect, source/cell events and SIGINT are verified. T50 follows
  to unblock T32 and the later T24 pages implementation, without waiting on CI.

- T20 passed CI and merged in PR #21 (`1bc404f`). T23 retains the checked
  T21/T25 dependency commits while #22/#23 remain open. Pending merge order
  is #22, then #23, then T23; main includes the same checked T20 code.

- T23 is open in [PR #24](https://github.com/JBlaschke/writer_rs/pull/24)
  (`b162c27`). T50 starts on `codex/typst-frontend` from that checked feature.
  Merge #22, #23, then #24 before T50; all PRs target main while CI runs.
  T50's brief freezes its private module split and narrow check/strict seams.


- T50 passes formatting, Clippy, default/feature rustdoc, 1,359 debug and
  1,358 release tests. All 52 frontend tests, 22 private units and 12 reviewed
  snapshots cover the structured syntax subset, metadata/literals, calls/tables,
  includes/assets, labels/notes/cites, exact math and located recovery. Library
  HTML/DOCX composition and offline native subset compilation pass; target-free
  CLI check is enabled. T32 follows to enable PDFs, then T24 actual pages.
- PR24's Linux/Windows CI repair `d8e91e7` corrects the ancestor test's completion
  barrier and catches intermediate directories created during watch retargeting.
  Focused 23 watcher units and 53 integration tests pass; T50 includes the
  equivalent cherry-pick `1dfa595` and passes both full suites with the repair.


- T50 is open in [PR #25](https://github.com/JBlaschke/writer_rs/pull/25)
  (`9a46045`). T32 starts on `codex/pdf-pipeline` from that checked feature.
  Merge #22, #23, #24, then #25 before T32; each PR targets main while CI runs.
  Its brief freezes private PDF diagnostic and World timestamp/mount seams.


- T32 passes formatting, Clippy, default/feature rustdoc, 1,387 debug and
  1,386 release tests. All 80 focused tests, 10 World units and 35 reviewed
  source/diagnostic snapshots cover embedded PDF builds and source-only dump,
  timestamps/reproducibility, resources, mapped failure retention, output safety
  and the complete numbering oracle. Basic/mixed PDFs have 3/2 pages at 50.8/91.5 kB;
  HTML is unchanged. T24 actual pages follows while CI runs independently.
- PR24's additional Windows missing-theme test repair `fe896de` uses the same SSE
  completion barrier as config recovery. Its focused real-process test passes;
  T50 includes equivalent `f32603f` and T32 includes `8fd053f`. Both final T32 full
  suites include that repair; remote CI proceeds independently.


- T32 is open in [PR #26](https://github.com/JBlaschke/writer_rs/pull/26)
  (`eb16145`). T24 starts on `codex/pages-view` from that checked feature.
  Merge #22, #23, #24, #25, then #26 before T24. All PRs target main while
  CI runs; its brief records builder/client/test ownership and no duplicate
  include-provider diagnostics.


- T24 passes formatting, Clippy, default/feature rustdoc, 1,401 debug and 1,400
  release tests. Twelve builder units, 26 watcher units, 47 real process/server
  tests, 13 actual Chrome cases and 26 mock/Chrome checks cover separate SVGs,
  key/byte reuse, lazy sizing, source anchors, selective requests, zoom and
  last-good/error/recovery behavior. T51 follows to enable later DOCX math.
- Independent [PR #27](https://github.com/JBlaschke/writer_rs/pull/27)
  (`fd233f1`) fixes main's macOS stale-directory event race and backports the
  existing PR22 harness guard; 1,185 debug/1,184 release tests pass on main.
  T24 includes equivalent `dbb25e5` and retains the already present guard.


- PRs #22–25 merged into main (`38fa4b3`) while the pages milestone was being
  validated. T24 retains their checked code. Pending feature order is #26,
  then T24; #27 repairs the independent watcher race and is included here.


- T24 is open in [PR #28](https://github.com/JBlaschke/writer_rs/pull/28)
  (`c9d2282`). T51 starts on `codex/typst-math` from that checked milestone.
  Its private symbol/call split and narrow recovery/generator choices are frozen
  in the brief. Merge #26, then #28 before T51; #27 is an independent CI repair.


- T51 passes formatting, Clippy, default/feature rustdoc, 1,428 debug and
  1,427 release tests. All 14 public tests, 13 private units, 72 reviewed
  snapshots and 11 Python tests pass. Actual Pandoc records, all 36 corpus
  bodies and all 1,058 distinct generated table expressions pass their gates.
  Pure conversion preserves unsupported source with located warnings and never
  evaluates code. T42 follows for editable DOCX math while CI runs.


- T51 is open in [PR #29](https://github.com/JBlaschke/writer_rs/pull/29)
  (`df800ce`). T42 starts on `codex/docx-math` from that checked milestone.
  Merge #26, #28, then #29 before T42; #27 remains an independent CI repair.
  T42's private XML/folding/renderer split is frozen in its brief; root owns
  DOCX integration, with independent corpus and route tests.


- T42 passes formatting, Clippy, default/feature rustdoc, 1,475 debug and
  1,474 release tests. Fourteen private units, 44 focused public/package tests
  and 20 package snapshot tests pass; all 73 OMML and 19 DOCX package goldens
  were independently reviewed. Native Typst/LaTeX equations remain editable,
  numbered frames preserve references and recovery, and actual Pandoc probes
  pass with exact documented aliases. T33 follows while CI runs.


- T42 is open in [PR #30](https://github.com/JBlaschke/writer_rs/pull/30)
  (`95267f8`). T33 starts on `codex/math-pdf-corpus` from that checked milestone.
  Merge #26, #28, #29, then #30 before T33; #27 remains an independent repair.
  The brief freezes a private shared preflight helper, existing CLI target
  forwarding and source/PDF visibility without new public APIs.


- T33 passes formatting, Clippy, default/feature rustdoc, 1,507 debug and
  1,506 release tests. All 19 check/CLI private units and 78 focused public,
  emitter and CLI tests pass. The 34 supported equations compile into one
  deterministic PDF; all three parser failures retain printable source,
  labels and numbering. Check adds the same parser without a World or output.
- PR #26 merged into main (`c0e35d2`) while T33 was validated. Pending feature
  order is #28, #29, #30, then T33; independent repair #27 proceeds separately.
  T43's reference/style showcase is staged next while CI runs.


- T33 is open in [PR #31](https://github.com/JBlaschke/writer_rs/pull/31)
  (`e846503`). T43 starts on `codex/docx-reference` from that checked milestone.
  Pending feature order is #28, #29, #30, #31, then T43; #26 is merged.
  The showcase/reference generator, private fixture/test ownership and narrow
  DocxReference-only CLI behavior are frozen in its brief. Manual Word checks
  remain explicit release checklist items, without automation claims.


- T43 passes formatting, all-target/all-feature Clippy, default/feature rustdoc,
  1,529 debug and 1,528 release tests. The complete reference uses every one of
  the 101 built-in styles and all 82 reachable styles. Both reproducible binary
  fixtures, all 22 focused reference/showcase/CLI tests, actual Pandoc merging
  and four dedicated platform/read-back smokes pass. Manual Word/LibreOffice/
  Google Docs checks remain explicitly unperformed release QA.
- Independent main-CI repair #27 now passes on Linux, macOS and Windows;
  #28 and #29 also pass all checks. #30 and #31 continue through CI.
  T34's portable export implementation and tests are staged while T43 publishes.


- T43 is open in [PR #32](https://github.com/JBlaschke/writer_rs/pull/32)
  (`3fc75ad`). T34 starts on `codex/typst-export` from that checked milestone.
  Pending merge order is #28, #29, #30, #31, #32, then T34; #27 is an independent
  repair. PRs #27–#31 now all pass CI. The export freeze preserves public APIs,
  adds only crate-private naming helpers, materializes span-based includes and
  copies resources with portable collision handling; §10 records the narrow
  contract clarification. T52's brief is prepared in parallel.


- T34 passes formatting, all-target/all-feature Clippy, default/feature rustdoc,
  1,561 debug and 1,560 release tests. All eight planning units, 23 new real
  library/CLI tests and 77 inherited emitter/CLI/watch regressions pass.
  Physical trees compile after source removal, real include fixture variants
  retain nested notes/assets, and all sidecar/input aliases are checked before
  any writes. BOM/front-matter parity and portable filename collisions pass.
- PRs #27–#32 now all pass CI. T52's native PDF, math-route, strict round-trip,
  HTTP/browser and example drafts are ready for validation after T34 publishes.

  
- T34 is open in [PR #33](https://github.com/JBlaschke/writer_rs/pull/33)
  (`20e2c8f`). T52 starts on `codex/native-typst` from that checked milestone.
  Pending feature merge order is #28, #29, #30, #31, #32, #33, then T52; #27
  remains an independent repair. PRs #27–#32 pass CI. The native builder,
  private target-aware reporting, consumed-input protection, strict round-trip
  suite and actual math/serve/example tests are installed for validation.


- T52 passes formatting, all-target/all-feature Clippy, default/feature rustdoc,
  1,601 debug and 1,600 release tests. All 14 real Chrome preview tests run
  successfully, without skips. All 15 exact Markdown round trips, four focused
  normalizer controls, 37 emitter tests, 27 native/math integration tests, four
  new private units and two native HTTP/SSE checks pass. New goldens and the
  four removed footnote-label spaces were independently reviewed.
- Main-CI repair #27 merged as `d6de622`; PR #28 was refreshed with that main
  merge (`98f6d2e`) and is rerunning CI. Its tree differs only in six recovery
  documentation lines. PRs #29–#33 pass all checks. T53 include-provider,
  frontend/package, source-map and selection drafts are staged next.


- T52's final explicit-format probe found and fixed `.md`/`.ipynb` native-main
  interception. The original MainFile::Path identity now survives render scratch
  changes and resets. All 22 native integration cases, 12 World units, final
  1,601/1,600 debug/release tests and all 14 real browser tests pass; source bytes
  and ordinary include interception remain protected by dedicated regressions.


- T52 is open in [PR #34](https://github.com/JBlaschke/writer_rs/pull/34)
  (feature `995ee9e`, synced head `573f480`). The parent sync imports only six
  recovery-documentation lines; validated source/tests/assets are unchanged.
  T53 starts on `codex/typst-includes` from that checked milestone, with provider,
  structured frontend/package, source-map/read-set and integration drafts
  installed. Pending merge order is #28, #29, #30, #31, #32, #33, #34, then T53.

- 2026-10-29: T53 is ready on `codex/typst-includes` from T52 `573f480`.
  Native Markdown fragments/notebook cell modules and structured mixed includes
  retain source identity, original bytes and transitive watch recovery. Exact
  missing-image findings merge at their strongest severity in mixed builds.
  All 1,634 debug/1,633 release tests pass (three intentional ignores), as do
  formatting, denied-warning Clippy/rustdoc and independently reviewed goldens.
  PRs #28–#33 are green; #34 is pending without failures. The next branch is
  T60 LaTeX body emission; its independent source drafts are prepared.

- 2026-10-29: T53 published as PR #35 (`377e6ec`), stacked after #34.
  T60 starts on `codex/latex-emitter` without waiting for CI. Its body emitter,
  escaping, highlighting, table/figure helpers, pure export namespace and
  corpus tests are being installed for compiler-backed validation. T61's
  template and materialisation sources remain independent ignored drafts.

- 2026-10-29: T60 validated on `codex/latex-emitter`: all 1,741 debug / 1,740
  release tests pass (three intentional ignores), plus formatting and denied-
  warning Clippy/rustdoc. Its 31 new goldens received independent review; known
  message path fields have cross-platform boundary controls. PRs #28–#33 are
  now merged. #34/#35 remain pending without failures. T61 renderer, templates,
  asset materializer, pipeline/CLI/reporting and tests are staged independently
  for the next branch; optional TeX tools are present except biber.

- 2026-10-29: T60 published as PR #36 (`d82475f`, main sync `5cea390`),
  with an empty-tree main merge after validation. T61 starts from that head on
  `codex/latex-export` without waiting for CI. Templates/preamble, actual image
  and bibliography materialization, shared safe preflight, detailed findings,
  exact CLI dump, per-write status records and tests are installed for runtime
  validation. T70 citation loader/renderer/resolver/test drafts are independent.


- 2026-10-29: T61 validated on `codex/latex-export`: complete templates,
  usage-driven preamble, copied/rendered resources, exact dump bytes, safe
  preflight and per-write status records. All 1,800 debug / 1,799 release tests
  pass (three intentional ignores), plus formatting and denied-warning
  Clippy/rustdoc. Twelve actual PDFLaTeX/XeLaTeX cases and the new custom-template
  example compile successfully; two optional Biber variants are unavailable.
  The full tour golden received independent review. Its eight unresolved
  citation findings remain an explicit T70 boundary. Existing PRs #34–#36 have
  no failed checks in the latest snapshot; #34 is green. T70 drafts are ready.


- 2026-10-29: T61 published as [PR #37](https://github.com/JBlaschke/writer_rs/pull/37)
  (`22adf47`). T70 starts on `codex/citations` without waiting for CI.
  Real bibliography/CSL loading, driver rendering, stable resolver replay and
  pipeline resource policy are installed. All 23 loader/driver units, 25
  resolver-related matches and 29 public cases pass. All 17 strict round trips
  pass; both new views exactly preserve the previous JSON facts for all 14
  non-citation fixtures. Real positive-citation TeX/BibTeX protocols pass all
  12 available cases, with two optional Biber variants unavailable. Goldens
  are under independent review; final lint/docs/debug/release gates remain.


- 2026-10-29: T70 acceptance complete on `codex/citations`: 1,865 debug
  cases verified across the full run and a focused CLI expectation rerun;
  all 1,864 release tests pass in one complete run (three intentional ignores).
  Formatting and denied-warning Clippy/rustdoc pass. Both independent golden
  reviews are clear; all 17 strict roundtrips and 14 unchanged baseline checks
  pass. All 12 positive TeX cases pass, with 8 real BibTeX backend proofs and
  two unavailable optional Biber variants. T71/T72/T73 drafts and independent
  review corrections are staged for their separate feature branches.


- 2026-10-29: T70 published as [PR #38](https://github.com/JBlaschke/writer_rs/pull/38)
  (`9eeea00`). T71 starts on `codex/target-checks` without waiting for CI.
  Target adapters, exact selected-content visibility and CLI routing are
  installed, including reviewed template-location and asset-URI corrections.
  Full no-run typechecking passes; runtime acceptance has started. T72/T73
  and complete T74 guide drafts remain staged separately for later branches.


- 2026-10-29: T71 acceptance complete: 1,904 distinct debug cases verified
  across the complete run and a 52-case frontend rerun; the full release suite
  passes all 1,903 tests (three intentional ignores). Formatting and denied-
  warning Clippy/rustdoc pass. All selected-target, source/asset provenance,
  actual renderer and no-write controls pass; the four diagnostic goldens add
  exactly eight raw infos and one HTML page-reference warning. Main is fully
  green, #34/#35 are green, and #36–#38 have no failures in the fresh CI audit.
  T72 scaffold/eject and its reviewed preflight corrections are staged next.


- 2026-10-29: T71 published as [PR #39](https://github.com/JBlaschke/writer_rs/pull/39)
  (`d56ff85`). T72 is validated on `codex/scaffold-eject`: four usable scaffold
  variants, real citations/default/mixed builds, physical Typst export compiled
  to PDF, exact resource ejection and preflighted no-clobber paths. All 1,933
  distinct debug cases pass across the complete run and an unchanged watcher
  rerun; all 1,932 release tests pass in one run, including every watcher test
  (three intentional ignores per mode). Formatting and denied-warning
  Clippy/rustdoc pass. The single initial cross-thread watcher timeout remains
  causally unconfirmed; no test/deadline was weakened. Main and #34–#37 are
  green, #38/#39 have pending checks without failures. T73 diagnostics is next;
  T74 guide and T75 release/site drafts remain staged independently.


- 2026-10-29: T72 published as [PR #40](https://github.com/JBlaschke/writer_rs/pull/40)
  (`772dc5e`), then repaired for Windows in `6eaa3c8`. Single-file parent errors
  retain existing DOCX I/O exit 1; invalid tree destinations stay usage exit 2.
  Package assertions retain each platform's actual safe refusal and all
  no-write inventories. After repair, 88 CLI units and 53 public cases pass in
  both modes, plus final formatting and denied-warning Clippy/rustdoc.
- T73 diagnostics is validated on `codex/diagnostics`: source excerpts and
  included-file precedence, compiler hints once, exact notebook/package origin,
  and unchanged diagnostic/overlay schemas. Baseline complete suites pass
  1,944 debug / 1,943 release cases (three intentional ignores), followed by
  the focused T72 parent-repair integration above. Both actual required-Chrome
  overlay/repair checks pass. T74 guide and T75 release/site installations are
  next; their independently reviewed drafts are ready.


- 2026-10-29: T73 published as [PR #41](https://github.com/JBlaschke/writer_rs/pull/41)
  (`ece9db6`). T74 guide acceptance is complete on `codex/user-guide`: ten pages,
  actual twelve-command help/default references, nine read-only drift checks,
  54 copied-project command cases, two clean bounded preview startups, isolated
  source installation and actual latexmk PDF/log/text proof. All 1,954 distinct
  debug cases pass across the full run and a 55-case rerun; all 1,953 release
  cases pass in one run (three intentional ignores). One spec comment was
  synchronized; the earlier watcher timeout remains unattributed, with its
  source/deadlines unchanged. Formatting and denied-warning Clippy/rustdoc pass.
  Both Windows debug jobs on #40's repair and #41 pass; release jobs remain
  pending in the last step snapshot. T75's combined 28-file artifact-only
  release/site bundle passes 59 pure tests; preliminary site validation is
  reconciling the spec's intentionally retained KaTeX font fallbacks.

- 2026-10-29: T74 published as [PR #42](https://github.com/JBlaschke/writer_rs/pull/42).
  T75 release/site implementation is locally accepted on `codex/release-site`
  (`5e3062d`): 62 helper cases, formatting and denied-warning Clippy/rustdoc
  pass. All 1,954 distinct debug cases pass across the complete run and one
  unchanged watcher rerun; all 1,953 release cases pass in one run, with three
  intentional ignores. The earlier watcher timeout remains unexplained and
  its source/deadlines/assertions unchanged. Actual macOS arm64 notices,
  deterministic archive/unpacked smoke and both 14-page site prefixes pass;
  all 1,324 source hashes are preserved. The 57,153,472-byte binary is under
  the 64 MiB ceiling. Main remains green in the final background audit; open
  dependency PRs have passing or pending checks without failures. Six hosted
  native jobs/publication remain unperformed. The user chose finishing after
  core milestones, so T76–T79 stay unimplemented.

- 2026-11-01: M8, the cross-format design layer, is specified in `docs/spec/design.md` with
  contract-change notes in config.md, html-output.md, typst-dialect.md, docx-output.md, cli.md and
  live-reload.md, and task files T80–T89 (waves 10–15 above). Nothing under `src/` or `assets/`
  changed; every task starts `todo`. T80 joins wave 10 beside T74; T81–T83 can run in parallel
  once it lands.

- 2026-11-02: T92 (wave 16) follows from the first design-only theme built on M8, the EIT Oxford
  controlled document: a `[design.styles]` table named after a Word vocabulary style replaced the
  built-in `pPr`/`rPr` wholesale, so `TOC Heading` and `Heading 1 Unlisted` could not be restyled
  without losing `outlineLvl 9` (and so entering the TOC field), `toc 2`–`toc 6` lost their indents
  and `Title` its centring, while `check` called every such style unused. T92 merges instead and
  exempts vocabulary names and the header furniture's `Header` from `design-style-unused`.

- 2026-11-20: T93–T95 (waves 17–19) follow from the same theme. Its `theme.toml` describes
  headings, the title block, the contents, captions and table text once, under the Word
  vocabulary names of T92, and Word applies them; the PDF did not, so the theme's `[pdf] template`
  repeated every value (142 lines for the report, a second template for the letter). T93 moves the
  package to `@writer/doc` 0.4.0 without changing it, T94 installs the prototype of
  `docs/research/R11-typst-vocabulary-styles.md` (the package applies those styles as show-set
  rules, a template overrides them key by key, `design-tokens` gives it the design as Typst
  values) and T95 rewrites the guide's passages. The contract is design.md §8.7 and
  typst-dialect.md §4.2 and §4.6. The three tasks run one after the other. T90, T91 and T92 are
  merged (PRs #64, #66, #65) and their rows say so now. `scripts/waves.py` no longer runs over
  this directory (seventeen frozen briefs name their dependency row `Dependencies`), so the three
  waves were computed by hand.

  The three tasks ran the same day on branch `claude/typst-vocabulary-styles`, one after the
  other, each given to a cheaper model (T93 to the smallest one), and arrive in one PR. The four
  quality gates pass on the result. Two errors of the plan showed while the tasks ran, and both
  are corrected where they came from. The prototype built the typed tokens for every document,
  which stopped a native document whose `design:` holds a value the tokens cannot convert
  (`native_typography_arguments_stay_with_the_compiler`); `writer-doc` now builds them for a
  `title-block` function alone (R11 §6, design.md §8.7, T94's steps and hints). T95's table of
  style names had the names in its first column, where `tests/guide.rs` reads every cell that
  holds one backticked name, between `## [design]` and `## Strictness`, as a configuration key;
  the PDF element comes first now.

- 2026-11-21: T96–T101 (waves 20–25) follow from the same theme once more. Under package 0.4.0
  its PDF was visibly tighter than its Word document and its HTML page; the three have to agree,
  on the looser look. `docs/research/R12-spacing-model.md` measured what Word does: a line is a
  box as tall as its pitch that hangs from the font's ascent, the larger of two adjacent blocks'
  spaces holds between them (not their sum, as design.md said until then), and a block keeps its
  space before at the top of page 1 only. design.md §0.3 states that as the model for all three
  outputs; §6.2, §6.3, §8.3, §8.5 and §8.8 say how each backend reaches it. R12 §5 holds
  reference code for the three backends. T96 gives Typst the fonts' line metrics, T97 moves the
  package to `@writer/doc` 0.5.0 without changing it, T98 installs the line boxes and the block
  rule in the package, T99 gives HTML the vocabulary styles and a div's outer spaces, T100 makes
  a styled div one block in Word and T101 rewrites the guide's passages. The six run one after
  the other: each installs its part of R12 §5 with `git apply` and checks itself against a state
  of the tree it records first, so the tasks need no commit between them. Before they were
  handed out, the whole sequence was run from a clean tree with each task file's own commands
  and the four quality gates after every task. That run changed the plan three times
  (2026-11-22). In HTML the subtitle, the authors and the date did not follow `Title`'s `align`,
  as they do in Word and the PDF: T99's reference code and design.md §8.8 now say so. A heading
  whose style sets no space stands about 8 pt further from the text around it in the PDF than
  under 0.4.0, because Typst's own heading space now counts between line boxes: R12 §7 has the
  numbers, and T101 tells the reader to set both keys on the heading styles. And Typst reads the
  paragraph leading, now zero, in two more places: a footnote's lines stood 17.3 pt apart where
  the body has 14.85 pt, and the rows of a display equation touched. The package code of R12
  §5.3 gives both a rule of their own (design.md §6.2), T98 pins them with two more tests, and
  R12 §7 has a table of every block outside the model that moved against 0.4.0, which T101
  lists in the guide's troubleshooting entry.

  The six tasks ran on 2026-11-22 on branch `claude/spacing-model` (PR #89), one after the other,
  each given to a cheaper model (T97 and T101 to the smallest one). After each task the tree was
  compared with the rehearsal's: every file that a diff or a fixed text decides is the same byte
  for byte, and the tests the workers wrote from their task's tables (T96's one in
  `tests/typst_design.rs`, the ten of `tests/typst_spacing.rs`, T99's seven in
  `tests/html_design.rs`) assert the same numbers and strings in other words. No task had to be
  repeated or corrected, and the four quality gates pass on the result (2142 tests).

  Two decisions wait for the maintainer's sign-off at review (R12 §7). D1: Word writes a styled
  div as one block (T100; the task can be dropped without touching the other five). D2: in HTML
  a vocabulary rule beats a theme rule of the same specificity (T99). Outside the model for now,
  each with its backend's own spacing: lists, block quotes, code blocks, the space around tables
  and figures, footnotes, callouts, equations and headings no style declares. R12 §8 holds the
  measurements a follow-up needs.

- 2026-11-22: T102–T122 (milestone M9, waves 26–40) are planned and not ready for hand-off;
  their status is `brief`. They follow from the owner's framing that writer's job is one set of
  defaults that every output follows: a document without `[design]`, which is most documents,
  still gets three unrelated looks, and the blocks listed above as outside the model keep each
  backend's spacing. `docs/research/R13-single-source-defaults.md` audits main at `5890724f`
  and proposes a built-in design as the lowest layer, which changes the contract (decision D13):
  design.md §0.4 records it as planned, with the exceptions that stay. T105 adds the layer behind
  a switch that changes no output, T108 switches body text, fonts, page and colours on, and each
  domain task after it switches its own; they run one per wave because each edits `theme.css`,
  `lib.typ` and `styles.xml`. T102 builds the harness that every acceptance uses, and T103 is
  the owner's Word readings. Each brief has a "Before hand-off" section: what the coordinator
  prototypes and measures, and which of the decisions D3–D19 must be taken, before the brief
  becomes a task. The waves were computed by hand: `scripts/waves.py` reads two characters after
  the T and so cannot parse T100 onward. T107 runs in wave 26 because it depends on T101 alone.
  Typst line numbers in the briefs refer to the typst-library and typst-layout 0.15.1 crates in
  the cargo registry (`~/.cargo/registry/src/index.crates.io-*/`), which writer compiles
  against, not to a Typst checkout.

- 2026-11-22, later: wave 26 is on `claude/single-source-defaults` (PR #90), after the owner
  signed D13 (the built-in design applies to every document) and D14 (`@writer/doc` 0.6.0).
  T102, T104, T105 and T107 are done. T103's inputs and reading sheet are in
  `docs/dev/word-record/`; the readings are the owner's. Each task ran in its own worktree
  through implementation, two reviews (acceptance and correctness) and a fix pass, and the
  coordinator merged the five branches. Only T104 changes output: the HTML paragraph rule of
  design.md §5.3 moves one gap of R12's probe p7, so `e404d1b5` records
  `tests/xfmt/expected/p7.txt` again. T102's re-measurements corrected four of R13's ‡ rows and
  two of R12 §8's HTML code-block values (R13 §2.5, §6.4). design.md §0.2's rewrite moves to
  T108's hand-off, since layer 0 applies no domain yet. The briefs of T108, T109, T111, T114,
  T116 and T118 gained a "Wave 26's results" section. T106 (wave 27) waits for T103's readings;
  T108 waits for T106 and for D3, D4, D5, D7, D8, D16 and D19.

- 2026-11-23: the owner signed every open decision of R13 (D3–D12, D15–D19) and T109's two open
  points; R13 §4.3 lists the values. He asked for every remaining M9 task in the order of the
  table, and for T103's readings to be taken by script. The coordinator works on
  `claude/m9-defaults`: each brief's "Before hand-off" work, then the task itself, one commit
  series per task.

- 2026-11-23 (coordinator): LaTeX's headings, captions, lists, code, tables and notes get no M9
  task; the LaTeX output reads text, fonts, page, colours, language and metadata only (T120).
