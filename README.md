# screenctl

`screenctl` is a desktop automation CLI written in Rust. It supports screen capture, window capture, mouse control, and keyboard control.

The current implementation targets Windows first, while keeping the design open for future macOS and Linux support.

For the detailed development plan, see [docs/development-plan.md](docs/development-plan.md).

## Features

- Capture the entire desktop, a specific monitor, a region, or a window
- Find windows by title, process name, or HWND
- Global mouse and keyboard operations
- Window-scoped operations using window-relative coordinates
- JSON output and YAML automation workflows
- Dry-run mode, timeouts, retries, logging, and failure screenshots

## Current Status

The Windows MVP currently includes:

- Full desktop, monitor, region, and window screenshots
- Window enumeration, inspection, and activation
- Mouse movement, clicking, double-clicking, scrolling, dragging, and button press/release
- Keyboard text input, key press/release, and hotkeys
- Window-scoped input using `--window-id`, `--window-title`, or `--window-process`
- Window client-area coordinate conversion and DPI awareness
- JSON output and dry-run mode
- YAML workflow timeout, retry, and failure-screenshot support

## Getting Started

Run commands from the project directory:

```bash
cargo run -- monitor list --json
cargo run -- window list --json
cargo run -- capture screen --output screen.png
cargo run -- capture window --title "Notepad" --output notepad.png
```

## Mouse Operations

Mouse coordinates use absolute screen coordinates by default. The origin is the top-left corner of the primary display.

```bash
# Show the current cursor position
cargo run -- mouse position

# Move, click, and double-click
cargo run -- mouse move --x 500 --y 300
cargo run -- mouse click --button left
cargo run -- mouse double-click --button left

# Press and release a mouse button
cargo run -- mouse button-down --button left
cargo run -- mouse button-up --button left

# Scroll
cargo run -- mouse scroll --delta -5

# Drag
cargo run -- mouse drag \
  --from-x 100 --from-y 100 \
  --to-x 500 --to-y 300 \
  --duration 500 --button left
```

Supported mouse buttons are `left`, `right`, and `middle`.

A click can also move the cursor to a target position first:

```bash
cargo run -- mouse click --button left --x 500 --y 300
```

## Keyboard Operations

```bash
# Type text
cargo run -- keyboard type "Hello Rust"

# Press a key
cargo run -- keyboard press enter
cargo run -- keyboard press escape

# Press and release manually
cargo run -- keyboard key-down shift
cargo run -- keyboard key-up shift

# Send a hotkey
cargo run -- keyboard hotkey ctrl c
cargo run -- keyboard hotkey ctrl shift s
```

Common key names include:

```text
enter escape tab backspace delete space
up down left right
ctrl shift alt win
```

Single characters can be used directly, for example `keyboard press a`. Use `keyboard type` for arbitrary Unicode text.

## Window-Scoped Operations

Window-scoped operations locate and activate the target window before sending input.

```bash
# Select by title and use client-area coordinates
cargo run -- \
  --window-title "Notepad" \
  --relative-window \
  mouse click --button left --x 100 --y 80

# Select by executable name and type text
cargo run -- \
  --window-process notepad.exe \
  keyboard type "hello"

# Select by HWND/window ID and drag
cargo run -- \
  --window-id 123456 \
  --relative-window \
  mouse drag --from-x 10 --from-y 10 --to-x 300 --to-y 200
```

Inspect available windows with:

```bash
cargo run -- window list --json
cargo run -- window info --process notepad.exe --json
```

If a selector matches multiple windows, the command fails and asks for a more specific selector or a direct `--window-id`.

## YAML Workflows

Run a YAML automation workflow with:

```bash
cargo run -- run examples/notepad.yaml
```

Example:

```yaml
name: notepad-demo

target:
  title_contains: "Notepad"
  activate: true

retry: 1
error_screenshot: "target/notepad-error.png"

steps:
  - wait: 300
  - click:
      x: 100
      y: 100
  - type: "screenctl demo"
  - hotkey: [ctrl, s]
  - screenshot:
      path: "target/notepad.png"
```

Use dry-run mode to inspect a workflow without executing input actions:

```bash
cargo run -- run examples/dry-run.yaml --dry-run
```

## Safety and Platform Notes

Input operations can affect the active desktop. The project does not implement keyboard logging or hidden/background control.

Window input attempts to activate the target window first. Windows foreground-lock policy may reject focus changes from a background process. In that case, `screenctl` returns an error and stops instead of sending input to an unknown foreground window.

## Development

Run formatting, linting, and tests with:

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## CI and Releases

Every push to `main`, pull request, or manual CI run executes formatting checks, Clippy, tests, and a release build on Windows.

To publish a Windows x64 release, create and push a version tag:

```bash
git tag v0.1.0
git push origin v0.1.0
```

The release workflow builds `screenctl.exe`, packages it with this README and `Cargo.lock`, generates a SHA-256 checksum, and creates a GitHub Release with generated release notes.
