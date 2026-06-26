use crate::alloc::Layout;
use crate::sys::pal::abi;

#[inline]
pub unsafe fn alloc(layout: Layout) -> *mut u8 {
    unsafe { abi::__dysnomia_pal_v1_alloc(layout.size() as u64, layout.align() as u64) }
}

#[inline]
pub unsafe fn dealloc(ptr: *mut u8, layout: Layout) {
    unsafe { abi::__dysnomia_pal_v1_dealloc(ptr, layout.size() as u64, layout.align() as u64) }
}

#[inline]
pub unsafe fn realloc(ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
    unsafe { super::realloc_fallback(ptr, layout, new_size) }
}
