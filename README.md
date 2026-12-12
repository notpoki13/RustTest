# Rust Webhook Sender

A small local Discord webhook sender built with Rust (Axum + reqwest) and a simple HTML interface.

## Requirements
- Rust and Cargo: https://www.rust-lang.org/tools/install

## Run
From this folder:

```bash
cargo run
```

Then open http://127.0.0.1:3000 in your browser.

## Safety / design
- Binds to `127.0.0.1` only, not your LAN or the public internet.
- Accepts standard HTTPS Discord webhook URLs only.
- Does not save webhook URLs or messages.
- Sends one message per button click, with a five-second cooldown.
- Disables all Discord mentions in the outgoing payload and blocks `@everyone` / `@here` text.
- Message length is limited to Discord's 2,000-character limit.

This is a local app. GitHub can store the source code, but GitHub Pages cannot run the Rust server. Do not publish a real webhook URL in your repository.
