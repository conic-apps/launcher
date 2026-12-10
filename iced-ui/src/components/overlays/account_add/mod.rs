// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/dialogs/account-add/`: the add-account dialog's body and the three
//! service screens it swaps between.
//!
//! The dialog and the wizard's add-account step are two `.slint` copies of the
//! same flow — only the panel around them differs — so a component here is the
//! one home for both, and the wizard's own copies in
//! `app/src/iced/screens/setup/` are the duplicates to retire. What the two
//! cannot share is the beat that swaps one screen for another: it is two `Timer`s
//! and five private properties inside a component in Slint, while iced runs a
//! delay as a task the caller schedules. So each swapping component takes the
//! mounted screen and the half of the slide it is playing as properties, and the
//! caller owns the state — the same shape the wizard's `StepSwap` already has,
//! which is what the dialog's adapter hands in.
//!
//! `AccountAddState` is not a type of its own: its fields are the properties
//! below, and its `callback`s are each component's own `Message`.

// The body is `account-add.slint` inside the `account-add/` directory, so the
// module has its directory's name — which is what the parity gate reads.
#[allow(clippy::module_inception)]
pub mod account_add;
pub mod account_add_dialog;
pub mod account_add_microsoft;
pub mod account_add_offline;
pub mod account_add_select;
pub mod account_add_yggdrasil;

pub use account_add::AccountAdd;
pub use account_add_dialog::AccountAddDialog;
pub use account_add_microsoft::{AccountAddMicrosoft, Link};
pub use account_add_offline::AccountAddOffline;
pub use account_add_select::AccountAddSelect;
pub use account_add_yggdrasil::{AccountAddYggdrasil, YggdrasilProfileItem};

use iced::widget::container;
use iced::{Element, Length};

/// `horizontal-stretch: 1` on a button: the `.slint` splits the row evenly, so
/// each of the two takes half of it. The design system's `Button` is as wide as
/// its label or as wide as a fixed width and never as wide as its parent, so the
/// halves are equal but each fill keeps its own width, centred in its half.
fn stretched<'a, Message>(button: Element<'a, Message>) -> Element<'a, Message>
where
    Message: 'a,
{
    container(button)
        .width(Length::Fill)
        .center_x(Length::Fill)
        .into()
}
