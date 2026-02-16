# droplr-cli

A command-line interface for [Droplr](https://droplr.com) file sharing.

## Installation

Requires Rust 1.70+.

```bash
cargo install --path .
```

## Setup

Store your Droplr credentials:

```bash
droplr auth --email you@example.com --password yourpassword
```

Credentials are saved to `~/.config/droplr/config.toml` with `0600` permissions. Override the config directory with the `DROPLR_CONFIG_DIR` environment variable.

## Usage

### Upload files

```bash
droplr upload file.txt
droplr upload screenshot.png document.pdf
droplr upload --copy image.png    # copy shortlink to clipboard
cat data.json | droplr upload -   # upload from stdin
```

### List drops

```bash
droplr list
droplr list -n 20                  # show 20 drops
droplr list -t IMAGE               # filter by type (IMAGE, VIDEO, AUDIO, FILE, LINK, NOTE)
droplr list --offset 10 -n 5       # pagination
```

### Delete a drop

```bash
droplr delete abc123
```

### Watch a directory

Auto-upload new files as they appear:

```bash
droplr watch ~/Screenshots
droplr watch ~/Screenshots --pattern "*.png"
droplr watch ~/Screenshots --copy              # copy each shortlink to clipboard
droplr watch ~/Screenshots --debounce-ms 1000  # custom debounce delay
```

The watcher skips dotfiles, deduplicates events, and waits for files to finish writing before uploading. Stop with Ctrl-C.

> **Tip (macOS):** An example launchd plist is included at `contrib/macos/io.github.itspriddle.droplr-cli.watch-desktop.plist` to auto-upload new screenshots from your Desktop. Edit the file to set your username and `droplr` path, then load it:
>
> ```bash
> cp contrib/macos/io.github.itspriddle.droplr-cli.watch-desktop.plist ~/Library/LaunchAgents/
> launchctl load ~/Library/LaunchAgents/io.github.itspriddle.droplr-cli.watch-desktop.plist
> ```

## Development

```bash
make            # fmt-check + lint + test + build
make test       # run tests
make lint       # clippy with -D warnings
make fmt        # apply formatting
make release    # optimized build
```
