# Snake WASM

A classic Snake game written in Rust, compiled to WebAssembly, and rendered on an HTML5 Canvas.

## Controls

| Key | Action |
|-----|--------|
| `W` / `ArrowUp` | Move up |
| `S` / `ArrowDown` | Move down |
| `A` / `ArrowLeft` | Move left |
| `D` / `ArrowRight` | Move right |
| `R` | Restart game |

## Local Development

1. Install prerequisites:
   ```bash
   rustup target add wasm32-unknown-unknown
   curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
   ```

2. Build the WASM module:
   ```bash
   wasm-pack build --target web --release
   ```

3. Serve with any static file server (e.g., `python3 -m http.server`) and open in a browser.

> **Note:** Opening `index.html` via `file://` will not work — WASM requires `application/wasm` MIME type which only a proper HTTP server provides.

## Deployment

The project deploys automatically to GitHub Pages via GitHub Actions on every push to `main`.

To enable:
1. Go to **Settings > Pages**
2. Set **Source** to **GitHub Actions**

## Project Structure

```
snake-wasm/
├── .github/
│   └── workflows/
│       └── deploy.yml     # CI/CD pipeline
├── src/
│   └── lib.rs             # Game logic (Rust)
├── .gitignore
├── Cargo.toml             # Rust package manifest
├── Cargo.lock             # Dependency lock file
├── index.html             # Frontend shell
└── README.md
```

## Tweakable Constants

| Constant | Location | Default | Description |
|----------|----------|---------|-------------|
| `GRID_W` | `src/lib.rs` | `20` | Grid width in cells |
| `GRID_H` | `src/lib.rs` | `20` | Grid height in cells |
| `CELL` | `src/lib.rs` | `24.0` | Pixel size of one cell |
| `TICK_MS` | `index.html` | `120` | Milliseconds per game tick |
