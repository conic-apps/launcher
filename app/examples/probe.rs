// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A minimal window for bisecting a drawing bug.
//!
//! The launcher's own window is too large a tree to say which widget stops
//! painting. This draws a handful of the same shapes in the same nesting and
//! writes a frame to `CONIC_SCREENSHOT`, so one layer at a time can be added
//! until the picture goes blank.
//!
//! `cargo run --example probe -- --features …` — development aid, not shipped.

use iced::widget::{column, container, scrollable, text};
use iced::{Element, Length, Task};

fn main() -> iced::Result {
    env_logger::init();

    iced::application(Probe::new, Probe::update, Probe::view)
        .title(|probe: &Probe| format!("probe {}", probe.step))
        .run()
}

#[derive(Default)]
struct Probe {
    step: u8,
}

#[derive(Debug, Clone)]
enum Message {
    Capture,
    CaptureNow(iced::window::Id),
    Captured(Box<iced::window::Screenshot>),
}

impl Probe {
    fn new() -> (Self, Task<Message>) {
        let step = std::env::var("PROBE_STEP")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(4);

        let task = if std::env::var_os("CONIC_SCREENSHOT").is_some() {
            Task::perform(
                async {
                    std::thread::sleep(std::time::Duration::from_millis(900));
                },
                |()| Message::Capture,
            )
        } else {
            Task::none()
        };

        (Self { step }, task)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Capture => iced::window::latest().and_then(|window| {
                Task::batch([
                    iced::window::resize(window, iced::Size::new(840.0, 532.0)),
                    Task::perform(
                        async {
                            std::thread::sleep(std::time::Duration::from_millis(400));
                        },
                        move |()| Message::CaptureNow(window),
                    ),
                ])
            }),
            Message::CaptureNow(window) => {
                iced::window::screenshot(window).map(|shot| Message::Captured(Box::new(shot)))
            }
            Message::Captured(shot) => {
                if let Some(path) = std::env::var_os("CONIC_SCREENSHOT") {
                    let size = shot.size;
                    if let Some(image) =
                        image::RgbaImage::from_raw(size.width, size.height, shot.rgba.to_vec())
                    {
                        let _ = image.save(&path);
                        log::warn!("wrote {}", std::path::Path::new(&path).display());
                    }
                }

                iced::exit()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let row = |label: &'static str, red: f32| -> Element<'_, Message> {
            container(text(label).size(14.0))
                .width(Length::Fill)
                .height(Length::Fixed(42.0))
                .style(move |_| container::Style {
                    background: Some(iced::Color::from_rgb(red, 0.25, 0.25).into()),
                    ..container::Style::default()
                })
                .into()
        };

        let rows = column![row("one", 0.7), row("two", 0.5), row("three", 0.3)].width(Length::Fill);

        let body: Element<'_, Message> = match self.step {
            // A bare column of boxes.
            0 => rows.into(),
            // The same, inside a scrollable.
            1 => scrollable(rows)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            // …pushed right by a padded container, as the list does.
            2 => container(scrollable(rows).width(Length::Fill).height(Length::Fill))
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(iced::Padding {
                    top: 0.0,
                    right: 320.0,
                    bottom: 0.0,
                    left: 0.0,
                })
                .into(),
            // …and inside a stack, as the screen puts it.
            3 => iced::widget::stack![scrollable(rows).width(Length::Fill).height(Length::Fill)]
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            // The launcher's own scroll container.
            8 => {
                use conic_iced_ui::components::scroll_view::ScrollView;
                use conic_iced_ui::theme::Tokens;

                let tokens = Tokens::default();

                let view = ScrollView::new(tokens, rows)
                    .on_scroll(|_| Message::Capture)
                    .on_background_clicked(Message::Capture);

                // The launcher gives the list an `Id` so it can be scrolled to;
                // the probe leaves it out unless asked, to see whether the id is
                // what stops the content painting.
                if std::env::var_os("PROBE_ID").is_some() {
                    view.id(iced::widget::Id::new("conic-instances-list"))
                        .view()
                } else {
                    view.view()
                }
            }
            // A canvas in the content, as every row has an icon.
            13 => {
                use conic_iced_ui::components::app_icon::AppIcon;
                use conic_iced_ui::theme::Tokens;

                let tokens = Tokens::default();
                let icon: Element<'_, Message> = AppIcon::new(tokens, "chevron-forward")
                    .size(14.0)
                    .color(iced::Color::WHITE)
                    .into();

                let content: Element<'_, Message> = column![icon, rows].width(Length::Fill).into();

                let inner: Element<'_, Message> = scrollable(content)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into();

                iced::widget::Stack::new()
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .push(inner)
                    .into()
            }
            // A stack around a scrollable, mapped the way the screen maps it.
            12 => {
                let inner: Element<'_, Message> = scrollable(rows)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into();

                let stacked: Element<'_, Message> = iced::widget::Stack::new()
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .push(inner)
                    .into();

                stacked.map(|_| ()).map(|()| Message::Capture)
            }
            // A scrollable under several nested stacks, as the app has.
            11 => {
                let inner: Element<'_, Message> = scrollable(rows)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into();

                let mut stack: Element<'_, Message> = inner;

                for _ in 0..3 {
                    stack = iced::widget::Stack::new()
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .push(stack)
                        .into();
                }

                stack
            }
            // iced's own button, the way the group row wraps its title.
            10 => {
                let label: Element<'_, Message> = container(
                    iced::widget::row![
                        iced::widget::text("Vanilla").size(14.0),
                        iced::widget::text("10").size(10.0),
                    ]
                    .spacing(8.0)
                    .height(Length::Fixed(14.0))
                    .align_y(iced::Alignment::Center),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(iced::Padding {
                    top: 0.0,
                    right: 0.0,
                    bottom: 0.0,
                    left: 16.0,
                })
                .into();

                let card: Element<'_, Message> = iced::widget::button(label)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(0)
                    .style(|_theme, _status| iced::widget::button::Style {
                        background: None,
                        ..Default::default()
                    })
                    .on_press(Message::Capture)
                    .into();

                let frame: Element<'_, Message> = container(card)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(iced::Padding {
                        top: 1.0,
                        right: 14.0,
                        bottom: 1.0,
                        left: 20.0,
                    })
                    .style(|_| container::Style {
                        background: Some(iced::Color::from_rgb(0.65, 0.89, 0.63).into()),
                        ..container::Style::default()
                    })
                    .into();

                let row: Element<'_, Message> = container(frame)
                    .width(Length::Fixed(480.0))
                    .height(Length::Fixed(40.0))
                    .into();

                column![row].width(Length::Fill).padding(24).into()
            }
            // The launcher's nesting for the list: its scrollable, the container
            // that reserves the 320px overhang, and the stack the screen mounts.
            9 => {
                use conic_iced_ui::components::scroll_view::ScrollView;
                use conic_iced_ui::theme::Tokens;

                let tokens = Tokens::default();

                let scrollable: Element<'_, Message> = ScrollView::new(tokens, rows)
                    .id(iced::widget::Id::new("conic-instances-list"))
                    .on_scroll(|_| Message::Capture)
                    .on_background_clicked(Message::Capture)
                    .view();

                let padded: Element<'_, Message> = container(scrollable)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(iced::Padding {
                        top: 0.0,
                        right: 320.0,
                        bottom: 0.0,
                        left: 0.0,
                    })
                    .into();

                let stacked: Element<'_, Message> = iced::widget::Stack::new()
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .push(padded)
                    .into();

                let list: Element<'_, Message> = container(stacked)
                    .width(Length::Fixed(680.0))
                    .height(Length::Fill)
                    .into();

                // The screen maps the list's messages twice, as the shell does.
                let list: Element<'_, Message> = if std::env::var_os("PROBE_MAP").is_some() {
                    list.map(|_| ()).map(|()| Message::Capture)
                } else {
                    list
                };

                return iced::widget::row![
                    container(iced::widget::Space::new())
                        .width(Length::Fill)
                        .height(Length::Fill),
                    list,
                ]
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(24)
                .into();
            }
            // The group row's shape: a two-layer stack in a fixed box.
            6 => {
                let body = |label: &'static str| -> Element<'_, Message> {
                    let frame: Element<'_, Message> =
                        container(iced::widget::text(label).size(14.0))
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .padding(8)
                            .style(|_| container::Style {
                                background: Some(iced::Color::from_rgb(0.3, 0.6, 0.3).into()),
                                ..container::Style::default()
                            })
                            .into();

                    let chevron: Element<'_, Message> = container(iced::widget::Space::new())
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .into();

                    let stack: Element<'_, Message> = iced::widget::Stack::new()
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .push(chevron)
                        .push(frame)
                        .into();

                    container(stack)
                        .width(Length::Fixed(480.0))
                        .height(Length::Fixed(40.0))
                        .into()
                };

                return column![body("group one"), body("group two")]
                    .width(Length::Fill)
                    .padding(24)
                    .into();
            }
            // The group row as `instances_list.rs` builds it: an icon layer, then a
            // frame whose fill is the group's colour, then a button carrying the
            // title, all wrapped in a mouse area.
            7 => {
                use conic_iced_ui::components::app_icon::AppIcon;
                use conic_iced_ui::components::button::Button;
                use conic_iced_ui::theme::Tokens;

                let tokens = Tokens::default();
                let accent = iced::Color::from_rgb(0.65, 0.89, 0.63);

                // `PROBE_ICON=0` swaps the canvas for a blank, to tell whether the
                // icon or the button is what collapses the row.
                let glyph: Element<'_, Message> =
                    if std::env::var("PROBE_ICON").as_deref() == Ok("0") {
                        iced::widget::Space::new().into()
                    } else {
                        AppIcon::new(tokens, "chevron-forward")
                            .size(14.0)
                            .color(tokens.default_text_color)
                            .into()
                    };

                let chevron: Element<'_, Message> = container(glyph)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(iced::Padding {
                        top: 13.0,
                        right: 0.0,
                        bottom: 0.0,
                        left: 20.0,
                    })
                    .into();

                let _title: Element<'_, Message> = iced::widget::row![
                    iced::widget::text("Vanilla")
                        .size(14.0)
                        .font(tokens.body_font()),
                    iced::widget::text("10").size(10.0).font(tokens.body_font()),
                ]
                .spacing(8.0)
                .height(Length::Fixed(14.0))
                .align_y(iced::Alignment::Center)
                .into();

                let button: Element<'_, Message> =
                    Button::new(tokens, "Vanilla").width(480.0).into();

                let frame: Element<'_, Message> = container(button)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(iced::Padding {
                        top: 1.0,
                        right: 14.0,
                        bottom: 1.0,
                        left: 20.0,
                    })
                    .style(move |_| container::Style {
                        background: Some(iced::Color { a: 0.8, ..accent }.into()),
                        ..container::Style::default()
                    })
                    .into();

                let stack: Element<'_, Message> = iced::widget::Stack::new()
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .push(chevron)
                    .push(frame)
                    .into();

                let row: Element<'_, Message> = container(stack)
                    .width(Length::Fixed(480.0))
                    .height(Length::Fixed(40.0))
                    .into();

                let row: Element<'_, Message> =
                    if std::env::var("PROBE_MOUSE").as_deref() == Ok("1") {
                        iced::widget::MouseArea::new(row)
                            .on_press(Message::Capture)
                            .into()
                    } else {
                        row
                    };

                return column![row].width(Length::Fill).padding(24).into();
            }
            // The launcher's own widgets: the animated button and the icon.
            5 => {
                use conic_iced_ui::components::app_icon::AppIcon;
                use conic_iced_ui::components::button::Button;
                use conic_iced_ui::theme::Tokens;

                let tokens = Tokens::default();

                let button: Element<'_, Message> =
                    Button::new(tokens, "a button").width(200.0).into();
                let icon: Element<'_, Message> = AppIcon::new(tokens, "settings").size(24.0).into();
                let plain: Element<'_, Message> = iced::widget::text("plain text")
                    .size(14.0)
                    .font(tokens.body_font())
                    .into();

                return column![
                    container(button)
                        .width(Length::Fill)
                        .height(Length::Fixed(42.0)),
                    container(icon)
                        .width(Length::Fill)
                        .height(Length::Fixed(42.0)),
                    container(plain)
                        .width(Length::Fill)
                        .height(Length::Fixed(42.0)),
                ]
                .width(Length::Fill)
                .padding(24)
                .into();
            }
            // …with a fixed-width row inside, as `InstanceListRow` does.
            _ => column![
                container(row("one", 0.7))
                    .width(Length::Fill)
                    .height(Length::Fixed(42.0)),
                container(row("two", 0.5))
                    .width(Length::Fill)
                    .height(Length::Fixed(42.0)),
            ]
            .width(Length::Fill)
            .into(),
        };

        container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(24)
            .style(|_| container::Style {
                background: Some(iced::Color::from_rgb(0.05, 0.05, 0.08).into()),
                ..container::Style::default()
            })
            .into()
    }
}
