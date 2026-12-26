// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The instance list: which instances are listed, the order and grouping they are
//! listed in, and the rows — with the geometry they are placed at — that the list
//! draws.
//!
//! [`instance::list_instances`] reads the instances on the runtime; [`Listing::land`]
//! applies the answer. The filter, groups, row geometry and persisted view state
//! are pure. Playtime is read lazily and memoised per listing.

use std::collections::{BTreeMap, HashMap};
use std::convert::identity;

use crate::graphics::Tokens;
use crate::graphics::widgets::ModLoaderKind;
use iced::Task;
use iced::time::{Duration, Instant};
use instance::{Instance, ModLoaderType, SortBy};

use super::last_played;
use super::view_state::{self as game, GroupMode, InstanceViewState, SortMode};
use crate::screens::game::RowData;
use crate::screens::game::instances_list::accent;

/// The room above the first group.
const GAP_TOP: f32 = 132.0;
/// …and its `GAP_BOTTOM`, the room under the last card.
const GAP_BOTTOM: f32 = 100.0;
/// A group header's height.
const GROUP_HEIGHT: f32 = 40.0;
/// An instance card's height.
const CARD_HEIGHT: f32 = 56.0;

/// The loader groups, in display order.
const LOADERS: [ModLoaderKind; 5] = [
    ModLoaderKind::Quilt,
    ModLoaderKind::Fabric,
    ModLoaderKind::Neoforge,
    ModLoaderKind::Forge,
    ModLoaderKind::Vanilla,
];

/// The rows [`Listing::rows`] built: what the list draws, the height its content
/// occupies, and where the current instance's card is, which is what
/// the list centres on.
#[derive(Debug, Clone, Default)]
pub struct Rows {
    /// The rows, already ordered and measured.
    pub rows: Vec<RowData>,
    /// The content height, which is the last row's bottom plus `GAP_BOTTOM`.
    pub height: f32,
    /// The current instance's `(row_y, height)`, `None` when no card shows it.
    pub current: Option<(f32, f32)>,
}

/// The instance list: the listing, the selection, and the order, grouping and
/// filter the player left it in.
///
/// The instances themselves are the domain's; this holds the copy the projection
/// was built from, and nothing here writes an `instance.toml`.
#[derive(Clone)]
pub struct Listing {
    /// The listed instances, in the order the domain sorted them.
    instances: Vec<Instance>,
    /// The selected instance's id.
    current: Option<String>,
    /// The sort the listing was read in.
    sort: SortMode,
    /// Whether the list is grouped by loader.
    group: GroupMode,
    /// The search filter, trimmed and lower-cased when it is matched.
    search: String,
    /// Which groups were left open. A group that is not in here is open.
    expanded: BTreeMap<String, bool>,
    /// Whether a listing has landed, which is `GameData::listing_ready`.
    landed: bool,
    /// The playtimes already counted, so the summary costs one walk.
    playtime: HashMap<String, u64>,
    flip: bool,
    /// A group that was just opened and whose header the list should bring below
    /// the toolbar once the new rows are measured.
    pending_group_scroll: Option<String>,
    /// The group scroll target and its serial.
    group_scroll_y: f32,
    group_scroll_serial: u64,
    /// Bumped when the selection should glide to the centre.
    selection_serial: u64,
    /// Deadlines for the collapse settle and group-toggle lock.
    settle_until: Option<Instant>,
    toggle_lock_until: Option<Instant>,
}

impl Default for Listing {
    fn default() -> Self {
        Self {
            instances: Vec::new(),
            current: None,
            sort: SortMode::Name,
            group: GroupMode::None,
            search: String::new(),
            expanded: BTreeMap::new(),
            landed: false,
            playtime: HashMap::new(),
            flip: true,
            pending_group_scroll: None,
            group_scroll_y: 0.0,
            group_scroll_serial: 0,
            selection_serial: 0,
            settle_until: None,
            toggle_lock_until: None,
        }
    }
}

impl Listing {
    /// The list the saved view state names: its sort, grouping, selection and
    /// which groups were left open.
    pub fn new() -> Self {
        let saved = game::load();
        let sort = saved.sort_mode();
        let group = saved.group();
        let current = Some(saved.current_id).filter(|id| !id.is_empty());

        Self {
            instances: Vec::new(),
            current,
            sort,
            group,
            search: String::new(),
            expanded: saved.expanded.into_iter().collect(),
            landed: false,
            playtime: HashMap::new(),
            flip: true,
            pending_group_scroll: None,
            group_scroll_y: 0.0,
            group_scroll_serial: 0,
            selection_serial: 0,
            settle_until: None,
            toggle_lock_until: None,
        }
    }

