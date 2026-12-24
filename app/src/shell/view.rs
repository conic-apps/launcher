use super::*;
use iced::Element;
use iced::widget::column;

impl App {
    /// `app.slint`: the title bar over the screen stack, both inside the window's
    /// own background.
    pub fn view(&self) -> Element<'_, Message> {
        // The layer the binding resolved: its sky, its world, its customs and the
        // configured dim. An empty `BackgroundData` draws the window colour and
        // nothing else, which is what a boot with no data looks like.
        let background = crate::window::WindowBackground::new(
            self.shared.tokens,
            self.background.data(&self.shared),
        )
        .view()
        .map(|()| Message::Escape);

        // The screen stack reserves the bar's 44px row and the bar is mounted as a
        // layer of its own, which is what lets the palette and the dialogs cover
        // it while the news, music and notification layers stay under it.
        let screens: Element<'_, Message> = column![
            iced::widget::Space::new().height(iced::Length::Fixed(44.0)),
            self.screens.view(&self.shared, &self.dropdown),
        ]
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into();

        // The background and the current screen move together, as osu shifts its
        // screen container, while the overlays and the title bar stay put.
        let screens: Element<'_, Message> = iced::widget::stack![background, screens]
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .into();
        let screens: Element<'_, Message> =
            iced::widget::Position::new(screens, self.background.screen_offset(), 0.0)
                .clip(true)
                .into();

        // The prompts, in the layer order `dialog-root.slint` declares. The binding
        // fills every slot its prompt is ported for; a closed one draws nothing.
        // `dialog-root.slint`'s order: the create dialog is its first layer, so the
        // prompts the binding composes draw over it.
        let dialogs: Element<'_, Message> = iced::widget::stack![
            self.create_instance
                .view(self.shared.tokens)
                .map(Message::CreateInstance),
            self.dialogs.view(&self.shared).map(Message::Dialogs),
        ]
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into();

        let tokens = self.shared.tokens;
        let window_size = self.shared.window_size;

        // Windows paints its own caption; every theme change has to reach it.
        crate::native::sync_theme(tokens);

        // The content manager's overlay sits over the screens and under the bar,
        // which is where the `.slint` mounted it.
        let content = self
            .layers
            .active(OverlaySlot::Content, self.content_open)
            .then(|| {
                crate::overlays::content::overlay::view(
                    &self.content,
                    tokens,
                    window_size,
                    self.shared.i18n,
                    &self.world_map,
                )
            });

        // The news browser: the list and the changelog detail, both built from
        // their bindings on this frame.
        let news: Option<Element<'_, Message>> =
            (self.layers.active(OverlaySlot::News, self.news.visible())
                || self
                    .layers
                    .active(OverlaySlot::NewsDetail, self.news_detail_visible))
            .then(|| {
                crate::overlays::news::view(
                    &self.news,
                    &self.news_detail,
                    tokens,
                    self.shared.i18n,
                    window_size,
                    self.news_detail_visible,
                )
                .map(|inner| Message::Overlay(overlays::Message::News(inner)))
            });

        // The per-instance drawer, from the draft the instance-settings binding
        // holds: only an open form has anything to draw.
        let instance_settings: Option<Element<'_, Message>> = self
            .instance_settings
            .view(&self.shared, window_size)
            .map(|layer| {
                let layer = layer.map(Message::InstanceSettings);

                // The drawer is mounted by `game-screen.slint`, which sits below the
                // title bar's 44px: its own top edge is under the bar.
                iced::widget::container(layer)
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .padding(iced::Padding {
                        top: crate::window::title_bar::HEIGHT,
                        right: 0.0,
                        bottom: 0.0,
                        left: 0.0,
                    })
                    .into()
            });

        let settings = self
            .layers
            .active(OverlaySlot::Settings, self.settings.is_open())
            .then(|| {
                self.settings
                    .view(&self.shared, &self.dropdown)
                    .map(Message::Settings)
            });

        let dropdown = self
            .layers
            .active(OverlaySlot::Dropdown, self.dropdown.is_open())
            .then(|| {
                self.dropdown
                    .overlay(tokens)
                    .map(|inner| Message::Overlay(overlays::Message::Dropdown(inner)))
            });

        let menu_instance = self.instance_menu.key.as_deref().and_then(|key| {
            self.game
                .list
                .instances()
                .iter()
                .find(|instance| instance.id == key)
        });
        let instance_menu = (self.instance_menu.open || self.instance_menu.closing).then(|| {
            crate::screens::game::controller::instance_menu(
                &self.shared,
                menu_instance,
                self.instance_menu.anchor,
            )
            .visible(self.instance_menu.open)
            .view(tokens)
            .map(|inner| Message::Overlay(overlays::Message::InstanceMenu(inner)))
        });

        let description_tooltip = self
            .shared
            .tooltips
            .description
            .as_ref()
            .map(|description| {
                crate::overlays::description_tooltip::overlay(description, tokens)
                    .map(|inner| Message::Overlay(overlays::Message::DescriptionTooltip(inner)))
            });

        let music = self
            .layers
            .active(OverlaySlot::Music, self.music.panel_open())
            .then(|| {
                crate::overlays::music_player::MusicPlayerOverlay::from_music(
                    &self.shared.music,
                    self.music.panel_open(),
                    self.music.playlist_open(),
                    window_size.height,
                )
                .view(tokens)
                .map(|inner| Message::Overlay(overlays::Message::Music(inner)))
            });

        let account_details = self
            .layers
            .active(
                OverlaySlot::AccountDetails,
                self.account_panels.details_open,
            )
            .then(|| {
                self.account_panels
                    .details
                    .view(&self.shared, window_size, self.account_panels.details_open)
                    .map(|inner| Message::Overlay(overlays::Message::AccountDetails(inner)))
            });

        let account_summary = self
            .layers
            .active(
                OverlaySlot::AccountSummary,
                self.account_panels.summary_open,
            )
            .then(|| {
                crate::overlays::account_summary::from_shared(
                    &self.shared,
                    self.account_panels.summary_open,
                    tokens,
                )
                .map(|inner| Message::Overlay(overlays::Message::AccountSummary(inner)))
            });

        let account_add = self
            .layers
            .active(OverlaySlot::AccountAdd, self.account_panels.add_open)
            .then(|| {
                self.account_panels
                    .add
                    .view(&self.shared, self.account_panels.add_open)
                    .map(|inner| Message::Overlay(overlays::Message::AccountAdd(inner)))
            });

        let notifications = crate::overlays::notifications::overlay_layer(
            &self.notifications,
            &self.shared.tasks,
            tokens,
        )
        .map(|inner| Message::Overlay(overlays::Message::Notifications(inner)));

        let toasts = crate::overlays::notifications::toasts_layer(
            &self.notifications,
            &self.shared.tasks,
            tokens,
        )
        .map(|inner| Message::Overlay(overlays::Message::Notifications(inner)));

        let crash = self
            .layers
            .active(OverlaySlot::Crash, self.crash.is_visible())
            .then(|| {
                self.crash
                    .view(tokens, window_size)
                    .map(|inner| Message::Overlay(overlays::Message::Crash(inner)))
            });

        let palette = self
            .layers
            .active(OverlaySlot::Palette, self.palette.visible())
            .then(|| {
                crate::overlays::command_palette::controller::palette(
                    &self.palette,
                    &self.shared,
                    self.palette_shell.hover,
                    window_size.width,
                )
                .view(tokens)
                .map(|inner| Message::Overlay(overlays::Message::Palette(inner)))
            });

        let tooltip = self.shared.tooltips.generic.as_ref().map(|tooltip| {
            crate::overlays::tooltip_overlay::overlay(tooltip, tokens).map(|never| match never {})
        });

        let palette_shadow = self.palette.visible();
        let app_shadow = !palette_shadow
            && (self.settings.is_open()
                || self.news.visible()
                || self.music.panel_open()
                || self.account_panels.details_open
                || self.account_panels.summary_open
                || self.account_panels.add_open
                || self.notifications.visible()
                || self.crash.is_visible());
        let screen_shadow = !palette_shadow
            && !app_shadow
            && (self.content_open || self.instance_settings.panel_visible());

        let layers: Element<'_, Message> = overlays::view(overlays::Layers {
            screens,
            instance_settings,
            content,
            screen_shadow,
            app_shadow,
            palette_shadow,
            settings,
            dropdown,
            instance_menu,
            description_tooltip,
            music,
            news,
            account_details,
            account_summary,
            account_add,
            notifications,
            toasts,
            crash,
            title_bar: self.title_bar.view(&self.shared),
            palette,
            dialogs,
            tooltip,
        });

        // The Conic Nexus dialog sits above the layer stack because its body is
        // driven by the multiplayer binding.
        let extension = self.multiplayer.overlay();
        let dialog: Element<'_, Message> = if self
            .layers
            .active(OverlaySlot::Multiplayer, self.multiplayer.visible())
        {
            // `MultiplayerExtension` is the dialog's *body*: `Dialog` is what mounts
            // it over the scrim, centres it and closes on a press outside, exactly as
            // `multiplayer-extension.slint` wraps it.
            let dialog_width = extension.dialog_width();
            let body = extension.view(self.shared.tokens).map(|inner| {
                Message::Multiplayer(
                    crate::overlays::multiplayer::controller::Message::Extension(inner),
                )
            });

            crate::overlays::dialogs::shell::Dialog::new(self.shared.tokens, body)
                .dialog_visible(self.multiplayer.visible())
                .dialog_width(dialog_width)
                .dismissible(true)
                .on_dismiss(Message::Multiplayer(
                    crate::overlays::multiplayer::controller::Message::Close,
                ))
                .view()
        } else {
            iced::widget::Space::new()
                .width(iced::Length::Fill)
                .height(iced::Length::Fill)
                .into()
        };

        // `stack!` is `Length::Shrink` by construction, and a shrinking stack lays
        // its layers out inside the base layer's intrinsic size: a `Fill` background
        // resolves to nothing and every later layer is clamped to nothing. The
        // `.slint` root is a rectangle over the whole window, so the stack states
        // that size itself. The third slot stays present so opening the multiplayer
        // dialog does not change the tree above the screens and replay their entrance.
        iced::widget::stack![layers, dialog]
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .into()
    }
}
