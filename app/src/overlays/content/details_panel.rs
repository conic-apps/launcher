// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/details-panel.slint`: one project's detail page — the header, the
//! icon/title/metadata block, the action row and the README under it.
//!
//! Four declarations, in the order the `.slint` file has them: [`MetadataEntry`],
//! [`DetailPill`], [`DetailBody`] and [`DetailPanel`], the last being an
//! [`OverlayPanel`] around the body.
//!
//! Everything the `.slint` read from `ContentState` arrives as a builder, since
//! the panel is a view over state the content screen owns. The words it built
//! with `@tr()` are fields too, so the caller hands in the finished strings.
//!
//! # What a view cannot express
//!
//! * `DetailPill`'s installed face cross-fades to Remove while hovered through a
//!   custom widget with its hover fill easing green→red; kind changes still swap
//!   the face and width without the slint's 200ms width transition.
//! * The checking pill's `opacity: 0.6` on the whole box: the fill carries the
//!   alpha instead, and the spinner inside it stays at full strength.
//! * `detail-body`, `detail-body-always` and the four `MarkdownBody` inputs that
//!   only existed so the `.slint` engine could cull off-screen runs: the parsed
//!   document arrives as the element [`DetailBody::body`] takes, so the two
//!   conditions are the caller's, and iced's markdown widget draws its whole
//!   document without being told where it sits in a scroll.
//! * The gallery's `clip: true` over a horizontal scroller: iced clips a
//!   container to its bounds, and the scroller scrolls its own children, which is
//!   what the `.slint` used the clip for.
//! * `OverlayPanel`'s entrance — the phase machine, the timers and the bands —
//!   stays with the caller, as its own module documents; [`DetailPanel`] hands it
//!   the visibility and the close.
//!
//! The heart is drawn like the game view's action icons: a 32px box that fills on
//! hover, with the tooltip named after the action a click would take. iced's
//! tooltip owns the hover of the control it wraps, so the `.slint`'s
//! `hovered: heart-touch.has-hover` needs no field here.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::widget::button;
use iced::widget::text::Wrapping;
use iced::widget::{Space, column, container, image, row, text};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Event, Font, Length, Padding,
    Pixels, Shadow, Size, Transformation, alignment, font, mouse, window,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::{ScrollView, ScrollViewHorizontal};
use crate::graphics::widgets::{AppIcon, HeaderBar, Link, Loading, Progress, TooltipArea};
use crate::overlays::overlay_panel::OverlayPanel;

/// The content kind that has no installed state: its detail page only ever
/// downloads or cancels, and its header carries a package glyph.
const PACKS: &str = "packs";

/// `DetailPill`'s three kinds.
const DOWNLOAD: &str = "download";
const CANCEL: &str = "cancel";
const INSTALLED: &str = "installed";

/// `DetailBody`'s fourth action: the disk is still being asked.
const CHECKING: &str = "checking";

/// A header's glyph: `remote-kind == "packs" ? "package" : "extension-puzzle-outline"`.
const HEADER_ICON_PACKS: &str = "package";
const HEADER_ICON: &str = "extension-puzzle-outline";

/// `MetadataEntry`'s `height: 20px`, its glyph, its label and the gap between
/// them.
const ENTRY_HEIGHT: f32 = 20.0;
const ENTRY_ICON: f32 = 20.0;
const ENTRY_TEXT: f32 = 14.0;
const ENTRY_SPACING: f32 = 4.0;

/// The hairline inside an entry, and the 13px the entry's row is offset by when
/// it carries one.
const ENTRY_DIVIDER_WIDTH: f32 = 1.0;
const ENTRY_DIVIDER_HEIGHT: f32 = 16.0;
const ENTRY_OFFSET: f32 = 13.0;

/// `Theme.default-text-color.transparentize(0.1)`.
const ENTRY_ALPHA: f32 = 0.9;

/// `DetailPill`: `height: 40px` and `border-radius: 10000px`, a radius past half
/// the box, so the box stores half of it.
const PILL_HEIGHT: f32 = 40.0;
const PILL_RADIUS: f32 = PILL_HEIGHT / 2.0;

/// `private property <length> face-padding: 20px`, on each side.
const FACE_PADDING: f32 = 20.0;

/// The row inside a face: `spacing: 4px` and a 15px label.
const FACE_SPACING: f32 = 4.0;
const FACE_LABEL: f32 = 15.0;

/// The faces' glyphs: 20px by default, 18px for the cross and 22px for the
/// checkmark.
const FACE_ICON: f32 = 20.0;
const CANCEL_ICON: f32 = 18.0;
const INSTALLED_ICON: f32 = 22.0;

/// `opacity: touch.pressed ? 0.9 : 1.0`.
const PRESSED_ALPHA: f32 = 0.9;

/// The spinner block under the header: `height: 112px`, with the spinner 40px in.
const LOADING_BLOCK: f32 = 112.0;
const LOADING_OFFSET: f32 = 40.0;
const LOADING_SPINNER: f32 = 32.0;
const LOADING_STROKE: f32 = 4.0;
const LOADING_GAP: f32 = 8.0;

/// The inner column's padding, and its `spacing`.
const INNER_PADDING_X: f32 = 24.0;
const INNER_PADDING_Y: f32 = 8.0;
const INNER_SPACING: f32 = 16.0;

/// The 88px icon box, its `border-radius: 12px` and the 16px beside it.
const ICON_BOX: f32 = 88.0;
const ICON_RADIUS: f32 = 12.0;
const ICON_GAP: f32 = 16.0;

