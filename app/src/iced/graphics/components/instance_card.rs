// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `display/instance-card.slint`: the instance card. The instance settings and
//! the delete-confirmation dialog draw the same block, so it is one component
//! rather than two near-copies.
//!
//! The card is the lavender frame and the content card inset into it. Both are
//! a `container` carrying a `Border` radius: the `.slint` file's two `Path`
//! outlines are lines and arcs only, so a radius is them exactly, and only the
//! frame's punch-out is lost with the path.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * The frame is one path with the content card punched out of it, so the
//!   card's translucent fill lands on whatever is behind the card. Two nested
//!   boxes paint the frame first and the fill over it, which leaves the card
//!   body tinted by the frame's lavender where the punch-out keeps it clear. A
//!   `canvas::Fill` with `fill::Rule::EvenOdd` would draw the same ring, at the
//!   cost of the two containers.
//! * `clip: true` clips the content card's children to its rounded box in
//!   Slint. iced's `container::clip` narrows the viewport to the bounds
//!   rectangle, so a corner clips square; the background picture carries the
//!   corner radii itself, which is the only place the difference showed.
//! * `overflow: elide` on the title: the text is measured 30px short of the
//!   row, as the `.slint` file does it, but a name long enough to elide is
//!   clipped by the content card rather than ended in an ellipsis.
//! * The title row's `TouchArea` is the row's own widget state, which is what
//!   animates the edit glyph's `transform-scale`; the `.slint` file's action of
//!   clearing the focus manager is left to the screen, because iced has no
//!   window-wide focus to clear.
//! * `init => self.focus()` and `changed has-focus` on the name field: a `view`
//!   cannot focus a widget, and iced reports no blur. [`InstanceCard::name_input_id`]
//!   names the field so a screen can run `operation::focus` with the id when it
//!   sets `name_editing`.
//! * `name-edited` fires on every change in Slint, once `name` has been written.
//!   iced reports the change itself, so the write-back carries it:
//!   [`InstanceCard::on_name_input`] is where a screen does what `name-edited`
//!   did. [`InstanceCard::on_name_edited`] is the extra report iced can give and
//!   Slint's edit has no use for — Enter in the field, the one point a screen can
//!   end an edit from without a blur.
//! * `if root.has-background && root.card-background.width > 0` guards the
//!   picture: an `image::Handle` cannot be measured from a `view`, so the card
//!   draws it whenever it was handed one and `has_background` is set.

use std::rc::Rc;
use std::time::Duration;

use iced::advanced::graphics::geometry;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::LineHeight;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::Animation;
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::canvas;
use iced::widget::image;
use iced::widget::text::Wrapping;
use iced::widget::{Column, Id, Row, Stack, container, space, text, text_input};
use iced::{
    Alignment, Background, Border, Color, ContentFit, Element, Event, Font, Length, Padding,
    Pixels, Point, Rectangle, Shadow, Size, Theme, Transformation, Vector, alignment, mouse,
    window,
};

use crate::iced_frontend::graphics::icons;
use crate::iced_frontend::graphics::theme::Tokens;

/// `height: 60px`.
const HEIGHT: f32 = 60.0;

/// The frame's `ArcTo` radius.
const FRAME_RADIUS: f32 = 8.0;

/// The content card's `border-radius`.
const CONTENT_RADIUS: f32 = 6.0;

/// `Theme.lavender.with-alpha(0.8)`.
const FRAME_ALPHA: f32 = 0.8;

/// `Theme.surface-0.with-alpha(0.4)`.
const CONTENT_ALPHA: f32 = 0.4;

/// `Rectangle { x: 16px }`: the colour strip the frame shows on the left.
const FRAME_LEFT: f32 = 16.0;

/// The frame's 1px on the other three sides of the content card.
const FRAME_EDGE: f32 = 1.0;

/// The title and the details start 16px into the content card, which puts them
/// at the card's `x: 32px`.
const TEXT_INSET: f32 = 16.0;

