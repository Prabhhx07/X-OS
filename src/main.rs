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
    use x86_64::{ VirtAddr, structures::paging::Page };

    println!("Hello World{}", "!");
    x_os::init();

    let offset = VirtAddr::new(boot_info.physical_memory_offset);
    let mut mapper = unsafe { x_os::memory::init(offset) };
    let mut frame_allocator = unsafe {
        x_os::memory::BootInfoFrameAllocator::init(&boot_info.memory_map)
    };

    let page = Page::containing_address(VirtAddr::new(0xdeadbeaf000));
    x_os::memory::map_to_vga(page, &mut mapper, &mut frame_allocator);

    let cells: *mut u16 = page.start_address().as_mut_ptr();
    for (i, byte) in b"NEW!".iter().enumerate() {
        let cell = 0x2f00 | (*byte as u16); // white on green
        unsafe {
            cells.add(80 * 10 + i).write_volatile(cell);
        }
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