/// The title: 24px semibold over a 24px line, at 90 percent of the body colour.
const TITLE_SIZE: f32 = 24.0;
const TITLE_ALPHA: f32 = 0.9;

/// The info column's `spacing: 8px`.
const INFO_SPACING: f32 = 8.0;

/// The metadata row: `spacing: 12px` between entries.
const METADATA_SPACING: f32 = 12.0;

/// The description, one step lighter than the title.
const DESCRIPTION_SIZE: f32 = 14.0;
const DESCRIPTION_ALPHA: f32 = 0.9;

/// The action row: `height: 40px`, `spacing: 8px`.
const ACTION_HEIGHT: f32 = 40.0;
const ACTION_SPACING: f32 = 8.0;

/// The checking pill: `width: 112px` of `Theme.blue` at `opacity: 0.6`, holding
/// an 18px spinner of `stroke-width: 6`.
const CHECKING_WIDTH: f32 = 112.0;
const CHECKING_ALPHA: f32 = 0.6;
const CHECKING_SPINNER: f32 = 18.0;
const CHECKING_STROKE: f32 = 6.0;

/// The heart: a 32px box with `border-radius: 100px`, a 20px glyph, filled
/// `surface-0` while pressed and `surface-1` while hovered.
const HEART_BOX: f32 = 32.0;
const HEART_RADIUS: f32 = HEART_BOX / 2.0;
const HEART_ICON: f32 = 20.0;

/// The in-flight download's readout: a 160×36 column, `spacing: 4px`, a 12px
/// label.
const PROGRESS_WIDTH: f32 = 160.0;
const PROGRESS_HEIGHT: f32 = 36.0;
const PROGRESS_SPACING: f32 = 4.0;
const PROGRESS_LABEL: f32 = 12.0;

/// `Installed: …`: 13px italic over a 36px line at 60 percent.
const VERSION_SIZE: f32 = 13.0;
const VERSION_ALPHA: f32 = 0.6;

/// The gallery: a 252px `surface-0` box, 24px inset on the sides and 16px on the
/// top and bottom, its items 204px tall with `spacing: 12px`.
const GALLERY_HEIGHT: f32 = 252.0;
const GALLERY_RADIUS: f32 = 8.0;
const GALLERY_INSET_X: f32 = 24.0;
const GALLERY_INSET_Y: f32 = 16.0;
const SHOT_HEIGHT: f32 = 204.0;
const SHOT_RADIUS: f32 = 8.0;
const GALLERY_SPACING: f32 = 12.0;

/// The scrollbar's offset from the gallery's edges.
const GALLERY_SCROLLBAR: f32 = 8.0;

/// One fact beside the title: a glyph, a label, and the hairline before it.
pub struct MetadataEntry<'a> {
    tokens: Tokens,
    icon: &'a str,
    text: String,
    link: bool,
    divider: bool,
    on_press: Option<Message>,
}

impl<'a> MetadataEntry<'a> {
    /// The `.slint` defaults: no glyph, no text, no hairline, nothing to click.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            icon: "",
            text: String::new(),
            link: false,
            divider: false,
            on_press: None,
        }
    }

    /// `icon`: the name of the entry's glyph in the icon set.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    /// `text`.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// `link`: paints the label `Theme.blue` and makes the entry pressable.
    pub fn link(mut self, link: bool) -> Self {
        self.link = link;
        self
    }

    /// `divider`: a hairline inside the entry's leading edge, which also offsets
    /// its row by 13px.
    pub fn divider(mut self, divider: bool) -> Self {
        self.divider = divider;
        self
    }

    /// `clicked`.
    pub fn on_press(mut self, on_press: Message) -> Self {
        self.on_press = Some(on_press);
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let ink = with_alpha(tokens.default_text_color, ENTRY_ALPHA);
        let on_press = self.on_press;

        let label: Element<'a, Message> = if self.link {
            let mut link = Link::new(tokens, self.text)
                .size(ENTRY_TEXT)
                .font(tokens.body_font())
                .color(tokens.blue);
            if let Some(message) = on_press {
                link = link.on_press(message);
            }
            link.into()
        } else {
            let label: Element<'a, Message> = text(self.text)
                .size(Pixels(ENTRY_TEXT))
                .font(tokens.body_font())
                .color(ink)
                // `overflow: elide` has no counterpart; the label keeps to one
                // line and is clipped by whatever pins the entry narrower.
                .wrapping(Wrapping::None)
                .into();
            match on_press {
                Some(message) => iced::widget::mouse_area(label).on_press(message).into(),
                None => label,
            }
        };

        let entry: Element<'a, Message> = row![
            AppIcon::new(tokens, self.icon)
                .size(ENTRY_ICON)
                .color(tokens.mauve)
                .view(),
            label,
        ]
        .spacing(ENTRY_SPACING)
        .height(Length::Fixed(ENTRY_HEIGHT))
        .align_y(Alignment::Center)
        .into();

        if self.divider {
            row![hairline(tokens), entry]
                .spacing(ENTRY_OFFSET - ENTRY_DIVIDER_WIDTH)
                .height(Length::Fixed(ENTRY_HEIGHT))
                .align_y(Alignment::Start)
                .into()
        } else {
            entry
        }
    }
}

/// One image of the gallery strip: `GalleryShot`'s `image` and `ratio`.
#[derive(Debug, Clone)]
pub struct DetailShot {
    /// `image`.
    pub image: image::Handle,
    /// `ratio`: width / height of the decoded bitmap, which the caller measures
    /// because Slint could not read an image's natural size either.
    pub ratio: f32,
}

