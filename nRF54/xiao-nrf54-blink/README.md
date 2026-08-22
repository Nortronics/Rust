# XIAO nRF54LM20A — Embedded Rust + VS Code Setup

This setup uses:

- Windows
- VS Code
- Rust
- Embassy
- `probe-rs`
- Seeed Studio XIAO nRF54LM20A
- onboard CMSIS-DAP debugger
- onboard red LED on `P1.22`

The working Rust target is:

```text
thumbv8m.main-none-eabihf
```

## Contents

1. [Install VS Code extensions](#1-install-vs-code-extensions)
2. [Check Rust and probe-rs](#2-check-rust-and-probe-rs)
3. [Create the project](#3-create-the-project)
4. [Cargo.toml](#4-cargotoml)
5. [.cargo/config.toml](#5-cargoconfigtoml)
6. [memory.x](#6-memoryx)
7. [src/main.rs](#7-srcmainrs)
8. [Build](#8-build)
9. [Check the onboard debugger](#9-check-the-onboard-debugger)
10. [Program and run](#10-program-and-run)
11. [Normal edit/build/run workflow](#11-normal-editbuildrun-workflow)
12. [Creating a new project from this template](#12-creating-a-new-project-from-this-template)
13. [Important problems encountered during setup](#13-important-problems-encountered-during-setup)

## 1. Install VS Code extensions

Install:

```text
rust-analyzer
Even Better TOML
probe-rs Debugger
```

## 2. Check Rust and probe-rs

In PowerShell:

```powershell
rustc --version
cargo --version
rustup --version
probe-rs --version
```

Known-working environment was approximately:

```text
rustc 1.98.0
cargo 1.98.0
rustup 1.29.0
probe-rs 0.32.0
```

If `probe-rs` is not installed:

```powershell
cargo install probe-rs-tools --locked
```

Install the ARM target:

```powershell
rustup target add thumbv8m.main-none-eabihf
```

## 3. Create the project

```powershell
cd C:\dev
cargo new xiao-nrf54-rust
cd xiao-nrf54-rust
code .
```

The project should eventually look like:

```text
xiao-nrf54-rust
│
├── .cargo
│   └── config.toml
│
├── src
│   └── main.rs
│
├── Cargo.toml
├── memory.x
└── .gitignore
```

## 4. `Cargo.toml`

Use:

```toml
[package]
name = "xiao-nrf54-rust"
version = "0.1.0"
edition = "2024"

[dependencies]
embassy-executor = { version = "0.10", features = [
    "platform-cortex-m",
    "executor-thread",
] }

embassy-time = { version = "0.5", features = [
    "defmt",
    "defmt-timestamp-uptime",
] }

embassy-nrf = { version = "0.11", features = [
    "nrf54lm20-app-s",
    "time",
    "time-driver-grtc",
    "gpiote",
] }

cortex-m = { version = "0.7", features = [
    "critical-section-single-core",
] }

cortex-m-rt = "0.7"

defmt = "1"
defmt-rtt = "1"
panic-probe = { version = "1", features = ["print-defmt"] }
```

Do **not** put `[build]`, `[env]` or `[target...]` sections in `Cargo.toml`.

## 5. `.cargo\config.toml`

Create:

```text
C:\dev\xiao-nrf54-rust\.cargo\config.toml
```

with:

```toml
[env]
DEFMT_LOG = "info"

[build]
target = "thumbv8m.main-none-eabihf"

[target.thumbv8m.main-none-eabihf]
rustflags = [
    "-Ctarget-cpu=cortex-m33",
    "-Clink-arg=-Tlink.x",
    "-Clink-arg=-Tdefmt.x",
]
```

This file is essential. Without it Cargo may compile Embassy for the Windows host, causing errors such as:

```text
invalid instruction mnemonic 'sev'
```

## 6. `memory.x`

Create:

```text
C:\dev\xiao-nrf54-rust\memory.x
```

with:

```text
MEMORY
{
    FLASH : ORIGIN = 0x00000000, LENGTH = 2036K
    RAM   : ORIGIN = 0x20000000, LENGTH = 511K
}
```

Make sure the file is actually saved before building.

## 7. `src\main.rs`

A working red LED blink test with RTT logging:

```rust
#![no_std]
#![no_main]

use defmt::info;
use embassy_executor::Spawner;
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_time::Timer;

use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    info!("Program started");

    let p = embassy_nrf::init(Default::default());

    info!("Embassy initialised");

    let mut led = Output::new(
        p.P1_22,
        Level::High,
        OutputDrive::Standard,
    );

    info!("Red LED configured");

    loop {
        info!("LED ON");
        led.set_low();
        Timer::after_millis(500).await;

        info!("LED OFF");
        led.set_high();
        Timer::after_millis(500).await;
    }
}
```

The XIAO onboard red LED is:

```text
P1.22
```

and is active-low:

```rust
led.set_low();   // LED ON
led.set_high();  // LED OFF
```

## 8. Build

For a clean first build:

```powershell
cargo clean
cargo build
```

A successful build ends with something like:

```text
Finished `dev` profile ...
```

The ELF will be located at:

```text
target\thumbv8m.main-none-eabihf\debug\xiao-nrf54-rust
```

## 9. Check the onboard debugger

Connect the XIAO over USB and run:

```powershell
probe-rs list
```

The board should appear similar to:

```text
Seeed Studio XIAO nRF54LM20A CMSIS-DAP
```

No separate J-Link is required for basic development.

## 10. Program and run

Use:

```powershell
probe-rs run --chip nRF54LM20A --allow-erase-all .\target\thumbv8m.main-none-eabihf\debug\xiao-nrf54-rust
```

The first programming operation may show:

```text
Erasing ...
Programming ...
Finished ...
```

Then `probe-rs` stays attached to the processor. This is normal.

The red LED should blink and RTT/defmt output should look approximately like:

```text
Program started
Embassy initialised
Red LED configured
LED ON
LED OFF
LED ON
LED OFF
```

Press:

```text
Ctrl+C
```

to stop `probe-rs` and return to the PowerShell prompt.

## 11. Normal edit/build/run workflow

Once everything is configured, the repeated development cycle is simply:

```powershell
cargo build
```

then:

```powershell
probe-rs run --chip nRF54LM20A --allow-erase-all .\target\thumbv8m.main-none-eabihf\debug\xiao-nrf54-rust
```

Then press:

```text
Ctrl+C
```

when finished monitoring.

## 12. Creating a new project from this template
Extract the ZIP 
package name in `Cargo.toml`:

```toml
[package]
name = "xiao-nrf54-rust"
```

## 13. Important problems encountered during setup

- `-Tlink.x` is required for the Cortex-M runtime linker script.
- `-Tdefmt.x` is required for the `.defmt` section used by `probe-rs`.
- `cortex-m` needs `critical-section-single-core` or linking fails with `_critical_section_1_0_acquire/release`.
- `DEFMT_LOG = "info"` must be in `.cargo\config.toml` for the `info!()` messages to appear.
- After changing `DEFMT_LOG` or major linker settings, use:

```powershell
cargo clean
cargo build
```

At this point the known-working chain is:

```text
VS Code
   ↓
Rust / Cargo
   ↓
Embassy
   ↓
thumbv8m.main-none-eabihf
   ↓
probe-rs
   ↓
XIAO onboard CMSIS-DAP
   ↓
nRF54LM20A
   ↓
P1.22 red LED
```

This is the clean baseline for a new XIAO nRF54LM20A Rust project.


## 14. Key areas explained
### What does `thumbv8m.main-none-eabihf` mean?

`thumbv8m.main-none-eabihf` is the **Rust compilation target**.

It tells Rust what type of processor and environment your program will run on.

## Breaking it down

| Part | Meaning |
|---|---|
| `thumb` | Use the ARM **Thumb instruction set**, used by Cortex-M microcontrollers |
| `v8m.main` | ARM **v8-M Mainline** architecture |
| `none` | There is **no operating system** — this is bare-metal embedded code |
| `eabi` | ARM **Embedded Application Binary Interface** |
| `hf` | Use **hardware floating-point** support |

So, in plain English:

> Compile this program for a bare-metal ARMv8-M Cortex-M processor, using Thumb instructions and hardware floating point.

For the nRF54 project, this goes together with:

```text
-C target-cpu=cortex-m33
```

You can think of it as:

```text
thumbv8m.main-none-eabihf
        ↓
general ARM architecture / environment

target-cpu=cortex-m33
        ↓
specific CPU
```

A normal Windows Rust program might instead target something like:

```text
x86_64-pc-windows-msvc
```

That produces code for your PC.

Your embedded target:

```text
thumbv8m.main-none-eabihf
```

produces ARM machine code suitable for the Cortex-M33-class processor in your embedded device.
