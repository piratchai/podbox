# PodBox

A modern, open-source iPod management suite — rewritten in Rust + Tauri.

> The original [iPod Box](https://ipod.zugetor.com) was a Windows-only WinForms application. PodBox is a complete redesign with a clean UI, cross-platform support (Windows/macOS/Linux), and modular architecture.

## Features

- **Device Management** — Discover and connect to Apple iPod devices via USB
- **Music Library** — Browse, scan, and manage music on connected iPods
- **ID3 Tag Editor** — Read and edit audio metadata (artist, album, genre, cover art)
- **Music Shop** — Purchase and sync tracks directly to your device
- **Usage Statistics** — Track listening habits, genres, and artist breakdowns
- **Modern UI** — Dark theme by default, responsive layout, smooth animations

## Architecture

```
┌───────────────────────────────────────┐
│            Frontend (Svelte)           │
│  Sidebar | Dashboard | Shop | Usage   │
└───────────────┬───────────────────────┘
                │  tauri::invoke
┌───────────────▼───────────────────────┐
│         Backend (Rust / Tauri)         │
│  ┌──────────┬──────────┬─────────────┐│
│  │ devices/ │  media/  │    api/     ││
│  │ discovery│  tags    │   shop      ││
│  └──────────┴──────────┴─────────────┘│
└───────────────────────────────────────┘
         ↓              ↓              ↓
    libusb/rusb    ID3 parsing    HTTP client
```

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) 18+
- [Tauri CLI](https://tauri.app/v1/guides/getting-started/prerequisites/)

### Install dependencies

```bash
npm install
cd src-tauri && cargo fetch && cd ..
```

### Development

```bash
npm run tauri:dev
```

### Build for production

```bash
npm run tauri:build
```

## Tech Stack

| Layer        | Technology          |
|-------------|--------------------|
| Language    | Rust 2021 edition   |
| GUI Framework | Tauri v2 + Webview2 |
| Frontend    | Svelte 4 + Vite     |
| USB Access  | rusb (libusb-rs)    |
| ID3 Tags    | Pure Rust parser (ID3v2) |
| HTTP Client | reqwest             |
| Serialization | serde              |

## License

MIT — Feel free to use, modify, and distribute.

## Credits

This project is a rewrite inspired by [iPod Box](https://ipod.zugetor.com). All proprietary code has been removed. No ipod.zugetor.com functionality or branding remains.

---

Built with ❤️ using Rust & Svelte.