/// The detail row's action: one pill whose fill and face say what a click does.
pub struct DetailPill<'a> {
    tokens: Tokens,
    kind: &'a str,
    removing: bool,
    download_label: String,
    cancel_label: String,
    installed_label: String,
    remove_label: String,
    on_press: Option<Message>,
}

impl<'a> DetailPill<'a> {
    /// A `download` pill: the `.slint` defaults, with no faces but the labels.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            kind: DOWNLOAD,
            removing: false,
            download_label: String::new(),
            cancel_label: String::new(),
            installed_label: crate::i18n::game::detail_pill::downloaded().to_owned(),
            remove_label: crate::i18n::game::detail_pill::remove().to_owned(),
            on_press: None,
        }
    }

    /// `kind`: `"download"`, `"cancel"` or `"installed"`. Anything else draws the
    /// download face.
    pub fn kind(mut self, kind: &'a str) -> Self {
        self.kind = kind;
        self
    }

    /// `removing`: the pointer is on an installed pill, which only then offers to
    /// take the project away. See the module documentation.
    pub fn removing(mut self, removing: bool) -> Self {
        self.removing = removing;
        self
    }

    /// The download face's `@tr("Download")`.
    pub fn download_label(mut self, label: impl Into<String>) -> Self {
        self.download_label = label.into();
        self
    }

    /// The cancel face's `@tr("Cancel")`.
    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// The installed face's `@tr("Downloaded")`.
    pub fn installed_label(mut self, label: impl Into<String>) -> Self {
        self.installed_label = label.into();
        self
    }

    /// The removing face's `@tr("Remove")`.
    pub fn remove_label(mut self, label: impl Into<String>) -> Self {
        self.remove_label = label.into();
        self
    }

    /// `clicked`.
    pub fn on_press(mut self, on_press: Message) -> Self {
        self.on_press = Some(on_press);
        self
    }

    /// The face on show, its glyph size and its label.
    fn face(&self) -> (&'static str, f32, &str) {
        if self.kind == CANCEL {
            ("xmark", CANCEL_ICON, &self.cancel_label)
        } else if self.kind == INSTALLED {
            if self.removing {
                ("trash", FACE_ICON, &self.remove_label)
            } else {
                ("checkmark-outline", INSTALLED_ICON, &self.installed_label)
            }
        } else {
            ("download", FACE_ICON, &self.download_label)
        }
    }

    /// `background`, in the state the pointer and the kind name.
    fn fill(&self, tokens: Tokens) -> Color {
        if self.kind == CANCEL {
            tokens.mauve
        } else if self.removing && self.kind == INSTALLED {
            tokens.red
        } else if self.kind == INSTALLED {
            tokens.green
        } else {
            tokens.blue
        }
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let kind = if self.kind == CANCEL {
            PillKind::Cancel
        } else if self.kind == INSTALLED {
            PillKind::Installed
        } else {
            PillKind::Download
        };
        let face = |glyph: &'static str, size: f32, label: &str| -> Element<'static, Message> {
            row![
                AppIcon::new(tokens, glyph)
                    .size(size)
                    .color(tokens.text_inverse)
                    .view(),
                text(label.to_owned())
                    .size(Pixels(FACE_LABEL))
                    .font(tokens.body_font())
                    .line_height(1.0)
                    .color(tokens.text_inverse)
                    .wrapping(Wrapping::None),
            ]
            .spacing(FACE_SPACING)
            .align_y(Alignment::Center)
            .width(Length::Shrink)
            .into()
        };

        let (faces, labels) = match kind {
            PillKind::Download => (
                vec![face("download", FACE_ICON, &self.download_label)],
                (0, 0),
            ),
            PillKind::Cancel => (vec![face("xmark", CANCEL_ICON, &self.cancel_label)], (0, 0)),
            PillKind::Installed => (
                vec![
                    face("checkmark-outline", INSTALLED_ICON, &self.installed_label),
                    face("trash", FACE_ICON, &self.remove_label),
                ],
                (0, 1),
            ),
        };
        let _ = labels;

        Element::new(PillWidget {
            tokens,
            kind,
            faces,
            on_press: self.on_press,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PillKind {
    Download,
    Cancel,
    Installed,
}

struct PillWidget {
    tokens: Tokens,
    kind: PillKind,
    faces: Vec<Element<'static, Message>>,
    on_press: Option<Message>,
}

#[derive(Debug)]
struct PillState {
    hovered: bool,
    pressed: bool,
    hover: Animation<f32>,
    value: f32,
    last_hovered: bool,
}

impl PillState {
    fn new() -> Self {
        Self {
            hovered: false,
            pressed: false,
            hover: Animation::new(0.0)
                .duration(Duration::from_millis(120))
                .easing(Easing::EaseOutQuad),
            value: 0.0,
            last_hovered: false,
        }
    }
}

impl Widget<Message, iced::Theme, iced::Renderer> for PillWidget {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fixed(PILL_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width_limit = limits.max().width;
        let mut measured: Vec<(f32, f32)> = Vec::with_capacity(self.faces.len());
        let mut nodes = Vec::with_capacity(self.faces.len());
        for (index, child) in self.faces.iter_mut().enumerate() {
            let child_limits =
                layout::Limits::new(Size::ZERO, Size::new(width_limit.max(0.0), PILL_HEIGHT));
            let node =
                child
                    .as_widget_mut()
                    .layout(&mut tree.children[index], renderer, &child_limits);
            measured.push((node.size().width, node.size().height));
            nodes.push(node);
        }
        let max_row = measured
            .iter()
            .map(|(width, _)| *width)
            .fold(0.0f32, f32::max);
        let width = (max_row + 2.0 * FACE_PADDING).min(limits.max().width);
        let size = Size::new(width, PILL_HEIGHT);
        let positioned = nodes
            .into_iter()
            .zip(measured)
            .map(|(node, (row_width, row_height))| {
                node.move_to(iced::Point::new(
                    FACE_PADDING + (max_row - row_width) / 2.0,
                    (PILL_HEIGHT - row_height) / 2.0,
                ))
            })
            .collect();
        layout::Node::with_children(size, positioned)
    }

    fn children(&self) -> Vec<Tree> {
        self.faces.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.faces);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            for ((child, child_tree), child_layout) in self
                .faces
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                child
                    .as_widget_mut()
                    .operate(child_tree, child_layout, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &iced::Rectangle,
    ) {
        let bounds = layout.bounds();
        let hovered = cursor.is_over(bounds);
        let state = tree.state.downcast_mut::<PillState>();
        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed {
                    state.pressed = false;
                    if hovered && let Some(message) = &self.on_press {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target = f32::from(self.kind == PillKind::Installed && state.hovered);
                if state.last_hovered != (target > 0.5) {
                    state.hover.go_mut(target, *now);
                    state.last_hovered = target > 0.5;
                }
                state.value = state.hover.interpolate_with(|value| value, *now);
                if state.hover.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
        for ((child, child_tree), child_layout) in self
            .faces
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            child.as_widget_mut().update(
                child_tree,
                event,
                child_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &iced::Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        let state = tree.state.downcast_ref::<PillState>();
        let hover = state.value.clamp(0.0, 1.0);
        let tokens = self.tokens;
        let base = match self.kind {
            PillKind::Download => tokens.blue,
            PillKind::Cancel => tokens.mauve,
            PillKind::Installed => mix_color(tokens.green, tokens.red, hover),
        };
        let opacity = if state.pressed { 0.9 } else { 1.0 };
        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: Border {
                    radius: PILL_RADIUS.into(),
                    ..Border::default()
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(Color {
                a: base.a * opacity,
                ..base
            }),
        );

        let mut children = layout.children();
        for (index, child) in self.faces.iter().enumerate() {
            let Some(child_layout) = children.next() else {
                break;
            };
            let alpha = match self.kind {
                PillKind::Installed if index == 0 => 1.0 - hover,
                PillKind::Installed if index == 1 => hover,
                _ => 1.0,
            } * opacity;
            if alpha <= 0.001 {
                continue;
            }
            renderer.with_group(
                child_layout.bounds(),
                renderer::Group::opacity(alpha),
                |renderer| {
                    child.as_widget().draw(
                        &tree.children[index],
                        renderer,
                        theme,
                        style,
                        child_layout,
                        cursor,
                        viewport,
                    );
                },
            );
        }

        if state.hovered {
            // A pressed pill dims its whole box: the group above already carries
            // `opacity`; nothing else to draw.
        }
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<PillState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(PillState::new())
    }
}

fn mix_color(from: Color, to: Color, value: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * value,
        g: from.g + (to.g - from.g) * value,
        b: from.b + (to.b - from.b) * value,
        a: from.a + (to.a - from.a) * value,
    }
}

/// The six detail panels' shared body: a header, the project's own block, the
/// action row, the README and the gallery.
pub struct DetailBody<'a> {
    tokens: Tokens,
    remote_kind: &'a str,
    loading: bool,
    title: String,
    header_title: Option<String>,
    icon: Option<image::Handle>,
    source: String,
    source_label: String,
    source_is_github: bool,
    downloads: String,
    followers: String,
    has_followers: bool,
    description: String,
    gallery: &'a [DetailShot],
    favorited: bool,
    add_favorite_hint: String,
    remove_favorite_hint: String,
    can_remove: bool,
    installed: bool,
    installed_text: String,
    checking_installed: bool,
    operating: bool,
    progress: f32,
    progress_max: f32,
    progress_text: String,
    pill_hovered: bool,
    download_label: String,
    cancel_label: String,
    installed_label: String,
    remove_label: String,
    body: Option<Element<'a, Message>>,
}

impl<'a> DetailBody<'a> {
    /// The `.slint` defaults: nothing loaded, a `mods` page, no gallery.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            remote_kind: "mods",
            loading: false,
            title: String::new(),
            header_title: None,
            icon: None,
            source: String::new(),
            source_label: String::new(),
            source_is_github: false,
            downloads: String::new(),
            followers: String::new(),
            has_followers: false,
            description: String::new(),
            gallery: &[],
            favorited: false,
            add_favorite_hint: String::new(),
            remove_favorite_hint: String::new(),
            can_remove: true,
            installed: false,
            installed_text: String::new(),
            checking_installed: false,
            operating: false,
            progress: 0.0,
            progress_max: 0.0,
            progress_text: String::new(),
            pill_hovered: false,
            download_label: String::new(),
            cancel_label: String::new(),
            installed_label: crate::i18n::game::detail_pill::downloaded().to_owned(),
            remove_label: crate::i18n::game::detail_pill::remove().to_owned(),
            body: None,
        }
    }

    /// `ContentState.remote-kind`: `"packs"` swaps the header's glyph.
    pub fn remote_kind(mut self, remote_kind: &'a str) -> Self {
        self.remote_kind = remote_kind;
        self
    }

    /// `ContentState.detail-loading`: a spinner where the project's block goes.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// `ContentState.detail-title`: the project's own name in the page body.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `ContentText.detail-title(ContentState.remote-kind)`: the header bar's title.
    pub fn header_title(mut self, title: impl Into<String>) -> Self {
        self.header_title = Some(title.into());
        self
    }

    /// `ContentState.detail-icon`.
    pub fn icon(mut self, icon: impl Into<Option<image::Handle>>) -> Self {
        self.icon = icon.into();
        self
    }

    /// `ContentState.detail-source`: the URL the link entry opens, and the reason
    /// the entry exists at all.
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = source.into();
        self
    }

    /// `ContentState.detail-source-label`.
    pub fn source_label(mut self, source_label: impl Into<String>) -> Self {
        self.source_label = source_label.into();
        self
    }

    /// `ContentState.detail-source-is-github`: the entry's glyph.
    pub fn source_is_github(mut self, source_is_github: bool) -> Self {
        self.source_is_github = source_is_github;
        self
    }

    /// `ContentState.detail-downloads`, already formatted.
    pub fn downloads(mut self, downloads: impl Into<String>) -> Self {
        self.downloads = downloads.into();
        self
    }

    /// `ContentState.detail-followers`, already formatted.
    pub fn followers(mut self, followers: impl Into<String>) -> Self {
        self.followers = followers.into();
        self
    }

    /// `ContentState.detail-has-followers`.
    pub fn has_followers(mut self, has_followers: bool) -> Self {
        self.has_followers = has_followers;
        self
    }

    /// `ContentState.detail-description`.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// `ContentState.detail-gallery`.
    pub fn gallery(mut self, gallery: &'a [DetailShot]) -> Self {
        self.gallery = gallery;
        self
    }

    /// `ContentState.detail-favorited`.
    pub fn favorited(mut self, favorited: bool) -> Self {
        self.favorited = favorited;
        self
    }

    /// The heart's tooltip while the project is not a favorite:
    /// `@tr("Add to favorites")`.
    pub fn add_favorite_hint(mut self, hint: impl Into<String>) -> Self {
        self.add_favorite_hint = hint.into();
        self
    }

    /// The heart's tooltip while it is: `@tr("Remove from favorites")`.
    pub fn remove_favorite_hint(mut self, hint: impl Into<String>) -> Self {
        self.remove_favorite_hint = hint.into();
        self
    }

    /// `ContentState.detail-can-remove`: a pack has no installed state at all.
    pub fn can_remove(mut self, can_remove: bool) -> Self {
        self.can_remove = can_remove;
        self
    }

    /// `ContentState.detail-installed`.
    pub fn installed(mut self, installed: bool) -> Self {
        self.installed = installed;
        self
    }

    /// `@tr("Installed: {}", ContentState.detail-installed-version)`, formatted by
    /// the caller. Empty draws no line.
    pub fn installed_text(mut self, installed_text: impl Into<String>) -> Self {
        self.installed_text = installed_text.into();
        self
    }

    /// `ContentState.detail-checking-installed`: the disk is still being asked.
    pub fn checking_installed(mut self, checking_installed: bool) -> Self {
        self.checking_installed = checking_installed;
        self
    }

    /// `ContentState.detail-operating`: a download or a removal is running.
    pub fn operating(mut self, operating: bool) -> Self {
        self.operating = operating;
        self
    }

    /// `ContentState.detail-progress`.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    /// `ContentState.detail-progress-max`: zero hides the readout.
    pub fn progress_max(mut self, progress_max: f32) -> Self {
        self.progress_max = progress_max;
        self
    }

    /// `ContentState.detail-progress-text`.
    pub fn progress_text(mut self, progress_text: impl Into<String>) -> Self {
        self.progress_text = progress_text.into();
        self
    }

    /// The pointer is on the action pill, which is what an installed pill reads
    /// as `removing`. The caller tracks it: see the module documentation.
    pub fn pill_hovered(mut self, pill_hovered: bool) -> Self {
        self.pill_hovered = pill_hovered;
        self
    }

    /// The pill's `@tr("Download")`.
    pub fn download_label(mut self, label: impl Into<String>) -> Self {
        self.download_label = label.into();
        self
    }

    /// The pill's `@tr("Cancel")`.
    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// The pill's `@tr("Downloaded")`.
    pub fn installed_label(mut self, label: impl Into<String>) -> Self {
        self.installed_label = label.into();
        self
    }

    /// The pill's `@tr("Remove")`.
    pub fn remove_label(mut self, label: impl Into<String>) -> Self {
        self.remove_label = label.into();
        self
    }

    /// The README, already parsed, with its own callbacks mapped onto
    /// [`Message`] by the caller. `None` draws nothing, which is the `.slint`
    /// `detail-body != "" || detail-body-always` decision moved to the caller.
    pub fn body(mut self, body: impl Into<Element<'a, Message>>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// What the pill does next: still asking the disk → a spinner; a download
    /// running → cancel; installed → done, removing on hover; otherwise →
    /// download.
    fn action(&self) -> &'static str {
        if self.can_remove && self.checking_installed {
            CHECKING
        } else if self.operating {
            CANCEL
        } else if self.can_remove && self.installed {
            INSTALLED
        } else {
            DOWNLOAD
        }
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let action = self.action();

        let header = HeaderBar::new(
            tokens,
            self.header_title
                .clone()
                .unwrap_or_else(|| self.title.clone()),
        )
        .icon(if self.remote_kind == PACKS {
            HEADER_ICON_PACKS
        } else {
            HEADER_ICON
        })
        .view();

        let mut sections: Vec<Element<'a, Message>> = vec![header];

        if self.loading {
            // 40px down a 112px block, which is the one place a spinner sits.
            sections.push(
                container(
                    Loading::new(tokens)
                        .size(LOADING_SPINNER)
                        .stroke_width(LOADING_STROKE)
                        .gap(LOADING_GAP),
                )
                .width(Length::Fill)
                .height(Length::Fixed(LOADING_BLOCK))
                .padding(Padding {
                    top: LOADING_OFFSET,
                    right: 0.0,
                    bottom: 0.0,
                    left: 0.0,
                })
                .into(),
            );
        } else {
            let mut inner: Vec<Element<'a, Message>> =
                vec![self.project_block(tokens), self.action_row(tokens, action)];

            if let Some(body) = self.body {
                inner.push(body);
            }

            if !self.gallery.is_empty() {
                inner.push(gallery(tokens, self.gallery));
            }

            sections.push(
                container(
                    column(inner)
                        .spacing(INNER_SPACING)
                        .width(Length::Fill)
                        .align_x(alignment::Horizontal::Left),
                )
                .width(Length::Fill)
                .padding(Padding {
                    top: INNER_PADDING_Y,
                    right: INNER_PADDING_X,
                    bottom: INNER_PADDING_Y,
                    left: INNER_PADDING_X,
                })
                .into(),
            );
        }

        let content = column(sections).spacing(0.0).width(Length::Fill);

        container(ScrollView::new(tokens, content).view())
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// The 88px icon and the lines centred against it: the title, the metadata
    /// row and the description.
    fn project_block(&self, tokens: Tokens) -> Element<'a, Message> {
        let picture: Element<'a, Message> = match self.icon.clone() {
            Some(handle) => iced::widget::image(handle)
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                .into(),
            None => Space::new().into(),
        };

        let icon = container(picture)
            .width(Length::Fixed(ICON_BOX))
            .height(Length::Fixed(ICON_BOX))
            .clip(true)
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_0)),
                border: Border {
                    radius: ICON_RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });

        let mut lines: Vec<Element<'a, Message>> = Vec::with_capacity(3);

        if !self.title.is_empty() {
            lines.push(
                text(self.title.clone())
                    .size(Pixels(TITLE_SIZE))
                    .font(Font {
                        weight: font::Weight::Semibold,
                        ..tokens.body_font()
                    })
                    .color(with_alpha(tokens.default_text_color, TITLE_ALPHA))
                    .wrapping(Wrapping::None)
                    .height(Length::Fixed(24.0))
                    .align_y(alignment::Vertical::Center)
                    .into(),
            );
        }

        let mut entries: Vec<Element<'a, Message>> = Vec::with_capacity(3);

        if !self.source.is_empty() {
            entries.push(
                MetadataEntry::new(tokens)
                    .icon(if self.source_is_github {
                        "github"
                    } else {
                        "code-slash-outline"
                    })
                    .text(self.source_label.clone())
                    .link(true)
                    .on_press(Message::OpenSource(self.source.clone()))
                    .view(),
            );
        }

        entries.push(
            MetadataEntry::new(tokens)
                .icon("download")
                .text(self.downloads.clone())
                // The divider belongs after the previous entry.
                .divider(!self.source.is_empty())
                .view(),
        );

        if self.has_followers {
            entries.push(
                MetadataEntry::new(tokens)
                    .icon("heart-outline")
                    .text(self.followers.clone())
                    .divider(true)
                    .view(),
            );
        }

        lines.push(
            row(entries)
                .spacing(METADATA_SPACING)
                .height(Length::Fixed(ENTRY_HEIGHT))
                .align_y(Alignment::Center)
                .wrap()
                .into(),
        );

        if !self.description.is_empty() {
            lines.push(
                text(self.description.clone())
                    .size(Pixels(DESCRIPTION_SIZE))
                    .font(tokens.body_font())
                    .color(with_alpha(tokens.default_text_color, DESCRIPTION_ALPHA))
                    .width(Length::Fill)
                    .wrapping(Wrapping::Word)
                    .into(),
            );
        }

        row![
            icon,
            container(
                column(lines)
                    .spacing(INFO_SPACING)
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Left)
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(alignment::Vertical::Center),
        ]
        .spacing(ICON_GAP)
        .width(Length::Fill)
        .align_y(Alignment::Center)
        .into()
    }

    /// The pill (or the spinner standing in for it), the heart, the progress
    /// readout and the installed line.
    fn action_row(&self, tokens: Tokens, action: &'static str) -> Element<'a, Message> {
        let mut items: Vec<Element<'a, Message>> = Vec::with_capacity(4);

        if action == CHECKING {
            items.push(checking_pill(tokens));
        } else {
            let on_press = match action {
                CANCEL => Message::RequestCancel,
                INSTALLED => Message::Remove,
                _ => Message::Download,
            };

            items.push(
                DetailPill::new(tokens)
                    .kind(action)
                    .removing(self.pill_hovered)
                    .download_label(self.download_label.clone())
                    .cancel_label(self.cancel_label.clone())
                    .installed_label(self.installed_label.clone())
                    .remove_label(self.remove_label.clone())
                    .on_press(on_press)
                    .view(),
            );
        }

        items.push(heart(
            tokens,
            self.favorited,
            if self.favorited {
                &self.remove_favorite_hint
            } else {
                &self.add_favorite_hint
            },
        ));

        if self.operating && self.progress_max > 0.0 {
            items.push(
                container(
                    column![
                        text(self.progress_text.clone())
                            .size(Pixels(PROGRESS_LABEL))
                            .font(tokens.body_font())
                            .color(tokens.subtext_1)
                            .width(Length::Fill)
                            .align_x(alignment::Horizontal::Center)
                            .wrapping(Wrapping::None),
                        Progress::new(tokens)
                            .loading(false)
                            .value(self.progress)
                            .max(self.progress_max),
                    ]
                    .spacing(PROGRESS_SPACING)
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center),
                )
                .width(Length::Fixed(PROGRESS_WIDTH))
                .height(Length::Fixed(PROGRESS_HEIGHT))
                .align_y(alignment::Vertical::Center)
                .into(),
            );
        }

        if !self.installed_text.is_empty() {
            items.push(
                container(
                    text(self.installed_text.clone())
                        .size(Pixels(VERSION_SIZE))
                        .font(Font {
                            style: font::Style::Italic,
                            ..tokens.body_font()
                        })
                        .color(with_alpha(tokens.subtext_1, VERSION_ALPHA))
                        .wrapping(Wrapping::None),
                )
                .height(Length::Fixed(PROGRESS_HEIGHT))
                .align_y(alignment::Vertical::Center)
                .into(),
            );
        }

        row(items)
            .spacing(ACTION_SPACING)
            .height(Length::Fixed(ACTION_HEIGHT))
            .align_y(Alignment::Center)
            .into()
    }
}

