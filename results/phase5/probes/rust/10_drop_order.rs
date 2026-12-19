use std::sync::Mutex;
static LOG: Mutex<Vec<u32>> = Mutex::new(Vec::new());
struct Guard(u32);
impl Drop for Guard {
    fn drop(&mut self) { LOG.lock().unwrap().push(self.0); }
}
fn main() {
    {
        let _a = Guard(1);
        let _b = Guard(2);
    }
    let log = LOG.lock().unwrap();
    println!("{} {}", log[0], log[1]);
}
