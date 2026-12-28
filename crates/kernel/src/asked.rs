//! An ask of a thread that reads files off the main thread, and its answer,
//! which the main thread takes as it wakes: dropped, the ask is taken back.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};

/// What an ask waits for: dropped, the ask is taken back.
#[derive(Debug)]
pub struct Asked<T> {
    answer: mpsc::Receiver<T>,
    cancelled: Arc<AtomicBool>,
}

/// What a thread answers an ask with.
#[derive(Debug)]
pub(crate) struct Answer<T> {
    sender: mpsc::Sender<T>,
    cancelled: Arc<AtomicBool>,
}

/// An ask, and what answers it.
pub(crate) fn asked<T>() -> (Asked<T>, Answer<T>) {
    let (sender, answer) = mpsc::channel();
    let cancelled = Arc::new(AtomicBool::new(false));
    let kept = Arc::clone(&cancelled);
    let asked = Asked { answer, cancelled };
    let answer = Answer {
        sender,
        cancelled: kept,
    };
    (asked, answer)
}

impl<T: Default> Asked<T> {
    /// The answer, once it is there; none while it is not. Of a thread that
    /// broke, an empty one.
    pub fn take(&self) -> Option<T> {
        match self.answer.try_recv() {
            Ok(answer) => Some(answer),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(T::default()),
        }
    }
}

impl<T> Drop for Asked<T> {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

impl<T> Answer<T> {
    /// Whether the ask was taken back, and needs no answer.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    /// Answers with `answer`, or with what comes in the place of the one
    /// before; whether the ask waits for it still.
    pub fn give(&self, answer: T) -> bool {
        self.sender.send(answer).is_ok()
    }
}