/// The whole detail page: an [`OverlayPanel`] around a [`DetailBody`].
pub struct DetailPanel<'a> {
    tokens: Tokens,
    body: Element<'a, Message>,
    open: bool,
    window_size: iced::Size,
}

impl<'a> DetailPanel<'a> {
    /// A closed panel over no window yet.
    pub fn new(tokens: Tokens, body: impl Into<Element<'a, Message>>) -> Self {
        Self {
            tokens,
            body: body.into(),
            open: false,
            window_size: iced::Size::ZERO,
        }
    }

    /// `ContentState.open-detail != ""`: the `.slint` read `panel-visible` the
    /// same way.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The window the panel is measured against; a `view` cannot read its own.
    pub fn window_size(mut self, window_size: iced::Size) -> Self {
        self.window_size = window_size;
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        OverlayPanel::new(self.tokens, self.body)
            .panel_visible(self.open)
            // `panel-background: Theme.base`.
            .panel_background(self.tokens.base)
            .window_size(self.window_size)
            .on_closed(Message::Close)
            .view()
    }
}

/// The panel's callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The source entry's `clicked`: `ContentState.open-url(detail-source)`.
    OpenSource(String),
    /// The pill while a download runs: `TaskState.request-cancel`. The panel
    /// reports the click only; the centre applies its own rule — a download that
    /// has been writing asks before it stops.
    RequestCancel,
    /// The pill while installed: `ContentState.remove`.
    Remove,
    /// The pill otherwise: `ContentState.download`.
    Download,
    /// The heart's `clicked`: `ContentState.toggle-favorite(detail-id)`.
    ToggleFavorite,
    /// The README's `link-clicked(url)`.
    LinkClicked(String),
    /// The README's `section-toggled(index)`.
    SectionToggled(usize),
    /// `OverlayPanel`'s `closed`: `ContentState.close-detail`.
    Close,
}

