# rpi-pico-embassy-template

A minimal [Embassy](https://embassy.dev) template for the Raspberry Pi Pico (RP2040) in Rust.
It blinks the onboard LED (GP25) and flashes over USB, no debug probe needed.

## Requirements

```
rustup target add thumbv6m-none-eabi
cargo install flip-link elf2uf2-rs
```

## Run

1. Hold the BOOTSEL button on the Pico and plug it in over USB (a drive named `RPI-RP2` appears).
2. Run:

```
cargo run --release
```

`elf2uf2-rs` copies the firmware to the drive and the LED starts blinking.

> On a Pico W the onboard LED is not on GP25 (it is wired through the Wi-Fi chip).
> Use an external LED on another pin instead.

## Use as a template

```
gh repo create my-project --template glpetrikov/rpi-pico-embassy-template --public --clone
```

## Layout

| File | Purpose |
|---|---|
| `src/main.rs` | Embassy blinky example |
| `memory.x`, `build.rs` | Linker memory layout for the RP2040 |
| `.cargo/config.toml` | Target, linker (`flip-link`) and runner (`elf2uf2-rs`) |
| `Embed.toml` | Optional, only for flashing with a debug probe (`cargo embed`) |

## Logging

`defmt-rtt` prints logs only when a debug probe is connected (SWD).
Without a probe the `info!` calls are silent.

## License and attribution

Based on [rp-rs/rp2040-project-template](https://github.com/rp-rs/rp2040-project-template),
modified to use Embassy instead of `rp2040-hal` (`Cargo.toml`, `src/main.rs`).

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE-2.0](LICENSE-APACHE-2.0))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