    /// Re-reads the listing off the event loop. The reply is the instances to
    /// hand to [`Listing::land`].
    pub fn reload(sort: SortBy) -> Task<Vec<Instance>> {
        Task::perform(
            async move {
                // An empty listing rather than a blank screen: `instance` warns
                // per skipped directory, so this covers only the failure to read
                // the directory at all.
                match instance::list_instances(sort).await {
                    Ok(instances) => instances,
                    Err(error) => {
                        log::error!("Could not list the instances: {error}");
                        Vec::new()
                    }
                }
            },
            identity,
        )
    }

    /// Applies a listing, keeping the selection valid: an instance that is gone
    /// falls back to the first one and is persisted, so it stops being restored
    /// on the next run.
    pub fn land(&mut self, instances: Vec<Instance>) {
        self.instances = instances;
        self.playtime.clear();
        self.landed = true;

        let kept = self
            .current
            .as_ref()
            .is_some_and(|id| self.instances.iter().any(|instance| &instance.id == id));
        if !kept {
            self.current = self.instances.first().map(|instance| instance.id.clone());
            self.persist();
        }
    }

    /// The listed instances, as the domain returned them.
    pub fn instances(&self) -> &[Instance] {
        &self.instances
    }

    pub fn has_instances(&self) -> bool {
        !self.instances.is_empty()
    }

    pub fn landed(&self) -> bool {
        self.landed
    }

    /// The selected instance's record.
    pub fn current(&self) -> Option<&Instance> {
        let id = self.current.as_ref()?;

        self.instances.iter().find(|instance| &instance.id == id)
    }

    /// The selected instance's id, which is the key every surface reports it by.
    pub fn current_id(&self) -> Option<&str> {
        self.current.as_deref()
    }

    /// The sort the listing is in, as the domain reads it.
    pub fn sort(&self) -> SortBy {
        to_sort_by(self.sort)
    }

    /// The sort the listing is in, as the toolbar selector shows it.
    pub fn sort_mode(&self) -> SortMode {
        self.sort
    }

    /// The grouping the listing is in.
    pub fn group(&self) -> GroupMode {
        self.group
    }

    /// The search filter.
    pub fn search(&self) -> &str {
        &self.search
    }

    pub fn show_placeholder(&self) -> bool {
        self.instances.is_empty() || (!self.search.trim().is_empty() && self.filtered().is_empty())
    }

    /// Sets the sort and writes it. The caller re-reads the listing with
    /// [`Listing::reload`], which is what applies the new order.
    pub fn set_sort(&mut self, sort: SortMode) {
        self.sort = sort;
        self.persist();
    }

    /// Sets the grouping and writes it. It takes effect on the next
    /// [`Listing::rows`], which is the same frame.
    pub fn set_group(&mut self, group: GroupMode) {
        self.group = group;
        self.persist();
    }

    /// Sets the filter. The text field's own contents are the toolbar's; this is
    /// the projection's copy, which is what decides what is listed.
    pub fn set_search(&mut self, search: &str) {
        self.search = search.to_string();
    }

    /// Whether `key`'s group is open.
    pub fn expanded(&self, key: &str) -> bool {
        self.expanded.get(key).copied().unwrap_or(true)
    }

    pub fn select(&mut self, key: &str) -> bool {
        if self.current.as_deref() == Some(key) {
            return false;
        }

        if !self.instances.iter().any(|instance| instance.id == key) {
            return false;
        }

        self.current = Some(key.to_string());
        self.persist();

        true
    }

    /// Asks the list to glide its current row to the centre. A card press does
    /// this even when the card was already current, as does the keyboard step.
    pub fn center(&mut self) {
        self.selection_serial = self.selection_serial.wrapping_add(1);
    }

    /// Whether a group click is still locked out while a collapse/expand plays.
    pub fn toggle_locked(&self) -> bool {
        self.toggle_lock_until
            .is_some_and(|until| Instant::now() < until)
    }

