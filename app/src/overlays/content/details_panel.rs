// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The project detail panel: metadata, action pills, installed controls, README body and gallery.
//!
//! iced cannot measure an image's natural size, so gallery shots carry their aspect ratio from the caller.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::widget::button;
use iced::widget::text::Wrapping;
use iced::widget::{Faded, Space, column, container, image, row, text};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Event, Font, Length, Padding,
    Pixels, Shadow, Size, alignment, font, mouse, window,
};

use crate::graphics::color_mix;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::{ScrollView, ScrollViewHorizontal};
use crate::graphics::widgets::{AppIcon, HeaderBar, Link, Loading, Progress, TooltipArea};
use crate::overlays::content::model::{Platform, RemoteKind};
use crate::overlays::overlay_panel::OverlayPanel;

/// What the detail page's main action represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DetailsActionKind {
    #[default]
    Download,
    Cancel,
    Installed,
    Checking,
}

const HEADER_ICON_PACKS: &str = "package";
const HEADER_ICON: &str = "extension-puzzle-outline";

const ENTRY_HEIGHT: f32 = 20.0;
const ENTRY_ICON: f32 = 18.0;
const ENTRY_TEXT: f32 = 14.0;
const ENTRY_SPACING: f32 = 5.0;

const ENTRY_ALPHA: f32 = 0.9;

const PILL_HEIGHT: f32 = 34.0;
const PILL_RADIUS: f32 = 8.0;

const FACE_PADDING: f32 = 14.0;
const FACE_SPACING: f32 = 6.0;
const FACE_LABEL: f32 = 13.0;
const FACE_ICON: f32 = 16.0;
const CANCEL_ICON: f32 = 15.0;
const INSTALLED_ICON: f32 = 17.0;

const LOADING_BLOCK: f32 = 112.0;
const LOADING_OFFSET: f32 = 40.0;
const LOADING_SPINNER: f32 = 32.0;
const LOADING_STROKE: f32 = 4.0;
const LOADING_GAP: f32 = 8.0;

const INNER_PADDING_X: f32 = 24.0;
const INNER_PADDING_Y: f32 = 8.0;
const INNER_SPACING: f32 = 16.0;

const ICON_BOX: f32 = 88.0;
const ICON_RADIUS: f32 = 12.0;
const ICON_GAP: f32 = 16.0;
const ICON_SPINNER: f32 = 24.0;
const ICON_SPINNER_STROKE: f32 = 4.0;
const ICON_SPINNER_GAP: f32 = 8.0;

const TITLE_SIZE: f32 = 24.0;
const TITLE_ALPHA: f32 = 0.92;

const INFO_SPACING: f32 = 8.0;

const METADATA_SPACING: f32 = 16.0;

const DESCRIPTION_SIZE: f32 = 14.0;
const DESCRIPTION_ALPHA: f32 = 0.88;

const ACTION_HEIGHT: f32 = 34.0;
const ACTION_SPACING: f32 = 8.0;

const CHECKING_WIDTH: f32 = 96.0;
const CHECKING_ALPHA: f32 = 0.6;
const CHECKING_SPINNER: f32 = 16.0;
const CHECKING_STROKE: f32 = 5.0;

const CIRCLE_BTN_BOX: f32 = 34.0;
const CIRCLE_BTN_RADIUS: f32 = CIRCLE_BTN_BOX / 2.0;
const CIRCLE_BTN_ICON: f32 = 19.0;

const PROGRESS_WIDTH: f32 = 180.0;
const PROGRESS_HEIGHT: f32 = 36.0;
const PROGRESS_SPACING: f32 = 4.0;
const PROGRESS_LABEL: f32 = 12.0;

const META_PILL_HEIGHT: f32 = 24.0;
const META_PILL_RADIUS: f32 = 6.0;
const META_PILL_PAD_X: f32 = 9.0;
const META_PILL_TEXT: f32 = 12.0;
const META_PILL_ICON: f32 = 14.0;
const META_TINT_MIX: f32 = 0.7;
const META_TINT_ALPHA: f32 = 0.5;
const FILE_NAME_MAX_WIDTH: f32 = 240.0;

const GALLERY_HEIGHT: f32 = 252.0;
const GALLERY_RADIUS: f32 = 8.0;
const GALLERY_INSET_X: f32 = 24.0;
const GALLERY_INSET_Y: f32 = 16.0;
const SHOT_HEIGHT: f32 = 204.0;
const SHOT_RADIUS: f32 = 8.0;
const GALLERY_SPACING: f32 = 12.0;
const GALLERY_SPINNER: f32 = 28.0;
const GALLERY_SPINNER_STROKE: f32 = 4.0;
const GALLERY_SPINNER_GAP: f32 = 8.0;

