// Same allocation churn as g1_alloc, with a bump allocator instead of the system allocator.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

const ARENA: usize = 256 << 20;
static mut BUF: [u8; ARENA] = [0; ARENA];
static OFFSET: AtomicUsize = AtomicUsize::new(0);

struct Bump;

unsafe impl GlobalAlloc for Bump {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let align = layout.align();
        let size = layout.size();
        loop {
            let cur = OFFSET.load(Ordering::Relaxed);
            let aligned = (cur + align - 1) & !(align - 1);
            let next = aligned.saturating_add(size);
            if next > ARENA {
                return System.alloc(layout);
            }
            if OFFSET
                .compare_exchange(cur, next, Ordering::SeqCst, Ordering::Relaxed)
                .is_ok()
            {
                return BUF.as_mut_ptr().add(aligned);
            }
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let start = BUF.as_ptr() as usize;
        let addr = ptr as usize;
        if addr < start || addr >= start + ARENA {
            System.dealloc(ptr, layout);
        }
    }
}

#[global_allocator]
static ALLOC: Bump = Bump;

fn main() {
    let start = std::time::Instant::now();
    let mut checksum = 0u64;
    let mut i = 0u64;
    while i < 4_000_000 {
        let mut v = Vec::with_capacity(4);
        v.push(i);
        v.push(i.wrapping_mul(3));
        v.push(i.wrapping_add(7));
        checksum = checksum.wrapping_add(v[0] ^ v[1] ^ v[2]);
        i += 1;
    }
    let ns = start.elapsed().as_nanos();
    println!("{checksum} {ns}");
}
