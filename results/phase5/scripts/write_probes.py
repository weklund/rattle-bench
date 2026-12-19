#!/usr/bin/env python3
"""Write the 24 Experiment K probes for rustc, Rattle dialect, and native Rattle."""

from pathlib import Path

ROOT = Path("/workspace/results/phase5/probes")

# Each probe is (id, slug, rust_source, native_source or None, expected stdout).
# Native None means the harness records "no native equivalent attempted" only when
# the source itself is omitted; every probe here has a native candidate so the
# compile result distinguishes a missing construct from a dialect-only gap.

PROBES = []


def add(pid, slug, rust, native, expect, args=None):
    PROBES.append(
        {
            "id": pid,
            "slug": slug,
            "rust": rust.strip() + "\n",
            "native": None if native is None else native.strip() + "\n",
            "expect": expect,
            "args": args or [],
        }
    )


add(
    "01",
    "generics",
    r'''
fn identity<T>(value: T) -> T { value }
fn main() {
    println!("{}", identity(7u32) + identity(5u32));
}
''',
    r'''
#![targets("x86_64-linux")]
fn identity<T>(value: T) -> T { value }
#[unconfined]
fn main() {
    println!("{}", identity(7u32).wrapping_add(identity(5u32)));
}
''',
    "12\n",
)

add(
    "02",
    "traits",
    r'''
trait Scale { fn scale(&self, n: u32) -> u32; }
struct Num(u32);
impl Scale for Num { fn scale(&self, n: u32) -> u32 { self.0 * n } }
fn apply(item: &impl Scale) -> u32 { item.scale(3) }
fn main() { println!("{}", apply(&Num(4))); }
''',
    r'''
#![targets("x86_64-linux")]
trait Scale { fn scale(&self, n: u32) -> u32; }
struct Num(u32);
impl Scale for Num { fn scale(&self, n: u32) -> u32 { self.0.wrapping_mul(n) } }
fn apply(item: &impl Scale) -> u32 { item.scale(3) }
#[unconfined]
fn main() { println!("{}", apply(&Num(4))); }
''',
    "12\n",
)

add(
    "03",
    "dyn_dispatch",
    r'''
trait Speak { fn speak(&self) -> u32; }
struct A;
struct B;
impl Speak for A { fn speak(&self) -> u32 { 2 } }
impl Speak for B { fn speak(&self) -> u32 { 5 } }
fn call(item: &dyn Speak) -> u32 { item.speak() }
fn main() {
    let boxed: Box<dyn Speak> = Box::new(B);
    println!("{}", call(&A) + boxed.speak());
}
''',
    r'''
#![targets("x86_64-linux")]
trait Speak: Drop { fn speak(&self) -> u32; }
#[derive(Drop)]
struct A;
#[derive(Drop)]
struct B;
impl Speak for A { fn speak(&self) -> u32 { 2 } }
impl Speak for B { fn speak(&self) -> u32 { 5 } }
fn call(item: &dyn Speak) -> u32 { item.speak() }
#[unconfined]
fn main() {
    let boxed: Box<dyn Speak> = Box::new(B);
    println!("{}", call(&A).wrapping_add(boxed.speak()));
}
''',
    "7\n",
)

add(
    "04",
    "associated_types",
    r'''
trait Produce { type Item; fn produce(&self) -> Self::Item; }
struct Factory;
impl Produce for Factory {
    type Item = u32;
    fn produce(&self) -> Self::Item { 9 }
}
fn main() { println!("{}", Factory.produce()); }
''',
    r'''
#![targets("x86_64-linux")]
trait Produce { type Item; fn produce(&self) -> Self::Item; }
struct Factory;
impl Produce for Factory {
    type Item = u32;
    fn produce(&self) -> Self::Item { 9 }
}
#[unconfined]
fn main() { println!("{}", Factory.produce()); }
''',
    "9\n",
)

add(
    "05",
    "enums_match",
    r'''
enum Token { Num(u32), Word }
fn score(token: Token) -> u32 {
    match token {
        Token::Num(n) => n,
        Token::Word => 1,
    }
}
fn main() { println!("{}", score(Token::Num(4)) + score(Token::Word)); }
''',
    r'''
#![targets("x86_64-linux")]
enum Token { Num(u32), Word }
fn score(token: Token) -> u32 {
    match token {
        Token::Num(n) => n,
        Token::Word => 1,
    }
}
#[unconfined]
fn main() { println!("{}", score(Token::Num(4)).wrapping_add(score(Token::Word))); }
''',
    "5\n",
)