const GALLERY_SCROLLBAR: f32 = 8.0;

/// One fact beside the title: a glyph and its label.
pub struct MetadataEntry<'a> {
    tokens: Tokens,
    icon: &'a str,
    text: String,
    link: bool,
    on_press: Option<Message>,
}

impl<'a> MetadataEntry<'a> {
    /// The defaults: no glyph, no text, nothing to click.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            icon: "",
            text: String::new(),
            link: false,
            on_press: None,
        }
    }

    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = icon;
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn link(mut self, link: bool) -> Self {
        self.link = link;
        self
    }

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
                .wrapping(Wrapping::None)
                .into();
            match on_press {
                Some(message) => iced::widget::mouse_area(label).on_press(message).into(),
                None => label,
            }
        };

        row![
            AppIcon::new(tokens, self.icon)
                .size(ENTRY_ICON)
                .color(tokens.mauve)
                .view(),
            label,
        ]
        .spacing(ENTRY_SPACING)
        .height(Length::Fixed(ENTRY_HEIGHT))
        .align_y(Alignment::Center)
        .into()
    }
}

#[derive(Debug, Clone)]
pub struct DetailShot {
    pub url: String,
    pub image: Option<image::Handle>,
    pub ratio: f32,
}

/// The detail row's primary action pill (Download or Cancel).
pub struct DetailPill {
    tokens: Tokens,
    kind: DetailsActionKind,
    on_press: Option<Message>,
}

impl DetailPill {
    /// A download pill.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            kind: DetailsActionKind::Download,
            on_press: None,
        }
    }

    pub fn kind(mut self, kind: DetailsActionKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn on_press(mut self, on_press: Message) -> Self {
        self.on_press = Some(on_press);
        self
    }

    #[cfg(test)]
    fn face(&self) -> (&'static str, f32, &'static str) {
        match self.kind {
            DetailsActionKind::Cancel => (
                "xmark",
                CANCEL_ICON,
                crate::localization::content::details_panel::cancel(),
            ),
            DetailsActionKind::Installed => (
                "checkmark-outline",
                INSTALLED_ICON,
                crate::localization::content::details_panel::downloaded(),
            ),
            DetailsActionKind::Download | DetailsActionKind::Checking => (
                "download",
                FACE_ICON,
                crate::localization::content::details_panel::download(),
            ),
        }
    }

    pub fn view(self) -> Element<'static, Message> {
        let tokens = self.tokens;
        let (glyph, size, label, fill, hover_fill) = match self.kind {
            DetailsActionKind::Cancel => (
                "xmark",
                CANCEL_ICON,
                crate::localization::content::details_panel::cancel(),
                tokens.mauve,
                mix_color(tokens.mauve, tokens.pink, 0.25),
            ),
            DetailsActionKind::Installed => (
                "checkmark-outline",
                INSTALLED_ICON,
                crate::localization::content::details_panel::downloaded(),
                tokens.green,
                mix_color(tokens.green, tokens.teal, 0.25),
            ),
            DetailsActionKind::Download | DetailsActionKind::Checking => (
                "download",
                FACE_ICON,
                crate::localization::content::details_panel::download(),
                tokens.blue,
                mix_color(tokens.blue, tokens.sapphire, 0.30),
            ),
        };

        action_pill(
            tokens,
            glyph,
            size,
            label,
            fill,
            hover_fill,
            tokens.text_inverse,
            self.on_press,
        )
    }
}

/// A borderless, full-radius action pill matching `InstanceSummary`'s launch
/// pill and the launcher's flat Catppuccin surface palette.
#[allow(clippy::too_many_arguments)]
fn action_pill(
    tokens: Tokens,
    glyph: &'static str,
    icon_size: f32,
    label: &'static str,
    fill: Color,
    hover_fill: Color,
    ink: Color,
    on_press: Option<Message>,
) -> Element<'static, Message> {
    let face: Element<'static, Message> = row![
        AppIcon::new(tokens, glyph)
            .size(icon_size)
            .color(ink)
            .view(),
        text(label.to_owned())
            .size(Pixels(FACE_LABEL))
            .font(Font {
                weight: font::Weight::Medium,
                ..tokens.body_font()
            })
            .line_height(1.0)
            .color(ink)
            .wrapping(Wrapping::None),
    ]
    .spacing(FACE_SPACING)
    .align_y(Alignment::Center)
    .width(Length::Shrink)
    .into();

    Element::new(ActionPillWidget {
        fill,
        hover_fill,
        face,
        on_press,
    })
}

