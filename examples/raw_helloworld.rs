#![no_std]
#![no_main]

use x86_64_linux_nolibc::io::write;
use x86_64_linux_nolibc::process::exit;

mod startup;

extern "C" fn run() -> ! {
    exit(main())
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    exit(255)
}

fn main() -> i32 {
    let out = b"Hello World!\n";
    let _ = write(1, out.as_ptr(), out.len());
    0
}