add(
    "06",
    "closures",
    r'''
fn apply_fn<F: Fn(u32) -> u32>(f: F, x: u32) -> u32 { f(x) }
fn apply_mut<F: FnMut(u32) -> u32>(mut f: F, x: u32) -> u32 { f(x) }
fn main() {
    let base = 10u32;
    let add = |x| x + base;
    let mut total = 0u32;
    let mut bump = |x| { total += x; total };
    let owned = String::from("ab");
    let take = move || owned.len();
    println!("{} {} {}", apply_fn(add, 2), apply_mut(bump, 3), take());
}
''',
    r'''
#![targets("x86_64-linux")]
fn apply_fn<F: Fn(u32) -> u32 + Drop>(f: F, x: u32) -> u32 { f(x) }
fn apply_mut<F: FnMut(u32) -> u32 + Drop>(mut f: F, x: u32) -> u32 { f(x) }
#[unconfined]
fn main() {
    let base = 10u32;
    let add = |x: u32| x.wrapping_add(base);
    let mut total = 0u32;
    let mut bump = |x: u32| { total = total.wrapping_add(x); total };
    let owned = String::from("ab");
    let take = move || owned.len();
    println!("{} {} {}", apply_fn(add, 2), apply_mut(bump, 3), take());
}
''',
    "12 3 2\n",
)

add(
    "07",
    "lifetimes",
    r'''
fn first<'a>(left: &'a str, _right: &'a str) -> &'a str { left }
fn main() {
    let a = String::from("alpha");
    let b = String::from("beta");
    println!("{}", first(&a, &b));
}
''',
    r'''
#![targets("x86_64-linux")]
fn first<'a>(left: &'a str, _right: &'a str) -> &'a str { left }
#[unconfined]
fn main() {
    let a = String::from("alpha");
    let b = String::from("beta");
    println!("{}", first(&a, &b));
}
''',
    "alpha\n",
)

add(
    "08",
    "const_generics",
    r'''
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
''',
    r'''
#![targets("x86_64-linux")]
fn sum<const N: usize>(values: [u32; N]) -> u32 {
    let mut total = 0u32;
    let mut i = 0usize;
    while i < N {
        total = total.wrapping_add(values[i]);
        i = i.wrapping_add(1);
    }
    total
}
#[unconfined]
fn main() { println!("{}", sum([1u32, 2, 3, 4])); }
''',
    "10\n",
)

add(
    "09",
    "result_question",
    r'''
fn parse_pair(text: &str) -> Result<u32, &'static str> {
    let (a, b) = text.split_once(':').ok_or("missing")?;
    let left: u32 = a.parse().map_err(|_| "left")?;
    let right: u32 = b.parse().map_err(|_| "right")?;
    Ok(left + right)
}
fn run() -> Result<u32, &'static str> {
    let value = parse_pair("4:5")?;
    Ok(value)
}
fn main() {
    match run() {
        Ok(v) => println!("{}", v),
        Err(e) => println!("err {}", e),
    }
}
''',
    r'''
#![targets("x86_64-linux")]
fn parse_pair(text: &str) -> Result<u32, &'static str> {
    let (a, b) = text.split_once(':').ok_or("missing")?;
    let left: u32 = a.parse().map_err(|_| "left")?;
    let right: u32 = b.parse().map_err(|_| "right")?;
    Ok(left.wrapping_add(right))
}
fn run() -> Result<u32, &'static str> {
    let value = parse_pair("4:5")?;
    Ok(value)
}
#[unconfined]
fn main() {
    match run() {
        Ok(v) => println!("{}", v),
        Err(e) => println!("err {}", e),
    }
}
''',
    "9\n",
)

add(
    "10",
    "drop_order",
    r'''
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
''',
    r'''
#![targets("x86_64-linux")]
use std::sync::Mutex;
static LOG: Mutex<Vec<u32>> = Mutex::new(Vec::new());
struct Guard(u32);
impl Drop for Guard {
    fn drop(&mut self) { LOG.lock().push(self.0); }
}
#[unconfined]
fn main() {
    {
        let _a = Guard(1);
        let _b = Guard(2);
    }
    let log = LOG.lock();
    println!("{} {}", log[0], log[1]);
}
''',
    "2 1\n",
)

