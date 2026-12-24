#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(x_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use alloc::{ boxed::Box, vec::Vec };
use bootloader::{ BootInfo, entry_point };
use core::panic::PanicInfo;
use x86_64::VirtAddr;
use x_os::{ allocator, memory };

entry_point!(main);

fn main(boot_info: &'static BootInfo) -> ! {
    x_os::init();
    let offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { memory::init(offset) };
    let mut frames = unsafe { memory::BootInfoFrameAllocator::init(&boot_info.memory_map) };
    allocator::init_heap(&mut mapper, &mut frames).expect("heap init failed");

    test_main();
    x_os::hlt_loop();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    x_os::test_panic_handler(info)
}

#[test_case]
fn simple_allocation() {
    let a = Box::new(41);
    let b = Box::new(13);
    assert_eq!(*a, 41);
    assert_eq!(*b, 13);
}

#[test_case]
fn large_vec() {
    let n: u64 = 1000;
    let mut v = Vec::new();
    for i in 0..n {
        v.push(i);
    }
    assert_eq!(v.iter().sum::<u64>(), ((n - 1) * n) / 2);
}

#[test_case]
fn many_boxes() {
    for i in 0..allocator::HEAP_SIZE {
        let x = Box::new(i);
        assert_eq!(*x, i);
    }
}
