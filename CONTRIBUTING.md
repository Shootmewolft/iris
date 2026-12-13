# Contributing to Iris

Thanks for helping. This guide covers everything you need to run Iris, find your way around the code and send a change that can be merged quickly.

- [Ground rules](#ground-rules)
- [Set up your machine](#set-up-your-machine)
- [Run and test](#run-and-test)
- [How the code is organized](#how-the-code-is-organized)
- [Code conventions](#code-conventions)
- [Interface text and languages](#interface-text-and-languages)
- [Tests](#tests)
- [Sending a pull request](#sending-a-pull-request)
- [Reporting bugs](#reporting-bugs)

## Ground rules

These are the product's promises. A change that breaks one will not be merged.

1. **Privacy.** No document text, translation or file path may leave the user's machine. Engines are reached on `localhost` only, unless the user turns on `privacy.allow_lan`. No analytics, no telemetry, no remote fonts, strict CSP.
2. **Local first.** Everything works offline once a model is downloaded. Network access happens only when the user asks for it (model downloads, update checks).
3. **Models are never bundled** with the installer. They are downloaded from the app.

## Set up your machine

You need:

| Tool | Version |
|---|---|
| [Rust](https://rustup.rs) | stable, with `clippy` and `rustfmt` |
| [Node.js](https://nodejs.org) | 22 or newer |
| [pnpm](https://pnpm.io) | 10 or newer |
| Python | 3.10 or newer |
| Linux only | [Tauri system dependencies](https://tauri.app/start/prerequisites/#linux) |

Then:

```sh
git clone https://github.com/Shootmewolft/iris.git
cd iris
python3 tools/runtime/fetch_runtime.py
pnpm -C apps/desktop/ui install
```

`fetch_runtime.py` downloads, with checksums, the binaries Iris ships with into `apps/desktop/src-tauri/resources/`:

- **PDFium** (`resources/pdfium/`), used to read and draw PDF pages.
- **llama-server** from llama.cpp (`resources/binaries/`), which runs the local models.

Add `--with-cuda` to also fetch the CUDA build of llama-server into `resources/binaries-cuda/` (about 900 MB). It is not needed unless you work on CUDA support.

### A model for development

To translate while developing, download a model from the app (the **Models** screen), or point the app at a GGUF you already have with the `[engine]` section of `config.toml`. Opus-MT (the Basic tier) is the smallest download.

## Run and test

| Task | Command |
|---|---|
| Run the app | `pnpm -C apps/desktop/ui tauri dev` |
| Build an installer | `pnpm -C apps/desktop/ui tauri build` |
| Rust tests | `IRIS_PDFIUM_DIR=apps/desktop/src-tauri/resources/pdfium cargo test --workspace` |
| Rust lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Rust format | `cargo fmt --all` |
| UI type check | `pnpm -C apps/desktop/ui check` |
| UI tests | `pnpm -C apps/desktop/ui test` |
| UI build | `pnpm -C apps/desktop/ui build` |
| Regenerate IPC bindings | `cargo test -p iris-desktop export_typescript_bindings` |
| Real llama-server test | `cargo test -p iris-engines --test sidecar -- --ignored` (needs `IRIS_LLAMA_SERVER` and `IRIS_DEV_MODEL`) |
| Real OCR test | `cargo test -p iris-ocr -- --ignored` (needs the ocrs models in `IRIS_OCR_MODELS`) |
| Website | `pnpm -C site install && pnpm -C site dev` |

Useful environment variables when running the app:

| Variable | Purpose |
|---|---|
| `IRIS_PDFIUM_DIR` | Folder with the PDFium library, if not in `resources/pdfium` |
| `IRIS_LLAMA_SERVER` | Path to a `llama-server` binary to use instead of the bundled one |

> [!WARNING]
> `pnpm check` recompiles the interface messages. Running it while `tauri dev` is up can break the dev server's hot reload: restart `tauri dev` afterwards.

CI runs formatting, clippy, the Rust tests and the UI check, tests and build on every pull request. Run them locally first.

## How the code is organized

Iris follows a **hexagonal architecture**. Dependencies point inward, toward the domain.

```text
           ┌──────────────── apps/desktop/src-tauri ────────────────┐
           │ Tauri commands (DTO in → one use case → DTO out)       │
           │ wiring.rs: builds adapters and hands them to use cases │
           └───────────────┬─────────────────────────┬──────────────┘
                           │                         │
                    ┌──────▼──────┐        ┌─────────▼─────────┐
                    │  iris-app   │        │     adapters      │
                    │  use cases  │        │ iris-pdf, -store, │
                    └──────┬──────┘        │ -engines, -ocr …  │
                           │               └─────────┬─────────┘
                           └──────────┬──────────────┘
                               ┌──────▼──────┐
                               │ iris-domain │
                               │ rules+ports │
                               └─────────────┘
```

| The code is about | It goes in |
|---|---|
| A rule that needs no IO (staleness, queue order, tier choice …) | `crates/iris-domain`, as a pure function |
| One user intent that coordinates several ports | `crates/iris-app`, as a use case |
| Talking to a library, a file, a process or the network | An adapter crate that implements a domain port |
| A new external capability | First a port (trait) in `iris-domain/src/ports.rs`, then the adapter |
| Converting to and from what the UI sees | `apps/desktop/src-tauri/src/commands/` |
| Anything visible | `apps/desktop/ui/src/features/<feature>/` |

Hard boundaries:

- `iris-domain` does no IO: no `std::fs`, `tokio::fs`, `rusqlite`, `reqwest`, `tauri`, `pdfium-render`.
- Adapters depend only on `iris-domain`, never on each other or on `iris-app`.
- `iris-app` depends only on `iris-domain` and receives adapters as trait objects or generics.
- Tauri commands hold no logic. All wiring happens in `src-tauri/src/wiring.rs`.
- Library crates return `thiserror` enums. `anyhow` is only used in the Tauri shell.

**Interface.** Svelte 5 with Tailwind CSS v4. Each feature folder keeps its components, its state (`*.svelte.ts`) and its tests together. Shared building blocks live in `src/shared/ui/atoms` and `src/shared/ui/molecules`. Presentational components get data through props. State and side effects live in containers and `*.svelte.ts` modules. Colors, fonts and sizes come from `src/shared/tokens`.

**IPC.** Commands and events are typed end to end with [tauri-specta](https://github.com/specta-rs/tauri-specta). `apps/desktop/ui/src/shared/ipc/bindings.ts` is generated: never edit it by hand. It is regenerated on every debug launch and by the command in the table above.

## Code conventions

- **No comments in code** (`//`, `/* */`, `///`, HTML or Svelte comments, SQL `--`). Names carry the intent. Functional directives (`#[allow]`, `biome-ignore`, `/// <reference>`) are fine.
- **No magic literals.** Statuses, kinds, modes, event names, command names and numbers with meaning are defined once: a Rust `enum` or `const`, or a TypeScript `as const` object with a derived type.

  ```ts
  export const WICK_STATE = { DONE: "done", BUSY: "busy", WAITING: "waiting" } as const;
  export type WickState = (typeof WICK_STATE)[keyof typeof WICK_STATE];
  ```

- **Small, named functions** for business rules, each with its own test.
- **Styling:** Tailwind utilities with the project tokens. No raw hex colors in components, no gradients, logical properties (`ms-*`, `pe-*`) instead of left/right. Animations must respect `prefers-reduced-motion`.
- **Language:** code, identifiers, docs and commit messages are in English.

## Interface text and languages

The interface is translated with [Paraglide](https://inlang.com/m/gerre34r/library-inlang-paraglideJs).

- **Never write user-visible text in components.** Add a key to `apps/desktop/ui/messages/en.json` **and** `apps/desktop/ui/messages/es.json`, then use it as `m["my.key"]()`.
- Errors that reach the UI travel from Rust as **typed error codes**. The UI maps each code to a message. Never send a sentence from Rust.
- Plurals and variables use Paraglide's syntax. Look at existing keys with `{count}` for examples.

**Adding an interface language:** add its code to `locales` in `apps/desktop/ui/project.inlang/settings.json`, create `messages/<code>.json` with every key from `en.json`, and run `pnpm -C apps/desktop/ui check`.

## Tests

Iris is developed **test first** when a behavior has a deterministic test: write the failing test, watch it fail, make it pass, then clean up.

| Code under test | Kind of test | Where |
|---|---|---|
| Domain rule | Pure unit test, no IO | `crates/iris-domain` |
| Use case | Unit test with in-memory fakes (no real models, no real database) | `crates/iris-app/tests`, helpers in `tests/support` |
| PDF and format extraction | Snapshot tests with `insta` over `fixtures/` | `crates/iris-pdf`, `crates/iris-formats` |
| Store and engines | Integration tests: SQLite in a temp dir, engines against a stub HTTP server | `crates/iris-store`, `crates/iris-engines` |
| UI state and components | Vitest + Testing Library | next to the component, `*.test.ts` |

- One test per rule, named after the behavior (`stale_when_applied_glossary_term_changes`).
- Assert every observable effect: return value, saved data, emitted event.
- No network in tests. Temporary files go in a temp dir, never in the repository.
- Tests that need real binaries or models are `#[ignore]` and documented in the table above.

## Sending a pull request

1. **Open an issue first** for anything bigger than a small fix, so we can agree on the approach.
2. Fork the repository and create a branch from `main`.
3. Keep the change focused: one behavior per pull request, with its tests and docs. Pull requests under ~400 changed lines get reviewed fastest.
4. Run formatting, clippy, the Rust tests and the UI check and tests locally.
5. Use [Conventional Commits](https://www.conventionalcommits.org):

   ```text
   feat(reader): keep the chapter title of the page start
   fix(store): keep cache recency strictly increasing
   docs: explain the OCR settings
   ```

6. Describe **what** changed and **why** in the pull request, with screenshots for visual changes (light and dark themes).

By contributing you agree that your work is released under the project's [MIT License](LICENSE).

## Reporting bugs

[Open an issue](https://github.com/Shootmewolft/iris/issues/new) with:

- your system (Windows / macOS / Linux, version), GPU and RAM,
- the Iris version (**Settings → About**),
- what you did, what you expected and what happened,
- with **Settings → Scans and advanced → Developer mode** on, each paragraph shows the model, the instructions and how long it took: include that if it helps.

**Do not attach private documents.** If a document triggers the bug, try to reproduce it with a public one, or describe its structure (scanned, two columns, tables …).
