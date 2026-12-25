//! Work run on a thread of its own, its answer brought back to the window as a message.

use iced::Task;
use iced::futures::channel::mpsc;

use crate::app::Message;

/// Runs `work` on a thread of its own and brings its answer back as a message.
pub(crate) fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) -> Message + Send + 'static,
) -> Task<Message> {
    iced_runtime::task::blocking(move |mut out: mpsc::Sender<Message>| {
        let answer = done(work());
        let _ = iced::futures::executor::block_on(iced::futures::SinkExt::send(&mut out, answer));
    })
}