    /// Collapses `key`'s group, or opens it and closes every other group, and
    /// writes the choice. Returns whether the group is now open.
    pub fn toggle(&mut self, key: &str) -> bool {
        let expanded = self.expanded(key);
        let now = Instant::now();

        self.settle_until = Some(now + Duration::from_millis(700));
        self.toggle_lock_until = Some(now + Duration::from_millis(350));
        self.flip = !expanded;

        if expanded {
            self.expanded.insert(key.to_string(), false);
        } else {
            for group in self.group_keys() {
                self.expanded.insert(group, false);
            }
            self.expanded.insert(key.to_string(), true);
            self.pending_group_scroll = Some(key.to_string());
        }

        self.persist();

        !expanded
    }

    /// The headers of the groups the current filter and grouping produce.
    fn group_keys(&self) -> Vec<String> {
        let filtered = self.filtered();
        Group::of(&filtered, self.group)
            .into_iter()
            .map(|group| group.key.key().to_string())
            .collect()
    }

    pub fn move_selection(&mut self, direction: i32) -> bool {
        if direction == 0 {
            return false;
        }

        let filtered = self.filtered();
        let mut seen = std::collections::HashSet::new();
        let mut ordered: Vec<(String, String)> = Vec::new();
        for group in Group::of(&filtered, self.group) {
            for instance in group.members {
                if seen.insert(instance.id.clone()) {
                    ordered.push((group.key.key().to_string(), instance.id.clone()));
                }
            }
        }
        if ordered.is_empty() {
            return false;
        }

        let current = self
            .current
            .as_deref()
            .and_then(|id| ordered.iter().position(|(_, instance)| instance == id));
        let next = match current {
            Some(index) => index as i32 + direction,
            None if direction < 0 => (ordered.len() - 1) as i32,
            None => 0,
        };
        if next < 0 || next >= ordered.len() as i32 {
            return false;
        }

        let (group, id) = ordered[next as usize].clone();
        if !self.adopt_selection(group, id) {
            return false;
        }

        self.center();
        true
    }

    fn adopt_selection(&mut self, group: String, id: String) -> bool {
        if self.current.as_deref() == Some(id.as_str()) {
            return false;
        }

        if self.group == GroupMode::Loader {
            for key in self.group_keys() {
                self.expanded.insert(key.clone(), key == group);
            }
            self.expanded.insert(group, true);
            self.flip = true;
        }

        self.current = Some(id);
        self.persist();

        true
    }

    pub fn normalize_expanded(&mut self) {
        if self.group != GroupMode::Loader {
            return;
        }

        let filtered = self.filtered();
        let group_keys: Vec<String> = Group::of(&filtered, self.group)
            .into_iter()
            .map(|group| group.key.key().to_string())
            .collect();
        let open: Vec<&String> = group_keys.iter().filter(|key| self.expanded(key)).collect();
        if open.len() <= 1 {
            return;
        }

        let current_group = self.current().map(|instance| {
            if instance.is_starred() {
                GroupKey::Starred
            } else {
                GroupKey::Loader(loader_kind(instance))
            }
            .key()
            .to_string()
        });
        let keep = current_group
            .filter(|key| open.contains(&key))
            .unwrap_or_else(|| open[0].clone());
        for key in group_keys {
            self.expanded.insert(key.clone(), key == keep);
        }
        self.flip = true;
    }

    /// After rows were measured for a newly opened group, records its header's
    /// top so the list can bring it below the toolbar.
    pub fn apply_pending_group_scroll(&mut self, rows: &Rows) {
        let Some(key) = self.pending_group_scroll.take() else {
            return;
        };

        if let Some(y) = rows.rows.iter().find_map(|row| match row {
            RowData::Group {
                key: group, row_y, ..
            } if group == &key => Some(*row_y),
            _ => None,
        }) {
            self.group_scroll_y = y;
            self.group_scroll_serial = self.group_scroll_serial.wrapping_add(1);
        }
    }

    /// Resets the layout's motion kind after the rows have baked it in.
    pub fn finish_layout(&mut self) {
        self.flip = true;
    }

    pub fn selection_serial(&self) -> u64 {
        self.selection_serial
    }

    pub fn group_scroll_y(&self) -> f32 {
        self.group_scroll_y
    }

    pub fn group_scroll_serial(&self) -> u64 {
        self.group_scroll_serial
    }

    pub fn settle_until(&self) -> Option<Instant> {
        self.settle_until
    }

    pub fn toggle_lock_until(&self) -> Option<Instant> {
        self.toggle_lock_until
    }

    /// The instance's playtime in seconds, counted once per listing.
    pub fn playtime(&mut self, id: &str) -> u64 {
        if let Some(value) = self.playtime.get(id) {
            return *value;
        }

        let value = instance::calculate_playtime(id).unwrap_or_default();
        self.playtime.insert(id.to_string(), value);

        value
    }