add(
    "11",
    "panic_catch",
    r'''
fn main() {
    let caught = std::panic::catch_unwind(|| {
        panic!("boom");
    });
    println!("{}", caught.is_err());
}
''',
    r'''
#![targets("x86_64-linux")]
#[unconfined]
fn main() {
    let caught = std::panic::catch_unwind(|| {
        panic!("boom");
    });
    println!("{}", caught.is_err());
}
''',
    "true\n",
)

add(
    "12",
    "smart_pointers",
    r'''
use std::cell::RefCell;
use std::rc::Rc;
fn main() {
    let boxed = Box::new(4u32);
    let shared = Rc::new(RefCell::new(3u32));
    *shared.borrow_mut() += 2;
    let again = Rc::clone(&shared);
    println!("{} {} {}", boxed, shared.borrow(), Rc::strong_count(&again));
}
''',
    r'''
#![targets("x86_64-linux")]
use std::cell::RefCell;
use std::rc::Rc;
#[unconfined]
fn main() {
    let boxed = Box::new(4u32);
    let shared = Rc::new(RefCell::new(3u32));
    {
        let mut slot = shared.borrow_mut();
        *slot = slot.wrapping_add(2);
    }
    let again = Rc::clone(&shared);
    println!("{} {} {}", boxed, shared.borrow(), Rc::strong_count(&again));
}
''',
    "4 5 2\n",
)

add(
    "13",
    "thread_mutex",
    r'''
use std::sync::{Arc, Mutex};
use std::thread;
fn main() {
    let counter = Arc::new(Mutex::new(0u32));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut guard = counter.lock().unwrap();
            *guard += 1;
        }));
    }
    for handle in handles { handle.join().unwrap(); }
    println!("{}", *counter.lock().unwrap());
}
''',
    r'''
#![targets("x86_64-linux")]
use std::sync::{Arc, Mutex};
use std::thread;
#[unconfined]
fn main() {
    let counter = Arc::new(Mutex::new(0u32));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut guard = counter.lock();
            *guard = guard.wrapping_add(1);
        }));
    }
    for handle in handles { handle.join(); }
    println!("{}", *counter.lock());
}
''',
    "4\n",
)

add(
    "14",
    "mpsc",
    r'''
use std::sync::mpsc;
use std::thread;
fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { tx.send(11u32).unwrap(); }).join().unwrap();
    println!("{}", rx.recv().unwrap());
}
''',
    r'''
#![targets("x86_64-linux")]
use std::lang::rust::sync::mpsc;
use std::thread;
#[unconfined]
fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { tx.send(11u32).unwrap(); }).join();
    println!("{}", rx.recv().unwrap());
}
''',
    "11\n",
)

add(
    "15",
    "atomic",
    r'''
use std::sync::atomic::{AtomicU64, Ordering};
fn main() {
    let value = AtomicU64::new(1);
    value.fetch_add(4, Ordering::SeqCst);
    println!("{}", value.load(Ordering::SeqCst));
}
''',
    r'''
#![targets("x86_64-linux")]
use std::sync::atomic::{AtomicU64, Ordering};
#[unconfined]
fn main() {
    let value = AtomicU64::new(1);
    value.fetch_add(4, Ordering::SeqCst);
    println!("{}", value.load(Ordering::SeqCst));
}
''',
    "5\n",
)

add(
    "16",
    "async_await",
    r'''
use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

fn finish(mut future: Pin<&mut dyn Future<Output = u32>>) -> u32 {
    loop {
        if let Poll::Ready(it) = future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            return it;
        }
    }
}

async fn add(a: u32, b: u32) -> u32 { a + b }

fn main() {
    println!("{}", finish(pin!(add(2, 3))));
}
''',
    r'''
#![targets("x86_64-linux")]
use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};

fn finish(mut future: Pin<&mut dyn Future<Output = u32>>) -> u32 {
    loop {
        if let Poll::Ready(it) = future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            return it;
        }
    }
}

async fn add(a: u32, b: u32) -> u32 { a.wrapping_add(b) }

#[unconfined]
fn main() {
    println!("{}", finish(pin!(add(2, 3))));
}
''',
    "5\n",
)

