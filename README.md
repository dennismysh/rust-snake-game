# Snake WASM

A classic Snake game written in Rust, compiled to WebAssembly, and playable in the browser.

## Controls

| Key | Action |
|-----|--------|
| `W` / `Arrow Up` | Move up |
| `S` / `Arrow Down` | Move down |
| `A` / `Arrow Left` | Move left |
| `D` / `Arrow Right` | Move right |
| `R` | Restart game |

## Local Development

### Prerequisites

- [Rust](https://rustup.rs/) (stable toolchain)
- `wasm32-unknown-unknown` target:
  ```
  rustup target add wasm32-unknown-unknown
  ```
- [wasm-pack](https://rustwasm.github.io/wasm-pack/):
  ```
  curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
  ```

### Build & Run

```bash
wasm-pack build --target web --release
python3 -m http.server
```

Then open `http://localhost:8000` in your browser.

> **Note:** Opening `index.html` via `file://` will not work — WASM requires a proper HTTP server to set the correct MIME type.

## Deployment

Push to the `main` branch. GitHub Actions will automatically build and deploy to GitHub Pages.

Make sure GitHub Pages is configured to use **GitHub Actions** as the source (Settings → Pages → Source: GitHub Actions).

## Project Structure

```
snake-wasm/
├── .github/
│   └── workflows/
│       └── deploy.yml    # CI/CD pipeline
├── src/
│   └── lib.rs            # Game logic + WASM bindings
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── index.html            # Frontend shell
└── README.md
```

## Tweakable Constants

| Constant | Location | Default | Description |
|----------|----------|---------|-------------|
| `GRID_W` | `src/lib.rs` | `20` | Grid width in cells |
| `GRID_H` | `src/lib.rs` | `20` | Grid height in cells |
| `CELL` | `src/lib.rs` | `24.0` | Pixel size of one cell |
| `TICK_MS` | `index.html` | `120` | Milliseconds per game tick |

## License

MIT
