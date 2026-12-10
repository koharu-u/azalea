# Azalea

Azalea is a native desktop image viewer built with Rust and egui. Open a file or browse a list of files from the command line. The viewer opens images fitted to the window and supports zooming, panning, and fullscreen.

## Build and install

Install Rust 1.95 or newer with Cargo and your platform's native linker. To build from the repository root or install the optimized `azalea` executable on Cargo's bin path, use these commands.

```sh
cargo build --locked
cargo build --locked --release
cargo install --locked --path .
```

On Linux, the GUI needs a Wayland or X11 session and a working OpenGL driver. Wayland uses `libwayland-client`, `libwayland-cursor`, `libwayland-egl`, `libxkbcommon`, and EGL. X11 uses `libX11`, `libXcursor`, `libXi`, `libXrandr`, `libxkbcommon-x11`, and GLX or EGL. On NixOS, you can expose the runtime libraries through a temporary shell.

```sh
nix-shell -E '
  with import <nixpkgs> {};
  let libraries = [ libglvnd wayland libxkbcommon libx11 libxcursor libxi libxrandr ];
  in mkShell {
    buildInputs = libraries;
    LD_LIBRARY_PATH = lib.makeLibraryPath libraries;
  }
' --run 'cargo run --locked -- "image.png"'
```

## Open images

```sh
azalea "雪 at dusk.jpg"
azalea first.png second.webp third.tiff
azalea -- -leading-dash.png
azalea --help
azalea --version
cargo run --locked -- "image.png"
```

Quote paths that contain spaces. Use `--` before a path beginning with `-`. `--help` (`-h`) and `--version` (`-V`) each run on their own without a graphical session. Running `azalea` without paths opens the empty window.

Previous and Next follow the exact order of the arguments, including duplicates, and stop at either end. When an entry fails to load, the viewer displays its path and error. Use Previous or Next to continue. During rapid navigation, the viewer finishes the active decode and then loads the current selection.

## Formats

Azalea identifies files by their contents. It supports JPEG (`.jpg`, `.jpeg`), PNG, WebP, GIF, BMP, and TIFF (`.tif`, `.tiff`). GIF and animated WebP display their first frame, APNG displays its default image, and TIFF displays its first page. Output is presented as 8-bit color with alpha. Some codec variants, such as palette TIFF, may be unsupported. EXIF orientation and embedded color profiles are outside the current display pipeline.

Only regular files up to 64 MiB are accepted. Images must be at most 8,192 pixels per side and 32 Mi pixels (33,554,432 pixels) in total. The OpenGL driver may impose a smaller texture limit. Codecs receive a 256 MiB decoding budget, which individual codecs enforce on a best-effort basis. The application's size and pixel-count limits apply independently of the codec budget.

## Controls

| Input | Action |
| --- | --- |
| Left Arrow / Right Arrow | Previous / Next image |
| `+` / `-` | Zoom in / out around the viewport center |
| `0` | Fit to window |
| `1` | Actual size (100%) |
| `F` | Toggle fullscreen |
| `Esc` | Exit fullscreen |
| Mouse wheel over the image area | Zoom around the pointer |
| Middle mouse drag | Pan on axes where the image extends past the viewport |

Fit recalculates on resize and keeps small images at their original size. Actual size maps one image pixel to one physical display pixel, including on high-DPI displays. Keyboard zoom uses 1.25× steps and stops at 1600% on the high end. The normal minimum is 1.5625%. Very small viewports can fit below that minimum.

## Development

`eframe` provides the native window and event loop, with egui for the interface and Glow for OpenGL. `src/main.rs` handles startup and `src/cli.rs` parses platform-native arguments. `src/images/` separates read-only filesystem access from image decoding. `src/viewer.rs` owns collection selection and viewport geometry. `src/app/` handles input, the background worker, and texture preparation and painting.

One background worker reads, decodes, and prepares pixels for the selected entry. The UI uploads the finished buffer as a texture and draws it using the current geometry. Changing the selection releases the previous texture, and obsolete worker results are dropped before another decode starts. Revisiting an entry reads it again. Closing the window does not wait for a decode in progress.

Lossy WebP frames also receive a header check before decoding because their embedded dimensions can differ from the container dimensions. This gives the viewer a chance to reject invalid sizes before the codec allocates its frame buffers.

```sh
rustup component add rustfmt clippy
cargo fmt --all -- --check
cargo check --locked --all-targets --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo audit
```

Install `cargo audit` with `cargo install cargo-audit --locked` if needed. CI runs the Rust checks headlessly on Ubuntu 24.04 with Rust 1.95.0 and the checked-in `Cargo.lock`. The tests cover codec output, malformed files, CLI diagnostics, viewport geometry, and the egui input, loading, and rendering paths. To verify OpenGL output and native input on your platform, launch with at least one image larger than the window and exercise the controls in a graphical session.

## License

Azalea is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
