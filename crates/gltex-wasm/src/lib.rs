#![no_std]

extern crate alloc;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::slice;
use core::str;
use core::sync::atomic::{AtomicUsize, Ordering};
use gltex_core::error::{AddonHint, ErrorCode, ParseError};

const HEAP_SIZE: usize = 1024 * 1024; // 1MB
static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];
static HEAP_POS: AtomicUsize = AtomicUsize::new(0);

struct BumpAllocator;

unsafe impl GlobalAlloc for BumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let align = layout.align();
        let size = layout.size();

        let mut pos = HEAP_POS.load(Ordering::Relaxed);
        let rem = pos % align;
        if rem != 0 {
            pos += align - rem;
        }

        if pos + size > HEAP_SIZE {
            return core::ptr::null_mut();
        }

        HEAP_POS.store(pos + size, Ordering::Relaxed);

        #[allow(static_mut_refs)]
        HEAP.as_mut_ptr().add(pos)
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // No-op
    }
}

#[global_allocator]
static ALLOCATOR: BumpAllocator = BumpAllocator;

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

static mut OUTPUT_PTR: *const u8 = core::ptr::null();
static mut OUTPUT_LEN: usize = 0;

#[no_mangle]
pub extern "C" fn gltex_alloc(len: usize) -> *mut u8 {
    // Reset heap on new parse cycle
    HEAP_POS.store(0, Ordering::Relaxed);

    if len > HEAP_SIZE {
        return core::ptr::null_mut();
    }
    HEAP_POS.store(len, Ordering::Relaxed);

    unsafe {
        #[allow(static_mut_refs)]
        HEAP.as_mut_ptr()
    }
}

#[no_mangle]
pub unsafe extern "C" fn gltex_dealloc(_ptr: *mut u8, _cap: usize) {
    // No-op
}

#[no_mangle]
pub unsafe extern "C" fn gltex_parse(ptr: *const u8, len: usize) -> *const u8 {
    let input = slice::from_raw_parts(ptr, len);
    let mut out = Vec::new();

    match str::from_utf8(input) {
        Ok(s) => match gltex_core::parse(s) {
            Ok(node) => {
                gltex_core::ir::encode_ir(&node, &mut out);
            }
            Err(e) => {
                encode_parse_error(&mut out, e);
            }
        },
        Err(e) => {
            encode_error(&mut out, ErrorCode::InvalidUtf8, e.valid_up_to());
        }
    }

    OUTPUT_PTR = out.as_ptr();
    OUTPUT_LEN = out.len();

    core::mem::forget(out);
    OUTPUT_PTR
}

#[no_mangle]
pub unsafe extern "C" fn gltex_get_output_len() -> usize {
    OUTPUT_LEN
}

fn encode_parse_error(out: &mut Vec<u8>, error: ParseError) {
    if error.addon_hint != AddonHint::None {
        out.push(gltex_core::ir::opcodes::ERROR_WITH_HINT);
        out.push(error.code as u8);
        out.push(error.addon_hint as u8);
    } else {
        out.push(gltex_core::ir::opcodes::ERROR);
        out.push(error.code as u8);
    }

    out.extend_from_slice(&(error.position as u32).to_le_bytes());
}

fn encode_error(out: &mut Vec<u8>, code: ErrorCode, position: usize) {
    out.push(gltex_core::ir::opcodes::ERROR);
    out.push(code as u8);
    out.extend_from_slice(&(position as u32).to_le_bytes());
}