add(
    "17",
    "macro_rules",
    r'''
macro_rules! twice {
    ($x:expr) => { $x + $x };
}
fn main() { println!("{}", twice!(6u32)); }
''',
    r'''
#![targets("x86_64-linux")]
macro_rules! twice {
    ($x:expr) => { $x.wrapping_add($x) };
}
#[unconfined]
fn main() { println!("{}", twice!(6u32)); }
''',
    "12\n",
)

add(
    "18",
    "derive",
    r'''
#[derive(Debug, Clone, PartialEq)]
struct Point { x: u32, y: u32 }
fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone();
    println!("{:?} {}", a, a == b);
}
''',
    r'''
#![targets("x86_64-linux")]
#[derive(Debug, Clone, PartialEq, Drop)]
struct Point { x: u32, y: u32 }
#[unconfined]
fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone();
    println!("{:?} {}", a, a == b);
}
''',
    "Point { x: 1, y: 2 } true\n",
)

add(
    "19",
    "ffi_strlen",
    r'''
use std::ffi::CString;
use std::os::raw::c_char;
unsafe extern "C" { fn strlen(text: *const c_char) -> usize; }
fn main() {
    let text = CString::new("rattle").unwrap();
    let n = unsafe { strlen(text.as_ptr()) };
    println!("{}", n);
}
''',
    r'''
#![targets("x86_64-linux")]
use std::ffi::CString;
unsafe extern "C" { fn strlen(text: *const core::ffi::c_char) -> usize; }
// Native and dialect builds of a foreign call need an image; the harness records the plain build.
#[unconfined]
fn main() {
    let text = CString::new("rattle").unwrap();
    let n = unsafe { strlen(text.as_ptr()) };
    println!("{}", n);
}
''',
    "6\n",
)

add(
    "20",
    "unsafe_ptr",
    r'''
fn main() {
    let mut value = 7u32;
    let ptr = &mut value as *mut u32;
    unsafe { *ptr += 5; }
    println!("{}", value);
}
''',
    r'''
#![targets("x86_64-linux")]
#[unconfined]
fn main() {
    let mut value = 7u32;
    let ptr = &mut value as *mut u32;
    unsafe { *ptr = (*ptr).wrapping_add(5); }
    println!("{}", value);
}
''',
    "12\n",
)

add(
    "21",
    "maps_sets",
    r'''
use std::collections::{BTreeMap, HashMap, HashSet};
fn main() {
    let mut hash = HashMap::new();
    hash.insert("a", 2u32);
    hash.insert("b", 3u32);
    let mut tree = BTreeMap::new();
    tree.insert(2u32, "b");
    tree.insert(1u32, "a");
    let mut set = HashSet::new();
    set.insert(4u32);
    set.insert(4u32);
    let tree_keys: Vec<u32> = tree.keys().copied().collect();
    println!("{} {} {} {:?}", hash["a"] + hash["b"], set.len(), tree_keys[0], tree_keys);
}
''',
    r'''
#![targets("x86_64-linux")]
use std::collections::{BTreeMap, HashMap, HashSet};
#[unconfined]
fn main() {
    let mut hash = HashMap::new();
    hash.insert("a", 2u32);
    hash.insert("b", 3u32);
    let mut tree = BTreeMap::new();
    tree.insert(2u32, "b");
    tree.insert(1u32, "a");
    let mut set = HashSet::new();
    set.insert(4u32);
    set.insert(4u32);
    let tree_keys: Vec<u32> = tree.keys().copied().collect();
    let sum = hash.get("a").copied().unwrap_or(0).wrapping_add(hash.get("b").copied().unwrap_or(0));
    println!("{} {} {} {:?}", sum, set.len(), tree_keys[0], tree_keys);
}
''',
    "5 1 1 [1, 2]\n",
)

add(
    "22",
    "iterators",
    r'''
fn main() {
    let values = [1u32, 2, 3, 4, 5];
    let total = values.iter().filter(|n| **n % 2 == 1).map(|n| n * 2).fold(0u32, |acc, n| acc + n);
    println!("{}", total);
}
''',
    r'''
#![targets("x86_64-linux")]
#[unconfined]
fn main() {
    let values = [1u32, 2, 3, 4, 5];
    let total = values.iter().filter(|n| **n % 2 == 1).map(|n| n.wrapping_mul(2)).fold(0u32, |acc, n| acc.wrapping_add(n));
    println!("{}", total);
}
''',
    "18\n",
)