    /// The rows, their content height and the current instance's card.
    pub fn rows(&self, tokens: Tokens) -> Rows {
        let filtered = self.filtered();
        let mut rows = Vec::new();
        let mut row_y = GAP_TOP;
        let mut current = None;

        for group in Group::of(&filtered, self.group) {
            let key = group.key.key();
            let collapsed = !self.expanded(key);
            rows.push(RowData::Group {
                uid: format!("group:{key}"),
                key: key.to_string(),
                title: group.title().to_string(),
                count: group.members.len() as i32,
                accent: group.accent(tokens),
                collapsed,
                flip: self.flip,
                opacity: 1.0,
                row_y,
                height: GROUP_HEIGHT,
            });
            row_y += GROUP_HEIGHT;

            let mut member_y = row_y;
            for instance in group.members {
                let is_current = self.current.as_deref() == Some(instance.id.as_str());
                rows.push(RowData::Card {
                    uid: format!("{}:{}", key, instance.id),
                    key: instance.id.clone(),
                    name: instance.config.name.clone(),
                    loader: loader_kind(instance),
                    accent: accent(tokens, loader_kind(instance)),
                    last_played: last_played(instance.last_played),
                    current: is_current,
                    background: None,
                    flip: self.flip,
                    opacity: if collapsed { 0.0 } else { 1.0 },
                    row_y: member_y,
                    height: CARD_HEIGHT,
                });
                member_y += CARD_HEIGHT;
                if collapsed {
                    continue;
                }
                // The current instance is centred on the first row that shows it,
                // which is the starred copy when it has one.
                if current.is_none() && is_current {
                    current = Some((row_y, CARD_HEIGHT));
                }
                row_y += CARD_HEIGHT;
            }
        }

        Rows {
            rows,
            height: row_y + GAP_BOTTOM,
            current,
        }
    }

    /// The instances the filter lets through, in listing order.
    fn filtered(&self) -> Vec<&Instance> {
        let query = self.search.trim().to_lowercase();
        if query.is_empty() {
            return self.instances.iter().collect();
        }

        self.instances
            .iter()
            .filter(|instance| {
                let runtime = &instance.config.runtime;
                [
                    instance.config.name.to_lowercase(),
                    runtime.minecraft.to_lowercase(),
                    loader_kind(instance).key().to_string(),
                ]
                .iter()
                .any(|field| field.contains(&query))
            })
            .collect()
    }

    /// Writes the view state the list was left in.
    fn persist(&self) {
        game::save(&InstanceViewState {
            current_id: self.current.clone().unwrap_or_default(),
            sort: self.sort,
            group_mode: self.group,
            expanded: self
                .expanded
                .iter()
                .map(|(key, open)| (key.clone(), *open))
                .collect(),
        });
    }
}

/// A group's identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GroupKey {
    Starred,
    All,
    Loader(ModLoaderKind),
}

impl GroupKey {
    fn key(self) -> &'static str {
        match self {
            Self::Starred => "starred",
            Self::All => "all",
            Self::Loader(loader) => loader.key(),
        }
    }
}

/// One group of the list: its identity and the instances in it.
struct Group<'a> {
    key: GroupKey,
    members: Vec<&'a Instance>,
}

impl<'a> Group<'a> {
    /// The groups `filtered` falls into, favourites first. A group with no
    /// members is left out.
    fn of(filtered: &[&'a Instance], mode: GroupMode) -> Vec<Self> {
        let mut groups = Vec::new();

        let favorites: Vec<&Instance> = filtered
            .iter()
            .copied()
            .filter(|instance| instance.is_starred())
            .collect();
        if !favorites.is_empty() {
            groups.push(Self {
                key: GroupKey::Starred,
                members: favorites,
            });
        }

        match mode {
            GroupMode::Loader => {
                for loader in LOADERS {
                    let members: Vec<&Instance> = filtered
                        .iter()
                        .copied()
                        .filter(|instance| loader_kind(instance) == loader)
                        .collect();
                    if !members.is_empty() {
                        groups.push(Self {
                            key: GroupKey::Loader(loader),
                            members,
                        });
                    }
                }
            }
            GroupMode::None if !filtered.is_empty() => groups.push(Self {
                key: GroupKey::All,
                members: filtered.to_vec(),
            }),
            GroupMode::None => {}
        }

        groups
    }

    /// The group's title: a loader's is its own name and does not change with
    /// the language.
    fn title(&self) -> &'static str {
        match self.key {
            GroupKey::Starred => crate::localization::game::instance_group_row::favorites(),
            GroupKey::All => crate::localization::game::instance_group_row::all_instances(),
            GroupKey::Loader(loader) => loader.name(),
        }
    }

