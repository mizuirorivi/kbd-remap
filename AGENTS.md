# Repository Guidelines

## Project Structure & Module Organization
- `src/` — React 19 + TypeScript UI (e.g., `App.tsx`, `KeyboardLayout.tsx`, styles in `*.css`).
- `src-tauri/` — Rust backend for Tauri (e.g., `lib.rs`, `keyboard_detector.rs`, `key_listener.rs`).
- `public/` — Static assets served by Vite.
- `dist/` — Frontend build output consumed by Tauri.
- Key config: `package.json`, `vite.config.ts`, `tsconfig*.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`.

## Build, Test, and Development Commands
- Frontend dev: `bun run dev` — Vite dev server on port 1420 (see `vite.config.ts`).
- App dev: `bun run tauri dev` — Runs Tauri + frontend with HMR.
- Frontend build: `bun run build` — Type-checks (`tsc`) and builds Vite output to `dist/`.
- App build: `bun run tauri build` — Produces desktop bundles via Tauri.
- Note: This repo uses Bun. Prefer `bun run …` over npm/yarn.

## Coding Style & Naming Conventions
- TypeScript/React: 2-space indentation; `camelCase` for vars/functions; `PascalCase` for components and component files (e.g., `KeyboardLayout.tsx`); co-locate styles as `Component.css`.
- TypeScript config: strict mode on; avoid unused vars/params (see `tsconfig.json`).
- Rust: format with `cargo fmt`; lint with `cargo clippy` (fix warnings before PR); `snake_case` for functions/modules, `PascalCase` for types; prefer `anyhow` for app-level errors and `thiserror` for library errors.

## Testing Guidelines
- Currently no tests are configured.
- Recommended: Vitest for frontend (`*.test.ts(x)` near source) and `cargo test` for Rust with `#[cfg(test)]` modules.
- Aim for focused unit tests around keyboard detection and mapping logic; add integration tests for Tauri commands where feasible.

## Commit & Pull Request Guidelines
- Use Conventional Commits (e.g., `feat: add HID usage analysis`, `fix(rust): handle RawInput errors`).
- Keep commits scoped and descriptive; reference issues (`#123`) where relevant.
- PRs should include: purpose/summary, implementation notes, screenshots for UI changes, and manual test steps. Link related issues and note breaking changes.

## Security & Configuration Tips
- Tauri identifier is `com.mizuiro-rivi.kbd-remap` (hyphens preferred). Update config and bundle IDs consistently.
- On Windows, hardware features require correct `windows` crate features (see `Cargo.toml`).
- Do not ship debug logging of raw HID data.
