# 🦀 FerrisLingo

**FerrisLingo** is a fast, responsive, Duolingo-inspired web application for learning **Rust (Edition 2024)** from the ground up — engineered 100% in **Rust + WebAssembly (Leptos CSR + Trunk)** for zero-backend hosting on **GitHub Pages**.

## Highlights
- **Zero Hearts, Zero Lockouts:** Unlimited attempts on every exercise with beginner-friendly Rust explanations and automatic weak-spot review queuing.
- **3 Progressive Exercise Modes:**
  1. **Code-Block Builder:** Tap-to-assemble Rust syntax tokens with realistic distractors.
  2. **Fill-in-the-Blank / Spot-the-Compiler-Error:** Bridge recognition and typing with missing keywords, types, or symbols.
  3. **Free-Form Rust Playground:** Rust-native syntax-highlighted Wasm code editor wired directly to `https://play.rust-lang.org/execute` (Edition 2024, stable, debug) with automatic grading, progressive hints, and offline/rate-limit fallback.
- **Gamification & Retention:** Vertical Skill Tree path, daily local streaks, XP, Leitner-box spaced repetition, Weak Spots queue, and `localStorage` + JSON Export/Import.
- **Curriculum:** Units 1–4 modeled on mithradates' *Easy Rust* progression (17 lessons, 90+ exercises).

## Run Locally

### Prerequisites
- Stable Rust toolchain (`rustup`) with `wasm32-unknown-unknown` target:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- [Trunk](https://trunkrs.dev/):
  ```bash
  cargo install --locked trunk
  ```

### Start the Live Dev Server
```bash
trunk serve
```
Then open [http://127.0.0.1:8080](http://127.0.0.1:8080) in your browser.

### Build Static Bundle
```bash
trunk build --release
```
For GitHub Pages subpath builds:
```bash
trunk build --release --public-url "/your-repo-name/"
```

## Run in a Container (Docker)
FerrisLingo ships with a multi-stage `Dockerfile` (Rust + Trunk builder -> minimal `nginx:1.27-alpine` static server) and `compose.yml`.

### Using Docker Compose
```bash
docker compose up --build -d
```
Then open [http://localhost:8080](http://localhost:8080).

### Using Docker CLI
```bash
docker build -t ferrislingo .
docker run -d --name ferrislingo -p 8080:80 ferrislingo
```
To build the container for a subpath deployment:
```bash
docker build --build-arg PUBLIC_URL="/ferrislingo/" -t ferrislingo .
```

## Deploy to GitHub Pages
1. Push this repository to GitHub with `main` as the default branch.
2. Open your repository **Settings → Pages**.
3. Under **Build and deployment**, set **Source** to **GitHub Actions**.
4. Push to `main` (or manually trigger **Deploy FerrisLingo to GitHub Pages** in the **Actions** tab).

The included `.github/workflows/deploy.yml` builds the Wasm bundle with `--public-url "/${GITHUB_REPOSITORY#*/}/"`, emits `dist/.nojekyll` and `dist/404.html`, and deploys automatically.
