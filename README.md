# Tic Tac Toe

A small tic tac toe game for one or two players for Linux desktops, written in Rust and packaged as a Flatpak.

## The idea

Keep it as small as possible while still being a real desktop app:

- **One file of game code** (`src/main.rs`).
- **One dependency.** [`minifb`](https://crates.io/crates/minifb) opens a window and handles mouse and keyboard input. There's no GUI toolkit: the board, X and O are drawn pixel by pixel into a buffer.
- **No text engine.** Whose turn it is and who won are shown in the window title. The About panel copies its letters from small pre-rendered images of Source Code Pro (`data/font-*.gray`).
- **Flatpak** so it installs and runs the same way on any distro, with its own app menu entry and icon.

## How to play

Two players share one mouse. Click a square to place X (pink), then O (blue), taking turns. The title bar shows whose turn it is, then `X wins!`, `O wins!` or `Draw!`. A win sets off confetti and makes the winning marks pulse. Click anywhere after the game ends to start again.

Press C to switch between two players and playing against the computer, keeping the current board. You are X and the computer is O. It takes a win when it can, blocks yours, and otherwise picks a random square, so you can beat it.

Press F1 for the About panel; F1, Esc or a click closes it without touching the game.

## Project layout

```
src/main.rs                        game logic, drawing, tests
data/io.github.waqid.TicTacToe.desktop   app menu entry
data/io.github.waqid.TicTacToe.svg       icon
data/io.github.waqid.TicTacToe.metainfo.xml   app store listing
data/screenshots/                  screenshots for the listing
data/font-*.gray                   About panel letters, made by data/make-font.sh
data/font-LICENSE.txt              Source Code Pro license (SIL OFL 1.1)
io.github.waqid.TicTacToe.yml      Flatpak build recipe
```

## Prerequisites

**To run from source:**

- Rust (stable) via [rustup](https://rustup.rs)
- An X11 or XWayland session (standard on GNOME/KDE, including Wayland desktops)

**To build the Flatpak**, also:

- `flatpak`
- The Flathub remote, **unfiltered**. Fedora's built-in Flathub remote filters out the build tools, so add a user-level one:

  ```sh
  flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  ```

- Flatpak Builder, the Freedesktop runtime and SDK, and the Rust SDK extension:

  ```sh
  flatpak install --user flathub org.flatpak.Builder \
      org.freedesktop.Platform//26.08 \
      org.freedesktop.Sdk//26.08 \
      org.freedesktop.Sdk.Extension.rust-stable//26.08
  ```

## Run from source

```sh
cargo run --release
cargo test           # win detection, computer moves, drawing and About text tests
```

## Build and install the Flatpak

Flatpak builds have no network access, so first copy the dependencies into `vendor/`. Redo this whenever `Cargo.toml` or `Cargo.lock` changes:

```sh
cargo vendor
```

Then build and install for your user:

```sh
flatpak run --filesystem=$PWD org.flatpak.Builder \
    --user --install --force-clean build-dir io.github.waqid.TicTacToe.yml
```

## Run the installed app

Search for **Tic Tac Toe** in your app menu, or run:

```sh
flatpak run io.github.waqid.TicTacToe
```

If the menu entry doesn't appear right away, log out and back in.

## Uninstall

```sh
flatpak uninstall --user io.github.waqid.TicTacToe
```

## Notes

- `vendor/` is about 250 MB, mostly Windows-only crates that are never compiled on Linux. Git ignores it.
- The app uses X11 (XWayland on Wayland desktops). Flatpak permissions: `--socket=x11` and `--share=ipc`.

## License

The code is [MIT](LICENSE). The About panel's letters are rendered from Source Code Pro, under the [SIL Open Font License 1.1](data/font-LICENSE.txt).