add(
    "23",
    "fs_args",
    r'''
use std::env;
use std::fs;
fn main() {
    let args: Vec<String> = env::args().collect();
    let path = &args[1];
    fs::write(path, "payload").unwrap();
    let text = fs::read_to_string(path).unwrap();
    println!("{} {}", args.len() - 1, text);
}
''',
    r'''
#![targets("x86_64-linux")]
use std::env;
use std::fs;
#[unconfined]
fn main() {
    let args: Vec<String> = env::args().collect();
    let path = &args[1];
    fs::write(path, "payload").unwrap();
    let text = fs::read_to_string(path).unwrap();
    println!("{} {}", args.len().wrapping_sub(1), text);
}
''',
    "1 payload\n",
    args=["FILE"],
)

add(
    "24",
    "tcp_and_test",
    r'''
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

#[test]
fn adds() { assert_eq!(2 + 2, 4); }

fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4];
        stream.read_exact(&mut buf).unwrap();
        stream.write_all(&buf).unwrap();
    });
    let mut client = TcpStream::connect(addr).unwrap();
    client.write_all(b"ping").unwrap();
    let mut buf = [0u8; 4];
    client.read_exact(&mut buf).unwrap();
    server.join().unwrap();
    println!("{}", std::str::from_utf8(&buf).unwrap());
}
''',
    r'''
#![targets("x86_64-linux")]
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

#[test]
fn adds() { assert!(2u32.wrapping_add(2) == 4); }

#[unconfined]
fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4];
        stream.read_exact(&mut buf).unwrap();
        stream.write_all(&buf).unwrap();
    });
    let mut client = TcpStream::connect(addr).unwrap();
    client.write_all(b"ping").unwrap();
    let mut buf = [0u8; 4];
    client.read_exact(&mut buf).unwrap();
    server.join();
    println!("{}", std::str::from_utf8(&buf).unwrap());
}
''',
    "ping\n",
)

NEGATIVES = {
    "07_use_after_move.rs": '''
fn main() {
    let text = String::from("moved");
    let _taken = text;
    println!("{}", text);
}
''',
    "07_alias_mut.rs": '''
fn main() {
    let mut value = 1u32;
    let a = &mut value;
    let b = &mut value;
    *a += 1;
    *b += 1;
    println!("{}", value);
}
''',
    "05_non_exhaustive.rs": '''
enum Token { Num(u32), Word }
fn score(token: Token) -> u32 {
    match token {
        Token::Num(n) => n,
    }
}
fn main() { println!("{}", score(Token::Word)); }
''',
    "07_use_after_move.rt": '''
#![targets("x86_64-linux")]
#[unconfined]
fn main() {
    let text = String::from("moved");
    let _taken = text;
    println!("{}", text);
}
''',
    "07_alias_mut.rt": '''
#![targets("x86_64-linux")]
#[unconfined]
fn main() {
    let mut value = 1u32;
    let a = &mut value;
    let b = &mut value;
    *a = a.wrapping_add(1);
    *b = b.wrapping_add(1);
    println!("{}", value);
}
''',
    "05_non_exhaustive.rt": '''
#![targets("x86_64-linux")]
enum Token { Num(u32), Word }
fn score(token: Token) -> u32 {
    match token {
        Token::Num(n) => n,
    }
}
#[unconfined]
fn main() { println!("{}", score(Token::Word)); }
''',
}


def main():
    for folder in ("rust", "dialect", "native", "negative"):
        (ROOT / folder).mkdir(parents=True, exist_ok=True)
    manifest = []
    for probe in PROBES:
        name = f"{probe['id']}_{probe['slug']}"
        (ROOT / "rust" / f"{name}.rs").write_text(probe["rust"])
        (ROOT / "dialect" / f"{name}.rs").write_text(probe["rust"])
        if probe["native"] is not None:
            (ROOT / "native" / f"{name}.rt").write_text(probe["native"])
        manifest.append(
            {
                "id": probe["id"],
                "slug": probe["slug"],
                "expect": probe["expect"],
                "args": probe["args"],
                "native": probe["native"] is not None,
            }
        )
    for name, source in NEGATIVES.items():
        (ROOT / "negative" / name).write_text(source.strip() + "\n")
    import json
    (ROOT / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"wrote {len(PROBES)} probes")


if __name__ == "__main__":
    main()