/// The hairline before an entry: `1px` by `16px` of `Theme.overlay-2`.
fn hairline(tokens: Tokens) -> Element<'static, Message> {
    container(Space::new())
        .width(Length::Fixed(ENTRY_DIVIDER_WIDTH))
        .height(Length::Fixed(ENTRY_DIVIDER_HEIGHT))
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.overlay_2)),
            ..container::Style::default()
        })
        .into()
}

/// The pill standing in for the action while the disk is being asked: `Theme.blue`
/// at 60 percent, holding a spinner.
fn checking_pill(tokens: Tokens) -> Element<'static, Message> {
    container(
        Loading::new(tokens)
            .size(CHECKING_SPINNER)
            .stroke_width(CHECKING_STROKE)
            .icon_color(Color::WHITE),
    )
    .width(Length::Fixed(CHECKING_WIDTH))
    .height(Length::Fixed(ACTION_HEIGHT))
    .align_x(alignment::Horizontal::Center)
    .align_y(alignment::Vertical::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(tokens.blue, CHECKING_ALPHA))),
        border: Border {
            radius: PILL_RADIUS.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

/// The project's own toggle, drawn like the game view's action icons.
fn heart<'a>(tokens: Tokens, favorited: bool, hint: &str) -> Element<'a, Message> {
    let glyph = AppIcon::new(tokens, if favorited { "heart" } else { "heart-outline" })
        .size(HEART_ICON)
        .view();

    let heart = button(glyph)
        .padding(Padding::ZERO)
        .width(Length::Fixed(HEART_BOX))
        .height(Length::Fixed(HEART_BOX))
        .style(move |_theme, status| heart_style(tokens, status))
        .on_press(Message::ToggleFavorite);

    // The glyph names the state, so the hint names the action that changes it.
    TooltipArea::new(tokens, hint.to_owned())
        .show_on_press(false)
        .view(heart)
}

/// The gallery: a 252px `surface-0` box with a horizontal strip of shots.
fn gallery<'a>(tokens: Tokens, shots: &'a [DetailShot]) -> Element<'a, Message> {
    let items: Vec<Element<'a, Message>> = shots
        .iter()
        .map(|shot| {
            let picture: Element<'a, Message> = iced::widget::image(shot.image.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Cover)
                .into();

            container(picture)
                .width(Length::Fixed(shot.ratio * SHOT_HEIGHT))
                .height(Length::Fixed(SHOT_HEIGHT))
                .clip(true)
                .style(|_| container::Style {
                    border: Border {
                        radius: SHOT_RADIUS.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                })
                .into()
        })
        .collect();

    let strip = row(items)
        .spacing(GALLERY_SPACING)
        .align_y(Alignment::Center);

    container(
        ScrollViewHorizontal::new(tokens, strip)
            .scrollbar_left(GALLERY_SCROLLBAR)
            .scrollbar_right(GALLERY_SCROLLBAR)
            .view(),
    )
    .width(Length::Fill)
    .height(Length::Fixed(GALLERY_HEIGHT))
    .padding(Padding {
        top: GALLERY_INSET_Y,
        right: GALLERY_INSET_X,
        bottom: GALLERY_INSET_Y,
        left: GALLERY_INSET_X,
    })
    .style(move |_| container::Style {
        background: Some(Background::Color(tokens.surface_0)),
        border: Border {
            radius: GALLERY_RADIUS.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

/// The pill's fill, faded with the press `opacity: touch.pressed ? 0.9 : 1.0`
/// the `.slint` put on the whole box.
fn pill_style(fill: Color, label: Color, status: button::Status) -> button::Style {
    let fade = match status {
        button::Status::Pressed => PRESSED_ALPHA,
        // The `.slint` pill is never disabled; one drawn without a message stays
        // at full strength.
        button::Status::Active | button::Status::Hovered | button::Status::Disabled => 1.0,
    };

    button::Style {
        background: Some(Background::Color(with_alpha(fill, fade))),
        text_color: with_alpha(label, fade),
        border: Border {
            radius: PILL_RADIUS.into(),
            ..Border::default()
        },
        ..button::Style::default()
    }
}

/// The heart's fill: `surface-0` while pressed, `surface-1` while hovered, and
/// nothing at rest.
fn heart_style(tokens: Tokens, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Pressed => tokens.surface_0,
        button::Status::Hovered => tokens.surface_1,
        button::Status::Active | button::Status::Disabled => Color::TRANSPARENT,
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: with_alpha(tokens.default_text_color, ENTRY_ALPHA),
        border: Border {
            radius: HEART_RADIUS.into(),
            ..Border::default()
        },
        shadow: Shadow::default(),
        ..button::Style::default()
    }
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{DetailBody, DetailPanel, DetailPill, Message, MetadataEntry};
    use crate::graphics::Tokens;

    #[test]
    fn a_metadata_entry_is_one_twenty_pixel_line() {
        let entry = MetadataEntry::new(Tokens::default())
            .icon("download")
            .text("1,204,331")
            .divider(true);
        let view: Element<'_, Message, Theme> = entry.view();
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(20.0));
    }

    #[test]
    fn the_pill_is_forty_pixels_of_the_face_its_kind_names() {
        let pill = DetailPill::new(Tokens::default())
            .kind("cancel")
            .cancel_label("Cancel");
        assert_eq!(pill.face().0, "xmark");
        let view: Element<'_, Message, Theme> = pill.view();
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(40.0));
    }

    #[test]
    fn an_installed_pill_says_remove_only_while_the_pointer_is_on_it() {
        let resting = DetailPill::new(Tokens::default())
            .kind("installed")
            .installed_label("Downloaded");
        assert_eq!(resting.face().0, "checkmark-outline");

        let hovered = DetailPill::new(Tokens::default())
            .kind("installed")
            .removing(true)
            .remove_label("Remove");
        assert_eq!(hovered.face().0, "trash");
    }

    #[test]
    fn a_pack_only_ever_downloads_or_cancels() {
        let pack = DetailBody::new(Tokens::default())
            .can_remove(false)
            .checking_installed(true)
            .installed(true);
        assert_eq!(pack.action(), "download");

        let running = DetailBody::new(Tokens::default())
            .can_remove(false)
            .operating(true);
        assert_eq!(running.action(), "cancel");

        let asking = DetailBody::new(Tokens::default()).checking_installed(true);
        assert_eq!(asking.action(), "checking");

        let done = DetailBody::new(Tokens::default()).installed(true);
        assert_eq!(done.action(), "installed");
    }

    #[test]
    fn the_body_fills_the_panel_a_loading_one_included() {
        let loading: Element<'_, Message, Theme> = DetailBody::new(Tokens::default())
            .remote_kind("packs")
            .loading(true)
            .title("Modpack info")
            .view();
        assert_eq!(loading.as_widget().size_hint().width, Length::Fill);

        let body: Element<'_, Message, Theme> = DetailBody::new(Tokens::default()).view();
        assert_eq!(body.as_widget().size_hint().height, Length::Fill);
    }

    #[test]
    fn a_closed_panel_draws_nothing_and_an_open_one_takes_the_window() {
        let body: Element<'_, Message, Theme> = DetailBody::new(Tokens::default()).view();
        let closed: Element<'_, Message, Theme> = DetailPanel::new(Tokens::default(), body)
            .open(false)
            .window_size(iced::Size::new(1280.0, 720.0))
            .view();
        assert_eq!(
            closed.as_widget().size_hint(),
            iced::Size::new(Length::Fill, Length::Fill)
        );

        let body: Element<'_, Message, Theme> = DetailBody::new(Tokens::default()).view();
        let open: Element<'_, Message, Theme> = DetailPanel::new(Tokens::default(), body)
            .open(true)
            .window_size(iced::Size::new(1280.0, 720.0))
            .view();
        assert_eq!(
            open.as_widget().size_hint(),
            iced::Size::new(Length::Fill, Length::Fill)
        );
    }
}
