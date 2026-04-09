# svg-visualizer (Tauri 2)

SVG viewer built with Tauri 2 + WebKitGTK. Same UI as the webkit6 port but
with Tauri's clean typed command bridge instead of manual IPC wiring.

## Requirements

```bash
# Rust >= 1.77 (Tauri 2 MSRV)
rustup update stable

# System libraries (Pop!_OS / Ubuntu 22.04+)
sudo apt install \
  libwebkit2gtk-4.1-dev \
  libappindicator3-dev \
  librsvg2-dev \
  patchelf \
  libsoup-3.0-dev \
  pkg-config \
  build-essential

# Tauri CLI
cargo install tauri-cli --version "^2"
```

## Build & Run

```bash
# Dev (hot-reload frontend, debug Rust)
cargo tauri dev

# Pass SVG files on the command line
cargo tauri dev -- -- file.svg

# Release build → target/release/svg-visualizer
cargo tauri build
./src-tauri/target/release/svg-visualizer file.svg
```

## Project structure

```
svg-visualizer-tauri/
├── src/                        # Frontend (served by Tauri asset protocol)
│   ├── index.html              # Full UI — uses window.__TAURI__.core.invoke()
│   └── svg-pan-zoom.min.js     # Loaded as a regular <script src="...">
└── src-tauri/                  # Rust backend
    ├── Cargo.toml
    ├── build.rs
    ├── tauri.conf.json
    ├── capabilities/
    │   └── main.json           # Tauri permission grants
    └── src/
        ├── main.rs             # Entry point
        ├── lib.rs              # All #[tauri::command] functions
        ├── svg_meta.rs         # SVG attribute parser (viewBox/width/height)
        └── recent.rs           # Persistent recent-files list
```

## Electron → Tauri migration map

| Electron | Tauri 2 |
|---|---|
| `ipcRenderer.send(ch, data)` | `invoke('command_name', { arg })` |
| `ipcMain.on(ch, handler)` | `#[tauri::command] fn handler(arg: T) -> R` |
| `ipcRenderer.on(ch, fn)` | `listen('event-name', fn)` |
| `dialog.showOpenDialog()` | `dialogOpen({ multiple: true, filters })` |
| `dialog.showSaveDialog()` | `dialogSave({ defaultPath, filters })` |
| `shell.showItemInFolder()` | `shellOpen('file:///path/to/dir')` |
| `fs.readFileSync(p)` | `invoke('read_svg', { path })` |
| Off-screen BrowserWindow + capturePage | Canvas `drawImage` + `toDataURL` |
| `app.getPath('userData')` | `app.path().app_data_dir()` |

## Key improvements over the webkit6 port

- **No manual IPC plumbing** — `#[tauri::command]` + `invoke()` replaces all
  the `UserContentManager` / `evaluate_javascript` machinery
- **No dialog lifetime bugs** — `tauri-plugin-dialog` handles everything
- **No offscreen WebView** — PNG export uses canvas `drawImage` + `toDataURL`,
  which works perfectly in WebKit without needing a realized window
- **Typed commands** — Rust return types are automatically serialized to JSON;
  errors surface as rejected promises in JS
- **Asset protocol** — `src/` files are served as `tauri://localhost/`,
  so `<script src="svg-pan-zoom.min.js">` just works

## License

MIT License

Copyright (c) 2024

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
