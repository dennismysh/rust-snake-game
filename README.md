# Snake Game (Rust + WebAssembly)

Classic snake game built in Rust, compiled to WebAssembly and rendered on an HTML5 Canvas.

## Prerequisites

- [Rust](https://rustup.rs/) (with `wasm32-unknown-unknown` target)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)

Install the required target and tool:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

## Build & Run

```sh
./build.sh
cd web && python3 -m http.server 8080
```

Then open [http://localhost:8080](http://localhost:8080) in your browser.

## Controls

| Key | Action |
|---|---|
| `W` / `Arrow Up` | Move up |
| `A` / `Arrow Left` | Move left |
| `S` / `Arrow Down` | Move down |
| `D` / `Arrow Right` | Move right |
| `Space` | Restart after game over |

## How It Works

- 20x20 grid rendered on a `<canvas>` element
- Snake grows when it eats food (red dot)
- Game speeds up every 5 points
- Wall and self-collision end the game
- High score persists during the session