struct ActionPillWidget {
    fill: Color,
    hover_fill: Color,
    face: Element<'static, Message>,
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

impl Widget<Message, iced::Theme, iced::Renderer> for ActionPillWidget {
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
        let width_limit = (limits.max().width - 2.0 * FACE_PADDING).max(0.0);
        let child_limits = layout::Limits::new(Size::ZERO, Size::new(width_limit, PILL_HEIGHT));
        let node = self
            .face
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &child_limits);
        let row_size = node.size();
        let width = (row_size.width + 2.0 * FACE_PADDING).min(limits.max().width);
        let size = Size::new(width, PILL_HEIGHT);
        let positioned = node.move_to(iced::Point::new(
            (width - row_size.width) / 2.0,
            (PILL_HEIGHT - row_size.height) / 2.0,
        ));
        layout::Node::with_children(size, vec![positioned])
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.face)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.face));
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
            if let (Some(child_layout), Some(child_tree)) =
                (layout.children().next(), tree.children.get_mut(0))
            {
                self.face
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
        let hovered = cursor.is_over(layout.bounds());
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
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.pressed => {
                state.pressed = false;
                if hovered && let Some(message) = &self.on_press {
                    shell.publish(message.clone());
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target = f32::from(state.hovered);
                if state.last_hovered != state.hovered {
                    state.hover.go_mut(target, *now);
                    state.last_hovered = state.hovered;
                }
                state.value = state.hover.interpolate_with(|value| value, *now);
                if state.hover.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
        if let (Some(child_layout), Some(child_tree)) =
            (layout.children().next(), tree.children.get_mut(0))
        {
            self.face.as_widget_mut().update(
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
        let fill = mix_color(self.fill, self.hover_fill, hover);
        let opacity = if state.pressed { 0.88 } else { 1.0 };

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
                a: fill.a * opacity,
                ..fill
            }),
        );

        if let Some(child_layout) = layout.children().next() {
            renderer.with_group(
                child_layout.bounds(),
                renderer::Group::opacity(opacity),
                |renderer| {
                    self.face.as_widget().draw(
                        &tree.children[0],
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

/// The detail panel's shared body: a header, the project's hero block,
/// borderless action pills and status tags, the README and the gallery.
pub struct DetailBody<'a> {
    tokens: Tokens,
    platform: Platform,
    remote_kind: RemoteKind,
    loading: bool,
    local_only: bool,
    title: String,
    icon: Option<image::Handle>,
    icon_loading: bool,
    project_url: String,
    source: String,
    source_label: String,
    source_is_github: bool,
    downloads: String,
    followers: String,
    has_followers: bool,
    description: String,
    gallery: &'a [DetailShot],
    favorited: bool,
    can_remove: bool,
    installed: bool,
    installed_version: String,
    installed_file_name: String,
    mod_disabled: bool,
    upgrade_version: Option<String>,
    checking_installed: bool,
    operating: bool,
    progress: f32,
    progress_max: f32,
    progress_text: String,
    body: Option<Element<'a, Message>>,
}

impl<'a> DetailBody<'a> {
    /// The defaults: nothing loaded, a `mods` page, no gallery.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            platform: Platform::Modrinth,
            remote_kind: RemoteKind::Mods,
            loading: false,
            local_only: false,
            title: String::new(),
            icon: None,
            icon_loading: false,
            project_url: String::new(),
            source: String::new(),
            source_label: String::new(),
            source_is_github: false,
            downloads: String::new(),
            followers: String::new(),
            has_followers: false,
            description: String::new(),
            gallery: &[],
            favorited: false,
            can_remove: true,
            installed: false,
            installed_version: String::new(),
            installed_file_name: String::new(),
            mod_disabled: false,
            upgrade_version: None,
            checking_installed: false,
            operating: false,
            progress: 0.0,
            progress_max: 0.0,
            progress_text: String::new(),
            body: None,
        }
    }

    pub(crate) fn platform(mut self, platform: Platform) -> Self {
        self.platform = platform;
        self
    }

    pub fn remote_kind(mut self, remote_kind: RemoteKind) -> Self {
        self.remote_kind = remote_kind;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// True when viewing a local jar with no Modrinth/CurseForge identity.
    pub fn local_only(mut self, local_only: bool) -> Self {
        self.local_only = local_only;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn icon(mut self, icon: impl Into<Option<image::Handle>>) -> Self {
        self.icon = icon.into();
        self
    }

    pub fn icon_loading(mut self, icon_loading: bool) -> Self {
        self.icon_loading = icon_loading;
        self
    }

    pub fn project_url(mut self, url: impl Into<String>) -> Self {
        self.project_url = url.into();
        self
    }

    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = source.into();
        self
    }

    pub fn source_label(mut self, source_label: impl Into<String>) -> Self {
        self.source_label = source_label.into();
        self
    }

    pub fn source_is_github(mut self, source_is_github: bool) -> Self {
        self.source_is_github = source_is_github;
        self
    }

    pub fn downloads(mut self, downloads: impl Into<String>) -> Self {
        self.downloads = downloads.into();
        self
    }

    pub fn followers(mut self, followers: impl Into<String>) -> Self {
        self.followers = followers.into();
        self
    }

    pub fn has_followers(mut self, has_followers: bool) -> Self {
        self.has_followers = has_followers;
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn gallery(mut self, gallery: &'a [DetailShot]) -> Self {
        self.gallery = gallery;
        self
    }

    pub fn favorited(mut self, favorited: bool) -> Self {
        self.favorited = favorited;
        self
    }

    pub fn can_remove(mut self, can_remove: bool) -> Self {
        self.can_remove = can_remove;
        self
    }

    pub fn installed(mut self, installed: bool) -> Self {
        self.installed = installed;
        self
    }

    /// The installed version string shown in the status metadata strip.
    pub fn installed_version(mut self, installed_version: impl Into<String>) -> Self {
        self.installed_version = installed_version.into();
        self
    }

    /// The primary installed file's name on disk.
    pub fn installed_file_name(mut self, file_name: impl Into<String>) -> Self {
        self.installed_file_name = file_name.into();
        self
    }

    /// Whether the installed mod is currently disabled (`.jar.disabled`).
    pub fn mod_disabled(mut self, disabled: bool) -> Self {
        self.mod_disabled = disabled;
        self
    }

    /// Newer compatible version string, when an upgrade is available.
    pub fn upgrade_version(mut self, version: Option<String>) -> Self {
        self.upgrade_version = version;
        self
    }

    pub fn checking_installed(mut self, checking_installed: bool) -> Self {
        self.checking_installed = checking_installed;
        self
    }

    pub fn operating(mut self, operating: bool) -> Self {
        self.operating = operating;
        self
    }

    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    pub fn progress_max(mut self, progress_max: f32) -> Self {
        self.progress_max = progress_max;
        self
    }

    pub fn progress_text(mut self, progress_text: impl Into<String>) -> Self {
        self.progress_text = progress_text.into();
        self
    }

    /// The README, already parsed, with its own callbacks mapped onto
    /// [`Message`] by the caller. `None` draws nothing.
    pub fn body(mut self, body: impl Into<Element<'a, Message>>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// What the primary control state is: transfer running -> cancel; checking
    /// disk -> spinner; installed -> management controls; otherwise -> download.
    fn action(&self) -> DetailsActionKind {
        if self.operating {
            DetailsActionKind::Cancel
        } else if self.can_remove && self.checking_installed {
            DetailsActionKind::Checking
        } else if self.can_remove && self.installed {
            DetailsActionKind::Installed
        } else {
            DetailsActionKind::Download
        }
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let action = self.action();

        let header = HeaderBar::new(tokens, header_title(self.remote_kind).to_owned())
            .icon(if self.remote_kind == RemoteKind::Packs {
                HEADER_ICON_PACKS
            } else {
                HEADER_ICON
            })
            .view();

        let mut sections: Vec<Element<'a, Message>> = vec![header];

        if self.loading {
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
            let mut inner: Vec<Element<'a, Message>> = vec![
                self.project_block(tokens),
                self.action_section(tokens, action),
            ];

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
        let picture: Element<'a, Message> = if self.icon_loading {
            container(
                Loading::new(tokens)
                    .size(ICON_SPINNER)
                    .stroke_width(ICON_SPINNER_STROKE)
                    .gap(ICON_SPINNER_GAP),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
        } else {
            match self.icon.clone() {
                Some(handle) => iced::widget::image(handle)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .content_fit(ContentFit::Cover)
                    .border_radius(ICON_RADIUS)
                    .into(),
                None => Space::new().into(),
            }
        };

        let icon_box = container(picture)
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

        let icon: Element<'a, Message> = if self.installed && self.mod_disabled {
            Faded::new(icon_box, 0.55).radius(ICON_RADIUS).into()
        } else {
            icon_box.into()
        };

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
                    .height(Length::Fixed(28.0))
                    .align_y(alignment::Vertical::Center)
                    .into(),
            );
        }

        if self.local_only {
            lines.push(
                text(crate::localization::content::details_panel::local_mod_hint())
                    .size(Pixels(12.0))
                    .font(tokens.body_font())
                    .color(tokens.subtext_0)
                    .wrapping(Wrapping::Word)
                    .into(),
            );
        } else {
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

            if !self.downloads.is_empty() {
                entries.push(
                    MetadataEntry::new(tokens)
                        .icon("download")
                        .text(self.downloads.clone())
                        .view(),
                );
            }

            if self.has_followers {
                entries.push(
                    MetadataEntry::new(tokens)
                        .icon("heart-outline")
                        .text(self.followers.clone())
                        .view(),
                );
            }

            if !entries.is_empty() {
                lines.push(
                    row(entries)
                        .spacing(METADATA_SPACING)
                        .height(Length::Fixed(ENTRY_HEIGHT))
                        .align_y(Alignment::Center)
                        .wrap()
                        .into(),
                );
            }
        }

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

    /// Flat, borderless action row matching `InstanceSummary`'s pill + circular
    /// icon button grammar, with an inline tinted metadata strip when installed.
    fn action_section(&self, tokens: Tokens, action: DetailsActionKind) -> Element<'a, Message> {
        if action == DetailsActionKind::Installed {
            return self.installed_controls(tokens);
        }

        let mut items: Vec<Element<'a, Message>> = Vec::with_capacity(4);

        if action == DetailsActionKind::Checking {
            items.push(checking_pill(tokens));
        } else {
            let on_press = match action {
                DetailsActionKind::Cancel => Message::RequestCancel,
                _ => Message::Download,
            };

            items.push(
                DetailPill::new(tokens)
                    .kind(action)
                    .on_press(on_press)
                    .view(),
            );
        }

        if !self.local_only {
            items.push(heart_button(tokens, self.favorited));
            if !self.project_url.is_empty() {
                items.push(platform_link_button(
                    tokens,
                    self.platform,
                    self.project_url.clone(),
                ));
            }
        }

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

        row(items)
            .spacing(ACTION_SPACING)
            .height(Length::Fixed(ACTION_HEIGHT))
            .align_y(Alignment::Center)
            .into()
    }

    /// Borderless action bar and tinted status strip for an installed mod or
    /// resource pack.
    fn installed_controls(&self, tokens: Tokens) -> Element<'a, Message> {
        let can_disable = self.remote_kind == RemoteKind::Mods;
        let has_upgrade = !self.local_only && self.upgrade_version.is_some();

        let mut pills: Vec<Element<'a, Message>> = Vec::with_capacity(6);

        if has_upgrade {
            pills.push(action_pill(
                tokens,
                "circle-up",
                FACE_ICON,
                crate::localization::content::details_panel::upgrade(),
                tokens.green,
                mix_color(tokens.green, tokens.teal, 0.25),
                tokens.text_inverse,
                Some(Message::Upgrade),
            ));
        }

        if !self.local_only {
            let (fill, hover, ink) = if has_upgrade || self.mod_disabled {
                (
                    tokens.surface_0,
                    tokens.surface_1,
                    with_alpha(tokens.default_text_color, 0.92),
                )
            } else {
                (
                    tokens.blue,
                    mix_color(tokens.blue, tokens.sapphire, 0.30),
                    tokens.text_inverse,
                )
            };
            pills.push(action_pill(
                tokens,
                "swap-horizontal-outline",
                FACE_ICON,
                crate::localization::content::details_panel::switch_version(),
                fill,
                hover,
                ink,
                Some(Message::SwitchVersion),
            ));
        }

        if can_disable {
            let (icon, label, fill, hover, ink) = if self.mod_disabled {
                (
                    "play-circle-outline",
                    crate::localization::content::details_panel::enable(),
                    tokens.green,
                    mix_color(tokens.green, tokens.teal, 0.25),
                    tokens.text_inverse,
                )
            } else {
                (
                    "pause-circle-outline",
                    crate::localization::content::details_panel::disable(),
                    tokens.surface_0,
                    tokens.surface_1,
                    with_alpha(tokens.default_text_color, 0.92),
                )
            };
            pills.push(action_pill(
                tokens,
                icon,
                FACE_ICON,
                label,
                fill,
                hover,
                ink,
                Some(Message::ToggleDisabled),
            ));
        }

        // Secondary icon-only actions matching `InstanceSummary`'s circular
        // action row: open folder, remove (warms red on hover), favorite.
        if !self.installed_file_name.is_empty() {
            pills.push(circle_icon_button(
                tokens,
                "folder-outline",
                crate::localization::content::details_panel::open_folder(),
                with_alpha(tokens.default_text_color, ENTRY_ALPHA),
                with_alpha(tokens.default_text_color, ENTRY_ALPHA),
                tokens.surface_1,
                Message::OpenInstalledFolder,
            ));
        }

        pills.push(circle_icon_button(
            tokens,
            "trash",
            crate::localization::content::details_panel::remove(),
            with_alpha(tokens.default_text_color, 0.80),
            tokens.red,
            with_alpha(tokens.red, 0.16),
            Message::Remove,
        ));

        if !self.local_only {
            pills.push(heart_button(tokens, self.favorited));
            if !self.project_url.is_empty() {
                pills.push(platform_link_button(
                    tokens,
                    self.platform,
                    self.project_url.clone(),
                ));
            }
        }

        let action_row = row(pills)
            .spacing(ACTION_SPACING)
            .height(Length::Fixed(ACTION_HEIGHT))
            .align_y(Alignment::Center);

        // Borderless tinted metadata strip (matching `InstanceSummary::MetaItem`)
        // showing installed/disabled state, current version, upgrade target and file name.
        let mut meta: Vec<Element<'a, Message>> = Vec::with_capacity(4);

        let (status_icon, status_text, status_accent) = if self.mod_disabled {
            (
                "pause-circle-outline",
                if self.installed_version.is_empty() {
                    crate::localization::content::details_panel::disabled_status().to_owned()
                } else {
                    format!(
                        "{} · {}",
                        crate::localization::content::details_panel::disabled_status(),
                        self.installed_version
                    )
                },
                tokens.peach,
            )
        } else {
            (
                "checkmark-outline",
                if self.installed_version.is_empty() {
                    crate::localization::content::details_panel::installed_status().to_owned()
                } else {
                    self.installed_version.clone()
                },
                tokens.green,
            )
        };
        meta.push(tinted_meta_pill(
            tokens,
            status_icon,
            status_text,
            status_accent,
        ));

        if let Some(target) = self.upgrade_version.as_ref().filter(|_| !self.local_only) {
            meta.push(tinted_meta_pill(
                tokens,
                "circle-up",
                crate::localization::content::details_panel::upgrade_to().replace("{}", target),
                tokens.teal,
            ));
        }

        if !self.installed_file_name.is_empty() {
            let shown = crate::graphics::layout::elide_one_line::<iced::Renderer>(
                &self.installed_file_name,
                tokens.body_font(),
                META_PILL_TEXT,
                1.0,
                FILE_NAME_MAX_WIDTH,
            );
            meta.push(
                text(shown)
                    .size(Pixels(META_PILL_TEXT))
                    .font(tokens.body_font())
                    .color(tokens.subtext_0)
                    .wrapping(Wrapping::None)
                    .into(),
            );
        }

        let meta_row = row(meta).spacing(8.0).align_y(Alignment::Center).wrap();

        column![action_row, meta_row]
            .spacing(10.0)
            .width(Length::Fill)
            .into()
    }
}

/// Borderless tinted metadata chip using the same color-mix formula as
/// `InstanceSummary::MetaItem`.
fn tinted_meta_pill<'a>(
    tokens: Tokens,
    icon: &'a str,
    label: String,
    tint: Color,
) -> Element<'a, Message> {
    let background = with_alpha(
        color_mix(tokens.surface_1, tint, META_TINT_MIX),
        META_TINT_ALPHA,
    );

    let content = row![
        AppIcon::new(tokens, icon)
            .size(META_PILL_ICON)
            .color(tint)
            .view(),
        text(label)
            .size(Pixels(META_PILL_TEXT))
            .font(Font {
                weight: font::Weight::Medium,
                ..tokens.body_font()
            })
            .line_height(1.0)
            .color(tint)
            .wrapping(Wrapping::None),
    ]
    .spacing(5.0)
    .align_y(Alignment::Center);

    container(content)
        .height(Length::Fixed(META_PILL_HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: META_PILL_PAD_X,
            bottom: 0.0,
            left: META_PILL_PAD_X,
        })
        .align_y(alignment::Vertical::Center)
        .style(move |_| container::Style {
            background: Some(Background::Color(background)),
            border: Border {
                radius: META_PILL_RADIUS.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn header_title(remote_kind: RemoteKind) -> &'static str {
    match remote_kind {
        RemoteKind::Mods => crate::localization::content::details_panel::mod_info(),
        RemoteKind::ResourcePacks => {
            crate::localization::content::details_panel::resource_pack_info()
        }
        RemoteKind::Packs => crate::localization::content::details_panel::modpack_info(),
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

    /// Whether a project is open.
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
            .panel_background(self.tokens.base)
            .window_size(self.window_size)
            .on_closed(Message::Close)
            .view()
    }
}

/// The panel's callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    OpenSource(String),
    /// A running download's cancel pill.
    RequestCancel,
    Remove,
    /// Opens the version selection modal to download a version.
    Download,
    /// Opens the version selection modal to switch the installed version.
    SwitchVersion,
    /// Upgrades directly to the newest compatible release.
    Upgrade,
    /// Toggles the installed mod between enabled and disabled.
    ToggleDisabled,
    /// Reveals the installed file in the system file manager.
    OpenInstalledFolder,
    ToggleFavorite,
    /// A link in the README was clicked.
    LinkClicked(String),
    /// A README section was toggled.
    SectionToggled(usize),
    Close,
}

fn platform_link_button<'a>(
    tokens: Tokens,
    platform: Platform,
    url: String,
) -> Element<'a, Message> {
    let hint = match platform {
        Platform::Modrinth => crate::localization::content::details_panel::open_on_modrinth(),
        Platform::CurseForge => crate::localization::content::details_panel::open_on_curseforge(),
    };
    let ink = with_alpha(tokens.default_text_color, ENTRY_ALPHA);
    circle_icon_button(
        tokens,
        "open-outline",
        hint,
        ink,
        tokens.blue,
        tokens.surface_1,
        Message::OpenSource(url),
    )
}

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