/// `name-row.y: 9px` less the content card's 1px frame.
const TITLE_TOP: f32 = 8.0;

const TITLE_HEIGHT: f32 = 16.0;
const TITLE_SIZE: f32 = 16.0;

/// `AppIcon { size: 16px }`.
const EDIT_ICON_SIZE: f32 = 16.0;

/// The glyph sits `4px` past the title's own width.
const EDIT_ICON_GAP: f32 = 4.0;

/// `width: min(self.preferred-width, parent.width - 30px)`: the room the edit
/// glyph keeps for itself.
const TITLE_RESERVE: f32 = 30.0;

const EDIT_ICON_NAME: &str = "create-outline";

/// `y: 9px + 16px + 6px` for the details, so the two rows are 6px apart.
const DETAILS_GAP: f32 = 6.0;

const DETAILS_HEIGHT: f32 = 13.0;
const DETAILS_SIZE: f32 = 11.0;

/// The details row's `spacing`.
const DETAILS_SPACING: f32 = 8.0;

const TAG_HEIGHT: f32 = 13.0;

/// Half of the `12px` the tag adds around its label.
const TAG_PADDING: f32 = 6.0;

/// `border-radius: 100px` on a 13px box, i.e. a pill; both renderers clamp a
/// radius larger than half the box.
const TAG_RADIUS: f32 = 100.0;

/// `Image { x: 100px }`: the picture starts this far into the content card.
const BACKGROUND_INSET: f32 = 100.0;

/// `Theme.default-text-color.transparentize(0.1)`.
const LABEL_ALPHA: f32 = 0.9;

/// `.transparentize(0.1).with-alpha(0.72)`: the labels keep the default colour
/// at 0.72, since `with-alpha` sets the alpha rather than shrinking it.
const SECONDARY_ALPHA: f32 = 0.72;

/// `selection-background-color: Theme.default-text-color.with-alpha(0.3)`.
const SELECTION_ALPHA: f32 = 0.3;

/// `transform-scale: pressed ? 97% : hovered ? 102% : 100%`.
const HOVER_SCALE: f32 = 1.02;
const PRESSED_SCALE: f32 = 0.97;

/// `animate transform-scale { duration: 100ms }`. Slint animates a property
/// with no `easing` on its default curve, which is linear.
const SCALE_DURATION: Duration = Duration::from_millis(100);

/// The fill of the loader tag. The `.slint` file's `tag-color`: the name,
/// lowercased, picks the fill, and an instance with no loader — or one this list
/// does not name — is vanilla and draws the green one.
pub fn tag_color(tokens: Tokens, loader: &str) -> Color {
    match loader.to_lowercase().as_str() {
        "quilt" => tokens.mauve,
        "fabric" => tokens.yellow,
        "forge" => tokens.blue,
        "neoforge" => tokens.peach,
        _ => tokens.green,
    }
}

/// An instance: the frame, the name, the loader and version tag, and the
/// optional playtime line.
pub struct InstanceCard<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = Font>
        + geometry::Renderer
        + iced::advanced::image::Renderer<Handle = image::Handle>,
{
    tokens: Tokens,
    name: &'a str,
    name_editable: bool,
    name_editing: bool,
    name_input_id: Option<Id>,
    loader: &'a str,
    minecraft_version: &'a str,
    has_background: bool,
    card_background: Option<image::Handle>,
    playtime: &'a str,
    playtime_label: &'a str,
    version_always: bool,
    on_name_input: Option<Rc<dyn Fn(String) -> Message + 'a>>,
    on_name_edited: Option<Message>,
    on_name_clicked: Option<Message>,
    _renderer: std::marker::PhantomData<Renderer>,
}

