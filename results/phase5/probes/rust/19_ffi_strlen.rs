use std::ffi::CString;
use std::os::raw::c_char;
unsafe extern "C" { fn strlen(text: *const c_char) -> usize; }
fn main() {
    let text = CString::new("rattle").unwrap();
    let n = unsafe { strlen(text.as_ptr()) };
    println!("{}", n);
}
