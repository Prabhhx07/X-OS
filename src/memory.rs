use x86_64::{
    VirtAddr,
    registers::control::Cr3,
    structures::paging::{ OffsetPageTable, PageTable },
};

pub unsafe fn init(offset: VirtAddr) -> OffsetPageTable<'static> {
    unsafe {
        let level_4_table = active_level_4_table(offset);
        OffsetPageTable::new(level_4_table, offset)
    }
}

unsafe fn active_level_4_table(offset: VirtAddr) -> &'static mut PageTable {
    let (frame, _) = Cr3::read();
    let virt = offset + frame.start_address().as_u64();
    let table: *mut PageTable = virt.as_mut_ptr();
    unsafe { &mut *table }
}
