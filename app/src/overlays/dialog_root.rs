// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/dialog-root.slint`: the layer every dialog of `dialogs/` is drawn
//! in.
//!
//! The `.slint` is nothing but order: fourteen dialogs declared one after the
//! other, so that declaration order is the z-order and the last one is on top.
//! Each hides itself until its own flag is set and draws its own scrim, so a
//! closed dialog lets everything through — which is why the layer itself has no
//! `visible` and no state.
//!
//! [`DialogRoot`] keeps that order as [`Layer`]: a caller fills the slots it has
//! a dialog for, and [`DialogRoot::view`] stacks them in the `.slint`'s
//! declaration order whatever order the calls came in. Two of the order's facts
//! are worth keeping: the delete prompts and the launch errors sit above the
//! instance settings overlay, and the mod prompt is drawn above the import
//! prompt.
//!
//! The `.slint`'s two callbacks are the caller's here. `confirm-quit` and
//! `restart-app` exist because the app root listens to `DialogRoot` rather than
//! to the dialog that raises them; in iced the composition root builds
//! `ConfirmQuitApp` and `RestartRequired` itself, so it binds their confirm
//! message where it builds them and nothing has to travel through this layer.
//! The visibility flags (`Dialogs.confirm-…-visible`, `LaunchErrors.visible`, …)
//! are the dialogs' own `visible` properties, and stay with the caller for the
//! same reason.

use iced::widget::{Space, stack};
use iced::{Element, Length};

/// The dialogs of the `.slint`, in its declaration order — which is the
/// z-order, bottom first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Layer {
    CreateInstance,
    ConfirmDeleteInstance,
    LaunchErrors,
    MultiplayerExtension,
    AccountAdd,
    Licenses,
    ConfirmDeleteSave,
    ConfirmDeleteAccount,
    ConfirmCancelTask,
    ConfirmStopGame,
    ConfirmQuitApp,
    RestartRequired,
    InstanceImport,
    ModInstall,
}

/// How many layers there are, which is how many slots a [`DialogRoot`] holds.
pub const LAYER_COUNT: usize = 14;

/// Every layer, in draw order.
pub const LAYERS: [Layer; LAYER_COUNT] = [
    Layer::CreateInstance,
    Layer::ConfirmDeleteInstance,
    Layer::LaunchErrors,
    Layer::MultiplayerExtension,
    Layer::AccountAdd,
    Layer::Licenses,
    Layer::ConfirmDeleteSave,
    Layer::ConfirmDeleteAccount,
    Layer::ConfirmCancelTask,
    Layer::ConfirmStopGame,
    Layer::ConfirmQuitApp,
    Layer::RestartRequired,
    Layer::InstanceImport,
    Layer::ModInstall,
];

/// The dialog layer: up to one dialog per [`Layer`], drawn in the `.slint`'s
/// order.
pub struct DialogRoot<'a, Message> {
    layers: [Option<Element<'a, Message>>; LAYER_COUNT],
}

impl<Message> Default for DialogRoot<'_, Message> {
    fn default() -> Self {
        Self {
            layers: std::array::from_fn(|_| None),
        }
    }
}

impl<'a, Message: 'a> DialogRoot<'a, Message> {
    /// The layer with every slot empty.
    pub fn new() -> Self {
        Self::default()
    }

    /// The dialog that `layer` names. A slot filled twice keeps the second
    /// dialog, which is what the `.slint`'s last-declaration-wins order would
    /// never be asked for.
    pub fn layer(mut self, layer: Layer, content: impl Into<Element<'a, Message>>) -> Self {
        self.layers[layer as usize] = Some(content.into());
        self
    }

    /// The layer's own extent: the whole window, since the dialogs inside it
    /// place themselves.
    pub fn view(self) -> Element<'a, Message> {
        // The slots are indexed by `Layer`, so draining them in order is the
        // `.slint`'s declaration order.
        let dialogs: Vec<Element<'a, Message>> = self.layers.into_iter().flatten().collect();

        if dialogs.is_empty() {
            return Space::new()
                .width(Length::Shrink)
                .height(Length::Shrink)
                .into();
        }

        stack(dialogs)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use iced::widget::Space;
    use iced::{Element, Length};

    use super::{DialogRoot, LAYER_COUNT, LAYERS, Layer};

    /// The `.slint` declares fourteen dialogs, and this port knows all of them.
    #[test]
    fn every_layer_of_the_slint_has_a_slot() {
        assert_eq!(LAYERS.len(), LAYER_COUNT);
        assert_eq!(Layer::CreateInstance as usize, 0);
        assert_eq!(Layer::ModInstall as usize, LAYER_COUNT - 1);
    }

    /// An empty layer draws nothing at all; one dialog makes it fill the window.
    #[test]
    fn the_layer_follows_what_it_holds() {
        let empty = DialogRoot::new();
        let view: Element<'_, ()> = empty.view();
        assert_eq!(view.as_widget().size_hint().width, Length::Shrink);

        let one = DialogRoot::new().layer(Layer::Licenses, Space::new());
        let view: Element<'_, ()> = one.view();
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
        assert_eq!(view.as_widget().size_hint().height, Length::Fill);
    }

    /// A slot far down the order still draws above the ones declared before it,
    /// which is what putting the mod prompt over the import prompt relies on.
    #[test]
    fn a_later_slot_is_drawn_above_an_earlier_one() {
        assert!(Layer::ModInstall > Layer::InstanceImport);
        assert!(Layer::ConfirmDeleteInstance > Layer::CreateInstance);
    }
}