impl<'a, Message, Renderer> InstanceCard<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = Font>
        + geometry::Renderer
        + iced::advanced::image::Renderer<Handle = image::Handle>
        + 'a,
{
    /// The `.slint` component's defaults: an empty, uneditable name, no loader,
    /// no version, no picture and no playtime.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            name: "",
            name_editable: false,
            name_editing: false,
            name_input_id: None,
            loader: "",
            minecraft_version: "",
            has_background: false,
            card_background: None,
            playtime: "",
            playtime_label: "",
            version_always: false,
            on_name_input: None,
            on_name_edited: None,
            on_name_clicked: None,
            _renderer: std::marker::PhantomData,
        }
    }

    /// `name`.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// `name-editable`: whether the title row can be edited at all.
    pub fn name_editable(mut self, name_editable: bool) -> Self {
        self.name_editable = name_editable;
        self
    }

    /// `name-editing`: the title row is swapped for a field.
    pub fn name_editing(mut self, name_editing: bool) -> Self {
        self.name_editing = name_editing;
        self
    }

    /// The id of the name field, for a screen that wants to focus it when it
    /// sets `name_editing`.
    pub fn name_input_id(mut self, id: impl Into<Id>) -> Self {
        self.name_input_id = Some(id.into());
        self
    }

    /// `loader`: the loader's display name, empty for a vanilla instance.
    pub fn loader(mut self, loader: &'a str) -> Self {
        self.loader = loader;
        self
    }

    /// `minecraft-version`.
    pub fn minecraft_version(mut self, minecraft_version: &'a str) -> Self {
        self.minecraft_version = minecraft_version;
        self
    }

    /// `has-background`: whether the instance has a picture to draw.
    pub fn has_background(mut self, has_background: bool) -> Self {
        self.has_background = has_background;
        self
    }

    /// `card-background`: the decoded picture.
    pub fn card_background(mut self, background: image::Handle) -> Self {
        self.card_background = Some(background);
        self
    }

    /// `playtime`: empty draws no playtime row.
    pub fn playtime(mut self, playtime: &'a str) -> Self {
        self.playtime = playtime;
        self
    }

    /// `playtime-label`.
    pub fn playtime_label(mut self, playtime_label: &'a str) -> Self {
        self.playtime_label = playtime_label;
        self
    }

    /// `version-always`: draw the version row even with no version.
    pub fn version_always(mut self, version_always: bool) -> Self {
        self.version_always = version_always;
        self
    }

    /// The `name` property's write-back. Every keystroke reports the whole new
    /// value, which is also where the `.slint` file's `name-edited` fires: iced
    /// reports the change itself rather than a notification after it.
    pub fn on_name_input(mut self, on_name_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_name_input = Some(Rc::new(on_name_input));
        self
    }

    /// The field was submitted with Enter, where a screen can end the edit it
    /// started. Slint ends one on blur instead, which iced does not report.
    pub fn on_name_edited(mut self, message: Message) -> Self {
        self.on_name_edited = Some(message);
        self
    }

    /// `name-clicked`: the title row was clicked while it was not edited.
    pub fn on_name_clicked(mut self, message: Message) -> Self {
        self.on_name_clicked = Some(message);
        self
    }

    pub fn view(&self) -> Element<'a, Message, Theme, Renderer> {
        let tokens = self.tokens;
        let editing = self.name_editing;

        // `if !root.name-editing` guards the title and
        // `if root.name-editable && root.name-editing` guards the field, so a
        // card put into edit mode without an editor draws neither.
        let title = if self.name_editable && editing {
            self.name_field()
        } else if editing {
            space().width(Length::Fill).height(Length::Fill).into()
        } else {
            text(self.name)
                .size(Pixels(TITLE_SIZE))
                .font(tokens.body_font())
                .color(with_alpha(tokens.default_text_color, LABEL_ALPHA))
                .align_x(alignment::Horizontal::Left)
                .align_y(alignment::Vertical::Center)
                .wrapping(Wrapping::None)
                .into()
        };

        let title_row = NameRow {
            tokens,
            title,
            editable: self.name_editable,
            editing,
            on_click: self.on_name_clicked.clone(),
        };

        // `name-row` at y: 9px and `details` at y: 31px, both inside the content
        // card, which is where the 8px and the 6px come from.
        let body = Column::new()
            .spacing(DETAILS_GAP)
            .width(Length::Fill)
            .push(title_row)
            .push(self.details());

        let text_layer = container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: TITLE_TOP,
                right: TEXT_INSET,
                bottom: 0.0,
                left: TEXT_INSET,
            });

        let mut content = Stack::new().width(Length::Fill).height(Length::Fill);
        if let Some(background) = self.background() {
            content = content.push(background);
        }
        let content = content.push(text_layer);

        let card = container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true)
            .style(move |_| filled(with_alpha(tokens.surface_0, CONTENT_ALPHA), CONTENT_RADIUS));

        container(card)
            .width(Length::Fill)
            .height(Length::Fixed(HEIGHT))
            .padding(Padding {
                top: FRAME_EDGE,
                right: FRAME_EDGE,
                bottom: FRAME_EDGE,
                left: FRAME_LEFT,
            })
            .style(move |_| filled(with_alpha(tokens.lavender, FRAME_ALPHA), FRAME_RADIUS))
            .into()
    }

    /// `Image { x: 100px; width: parent.width - 100px; height: 100%; image-fit: cover }`,
    /// flush with the content card's right edge.
    fn background(&self) -> Option<Element<'a, Message, Theme, Renderer>> {
        if !self.has_background {
            return None;
        }

        let handle = self.card_background.clone()?;

        // The picture's two right corners are the content card's, which Slint's
        // rounded clip holds and a rectangular one does not.
        let radius = Radius {
            top_right: CONTENT_RADIUS,
            bottom_right: CONTENT_RADIUS,
            ..Radius::default()
        };

        Some(
            container(
                iced::widget::image(handle)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .content_fit(ContentFit::Cover)
                    .border_radius(radius),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                left: BACKGROUND_INSET,
                ..Padding::ZERO
            })
            .into(),
        )
    }

    /// `name-input`: a bare field over the content card, 16px tall like the
    /// title it replaces.
    fn name_field(&self) -> Element<'a, Message, Theme, Renderer> {
        let tokens = self.tokens;

        let mut field = text_input("", self.name)
            .padding(Padding::ZERO)
            .line_height(LineHeight::Absolute(Pixels(TITLE_HEIGHT)))
            .size(Pixels(TITLE_SIZE))
            .font(tokens.body_font())
            .width(Length::Fill)
            .style(move |_, _| name_field_style(tokens))
            .on_input_maybe(
                self.on_name_input
                    .clone()
                    .map(|on_input| move |value: String| on_input(value)),
            )
            .on_submit_maybe(self.on_name_edited.clone());

        if let Some(id) = &self.name_input_id {
            field = field.id(id.clone());
        }

        field.into()
    }

    /// The tag, the Minecraft version and the playtime, 8px apart.
    fn details(&self) -> Row<'a, Message, Theme, Renderer> {
        let tokens = self.tokens;
        let key = self.loader;
        let loader = if key.is_empty() { "Vanilla" } else { key };

        let tag = container(
            text(loader)
                .size(Pixels(DETAILS_SIZE))
                .font(Font {
                    weight: Weight::Medium,
                    ..tokens.body_font()
                })
                .color(tokens.text_inverse)
                .align_y(alignment::Vertical::Center),
        )
        .height(Length::Fixed(TAG_HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: TAG_PADDING,
            bottom: 0.0,
            left: TAG_PADDING,
        })
        .align_y(alignment::Vertical::Center)
        .style(move |_| filled(tag_color(tokens, key), TAG_RADIUS));

        let mut details = Row::new().spacing(DETAILS_SPACING);
        details = details
            .width(Length::Fill)
            .height(Length::Fixed(DETAILS_HEIGHT))
            .align_y(Alignment::Center)
            .push(tag);

        if self.version_always || !self.minecraft_version.is_empty() {
            details = details.push(
                Row::new()
                    .spacing(0.0)
                    .align_y(Alignment::Center)
                    .push(detail_text::<Message, Renderer>(
                        tokens,
                        "Minecraft: ",
                        Weight::Light,
                        SECONDARY_ALPHA,
                    ))
                    .push(detail_text::<Message, Renderer>(
                        tokens,
                        self.minecraft_version,
                        Weight::Medium,
                        LABEL_ALPHA,
                    )),
            );
        }

        if !self.playtime.is_empty() {
            details = details.push(
                Row::new()
                    .spacing(0.0)
                    .align_y(Alignment::Center)
                    .push(detail_text::<Message, Renderer>(
                        tokens,
                        self.playtime_label,
                        Weight::Light,
                        SECONDARY_ALPHA,
                    ))
                    .push(detail_text::<Message, Renderer>(
                        tokens,
                        self.playtime,
                        Weight::Medium,
                        LABEL_ALPHA,
                    )),
            );
        }

        details
    }
}

