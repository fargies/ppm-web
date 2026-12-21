# PPM Web UI

[![CI](https://github.com/fargies/ppm-web/actions/workflows/main.yml/badge.svg)](https://github.com/fargies/ppm-web/actions/workflows/main.yml)
[![Coverage](https://coveralls.io/repos/github/fargies/ppm-web/badge.svg?branch=master)](https://coveralls.io/github/fargies/ppm-web?branch=master)
[![License](https://img.shields.io/badge/license-Zlib-green)](LICENSE)

[![GitHub Sponsors](https://img.shields.io/badge/Sponsor-GitHub-ea4aaa?logo=githubsponsors)](https://github.com/sponsors/fargies)
[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20A%20Coffee-FFDD00?logo=buymeacoffee&logoColor=black)](https://www.buymeacoffee.com/fargies)

Web User Interface for [PPM](https://github.gremory.org/ppm/).

## Build & Run

To build this application, a valid [Rust](https://rust-lang.org/tools/install/)
and [Node.js](https://nodejs.org/en/download) installation is required.

To build the app:

```bash
cargo build
```

To run the app:

```bash
cargo run
```

## Configuration

The webserver will try to connect to a PPM server using `PPM_LISTEN` environment
variable, or default to `127.0.0.1:5000`.

The web-app itself will be serviced on an address which can be set using
`PPMWEB_LISTEN` environment variable, and defaults to `127.0.0.1:3000`.

### Authentication

TOTP authentication can be enabled using one of the following schemes (order by
priority):

- set `PPM_AUTH` environment variable.
- `~/.config/partner/ppm-web.key` or
  `~/Libarary/Application Support/partner/ppm-web.key` key file.
- `~/.ppm-web.key` or `./.ppm-web-key` key file.

Those key files or variables can contain:

- a valid `otpauth://totp/...` url
- a valid base32 secret
- a string with at least 16 bytes (20 recommended)

The activation of authentication may be enforced by adding `--auth` on the
command line, forcing the server to stop with an error if authentication fails
to load.

## Tests

```bash
# tests may be ran directly from cargo
cargo test

# to run `vitest` in watch mode
cd src/app ; npm install && npx vitest --coverage
```

## Development

```bash
# Install cargo-make if not already installed
cargo install cargo-make

# Build and run "dev" server, spawns:
# - ppm-webapp to serve websocket to daemon
# - ppm-daemon with sample configuration
# - vite to serve the front-end with sourcemap and hot-reload
cargo make serve:dev
```
