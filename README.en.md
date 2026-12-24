# Research Blog

[中文](README.md) · **English**

A personal blog, resume and job-application setup that an agent such as Claude Code or Codex can install and run for you. Everything also works directly through one Rust CLI (`blogctl`), VS Code or the local Tauri desktop app.

Built for technical notes: write LaTeX math directly in Markdown without escaping underscores, keep figures and A4 resumes in Typst source, pull references and PDF annotations from local Zotero, and publish static HTML to GitHub Pages. When applying for jobs, compare postings against your own notes and master CV, then compile tailored one-page PDFs locally. Website CSS, VS Code themes and Typst diagram parameters are all generated from [`ZEN.md`](ZEN.md).

[Live Demo](https://mryu888-plus.github.io/research-blog/) · [Quick Start](#quick-start) · [Resumes & Job Search](#resumes--job-search) · [Agent Guide](AGENTS.md) · [License](LICENSE)

![Research Blog demo](docs/assets/demo.gif)

*Live preview updating in place, switching colors in `ZEN.md`, zooming math and Typst figures, and following citations and wikilinks.*

![Starter site home page](docs/assets/workbench-home.png)

*A fresh site initialized from the template with default ZEN colors.*

## Working with an Agent

Hand a site directory to Claude Code or Codex and state what you want in plain words:

> Change the light theme accent color to blue.

The agent edits one JSON value in [`ZEN.md`](ZEN.md), runs `blogctl zen`, and checks the site with `blogctl check`. Every kind of change has one file to edit, one command to verify it, and explicit rules in [`AGENTS.md`](AGENTS.md).

| Request | Where it edits | Verification command |
| --- | --- | --- |
| Colors, fonts, column width, figure strokes | JSON blocks in [`ZEN.md`](ZEN.md) | `blogctl zen --check` |
| Posts, series order, topic hierarchy | Markdown, `site/data/collections.json`, `site/config.toml` | `blogctl check` |
| Vector diagrams | `figures/*.typ` next to the post | Compiled to SVG on build |
| Bibliography entries | `site/data/references.json` | Compiled on build |
| Update CV or tailor a one-page variant | `profile/cv.typ`, `profile/cv.<name>.typ` | `blogctl resume --max-pages 1` |
| Compare a JD or rank public job feeds | `profile/jobs.local.toml`, `output/jobs/` | `blogctl jobs match` / `recommend` |
| Page templates and CSS | `site/templates/` and `site/static/` | `blogctl check` |
| Pin and install Zola & Typst | Automatic on first run | `blogctl tools` |

## Quick Start

Download `blogctl` for your OS from [GitHub Releases](https://github.com/mryu888-plus/research-blog/releases) and place it in your `PATH`. No Python or Node.js runtime is needed. `blogctl` downloads and checksum-verifies **Zola 0.23.4** and **Typst 0.15.1** on first run. Linux needs a CJK font such as `fonts-noto-cjk` for Typst figures and resumes.

```sh
blogctl init my-notes --name "My Research Notes" --author "Your Name" --url "https://USERNAME.github.io/REPO/"
cd my-notes
blogctl preview
```

Open the local URL printed in the terminal, edit a post, and save. The preview updates in place without resetting your scroll position. To publish on GitHub Pages, push the initialized directory to a GitHub repository with **Settings -> Pages -> GitHub Actions** enabled.

The site UI, starter templates and manuals are written in Chinese; `blogctl` runs on Windows, Linux and macOS.

## Writing & Literature

- **Markdown Math**: Write `$x_i$` and `$$...$$` directly. `blogctl` protects math in a temporary staging copy without touching your Markdown files.
- **Typst Figures**: Put `figures/<id>.typ` in a post folder and embed `{{ <fig id="..." /> }}`. Compiled to SVG with click-to-zoom.
- **Wikilinks & Graph**: Link notes with `[[Title]]`, `[[Title|Label]]` or `[[Title#Heading]]`. Backlinks render at the bottom of each post and on `/graph/`.
- **Zotero Integration**: The optional VS Code extension connects to local Zotero (`127.0.0.1:23119`) to turn PDF annotations into draft notes and insert `[@citekey]` citations. Without Zotero, edit `site/data/references.json` or per-post `refs.bib` directly.

## Resumes & Job Search

`profile/cv.typ` holds your master resume (`work`, `internship`, `research` and `project` entries) and generates both the `/about/` page and A4 PDFs. Phone and WeChat stay in `profile/contact.local.json`, which is injected only into local PDFs and excluded from public builds. New sites default to `profile_enabled = false` so demo data is never published on `/about/` by accident.

When tailoring for a role, `blogctl jobs match` compares the posting against your existing posts and `profile/cv.typ`. It lists matching notes and experiences alongside uncovered requirements so an agent does not invent claims you cannot back up.

```sh
blogctl resume --max-pages 1                         # Compile master CV; fail if over 1 page
blogctl jobs match --file jd.txt --scaffold backend  # Compare JD with posts + CV, create profile/cv.backend.typ
blogctl resume --variant backend --max-pages 1       # Compile output/pdf/cv.backend.pdf
blogctl jobs recommend                               # Score public feeds from profile/jobs.local.toml
blogctl jobs track --company "Acme" --title "SWE"    # Record application so future runs skip it
```

Job feed filtering supports login-free public endpoints only (Greenhouse, Lever, RSS/Atom and local JSON files). `profile/contact.local.json`, `profile/cv.*.typ`, `profile/jobs.local.toml` and `output/` are git-ignored.

## Building from Source

Requires Rust stable (plus Node.js 18+ when working on the VS Code extension, Tauri Studio app or frontend JS tests):

```sh
cargo build -p blogctl
cargo test --workspace --locked
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/architecture.md](docs/architecture.md) for contributor checks and layout details.

## License

Code, ZEN design tokens, templates and starter demo content use the [MIT License](LICENSE). Visual exploration archives and third-party dependencies are documented in [CONTENT_LICENSE.md](CONTENT_LICENSE.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
