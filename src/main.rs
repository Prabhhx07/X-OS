#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(x_os::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use x_os::println;
use bootloader::{ BootInfo, entry_point };

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    use x86_64::{ VirtAddr, structures::paging::Translate };

    println!("Hello World{}", "!");
    x_os::init();

    let offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mapper = unsafe { x_os::memory::init(offset) };

    let addresses = [
        0xb8000,
        kernel_main as *const () as u64,
        boot_info.physical_memory_offset,
        0xdeadbeef,
    ];

    for address in addresses {
        let virt = VirtAddr::new(address);
        println!("{:?} -> {:?}", virt, mapper.translate_addr(virt));
    }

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
