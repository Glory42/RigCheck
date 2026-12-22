//! The short confirmation bar for actions that otherwise change nothing
//! visible at the top of the window (ROADMAP Phase 10).

use std::time::Duration;

use iced::widget::{button, container, row, space, text};
use iced::{Center, Element, Fill, Task};

use crate::Message;
use crate::i18n::I18n;
use crate::style::{BOLD, Colors};

/// How long a notice stays up unless dismissed.
pub const SHOW_FOR: Duration = Duration::from_secs(4);

/// What the notice bar says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    Copied,
    FetchedCleared,
    ImagesCleared,
    KeyRemoved,
}

impl Notice {
    fn id(self) -> &'static str {
        match self {
            Notice::Copied => "notice-copied",
            Notice::FetchedCleared => "notice-fetched-cleared",
            Notice::ImagesCleared => "notice-images-cleared",
            Notice::KeyRemoved => "notice-key-removed",
        }
    }
}

/// The bar under the top bar: what happened and a way to close it early.
pub fn view(notice: Notice, i18n: &I18n, colors: Colors) -> Element<'static, Message> {
    let dismiss = button(text(i18n.t("notice-dismiss")).font(BOLD).size(12))
        .padding([5, 10])
        .style(colors.button(false))
        .on_press(Message::DismissNotice);
    container(
        row![
            text(i18n.t(notice.id())).font(BOLD).size(13),
            space::horizontal(),
            dismiss,
        ]
        .spacing(12)
        .align_y(Center),
    )
    .padding([8, 12])
    .width(Fill)
    .style(move |_| colors.boxed(colors.panel2))
    .into()
}

/// A one-shot timer: the notice with `serial` expires after [`SHOW_FOR`].
/// Replacing a notice bumps the serial, so an older timer can't dismiss a
/// newer notice. Tests drop the task unrun.
pub fn expire(serial: u64) -> Task<Message> {
    Task::perform(
        async move {
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                std::thread::sleep(SHOW_FOR);
                let _ = sender.send(serial);
            });
            receiver.await.unwrap_or(serial)
        },
        Message::ExpireNotice,
    )
}