    fn accent(&self, tokens: Tokens) -> iced::Color {
        match self.key {
            GroupKey::Starred => tokens.yellow,
            GroupKey::All => tokens.lavender,
            GroupKey::Loader(loader) => accent(tokens, loader),
        }
    }
}

/// The instance's mod loader, `Vanilla` when it has none.
fn loader_kind(instance: &Instance) -> ModLoaderKind {
    match instance.config.runtime.mod_loader_type {
        Some(ModLoaderType::Quilt) => ModLoaderKind::Quilt,
        Some(ModLoaderType::Fabric) => ModLoaderKind::Fabric,
        Some(ModLoaderType::Neoforge) => ModLoaderKind::Neoforge,
        Some(ModLoaderType::Forge) => ModLoaderKind::Forge,
        None => ModLoaderKind::Vanilla,
    }
}

/// The sorting the domain reads the listing in.
fn to_sort_by(mode: SortMode) -> SortBy {
    match mode {
        SortMode::Name => SortBy::Name,
        SortMode::Version => SortBy::Version,
        SortMode::LastPlay => SortBy::LastPlayed,
        SortMode::Playtime => SortBy::Playtime,
    }
}

#[cfg(test)]
mod tests {
    use super::{CARD_HEIGHT, GAP_TOP, GROUP_HEIGHT, Group, GroupKey, Listing, to_sort_by};
    use crate::graphics::Tokens;
    use instance::{Instance, InstanceConfig, ModLoaderType, SortBy};

    use crate::graphics::widgets::ModLoaderKind;
    use crate::screens::game::controller::view_state::{GroupMode, SortMode};

    fn instance(id: &str, loader: Option<ModLoaderType>) -> Instance {
        let mut config = InstanceConfig::default();
        config.runtime.mod_loader_type = loader;

        Instance {
            config,
            installed: true,
            id: id.to_string(),
            last_played: None,
            has_background: false,
            last_exit_abnormal: false,
        }
    }

    fn listing(instances: Vec<Instance>, group: GroupMode) -> Listing {
        let mut listing = Listing::default();
        listing.land(instances);
        listing.set_group(group);
        listing
    }

    #[test]
    fn an_ungrouped_list_is_one_group_of_everything() {
        let listing = listing(
            vec![instance("a", None), instance("b", None)],
            GroupMode::None,
        );

        let rows = listing.rows(Tokens::default());

        assert_eq!(rows.rows.len(), 3);
        assert_eq!(
            rows.height,
            GAP_TOP + GROUP_HEIGHT + 2.0 * CARD_HEIGHT + 100.0
        );
    }

