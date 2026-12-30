# x86_64-linux-nolibc

Write small `#![no_std]` Rust programs that print to a terminal and exit
using x86-64 Linux system calls directly. The resulting binaries run without
libc or a dynamic loader.

## Run Hello World

On x86-64 Linux, install rustup and GCC with static PIE support. From the
repository root, run

```console
$ cargo run --locked --example helloworld
Hello World!
```

The minimum Rust version is 1.88. The repository pins Rust 1.88.0 and
selects the `x86_64-unknown-none` target. That target supplies Rust's
`core` library without assuming an operating system. The program still
needs Linux because it uses the Linux syscall ABI.

## How it works

The [Hello World example](examples/helloworld.rs) aliases this crate as
`std` so the code that prints a greeting looks familiar.

```rust
use x86_64_linux_nolibc as std;
use std::println;

fn main() -> Result<(), i32> {
    println!("Hello World!");
    Ok(())
}
```

The rest of the example supplies what normally runs around `main`.
[`rcrt1`](https://crates.io/crates/rcrt1) defines the `_start` entry point
and applies relocations. The example calls `main`, converts its result to
an exit status with `Termination::report`, and calls `process::exit`.
It also defines a panic handler.

## Examples

Run any example with `cargo run --example <name>`.

| Example | Behavior | Exit status |
| --- | --- | --- |
| [helloworld](examples/helloworld.rs) | Prints `Hello World!` with `println!` | 0 |
| [raw_helloworld](examples/raw_helloworld.rs) | Writes the same bytes to file descriptor 1 with `io::write` | 0 |
| [raw_error](examples/raw_error.rs) | Returns a nonzero status without printing | 1 |
| [panic](examples/panic.rs) | Prints the panic message to stderr | 255 |

## Start a standalone binary

From this checkout, create a project that uses the published crate.

```sh
cargo new --bin ../hello-nolibc
cp examples/helloworld.rs ../hello-nolibc/src/main.rs
cp build.rs rust-toolchain.toml ../hello-nolibc/
mkdir -p ../hello-nolibc/.cargo
cp .cargo/config.toml ../hello-nolibc/.cargo/
cd ../hello-nolibc
cargo add x86_64-linux-nolibc@0.2 rcrt1@2.6
cargo run
```

The binary needs its own [Cargo configuration](.cargo/config.toml) and
[build script](build.rs). Cargo invokes GCC as the linker, skips the usual
C startup files with `-nostartfiles`, and builds a static position-independent
executable with `-static-pie`.

## License

[Apache-2.0](LICENSE)
