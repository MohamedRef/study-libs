//! Host-neutral document dialog states. The app owns permissions, providers,
//! copies and the Android, desktop or browser adapter. Also slow work off
//! the UI thread ([`off_thread`], [`detach`]).

mod background;

pub use background::{OffThread, detach, off_thread};

use std::future::Future;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentState {
    Busy,
    Failed,
    Cancelled,
    Saved(Option<String>),
    Opened { name: String, path: String },
}

impl DocumentState {
    /// Status protocol used by the Android document activity.
    pub fn from_android_status(code: i32, name: Option<String>, path: Option<String>) -> Self {
        match (code, path) {
            (0 | 4, _) => Self::Cancelled,
            (1, _) => Self::Busy,
            (3, _) => Self::Saved(name),
            (5, Some(path)) => Self::Opened {
                name: name.unwrap_or_default(),
                path,
            },
            _ => Self::Failed,
        }
    }
}

/// Poll using the host's timer. Callers own the lifecycle of the resulting future.
pub async fn finish_document_dialog<F: Future<Output = ()>>(
    mut state: impl FnMut() -> DocumentState,
    mut sleep: impl FnMut(Duration) -> F,
) -> DocumentState {
    loop {
        match state() {
            DocumentState::Busy => sleep(Duration::from_millis(300)).await,
            done => return done,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::future::ready;
    use std::task::{Context, Poll, Waker};

    #[test]
    fn a_busy_document_polls_until_cancelled() {
        let mut statuses = [
            DocumentState::Busy,
            DocumentState::Busy,
            DocumentState::Cancelled,
        ]
        .into_iter();
        let delays = Cell::new(0);
        let mut result = std::pin::pin!(finish_document_dialog(
            || statuses.next().unwrap(),
            |delay| {
                assert_eq!(delay, Duration::from_millis(300));
                delays.set(delays.get() + 1);
                ready(())
            }
        ));
        assert_eq!(
            result
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop())),
            Poll::Ready(DocumentState::Cancelled)
        );
        assert_eq!(delays.get(), 2);
    }

    #[test]
    fn only_a_completed_open_with_a_cache_copy_is_usable() {
        let path = "/cache/import.zip".to_owned();
        assert_eq!(
            DocumentState::from_android_status(5, None, None),
            DocumentState::Failed
        );
        assert_eq!(
            DocumentState::from_android_status(5, None, Some(path.clone())),
            DocumentState::Opened {
                name: String::new(),
                path
            }
        );
        assert_eq!(
            DocumentState::from_android_status(3, None, None),
            DocumentState::Saved(None)
        );
    }
}
