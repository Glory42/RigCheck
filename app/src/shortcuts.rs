//! The keyboard-shortcut sheet (ROADMAP Phase 10): `?` opens it over any
//! page; Esc or CLOSE dismisses it.

use iced::widget::{button, center, column, container, stack, text};
use iced::{Color, Element, Fill};

use crate::Message;
use crate::i18n::I18n;
use crate::style::{BOLD, Colors};

/// Draws `page`, with the shortcut list over it while `open`.
pub fn wrap<'a>(
    page: Element<'a, Message>,
    open: bool,
    i18n: &I18n,
    colors: Colors,
) -> Element<'a, Message> {
    if !open {
        return page;
    }
    stack![page, overlay(i18n, colors)].into()
}

/// The dimmed backdrop and the card listing every shortcut.
fn overlay(i18n: &I18n, colors: Colors) -> Element<'static, Message> {
    let mut keys = column![].spacing(8);
    for id in [
        "about-keys-tabs",
        "about-keys-search",
        "about-keys-move",
        "about-keys-back",
        "about-keys-help",
    ] {
        keys = keys.push(text(i18n.t(id)).font(BOLD).size(12));
    }
    let close = button(text(i18n.t("shortcuts-close")).font(BOLD).size(12))
        .padding([6, 10])
        .style(colors.button(false))
        .on_press(Message::CloseShortcuts);
    let card = container(
        column![
            text(i18n.t("about-keyboard")).font(BOLD).size(20),
            keys,
            close
        ]
        .spacing(14),
    )
    .padding(18)
    .max_width(620)
    .style(move |_| colors.boxed(colors.panel));
    let backdrop = container(center(card))
        .width(Fill)
        .height(Fill)
        .padding(18)
        .style(move |_| container::Style {
            background: Some(
                Color {
                    a: 0.72,
                    ..colors.line
                }
                .into(),
            ),
            ..container::Style::default()
        });
    backdrop.into()
}
