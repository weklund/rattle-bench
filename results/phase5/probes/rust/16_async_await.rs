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
