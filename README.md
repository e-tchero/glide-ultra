# Glide Ultra

A stripped-down Windows fork of Glide: one animated cursor, one material, and no settings WebView.

## What it includes

- Animated Windows cursor shapes with spring motion.
- Liquid glass rendering, including local background refraction.
- High-DPI monitor support.
- A small crash-recovery guard that restores the normal Windows cursor if the renderer exits unexpectedly.
- No settings panel, WebView2, microphone monitoring, keyboard activity detection, clipboard checks, sound, badges, focus timer, automatic update checks, or network calls.

The glass renderer reads only the small screen region around the cursor that it needs to draw the material. Frames remain in memory and are not saved or transmitted. Mouse position and button state are used locally for cursor rendering and animation.

## Controls

| Shortcut | Action |
| --- | --- |
| Ctrl + Alt + G | Pause or resume Glide Ultra |
| Ctrl + Alt + Q | Exit Glide Ultra |

When paused or exited, the normal Windows cursor is restored. The crash-recovery guard also restores it if the renderer terminates unexpectedly.

## Install

Download the Windows installer from the [Actions build artifact](https://github.com/e-tchero/glide-ultra/actions). It is a per-user installer and does not request administrator access. The optional **Start with Windows** component is not selected by default.

Requires 64-bit Windows 10 or 11. No WebView2 runtime is required.

## Build

The Windows CI workflow builds and tests the native Windows GNU target, packages it with NSIS, and publishes the installer and SHA-256 checksum as workflow artifacts.

For a local Windows build, install Rust with the `x86_64-pc-windows-gnu` target, MinGW-w64, and NSIS. Then run:

```sh
cargo test --target x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu --bin GlideUltra
```

The installer script is `installer/glide-ultra.nsi`.

## Project scope

The original Glide source is retained in this fork for reference. The shipped Glide Ultra executable is built from `src/ultra.rs`, reusing the cursor physics, shape renderer, and glass magnification implementation. The original `fr4gout/glide` repository is not modified.
