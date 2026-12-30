// SPDX-License-Identifier: Apache-2.0

fn main() {
    // Host-side unit tests use the normal Linux startup files.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("none") {
        return;
    }

    println!("cargo:rustc-link-arg=-nostartfiles");
    println!("cargo:rustc-link-arg=-static-pie");
}
