fn sum<const N: usize>(values: [u32; N]) -> u32 {
    let mut total = 0;
    let mut i = 0;
    while i < N {
        total += values[i];
        i += 1;
    }
    total
}
fn main() { println!("{}", sum([1u32, 2, 3, 4])); }
