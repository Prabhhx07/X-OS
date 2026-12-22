#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(x_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use x_os::println;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");
    x_os::init();

    #[cfg(not(test))]
    stack_overflow();

    #[cfg(test)]
    test_main();

    println!("It did not crash!");
    loop {
    }
}

#[cfg(not(test))]
#[allow(unconditional_recursion)]
fn stack_overflow() {
    stack_overflow();
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {
    }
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
