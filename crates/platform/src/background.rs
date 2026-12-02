//! Slow work off the UI thread. A Dioxus app handles taps, timers and
//! redraws on one executor thread: a few seconds of decoding or hashing
//! there freezes every button on screen. These run the work on a thread of
//! its own and hand the result back to an `async` caller.
//!
//! wasm32 has no threads: there the work runs at once, in place.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Waker};

/// What the thread hands back: `Some(result)`, or `None` if it panicked.
struct Slot<T> {
    done: Option<Option<T>>,
    waker: Option<Waker>,
}

/// The result of [`off_thread`]: `Some(value)`, or `None` when the work
/// panicked. Dropping it does not stop the thread; its result is dropped.
pub struct OffThread<T> {
    slot: Arc<Mutex<Slot<T>>>,
}

impl<T> Future for OffThread<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
        match slot.done.take() {
            Some(result) => Poll::Ready(result),
            None => {
                slot.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Runs `work` on a new thread named `name`; the future resolves once it
/// is done. If no thread can be started, the work runs in place.
pub fn off_thread<T, F>(name: &str, work: F) -> OffThread<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let slot = Arc::new(Mutex::new(Slot {
        done: None,
        waker: None,
    }));
    let run = {
        let slot = Arc::clone(&slot);
        move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).ok();
            let mut slot = slot.lock().unwrap_or_else(PoisonError::into_inner);
            slot.done = Some(result);
            if let Some(waker) = slot.waker.take() {
                waker.wake();
            }
        }
    };
    spawn_or_run(name, run);
    OffThread { slot }
}

/// Runs `work` on a new thread named `name` and forgets it (or in place
/// where there are no threads).
pub fn detach(name: &str, work: impl FnOnce() + Send + 'static) {
    spawn_or_run(name, work);
}

fn spawn_or_run(name: &str, work: impl FnOnce() + Send + 'static) {
    if cfg!(target_arch = "wasm32") {
        work();
        return;
    }
    // `spawn` hands the closure back only through a panic, so a shared
    // cell keeps it for the in-place fallback.
    let cell = Arc::new(Mutex::new(Some(work)));
    let theirs = Arc::clone(&cell);
    let spawned = std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || {
            let work = theirs.lock().unwrap_or_else(PoisonError::into_inner).take();
            if let Some(work) = work {
                work();
            }
        });
    if spawned.is_err() {
        let work = cell.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(work) = work {
            work();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::task::Wake;
    use std::time::Duration;

    /// Wakes a test that blocks on a channel.
    struct Ping(Mutex<mpsc::Sender<()>>);

    impl Wake for Ping {
        fn wake(self: Arc<Self>) {
            let _ = self.0.lock().unwrap().send(());
        }
    }

    fn block_on<T>(mut fut: OffThread<T>) -> Option<T> {
        let (tx, rx) = mpsc::channel();
        let waker = Waker::from(Arc::new(Ping(Mutex::new(tx))));
        let mut cx = Context::from_waker(&waker);
        loop {
            if let Poll::Ready(v) = Pin::new(&mut fut).poll(&mut cx) {
                return v;
            }
            rx.recv_timeout(Duration::from_secs(10)).expect("woken");
        }
    }

    #[test]
    fn the_caller_is_free_while_the_work_runs() {
        let (go, wait) = mpsc::channel::<()>();
        let mut fut = off_thread("test-slow", move || {
            wait.recv().unwrap();
            name_of_this_thread()
        });
        // Not done yet, and polling doesn't block the caller.
        let waker = Waker::noop();
        assert!(
            Pin::new(&mut fut)
                .poll(&mut Context::from_waker(waker))
                .is_pending()
        );
        go.send(()).unwrap();
        assert_eq!(block_on(fut).as_deref(), Some("test-slow"));
    }

    #[test]
    fn a_panic_resolves_to_none() {
        let fut = off_thread("test-panic", || -> u8 { panic!("boom") });
        assert_eq!(block_on(fut), None);
    }

    #[test]
    fn detached_work_runs_on_its_own_thread() {
        let (tx, rx) = mpsc::channel();
        detach("test-detach", move || {
            tx.send(name_of_this_thread()).unwrap()
        });
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(10)).unwrap(),
            "test-detach"
        );
    }

    fn name_of_this_thread() -> String {
        std::thread::current().name().unwrap_or_default().to_owned()
    }
}