impl<'a, Message, Renderer> From<InstanceCard<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = Font>
        + geometry::Renderer
        + iced::advanced::image::Renderer<Handle = image::Handle>
        + 'a,
{
    fn from(card: InstanceCard<'a, Message, Renderer>) -> Self {
        card.view()
    }
}

/// The card's title row: the title, and the edit glyph the row animates.
///
/// It is a widget of its own because the `.slint` row hangs both the click and
/// the glyph's `transform-scale` (102% hovered, 97% pressed, 100ms) off one
/// `TouchArea`: the pointer's state has to be read at draw time, which a
/// composed `mouse_area` cannot give.
struct NameRow<'a, Message, Renderer>
where
    Renderer: iced::advanced::text::Renderer<Font = Font> + geometry::Renderer,
{
    tokens: Tokens,
    title: Element<'a, Message, Theme, Renderer>,
    editable: bool,
    editing: bool,
    on_click: Option<Message>,
}

#[derive(Debug)]
struct State {
    hover: Animation<f32>,
    press: Animation<f32>,
    /// The last interpolated `(hover, press)` progress, kept because `draw` has
    /// no `Instant` to interpolate with.
    progress: (f32, f32),
    /// Latched between the press and the release, so a drag away from the row
    /// cancels the click the way `TouchArea` does.
    pressed: bool,
    last: Option<(bool, bool)>,
}

