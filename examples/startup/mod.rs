// SPDX-License-Identifier: Apache-2.0

// rcrt1's startup macro uses the pre-stabilization naked function syntax.
#[unsafe(naked)]
#[unsafe(no_mangle)]
unsafe extern "C" fn _start() -> ! {
    // Pass the dynamic section, original Linux stack and entry function to
    // rcrt1. The kernel aligns rsp to 16 bytes, so use call for the C ABI.
    core::arch::naked_asm!(
        "lea rdi, [rip + _DYNAMIC]",
        "mov rsi, rsp",
        "lea rdx, [rip + {run}]",
        "call {rcrt}",
        "ud2",
        run = sym super::run,
        rcrt = sym rcrt1::rcrt,
    )
}