    #[test]
    fn a_grouped_list_names_each_loader_group_by_its_key() {
        let mut starred = instance("a", Some(ModLoaderType::Fabric));
        starred.config.name = "Starred".to_string();
        // `is_starred` reads a marker file, so the group is built from whatever
        // it reports; a group with no members is dropped.
        let groups = Group::of(&[&starred], GroupMode::Loader);

        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].key, GroupKey::Loader(ModLoaderKind::Fabric));
    }

    #[test]
    fn a_collapsed_group_keeps_its_cards_hidden_in_place() {
        let listing = listing(
            vec![instance("a", Some(ModLoaderType::Forge))],
            GroupMode::Loader,
        );
        let mut closed = listing.clone();
        closed.toggle("forge");

        let open = listing.rows(Tokens::default());
        let shut = closed.rows(Tokens::default());
        closed.finish_layout();

        assert_eq!(open.rows.len(), 2);
        assert_eq!(shut.rows.len(), 2, "the hidden card stays in the model");
        assert_eq!(
            shut.height,
            GAP_TOP + GROUP_HEIGHT + 100.0,
            "a collapsed group's cards take no room"
        );
        match &shut.rows[1] {
            crate::screens::game::RowData::Card {
                opacity,
                row_y,
                flip,
                ..
            } => {
                assert_eq!(*opacity, 0.0);
                assert_eq!(*row_y, GAP_TOP + GROUP_HEIGHT);
                assert!(!flip, "a collapse uses the 300ms curve");
            }
            _ => panic!("expected the hidden card"),
        }
    }

    #[test]
    fn opening_a_group_closes_the_others() {
        let mut listing = listing(
            vec![
                instance("a", Some(ModLoaderType::Fabric)),
                instance("b", Some(ModLoaderType::Forge)),
            ],
            GroupMode::Loader,
        );
        listing.toggle("fabric");
        assert!(!listing.expanded("fabric"));
        assert!(listing.expanded("forge"));

        listing.toggle("fabric");
        assert!(listing.expanded("fabric"));
        assert!(!listing.expanded("forge"));
    }

    #[test]
    fn selecting_an_instance_does_not_change_group_state() {
        let mut listing = listing(
            vec![
                instance("a", Some(ModLoaderType::Fabric)),
                instance("b", Some(ModLoaderType::Forge)),
            ],
            GroupMode::Loader,
        );
        listing.toggle("forge");

        assert!(listing.select("b"));

        assert!(!listing.expanded("forge"));
        assert!(listing.expanded("fabric"));
        assert_eq!(listing.current_id(), Some("b"));
    }

    #[test]
    fn moving_the_selection_opens_the_target_group_and_centres_it() {
        let mut listing = listing(
            vec![
                instance("a", Some(ModLoaderType::Fabric)),
                instance("b", Some(ModLoaderType::Forge)),
            ],
            GroupMode::Loader,
        );
        // Close every group except the current one, then step into Forge.
        listing.toggle("fabric");
        listing.toggle("fabric");
        assert!(listing.expanded("fabric"));
        assert!(!listing.expanded("forge"));

        assert!(listing.move_selection(1));
        assert_eq!(listing.current_id(), Some("b"));
        assert!(!listing.expanded("fabric"));
        assert!(listing.expanded("forge"));
        assert_eq!(listing.selection_serial(), 1);
        assert!(!listing.move_selection(1), "the end does not wrap");
    }

    #[test]
    fn selecting_the_instance_already_current_changes_nothing() {
        let mut listing = listing(vec![instance("a", None)], GroupMode::None);
        listing.land(vec![instance("a", None)]);
        let current = listing.current_id().map(str::to_string);

        assert!(!listing.select(current.as_deref().unwrap_or_default()));
    }

    #[test]
    fn a_key_that_names_no_listed_instance_is_not_selected() {
        let mut listing = listing(vec![instance("a", None)], GroupMode::None);

        assert!(!listing.select("gone"));
    }

    #[test]
    fn the_selection_falls_back_to_the_first_instance_when_the_old_one_is_gone() {
        let mut listing = Listing::default();
        listing.land(vec![instance("a", None), instance("b", None)]);
        listing.select("b");

        listing.land(vec![instance("a", None)]);

        assert_eq!(listing.current_id(), Some("a"));
    }

    #[test]
    fn the_saved_sort_maps_to_the_domain_order() {
        for (mode, sort) in [
            (SortMode::Name, SortBy::Name),
            (SortMode::Version, SortBy::Version),
            (SortMode::LastPlay, SortBy::LastPlayed),
            (SortMode::Playtime, SortBy::Playtime),
        ] {
            assert_eq!(
                std::mem::discriminant(&to_sort_by(mode)),
                std::mem::discriminant(&sort)
            );
        }
    }

    #[test]
    fn the_placeholder_is_empty_only_after_listing_or_an_unmatched_search() {
        let mut listing = Listing::default();
        assert!(!listing.landed());
        assert!(listing.show_placeholder());

        listing.land(vec![instance("a", None)]);
        assert!(!listing.show_placeholder());

        listing.set_search("missing");
        assert!(listing.show_placeholder());
    }

    #[test]
    fn the_filter_matches_the_name_the_version_and_the_loader() {
        let mut only = instance("a", Some(ModLoaderType::Quilt));
        only.config.name = "Farm".to_string();
        only.config.runtime.minecraft = "1.21.1".to_string();
        let listing = {
            let mut listing = Listing::default();
            listing.land(vec![only]);
            listing
        };

        for query in ["farm", "1.21", "quilt"] {
            let mut listing = listing.clone();
            listing.set_search(query);
            assert_eq!(
                listing.rows(Tokens::default()).rows.len(),
                2,
                "'{query}' matches"
            );
        }

        let mut listing = listing;
        listing.set_search("forge");
        assert_eq!(
            listing.rows(Tokens::default()).rows.len(),
            0,
            "a filter that matches nothing lists no group"
        );
    }
}
