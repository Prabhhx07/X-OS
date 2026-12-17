#![no_std]
#![no_main]

mod vga_buffer;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
    }
}

static HELLO: &[u8] = b"Hello World!";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut writer = vga_buffer::Writer::new_for_testing();
    writer.write_string("Hello ");
    writer.write_string("Wörld!\n");
    writer.write_string("Second line");
    loop {
    }
}
