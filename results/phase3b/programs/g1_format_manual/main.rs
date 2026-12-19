// Same text as parse, built without format! or heap growth beyond one reserve.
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
    let start = std::time::Instant::now();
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
    let ns = start.elapsed().as_nanos();
    println!("{} {ns}", text.len());
}