impl State {
    fn new() -> Self {
        Self {
            hover: Animation::new(0.0).duration(SCALE_DURATION),
            press: Animation::new(0.0).duration(SCALE_DURATION),
            progress: (0.0, 0.0),
            pressed: false,
            last: None,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for NameRow<'_, Message, Renderer>
where
    Renderer: iced::advanced::text::Renderer<Font = Font> + geometry::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(TITLE_HEIGHT))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fixed(TITLE_HEIGHT), Size::ZERO);

        // The field takes the whole row; the title leaves the glyph its 30px.
        let width = if self.editing {
            size.width
        } else {
            (size.width - TITLE_RESERVE).max(0.0)
        };

        let title = self.title.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(width, TITLE_HEIGHT)),
        );

        layout::Node::with_children(size, vec![title])
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(self.title.as_widget())]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.title.as_widget()]);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            if let Some(title) = layout.children().next() {
                self.title.as_widget_mut().operate(
                    &mut tree.children[0],
                    title,
                    renderer,
                    operation,
                );
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let interactive = !self.editing;
        let hovered = self.editable && interactive && cursor.is_over(bounds);

        let state = tree.state.downcast_mut::<State>();

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if interactive && cursor.is_over(bounds) =>
            {
                state.pressed = true;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed
                    && interactive
                    && cursor.is_over(bounds)
                    && let Some(message) = self.on_click.take()
                {
                    shell.publish(message);
                }

                state.pressed = false;
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target = (hovered as u8 as f32, state.pressed as u8 as f32);

                if state.last != Some((hovered, state.pressed)) {
                    state.hover.go_mut(target.0, *now);
                    state.press.go_mut(target.1, *now);
                    state.last = Some((hovered, state.pressed));
                }

                if state.hover.is_animating(*now) || state.press.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        let now = iced::time::Instant::now();

        state.progress = (
            state.hover.interpolate_with(|value| value, now),
            state.press.interpolate_with(|value| value, now),
        );

        // The field under an edit row keeps its focus, cursor and clipboard from
        // here; the row itself only reads the pointer.
        if let Some(title) = layout.children().next() {
            self.title.as_widget_mut().update(
                &mut tree.children[0],
                event,
                title,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let mut children = layout.children();

        let title = children.next();

        if let Some(title) = title {
            self.title.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                title,
                cursor,
                viewport,
            );
        }

        if !self.editable || self.editing {
            return;
        }

        let state = tree.state.downcast_ref::<State>();
        let (hover, press) = state.progress;

        // `transform-scale: pressed ? 97% : hovered ? 102% : 100%`
        let scale = PRESSED_SCALE + (HOVER_SCALE - PRESSED_SCALE) * (1.0 - press);
        let scale = 1.0 + (scale - 1.0) * hover;

        // `x: name-text.width + 4px`, and its own 16px centre it in the row.
        let title_width = title.map_or(0.0, |title| title.bounds().width);
        let origin = Point::new(
            bounds.x + title_width + EDIT_ICON_GAP,
            bounds.y + (bounds.height - EDIT_ICON_SIZE) / 2.0,
        );

        draw_glyph(renderer, self.tokens, origin, scale);
    }
}

impl<'a, Message, Renderer> From<NameRow<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::text::Renderer<Font = Font> + geometry::Renderer + 'a,
{
    fn from(row: NameRow<'a, Message, Renderer>) -> Self {
        Self::new(row)
    }
}

/// `AppIcon { name: "create-outline"; size: 16px }`, drawn here rather than
/// through [`crate::iced_frontend::graphics::components::AppIcon`] because that element is fixed to the
/// default renderer and this card is generic over its own.
fn draw_glyph<Renderer>(renderer: &mut Renderer, tokens: Tokens, origin: Point, scale: f32)
where
    Renderer: geometry::Renderer,
{
    let Some(glyph) = icons::glyph(EDIT_ICON_NAME) else {
        return;
    };

    let color = with_alpha(tokens.default_text_color, LABEL_ALPHA);

    // The clip is padded so the 102% hover scale does not cut the glyph's edge.
    let pad = EDIT_ICON_SIZE * (HOVER_SCALE - 1.0);
    let mut frame = canvas::Frame::with_bounds(
        renderer,
        Rectangle::new(
            Point::new(-pad, -pad),
            Size::new(EDIT_ICON_SIZE + pad * 2.0, EDIT_ICON_SIZE + pad * 2.0),
        ),
    );

    // View-box units against frame pixels: see `AppIcon`.
    let stroke_scale = EDIT_ICON_SIZE / glyph.viewbox;
    frame.scale(stroke_scale);
    frame.fill(&glyph.fill, color);

    if let Some(width) = glyph.stroke_width {
        frame.stroke(
            &glyph.stroke,
            canvas::Stroke::default()
                .with_color(color)
                .with_width(width * stroke_scale)
                .with_line_cap(canvas::LineCap::Round)
                .with_line_join(canvas::LineJoin::Round),
        );
    }

    let geometry = frame.into_geometry();

    // `transform-scale` turns about the element's centre, its default origin.
    let center = Point::new(
        origin.x + EDIT_ICON_SIZE / 2.0,
        origin.y + EDIT_ICON_SIZE / 2.0,
    );
    let transformation = Transformation::translate(center.x, center.y)
        * Transformation::scale(scale)
        * Transformation::translate(-center.x, -center.y);

    renderer.with_transformation(transformation, |renderer| {
        renderer.with_translation(Vector::new(origin.x, origin.y), |renderer| {
            renderer.draw_geometry(geometry);
        });
    });
}

fn detail_text<'a, Message, Renderer>(
    tokens: Tokens,
    content: &'a str,
    weight: Weight,
    alpha: f32,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::text::Renderer<Font = Font> + 'a,
{
    text(content)
        .size(Pixels(DETAILS_SIZE))
        .font(Font {
            weight,
            ..tokens.body_font()
        })
        .color(with_alpha(tokens.default_text_color, alpha))
        .align_y(alignment::Vertical::Center)
        .into()
}

fn filled(background: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(background)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(radius),
        },
        shadow: Shadow::default(),
        snap: true,
        ..container::Style::default()
    }
}

