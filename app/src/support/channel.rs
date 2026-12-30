// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Process-scoped static event channels bridging foreign callbacks or worker
//! sinks into [`iced::Subscription`] streams.

use std::hash::{Hash, Hasher};
use std::sync::{Mutex, OnceLock};

use futures::StreamExt;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use iced::Subscription;

/// A lazily initialized unbounded channel suitable for `static` items that
/// bridge FFI callbacks or non-iced sinks into the iced event loop.
///
/// The channel initializes on first [`send`](Self::send) or
/// [`subscription`](Self::subscription) call so events emitted before the
/// subscription starts are buffered rather than dropped.
pub(crate) struct EventChannel<T: Send + 'static> {
    sender: OnceLock<UnboundedSender<T>>,
    receiver: Mutex<Option<UnboundedReceiver<T>>>,
}

struct ChannelRef<T: Send + 'static>(&'static EventChannel<T>);

impl<T: Send + 'static> Hash for ChannelRef<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::from_ref(self.0).hash(state);
    }
}

impl<T: Send + 'static> EventChannel<T> {
    pub(crate) const fn new() -> Self {
        Self {
            sender: OnceLock::new(),
            receiver: Mutex::new(None),
        }
    }

    /// Ensures the underlying channel exists and returns its sender.
    pub(crate) fn sender(&self) -> &UnboundedSender<T> {
        self.sender.get_or_init(|| {
            let (sender, receiver) = unbounded();
            *self
                .receiver
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(receiver);
            sender
        })
    }

    /// Pushes `event` into the channel; drops silently if the receiver was dropped.
    pub(crate) fn send(&self, event: T) {
        let _ = self.sender().unbounded_send(event);
    }

    /// Takes the receiving half once, initializing the channel first so an
    /// early subscription never observes `None` before the first [`send`](Self::send).
    pub(crate) fn take_receiver(&self) -> Option<UnboundedReceiver<T>> {
        let _ = self.sender();
        self.receiver
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
    }

    /// Streams every event pushed into this static channel as an iced
    /// [`Subscription`], keyed by the channel's static address so multiple
    /// channels of the same `T` never collide.
    pub(crate) fn subscription(&'static self) -> Subscription<T> {
        Subscription::run_with(ChannelRef(self), |channel| {
            let receiver = channel.0.take_receiver();

            futures::stream::unfold(receiver, |state| async move {
                let mut receiver = state?;
                let event = receiver.next().await?;
                Some((event, Some(receiver)))
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    use super::{ChannelRef, EventChannel};

    #[test]
    fn send_before_take_buffers_events() {
        let channel = EventChannel::new();
        channel.send(1_u32);
        channel.send(2_u32);

        let mut rx = channel.take_receiver().expect("first take succeeds");
        assert!(channel.take_receiver().is_none(), "receiver taken once");
        assert_eq!(rx.try_recv(), Ok(1));
        assert_eq!(rx.try_recv(), Ok(2));
    }

    #[test]
    fn take_before_send_initializes_channel() {
        let channel = EventChannel::new();
        let mut rx = channel.take_receiver().expect("initializes and returns rx");
        channel.send("hello");
        assert_eq!(rx.try_recv(), Ok("hello"));
    }

    #[test]
    fn distinct_static_channels_hash_differently() {
        static A: EventChannel<()> = EventChannel::new();
        static B: EventChannel<()> = EventChannel::new();

        let hash = |c: &'static EventChannel<()>| {
            let mut hasher = DefaultHasher::new();
            ChannelRef(c).hash(&mut hasher);
            hasher.finish()
        };

        assert_ne!(hash(&A), hash(&B));
    }
}
