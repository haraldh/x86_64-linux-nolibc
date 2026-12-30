#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec;
use x86_64_linux_nolibc as std;

use std::allocator::MmapAllocator;
use std::println;
use std::process::{exit, Termination};

#[global_allocator]
static HEAP: MmapAllocator = MmapAllocator;

rcrt1::x86_64_linux_startup!(
    fn _start() -> ! {
        exit(main().report().to_i32())
    }
);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    exit(255)
}

fn main() -> Result<(), i32> {
    let mut numbers = vec![1, 2, 3];
    numbers.extend([4, 5]);
    println!("{:?}", numbers);
    Ok(())
}
