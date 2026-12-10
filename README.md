# Azalea

Azalea is a desktop image viewer project built in Rust. The project is in **Phase 0 — Project Foundation**. Running it opens a native window that displays the current phase. Image viewing is planned for later phases.

## Technology stack

Azalea uses stable Rust (2024 edition) and Cargo. `eframe` provides the native window and event loop, re-exports the matching `egui` UI library, and uses the `glow` OpenGL backend. The enabled features provide bundled fonts and both Wayland and X11 support on Linux. See the [eframe 0.38 feature list](https://docs.rs/crate/eframe/0.38.0/features).

`eframe` is the only direct dependency. It uses `image` internally for the bundled window icon. `Cargo.lock` records the resolved dependency versions for reproducible builds. Application-level image decoding, error and logging libraries, argument parsing, serialization, and async I/O can be evaluated when a feature needs them.

## Development setup

Install stable Rust 1.95 or newer with Cargo, rustfmt, and Clippy, along with your platform's native linker. If you use rustup, you can install the Rust tools with the following command.

```sh
rustup toolchain install stable --component rustfmt --component clippy
```

Running the GUI on Linux requires a graphical Wayland or X11 session, a working OpenGL driver, and the corresponding runtime libraries. Wayland uses `libwayland-client`, `libwayland-cursor`, `libwayland-egl`, `libxkbcommon`, and EGL. X11 uses `libX11`, `libXcursor`, `libXi`, `libXrandr`, `libxkbcommon-x11`, and a GLX or EGL implementation.

## Build and run

From the repository root, build and launch the debug application.

```sh
cargo build
cargo run
```

The **Azalea** window should display **Phase 0 — Project Foundation**. Close the window using the desktop's normal window controls. Use `cargo build --release` for an optimized build.

On NixOS, if the runtime libraries are outside the loader's search path, use a temporary shell. This command uses the configured `<nixpkgs>` and assumes a working desktop graphics driver.

```sh
nix-shell -E '
  with import <nixpkgs> {};
  let libraries = [ libglvnd wayland libxkbcommon libx11 libxcursor libxi libxrandr ];
  in mkShell {
    buildInputs = libraries;
    LD_LIBRARY_PATH = lib.makeLibraryPath libraries;
  }
' --run 'cargo run'
```

## Tests and quality checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo check --all-targets --all-features
cargo test --all-targets --all-features
cargo audit
```

Install the audit tool with `cargo install cargo-audit --locked` if it is missing. The automated tests check heading visibility at startup and after a resize, plus startup diagnostics on Linux when the display is absent or inaccessible. Use `cargo run` in a graphical session to verify that the native window opens and closes.

## Initial architecture

- `src/main.rs` configures native startup and reports framework errors to standard error with a failing exit status.
- `src/app.rs` implements the `eframe::App` lifecycle and draws the Phase 0 screen. The app has no viewer state or background jobs.

As viewer features arrive, keep `std::fs` access and image decoding in separate modules. Keep disk I/O and decoding outside the UI repaint callback so future loading can be deferred or moved to a worker when needed. Future file mutations should favor recoverable operations.

## License

Azalea is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
