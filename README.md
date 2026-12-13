<div align="center">

<img src="site/public/favicon.svg" width="72" height="72" alt="Iris logo">

# Iris

**Read any document in your language.**

Iris is a desktop reader that translates books, papers and reports while you read them,<br>
with AI models that run entirely on your computer. No account, no cloud, no internet needed.

[![CI](https://github.com/Shootmewolft/iris/actions/workflows/ci.yml/badge.svg)](https://github.com/Shootmewolft/iris/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Shootmewolft/iris?color=5B3FD9)](https://github.com/Shootmewolft/iris/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-1D1A26)](LICENSE)

[**Download**](https://github.com/Shootmewolft/iris/releases/latest) ·
[Website](https://iris.shootmewolft.com) ·
[Report a bug](https://github.com/Shootmewolft/iris/issues/new) ·
[Contribute](CONTRIBUTING.md)

<img src="docs/images/dual.png" alt="Iris in dual mode: the original PDF page on the left, its Spanish translation on the right." width="900">

</div>

## Contents

- [Why Iris](#why-iris)
- [Features](#features)
- [Install](#install)
- [Pick a model](#pick-a-model)
- [Using Iris](#using-iris)
- [Configuration](#configuration)
- [Privacy](#privacy)
- [Build from source](#build-from-source)
- [Project layout](#project-layout)
- [Contributing](#contributing)
- [License](#license)

## Why Iris

| | |
|---|---|
| 🔒 **Private** | Your documents, their text and their translations never leave your machine. |
| ✈️ **Offline** | You only need internet once, to download the app and a model. |
| 📖 **Translates as you read** | Iris starts with the page in front of you and keeps a few pages ahead. Nothing is translated twice. |
| 🧑‍🎓 **Made for studying** | Fix any paragraph, pin terms in a glossary, take notes and export the result. |

## Features

**Reading**

- Opens **PDF, Word (`.docx`), EPUB, ODT, Markdown, HTML and plain text**.
- Three views: **Reading** (translated text in a book layout), **Dual** (original page next to its translation, with synced scrolling) and **PDF** (the original page).
- Light, sepia and dark themes, book typography, adjustable text size.
- Tap a paragraph to see the original. Full-text search across the document.
- Minimap of the whole document that shows which pages are already translated.

**Translation**

- Local models through a bundled [llama.cpp](https://github.com/ggml-org/llama.cpp) server, on your GPU (Vulkan / Metal) or CPU.
- Bring your own: connect **LM Studio** or **Ollama**. Iris finds them on your machine.
- **Glossary**, global or per document, so each term is always translated the same way.
- Edit any paragraph. Your version is kept even if you change the model.
- Give the model extra instructions ("keep it formal", "don't translate code"), for every document or for a single paragraph.
- Retranslate a paragraph, a table or a whole document.

**Scanned books**

- OCR with [ocrs](https://github.com/robertknight/ocrs) or [Tesseract](https://github.com/tesseract-ocr/tesseract) (if installed).
- Paragraphs read with low confidence are flagged so you can compare them with the page image.

**Your library**

- Notes on any paragraph, reading progress per document.
- Export to **EPUB, PDF, HTML or Markdown**, translation only or bilingual paragraph by paragraph.
- Backup and restore of the whole library.
- Automatic, signed updates.

<details>
<summary><b>More screenshots</b></summary>
<br>

| Reading | Reading, dark theme |
|---|---|
| <img src="docs/images/reader.png" alt="Iris reading view with a translated chapter"> | <img src="docs/images/reader-dark.png" alt="Iris reading view in the dark theme"> |

</details>

## Install

Download the installer for your system from the **[latest release](https://github.com/Shootmewolft/iris/releases/latest)**:

| System | File |
|---|---|
| Windows 10/11 (x64) | `Iris_<version>_x64-setup.exe` or `.msi` |
| macOS, Apple Silicon | `Iris_<version>_aarch64.dmg` |
| macOS, Intel | `Iris_<version>_x64.dmg` |
| Linux | `.AppImage`, `.deb` or `.rpm` |

The installer is about **60 MB**. The first time you open Iris, it checks your hardware and recommends a model to download (see below). Updates arrive from inside the app.

> [!NOTE]
> Builds are not code-signed by Apple or Microsoft yet. On macOS, open Iris once, then go to **System Settings → Privacy & Security** and choose **Open Anyway**. On Windows, choose **More info → Run anyway** in SmartScreen.

## Pick a model

Iris recommends a tier for your hardware during setup. You can switch at any time from the **Models** screen.

| Tier | Model | Download | Runs well on | Languages |
|---|---|---|---|---|
| **Basic** | Opus-MT en→es | 315 MB | Any computer with 8 GB RAM | English → Spanish only |
| **Medium** | Hy-MT2 1.8B (Q4_K_M) | 1.1 GB | Integrated GPU, 16 GB RAM | Multilingual |
| **High** | Hy-MT2 7B (Q4_K_M) | 4.6 GB | GPU with 8 GB VRAM, or an M-series Mac | Multilingual |
| **Max** | Hy-MT2 7B (Q8_0) | ~8 GB | GPU with 12 GB VRAM, or a Mac with 32 GB | Multilingual |

Iris translates **into** Spanish, English, French, German, Portuguese and Italian, from dozens of source languages. Models are downloaded from the app and are never bundled with the installer.

> [!TIP]
> Have an NVIDIA GPU? The standard build uses Vulkan, which already runs on NVIDIA cards. A CUDA build of the runtime is optional (see [Build from source](#build-from-source)); when it is present, **Settings → AI engine → Acceleration** shows a CUDA option.

## Using Iris

1. **Open a document.** Drag it into the window or use **Open** in the library.
2. **Read.** Iris translates the current page first, then the next few. Each paragraph's mark tells you its state: lit when translated, flickering while being translated, dotted when waiting.
3. **Adjust.** Edit a paragraph, add glossary terms, leave notes.
4. **Export** the result when you are done.

### Keyboard shortcuts

| Keys | Action |
|---|---|
| <kbd>Ctrl</kbd> <kbd>K</kbd> | Command palette |
| <kbd>Ctrl</kbd> <kbd>F</kbd> | Search in the document |
| <kbd>Ctrl</kbd> <kbd>T</kbd> | Translate the whole chapter |
| <kbd>Ctrl</kbd> <kbd>E</kbd> | Export |
| <kbd>←</kbd> <kbd>→</kbd> | Previous / next page |
| <kbd>J</kbd> <kbd>K</kbd> | Next / previous paragraph |
| <kbd>O</kbd> | Show the original of the paragraph |
| <kbd>E</kbd> | Edit the paragraph |
| <kbd>N</kbd> | Add a note |
| <kbd>M</kbd> | Toggle dual mode |
| <kbd>Esc</kbd> | Close |

On macOS use <kbd>Cmd</kbd> instead of <kbd>Ctrl</kbd>.

## Configuration

Everything in **Settings** is stored in a plain `config.toml` that Iris reloads as soon as you save it:

| System | Path |
|---|---|
| Linux | `~/.config/app.iris.reader/config.toml` |
| macOS | `~/Library/Application Support/app.iris.reader/config.toml` |
| Windows | `%APPDATA%\app.iris.reader\config.toml` |

<details>
<summary><b>Example</b></summary>

```toml
[language]
target = "es"
fallback_source = "en"

[translation]
look_ahead = 5
reader_request = "Keep a formal register."

[appearance]
theme = "sepia"
text_size = "medium"

[runtime]
acceleration = "auto"   # auto | gpu | cuda | cpu

[ocr]
engine = "ocrs"         # ocrs | tesseract
dpi = 300

[storage]
models_dir = "~/models"
image_cache = "two_gb"  # two_gb | five_gb | unlimited

[privacy]
allow_lan = false
```

</details>

Sections: `language`, `translation`, `appearance`, `privacy`, `advanced`, `models`, `storage`, `runtime`, `ocr` and `engine` (a custom engine such as LM Studio, Ollama or your own GGUF file).

## Privacy

- **No document text, translation or file path leaves your computer.** Ever.
- Iris only talks to engines on `localhost`. A LAN host (for example Ollama on another machine at home) is allowed only if you turn on `privacy.allow_lan`.
- No analytics, no telemetry, no accounts.
- Fonts are bundled. The interface runs under a strict Content Security Policy.
- The only network requests are the ones you start: downloading a model or an OCR model, and checking for updates.

## Build from source

<details open>
<summary><b>Prerequisites</b></summary>

- [Rust](https://rustup.rs) (stable) and [Node.js](https://nodejs.org) 22+ with [pnpm](https://pnpm.io) 10+
- Python 3, to fetch the runtime binaries
- Linux only: the [Tauri system dependencies](https://tauri.app/start/prerequisites/#linux) (`webkit2gtk-4.1` and friends)

</details>

```sh
git clone https://github.com/Shootmewolft/iris.git
cd iris

python3 tools/runtime/fetch_runtime.py        # PDFium + llama-server into apps/desktop/src-tauri/resources/
pnpm -C apps/desktop/ui install

pnpm -C apps/desktop/ui tauri dev             # run the app
pnpm -C apps/desktop/ui tauri build           # build an installer
```

`fetch_runtime.py --with-cuda` also downloads the CUDA build of `llama-server` (about 900 MB extra) into `binaries-cuda/`, for NVIDIA users who want it.

Tests and checks:

```sh
IRIS_PDFIUM_DIR=apps/desktop/src-tauri/resources/pdfium cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
pnpm -C apps/desktop/ui check && pnpm -C apps/desktop/ui test
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full development guide.

## Project layout

Iris is a [Tauri 2](https://tauri.app) app: a Rust core with a hexagonal architecture and a [Svelte 5](https://svelte.dev) interface.

```text
crates/
  iris-domain     business rules and ports, no IO
  iris-app        use cases (open, translate, export, ...)
  iris-pdf        PDF extraction and rendering (PDFium)
  iris-formats    Word, EPUB, ODT, Markdown, HTML, text
  iris-ocr        OCR engines (ocrs, Tesseract)
  iris-engines    llama-server, Opus-MT, LM Studio, Ollama
  iris-models     model catalog and downloads
  iris-hardware   hardware detection and tier recommendation
  iris-store      SQLite library, translation cache, image cache
  iris-config     config.toml, hot reload
  iris-export     EPUB, PDF, HTML, Markdown export
apps/desktop/
  src-tauri       Tauri shell: commands, wiring
  ui              Svelte 5 interface
site/             website (Astro)
tools/runtime/    runtime binary fetcher
```

## Contributing

Bug reports, translations of the interface and pull requests are welcome. Start with **[CONTRIBUTING.md](CONTRIBUTING.md)**.

## License

Iris is released under the [MIT License](LICENSE). Models and runtime binaries keep their own licenses; the app shows them where they apply.
