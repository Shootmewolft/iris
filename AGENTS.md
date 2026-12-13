# Iris — agent guide

Iris is a local-first desktop reader (Tauri 2 + Rust + Svelte 5) that shows PDF, Word, EPUB and other documents translated while reading, with AI models running entirely on the user's machine. No document text ever leaves the machine.

**Status:** phases 1–5 code complete (2026-12-12): reader, models and onboarding, study tools, formats with OCR, export, backup, hot-reload config and updater. Exit criteria await hands-on checks. See `.agents/docs/roadmap.md`.

## Read first

1. `.agents/docs/product.md` — what we build and the phase you are in.
2. `.agents/docs/architecture.md` — where code goes.
3. `.agents/docs/decisions.md` — binding (Accepted) and pending (Proposed) decisions.
4. `.agents/docs/evaluation.md` — known issues in the plan; do not reintroduce them.

Full index: `.agents/README.md`.

## Non-negotiable rules

- **Privacy:** no document text, translation or file path leaves the machine. Engines accept loopback hosts only unless the user explicitly allows a LAN host. No analytics. Fonts bundled. Strict CSP.
- **Hexagonal boundaries:** `iris-domain` has no IO; adapters depend only on the domain; Tauri commands hold no logic.
- **Zero comments in code** (`//`, `/* */`, `///`, Svelte/HTML comments, SQL `--`) unless the user asks. Functional directives only.
- **No hardcoded literals** for statuses, kinds, modes, priorities, event and command names, magic numbers: Rust enums/`const`, TypeScript `as const` objects with derived types.
- **No user-facing literal text:** Paraglide messages in the UI, typed error codes from Rust, Fluent for native strings.
- **Test-first** for behavior changes with a runnable deterministic test; tests per layer as in `.agents/docs/stack-and-testing.md`.
- **Language:** code, identifiers, docs and commits in English. UI copy lives in `messages/es.json` and `messages/en.json`.
- **Licensing:** Iris source is MIT (ADR-0015). Third-party licenses do not restrict dependencies or bundled binaries (ADR-0019, user decision): use what the feature needs. Models are never bundled.
- **Git is user-owned:** never branch, commit, push or open PRs unless explicitly asked. Conventional Commits, no AI attribution.
- **Never edit** `.agents/docs/plan-original.es.md`. Proposed ADRs need user confirmation before code depends on them.

## Project skills

Load the matching skill before working. Skills live in `.agents/skills/` (symlinked at `.claude/skills/`).

| Skill | Load when |
|-------|-----------|
| `iris-architecture` | Creating or moving Rust code, crates, ports, use cases, wiring |
| `iris-design-system` | Any Svelte component, CSS, theme, layout |
| `iris-i18n` | Any user-visible string, error reaching the UI, language handling |
| `iris-pdf-extraction` | `iris-pdf`, `DocumentSource`, fixtures bench |
| `iris-translation-pipeline` | Queue, cache, glossary, prompt, engines, tiers |
| `iris-tauri-ipc` | Commands, events, DTOs, bindings, capabilities, CSP |
| `iris-testing` | Writing or changing tests |
| `iris-docs` | Editing `.agents/`, ADRs, plan or design snapshot |

## Commands

| Task | Command |
|------|---------|
| Rust tests | `IRIS_PDFIUM_DIR=<pdfium lib dir> cargo test --workspace` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Real sidecar test | `cargo test -p iris-engines --test sidecar -- --ignored` (needs `IRIS_LLAMA_SERVER`, `IRIS_DEV_MODEL`) |
| UI check / tests / build | `pnpm -C apps/desktop/ui check`, `pnpm -C apps/desktop/ui test`, `pnpm -C apps/desktop/ui build` |
| Regenerate IPC bindings | `cargo test -p iris-desktop export_typescript_bindings` (also on every debug launch) |
| Real OCR test | `cargo test -p iris-ocr -- --ignored` (models from `IRIS_OCR_MODELS`, default `~/.local/share/iris-phase0/models/ocrs`) |
| Bundle runtime binaries | `python3 tools/runtime/fetch_runtime.py` (fills `apps/desktop/src-tauri/resources/`) |
| Run the app | `IRIS_PDFIUM_DIR=<pdfium lib dir> IRIS_LLAMA_SERVER=<llama-server path> pnpm -C apps/desktop/ui tauri dev` |

Dev binaries (not in git): PDFium chromium/8179 in `~/.local/share/iris-dev/pdfium-8179/lib`, llama.cpp b13171 Vulkan build and shortlist GGUFs, Opus-MT and `ocrs` models in `~/.local/share/iris-phase0/`.
