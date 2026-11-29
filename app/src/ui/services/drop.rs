// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The OS file-drop port: the window's one drop filter, and the routing that
//! hands each dropped path to the target that claims it.
//!
//! The paths of one gesture arrive one `DroppedFile` event each, in a single
//! burst, so they are collected before anything is dispatched: dropping three
//! jars must ask once, not three times.
//!
//! A new dropped format is a new [`Target`], not another window filter — the
//! winit backend has one filter slot and [`window::on_window_event`] fans it out,
//! but only one of those subscriptions may decide what a drop means.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use slint::{Timer, TimerMode};

use crate::slint_backend::App;

/// A surface that takes dropped files.
pub(crate) trait Target {
    /// Whether this target takes `path`.
    ///
    /// Targets are asked in registration order and the first claim wins, so a
    /// target that takes everything must be registered last.
    fn claims(&self, path: &Path) -> bool;

    /// Takes the paths this target claimed in one drop, in drop order.
    fn receive(&self, paths: Vec<PathBuf>);
}

/// How long the router waits for the rest of one gesture. The burst arrives
/// well inside it, and a shorter one risks splitting a multi-file drop.
const SETTLE: Duration = Duration::from_millis(50);

pub(crate) fn setup(ui: &App, targets: Vec<Rc<dyn Target>>) {
    let pending: Rc<RefCell<Vec<PathBuf>>> = Rc::new(RefCell::new(Vec::new()));
    let flush = Rc::new(Timer::default());
    {
        let pending = Rc::clone(&pending);
        flush.start(TimerMode::SingleShot, SETTLE, move || {
            let paths = pending.borrow_mut().drain(..).collect();
            dispatch(&targets, paths);
        });
    }
    window::on_window_event(ui, move |event| {
        let winit::event::WindowEvent::DroppedFile(path) = event else {
            return;
        };
        log::debug!("drop: {}", path.display());
        pending.borrow_mut().push(path.clone());
        // Every path of the gesture pushes the flush back, so the burst is one
        // drop.
        flush.restart();
    });
}

fn dispatch(targets: &[Rc<dyn Target>], paths: Vec<PathBuf>) {
    let mut claimed: Vec<Vec<PathBuf>> = targets.iter().map(|_| Vec::new()).collect();
    for path in paths {
        match targets.iter().position(|target| target.claims(&path)) {
            Some(index) => claimed[index].push(path),
            None => log::warn!("drop: no target takes {}", path.display()),
        }
    }
    for (target, paths) in targets.iter().zip(claimed) {
        if !paths.is_empty() {
            target.receive(paths);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// A target that claims by file extension and remembers what it was given.
    struct Recorder {
        extension: &'static str,
        taken: RefCell<Vec<Vec<PathBuf>>>,
    }

    impl Recorder {
        fn new(extension: &'static str) -> Rc<Self> {
            Rc::new(Self {
                extension,
                taken: RefCell::new(Vec::new()),
            })
        }
    }

    impl Target for Recorder {
        fn claims(&self, path: &Path) -> bool {
            path.extension().and_then(|extension| extension.to_str()) == Some(self.extension)
        }

        fn receive(&self, paths: Vec<PathBuf>) {
            self.taken.borrow_mut().push(paths);
        }
    }

    #[test]
    fn each_target_gets_the_paths_it_claimed_in_one_call() {
        let jars = Recorder::new("jar");
        let others = Recorder::new("zip");
        let targets: Vec<Rc<dyn Target>> = vec![jars.clone(), others.clone()];

        dispatch(
            &targets,
            ["/a/one.jar", "/a/two.zip", "/a/three.jar"]
                .map(PathBuf::from)
                .to_vec(),
        );

        assert_eq!(
            *jars.taken.borrow(),
            vec![vec![
                PathBuf::from("/a/one.jar"),
                PathBuf::from("/a/three.jar")
            ]]
        );
        assert_eq!(
            *others.taken.borrow(),
            vec![vec![PathBuf::from("/a/two.zip")]]
        );
    }

    #[test]
    fn a_target_with_nothing_taken_is_not_called() {
        let jars = Recorder::new("jar");
        let others = Recorder::new("zip");
        let targets: Vec<Rc<dyn Target>> = vec![jars.clone(), others.clone()];

        dispatch(&targets, vec![PathBuf::from("/a/one.jar")]);

        assert_eq!(jars.taken.borrow().len(), 1);
        assert!(others.taken.borrow().is_empty());
    }
}
