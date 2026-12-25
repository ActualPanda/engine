use std::pin::pin;
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Wake};

struct ThreadWaker {
    state: Mutex<bool>,
    ready: Condvar,
}

impl Wake for ThreadWaker {
    fn wake(self: std::sync::Arc<Self>) {
        let mut woken = self.state.lock().unwrap();
        *woken = true;
        self.ready.notify_one();
    }

    fn wake_by_ref(self: &std::sync::Arc<Self>) {
        let mut woken = self.state.lock().unwrap();
        *woken = true;
        self.ready.notify_one();
    }
}

pub fn block_on<F>(future: F) -> F::Output
where
    F: Future,
{
    let mut future = pin!(future);
    let thread_waker = Arc::new(ThreadWaker {
        state: Mutex::new(false),
        ready: Condvar::new(),
    });
    let waker = thread_waker.clone().into();
    let mut cx = Context::from_waker(&waker);

    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => {
                let mut woken = thread_waker.state.lock().unwrap();
                while !*woken {
                    woken = thread_waker.ready.wait(woken).unwrap();
                }
                *woken = false
            }
        }
    }
}
