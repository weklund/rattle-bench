// Same parse as g1_parse, with a bump allocator instead of the system allocator.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

const ARENA: usize = 16 << 20;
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
    let mut text = String::new();
    for i in 0..20000u32 {
        if i > 0 {
            text.push(' ');
        }
        text.push_str(&format!("{}+{}*{}", i % 97, (i * 3) % 89, (i * 7) % 83));
    }
    let start = std::time::Instant::now();
    let mut total = 0i64;
    for part in text.split_whitespace() {
        let mut nums = [0i64; 3];
        let mut n = 0usize;
        let mut cur = 0i64;
        let mut in_num = false;
        for b in part.bytes() {
            if b.is_ascii_digit() {
                cur = cur * 10 + (b - b'0') as i64;
                in_num = true;
            } else if in_num {
                nums[n] = cur;
                n += 1;
                cur = 0;
                in_num = false;
            }
        }
        if in_num {
            nums[n] = cur;
        }
        total = total.wrapping_add(nums[0] + nums[1] * nums[2]);
    }
    let ns = start.elapsed().as_nanos();
    println!("{total} {ns}");
}
