// Parse the same expressions, with the text written into one reserved buffer.
fn push_u32(buf: &mut Vec<u8>, mut n: u32) {
    let mut tmp = [0u8; 10];
    let mut len = 0usize;
    if n == 0 {
        buf.push(b'0');
        return;
    }
    while n > 0 {
        tmp[len] = b'0' + (n % 10) as u8;
        len += 1;
        n /= 10;
    }
    while len > 0 {
        len -= 1;
        buf.push(tmp[len]);
    }
}

fn main() {
    let mut text = Vec::with_capacity(1 << 20);
    for i in 0..20000u32 {
        if i > 0 {
            text.push(b' ');
        }
        push_u32(&mut text, i % 97);
        text.push(b'+');
        push_u32(&mut text, (i * 3) % 89);
        text.push(b'*');
        push_u32(&mut text, (i * 7) % 83);
    }
    let start = std::time::Instant::now();
    let mut total = 0i64;
    let mut i = 0usize;
    while i < text.len() {
        let mut nums = [0i64; 3];
        let mut n = 0usize;
        let mut cur = 0i64;
        let mut in_num = false;
        while i < text.len() && text[i] != b' ' {
            let b = text[i];
            if b >= b'0' && b <= b'9' {
                cur = cur * 10 + (b - b'0') as i64;
                in_num = true;
            } else if in_num {
                nums[n] = cur;
                n += 1;
                cur = 0;
                in_num = false;
            }
            i += 1;
        }
        if in_num {
            nums[n] = cur;
        }
        total = total.wrapping_add(nums[0] + nums[1] * nums[2]);
        i += 1;
    }
    let ns = start.elapsed().as_nanos();
    println!("{total} {ns}");
}