fn heart_button<'a>(tokens: Tokens, favorited: bool) -> Element<'a, Message> {
    let icon = if favorited { "heart" } else { "heart-outline" };
    let hint = if favorited {
        crate::localization::content::details_panel::remove_from_favorites()
    } else {
        crate::localization::content::details_panel::add_to_favorites()
    };
    let ink = if favorited {
        tokens.red
    } else {
        with_alpha(tokens.default_text_color, ENTRY_ALPHA)
    };
    circle_icon_button(
        tokens,
        icon,
        hint,
        ink,
        ink,
        tokens.surface_1,
        Message::ToggleFavorite,
    )
}

/// Circular icon-only action button matching `InstanceSummary`'s action row.
fn circle_icon_button<'a>(
    tokens: Tokens,
    icon: &'static str,
    hint: &'static str,
    rest_ink: Color,
    hover_ink: Color,
    hover_bg: Color,
    message: Message,
) -> Element<'a, Message> {
    let glyph = AppIcon::new(tokens, icon)
        .size(CIRCLE_BTN_ICON)
        .color(rest_ink)
        .view();

    let btn = button(glyph)
        .padding(Padding::ZERO)
        .width(Length::Fixed(CIRCLE_BTN_BOX))
        .height(Length::Fixed(CIRCLE_BTN_BOX))
        .style(move |_theme, status| {
            let (background, text_color) = match status {
                button::Status::Pressed => (tokens.surface_2, hover_ink),
                button::Status::Hovered => (hover_bg, hover_ink),
                button::Status::Active | button::Status::Disabled => (Color::TRANSPARENT, rest_ink),
            };
            button::Style {
                background: Some(Background::Color(background)),
                text_color,
                border: Border {
                    radius: CIRCLE_BTN_RADIUS.into(),
                    ..Border::default()
                },
                shadow: Shadow::default(),
                ..button::Style::default()
            }
        })
        .on_press(message);

    TooltipArea::new(tokens, hint.to_owned())
        .show_on_press(false)
        .view(btn)
}

