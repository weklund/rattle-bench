fn main() {
    let values = [1u32, 2, 3, 4, 5];
    let total = values.iter().filter(|n| **n % 2 == 1).map(|n| n * 2).fold(0u32, |acc, n| acc + n);
    println!("{}", total);
}