/// The field is bare over the content card and only marks the caret and the
/// selection, so the `.slint` component's own colours are the whole style.
fn name_field_style(tokens: Tokens) -> text_input::Style {
    let text = with_alpha(tokens.default_text_color, LABEL_ALPHA);

    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        icon: text,
        placeholder: text,
        value: text,
        selection: with_alpha(tokens.default_text_color, SELECTION_ALPHA),
    }
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{
        DETAILS_GAP, DETAILS_HEIGHT, FRAME_EDGE, FRAME_LEFT, HEIGHT, InstanceCard, TEXT_INSET,
        TITLE_HEIGHT, TITLE_TOP, tag_color,
    };
    use crate::iced_frontend::graphics::theme::{Flavor, Tokens};

    /// The card's own comment puts the title row at (32, 9): 16px of colour
    /// strip plus 16px of title inset, and 1px of frame plus an 8px top inset.
    /// The details follow it 6px below the 16px row.
    #[test]
    fn the_rows_sit_where_the_file_says() {
        assert_eq!(FRAME_LEFT + TEXT_INSET, 32.0);
        assert_eq!(FRAME_EDGE + TITLE_TOP, 9.0);
        assert_eq!(FRAME_EDGE + TITLE_TOP + TITLE_HEIGHT + DETAILS_GAP, 31.0);
        assert_eq!(DETAILS_HEIGHT, 13.0);
    }

    #[test]
    fn the_loader_picks_the_tag_colour() {
        let tokens = Tokens::new(Flavor::Mocha, false);

        assert_eq!(tag_color(tokens, "quilt"), tokens.mauve);
        assert_eq!(tag_color(tokens, "fabric"), tokens.yellow);
        assert_eq!(tag_color(tokens, "forge"), tokens.blue);
        assert_eq!(tag_color(tokens, "neoforge"), tokens.peach);
        assert_eq!(tag_color(tokens, "NeoForge"), tokens.peach);
    }

    /// `Rectangle { x: 16px; width: parent.width - 16px - 1px; height:
    /// parent.height - 2px }`: the content card is the frame's colour strip plus
    /// a 1px edge.
    #[test]
    fn the_content_card_is_inset_into_the_frame() {
        assert_eq!(FRAME_LEFT + FRAME_EDGE, 17.0);
        assert_eq!(HEIGHT - FRAME_EDGE - FRAME_EDGE, 58.0);
    }

    /// The `.slint` `tag-color` falls through to the vanilla case, which is the
    /// one the empty loader of a vanilla instance takes.
    #[test]
    fn the_vanilla_tag_is_green() {
        let tokens = Tokens::new(Flavor::Latte, true);

        assert_eq!(tag_color(tokens, ""), tokens.green);
        assert_eq!(tag_color(tokens, "liteloader"), tokens.green);
    }

    #[test]
    fn the_card_is_a_full_width_sixty_pixel_row() {
        let element: Element<'_, (), Theme, iced::Renderer> = InstanceCard::new(Tokens::default())
            .name("1.21")
            .loader("Fabric")
            .minecraft_version("1.21.4")
            .on_name_clicked(())
            .on_name_edited(())
            .on_name_input(|_| ())
            .view();

        let size = element.as_widget().size_hint();

        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fixed(HEIGHT));
    }
}