fn gallery<'a>(tokens: Tokens, shots: &'a [DetailShot]) -> Element<'a, Message> {
    let items: Vec<Element<'a, Message>> = shots
        .iter()
        .map(|shot| {
            let (content, background): (Element<'a, Message>, Option<Background>) =
                match shot.image.clone() {
                    Some(handle) => (
                        iced::widget::image(handle)
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .content_fit(ContentFit::Cover)
                            .border_radius(SHOT_RADIUS)
                            .into(),
                        None,
                    ),
                    None => (
                        container(
                            Loading::new(tokens)
                                .size(GALLERY_SPINNER)
                                .stroke_width(GALLERY_SPINNER_STROKE)
                                .gap(GALLERY_SPINNER_GAP),
                        )
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .center_x(Length::Fill)
                        .center_y(Length::Fill)
                        .into(),
                        Some(Background::Color(tokens.surface_1)),
                    ),
                };

            container(content)
                .width(Length::Fixed(shot.ratio * SHOT_HEIGHT))
                .height(Length::Fixed(SHOT_HEIGHT))
                .clip(true)
                .style(move |_| container::Style {
                    background,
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

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{DetailBody, DetailPanel, DetailPill, DetailsActionKind, Message, MetadataEntry};
    use crate::graphics::Tokens;
    use crate::overlays::content::model::{Platform, RemoteKind};

    #[test]
    fn a_metadata_entry_is_one_twenty_pixel_line() {
        let entry = MetadataEntry::new(Tokens::default())
            .icon("download")
            .text("1.2M");
        let view: Element<'_, Message, Theme> = entry.view();
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(20.0));
    }

    #[test]
    fn the_pill_is_thirty_four_pixels_of_the_face_its_kind_names() {
        let pill = DetailPill::new(Tokens::default()).kind(DetailsActionKind::Cancel);
        assert_eq!(pill.face().0, "xmark");
        let view: Element<'_, Message, Theme> = pill.view();
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(34.0));
    }

    #[test]
    fn a_pack_only_ever_downloads_or_cancels() {
        let pack = DetailBody::new(Tokens::default())
            .can_remove(false)
            .checking_installed(true)
            .installed(true);
        assert_eq!(pack.action(), DetailsActionKind::Download);

        let running = DetailBody::new(Tokens::default())
            .can_remove(false)
            .operating(true);
        assert_eq!(running.action(), DetailsActionKind::Cancel);

        let asking = DetailBody::new(Tokens::default()).checking_installed(true);
        assert_eq!(asking.action(), DetailsActionKind::Checking);

        let done = DetailBody::new(Tokens::default()).installed(true);
        assert_eq!(done.action(), DetailsActionKind::Installed);
    }

    #[test]
    fn an_installed_mod_renders_controls_in_all_states() {
        let installed: Element<'_, Message, Theme> = DetailBody::new(Tokens::default())
            .remote_kind(RemoteKind::Mods)
            .title("Sodium")
            .installed(true)
            .installed_version("0.6.5")
            .installed_file_name("sodium-0.6.5.jar")
            .upgrade_version(Some("0.6.8".into()))
            .view();
        assert_eq!(installed.as_widget().size_hint().height, Length::Fill);

        let disabled: Element<'_, Message, Theme> = DetailBody::new(Tokens::default())
            .remote_kind(RemoteKind::Mods)
            .title("Sodium")
            .installed(true)
            .mod_disabled(true)
            .local_only(true)
            .view();
        assert_eq!(disabled.as_widget().size_hint().height, Length::Fill);
    }

    #[test]
    fn the_body_fills_the_panel_a_loading_one_included() {
        let loading: Element<'_, Message, Theme> = DetailBody::new(Tokens::default())
            .remote_kind(RemoteKind::Packs)
            .loading(true)
            .title("Modpack info")
            .view();
        assert_eq!(loading.as_widget().size_hint().width, Length::Fill);

        let body: Element<'_, Message, Theme> = DetailBody::new(Tokens::default()).view();
        assert_eq!(body.as_widget().size_hint().height, Length::Fill);

        let icon_loading: Element<'_, Message, Theme> =
            DetailBody::new(Tokens::default()).icon_loading(true).view();
        assert_eq!(icon_loading.as_widget().size_hint().height, Length::Fill);

        let shots = [super::DetailShot {
            url: "https://example.invalid/shot.png".into(),
            image: None,
            ratio: 16.0 / 9.0,
        }];
        let with_loading_gallery: Element<'_, Message, Theme> =
            DetailBody::new(Tokens::default()).gallery(&shots).view();
        assert_eq!(
            with_loading_gallery.as_widget().size_hint().height,
            Length::Fill
        );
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
