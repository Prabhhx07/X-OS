#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(x_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use x_os::println;
use bootloader::{ BootInfo, entry_point };
extern crate alloc;
use alloc::{ boxed::Box, vec::Vec };
entry_point!(kernel_main);

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    use x86_64::VirtAddr;

    println!("Hello World{}", "!");
    x_os::init();

    let offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { x_os::memory::init(offset) };
    let mut frame_allocator = unsafe {
        x_os::memory::BootInfoFrameAllocator::init(&boot_info.memory_map)
    };

    x_os::allocator::init_heap(&mut mapper, &mut frame_allocator).expect("heap init failed");

    let number = Box::new(41);
    println!("boxed value {} at {:p}", number, number);

    let mut list = Vec::new();
    for i in 0..500 {
        list.push(i);
    }
    println!("sum of vector: {}", list.iter().sum::<u64>());

    #[cfg(test)]
    test_main();

    println!("It did not crash!");
    x_os::hlt_loop();
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    x_os::hlt_loop();
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    x_os::test_panic_handler(info)
}

#[test_case]
fn trivial_assertion() {
    assert_eq!(1, 1);
}
