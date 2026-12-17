// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/screens/game/controller.rs`'s instance list: which instances are listed,
//! the order and grouping they are listed in, and the rows — with the geometry
//! the `.slint` placed them at — that the list draws.
//!
//! The list is the domain's: [`instance::list_instances`] reads one
//! `instance.toml` per instance, so `reload` runs it on the runtime and
//! [`Listing::land`] applies the answer. Everything else here is pure: the
//! filter, the groups, the row geometry, and the persisted view state
//! (`usecases::game`), which is written on a sort, a grouping, a group toggle and
//! an instance switch — not on a search or a refresh, because a write is a few
//! kilobytes of JSON.
//!
//! The row geometry is the `.slint`'s own: rows are placed at the `row-y` they
//! are given rather than stacked end to end, `132px` above the first group and
//! `100px` below the last card, so the list's content height is what the caller
//! scrolls over.
//!
//! What is not here:
//!
//! * **The card backgrounds.** `GameRow.background` was decoded off the event
//!   loop and cached per instance id against the file's stamp. That cache, and
//!   the decode, are the remaining work: the server's sync
//!   [`dialogs::decode_background`](crate::overlays::dialogs::controller) is
//!   the decode half, and it must not run per frame, so a row draws no picture
//!   until the cache lands.
//! * **The reveal and the FLIP.** The screen's entrance animates rows when they
//!   mount; this controller does not keep a 50ms reveal timer or reconcile the
//!   previous row order, so a reorder is drawn in one frame rather than gliding.
//! * **Playtime is read lazily and memoised** by [`Listing::playtime`], the way
//!   the controller cached it, so a frame that draws the summary costs one
//!   `instance/` walk the first time and nothing after it.

use std::collections::{BTreeMap, HashMap};
use std::convert::identity;

use crate::graphics::Tokens;
use iced::Task;
use instance::{Instance, ModLoaderType, SortBy};

use super::last_played;
use crate::i18n::Lang;
use crate::screens::game::RowData;
use crate::screens::game::instances_list::accent;
use crate::usecases::game::{self, GroupMode, InstanceViewState, SortMode};

/// The `.slint`'s `GAP_TOP`: the room above the first group.
const GAP_TOP: f32 = 132.0;
/// …and its `GAP_BOTTOM`, the room under the last card.
const GAP_BOTTOM: f32 = 100.0;
/// A group header's height.
const GROUP_HEIGHT: f32 = 42.0;
/// An instance card's height.
const CARD_HEIGHT: f32 = 58.0;

/// The loader groups, in the order the `.slint` lists them: the key a group is
/// named by and the title it draws.
const LOADERS: [(&str, &str); 5] = [
    ("quilt", "Quilt"),
    ("fabric", "Fabric"),
    ("neoforge", "Neoforge"),
    ("forge", "Forge"),
    ("vanilla", "Vanilla"),
];

/// The rows [`Listing::rows`] built: what the list draws, the height its content
/// occupies, and where the current instance's card is, which is what
/// `InstancesList::scroll_to_current` centres on.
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
    sort: SortBy,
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
}

impl Default for Listing {
    fn default() -> Self {
        Self {
            instances: Vec::new(),
            current: None,
            sort: SortBy::Name,
            group: GroupMode::None,
            search: String::new(),
            expanded: BTreeMap::new(),
            landed: false,
            playtime: HashMap::new(),
        }
    }
}

impl Listing {
    /// The list the saved view state names: its sort, grouping, selection and
    /// which groups were left open.
    pub fn new() -> Self {
        let saved = game::load();
        let sort = sort_of(saved.sort_mode());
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

    /// `GameState.has-instances`.
    pub fn has_instances(&self) -> bool {
        !self.instances.is_empty()
    }

    /// `listing-ready`: a listing has landed, whether or not it holds anything.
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

    /// The sort the listing is in.
    pub fn sort(&self) -> SortBy {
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

    /// The sort key the toolbar's selector shows.
    pub fn sort_key(&self) -> &'static str {
        sort_key(self.sort)
    }

    /// The grouping key the toolbar's selector shows.
    pub fn group_key(&self) -> &'static str {
        match self.group {
            GroupMode::Loader => "loader",
            GroupMode::None => "none",
        }
    }

    /// `GameState.show-placeholder`: no instances at all, or a search that matches
    /// none.
    pub fn show_placeholder(&self) -> bool {
        self.instances.is_empty() || (!self.search.trim().is_empty() && self.filtered().is_empty())
    }

    /// Sets the sort and writes it. The caller re-reads the listing with
    /// [`Listing::reload`], which is what applies the new order.
    pub fn set_sort(&mut self, sort: SortBy) {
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

    /// Makes `key` the current instance, and — when the list is grouped by loader
    /// — opens its group and closes the others, the accordion rule the group
    /// header and the arrow keys share. Returns whether the selection moved.
    ///
    /// A key that names no listed instance changes nothing.
    pub fn select(&mut self, key: &str) -> bool {
        if self.current.as_deref() == Some(key) {
            return false;
        }

        let Some(instance) = self.instances.iter().find(|instance| instance.id == key) else {
            return false;
        };

        if self.group == GroupMode::Loader {
            let target = loader_key(instance);
            for (group, _) in LOADERS {
                self.expanded.insert(group.to_string(), group == target);
            }
            self.expanded.insert(target.to_string(), true);
        }

        self.current = Some(key.to_string());
        self.persist();

        true
    }

    /// Collapses `key`'s group, or opens it, and writes the choice.
    pub fn toggle(&mut self, key: &str) {
        let open = !self.expanded(key);
        self.expanded.insert(key.to_string(), open);
        self.persist();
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
    pub fn rows(&self, tokens: Tokens, catalog: Lang) -> Rows {
        let filtered = self.filtered();
        let mut rows = Vec::new();
        let mut row_y = GAP_TOP;
        let mut current = None;

        for group in Group::of(&filtered, self.group) {
            let collapsed = !self.expanded(group.key);
            rows.push(RowData::Group {
                uid: format!("group:{}", group.key),
                key: group.key.to_string(),
                title: group.title(catalog).to_string(),
                count: group.members.len() as i32,
                accent: accent(tokens, group.key),
                collapsed,
                row_y,
                height: GROUP_HEIGHT,
            });
            row_y += GROUP_HEIGHT;

            // A collapsed group's cards are dropped: the model has no FLIP
            // animation to keep them in place while the rows below glide up, so a
            // hidden card would hold the same slot as an open one.
            if collapsed {
                continue;
            }

            for instance in group.members {
                let is_current = self.current.as_deref() == Some(instance.id.as_str());
                rows.push(RowData::Card {
                    uid: format!("{}:{}", group.key, instance.id),
                    key: instance.id.clone(),
                    name: instance.config.name.clone(),
                    loader: loader_name(instance),
                    accent: accent(tokens, loader_key(instance)),
                    last_played: last_played(catalog, instance.last_played),
                    current: is_current,
                    // See the module notes: the decode cache is not ported.
                    background: None,
                    row_y,
                    height: CARD_HEIGHT,
                });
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
                    loader_key(instance).to_string(),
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
            sort: sort_key(self.sort).to_string(),
            group_mode: match self.group {
                GroupMode::Loader => "loader",
                GroupMode::None => "none",
            }
            .to_string(),
            expanded: self
                .expanded
                .iter()
                .map(|(key, open)| (key.clone(), *open))
                .collect(),
        });
    }
}

/// One group of the list: its key, the title it draws and the instances in it.
struct Group<'a> {
    key: &'static str,
    title: Title,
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
                key: "starred",
                title: Title::Favorites,
                members: favorites,
            });
        }

        match mode {
            GroupMode::Loader => {
                for (key, title) in LOADERS {
                    let members: Vec<&Instance> = filtered
                        .iter()
                        .copied()
                        .filter(|instance| loader_key(instance) == key)
                        .collect();
                    if !members.is_empty() {
                        groups.push(Self {
                            key,
                            title: Title::Literal(title),
                            members,
                        });
                    }
                }
            }
            GroupMode::None if !filtered.is_empty() => groups.push(Self {
                key: "all",
                title: Title::All,
                members: filtered.to_vec(),
            }),
            GroupMode::None => {}
        }

        groups
    }

    /// The group's title, translated: a loader's is its own name and does not
    /// change with the language.
    fn title<'c>(&self, catalog: Lang) -> &'c str {
        match self.title {
            Title::Favorites => crate::i18n::game::instance_group_row::favorites_in(catalog),
            Title::All => crate::i18n::game::instance_group_row::all_instances_in(catalog),
            Title::Literal(title) => title,
        }
    }
}

/// Where a group's title comes from.
#[derive(Debug, Clone, Copy)]
enum Title {
    /// The favourites group, which every grouping shows first.
    Favorites,
    /// The one group an ungrouped list shows.
    All,
    /// A loader's own name.
    Literal(&'static str),
}

/// The instance's mod loader as the card tags it, `Vanilla` when it has none.
fn loader_name(instance: &Instance) -> String {
    instance
        .config
        .runtime
        .mod_loader_type
        .as_ref()
        .map(ModLoaderType::to_string)
        .unwrap_or_else(|| "Vanilla".to_string())
}

/// The instance's loader as a group key and a colour key: lower case, `vanilla`
/// when it has none.
fn loader_key(instance: &Instance) -> &'static str {
    match instance.config.runtime.mod_loader_type {
        Some(ModLoaderType::Quilt) => "quilt",
        Some(ModLoaderType::Fabric) => "fabric",
        Some(ModLoaderType::Neoforge) => "neoforge",
        Some(ModLoaderType::Forge) => "forge",
        None => "vanilla",
    }
}

/// The sorting the domain reads the listing in, from the saved one.
fn sort_of(mode: SortMode) -> SortBy {
    match mode {
        SortMode::Name => SortBy::Name,
        SortMode::Version => SortBy::Version,
        SortMode::LastPlay => SortBy::LastPlayed,
        SortMode::Playtime => SortBy::Playtime,
    }
}

/// …and back, as the key the view state stores.
fn sort_key(sort: SortBy) -> &'static str {
    match sort {
        SortBy::Name => "name",
        SortBy::Version => "version",
        SortBy::LastPlayed => "lastplay",
        SortBy::Playtime => "playtime",
    }
}

#[cfg(test)]
mod tests {
    use super::{CARD_HEIGHT, GAP_TOP, GROUP_HEIGHT, Group, Listing, sort_key, sort_of};
    use crate::graphics::Tokens;
    use instance::{Instance, InstanceConfig, ModLoaderType, SortBy};

    use crate::i18n::Lang;
    use crate::usecases::game::{GroupMode, SortMode};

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

        let rows = listing.rows(Tokens::default(), Lang::default());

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
        assert_eq!(groups[0].key, "fabric");
    }

    #[test]
    fn a_collapsed_group_keeps_its_header_and_drops_its_cards() {
        let listing = listing(
            vec![instance("a", Some(ModLoaderType::Forge))],
            GroupMode::Loader,
        );
        let mut closed = listing.clone();
        closed.toggle("forge");

        let open = listing.rows(Tokens::default(), Lang::default());
        let shut = closed.rows(Tokens::default(), Lang::default());

        assert_eq!(open.rows.len(), 2);
        assert_eq!(shut.rows.len(), 1);
        assert_eq!(
            shut.height,
            GAP_TOP + GROUP_HEIGHT + 100.0,
            "a collapsed group's cards take no room"
        );
    }

    #[test]
    fn selecting_an_instance_in_a_grouped_list_opens_only_its_group() {
        let mut listing = listing(
            vec![
                instance("a", Some(ModLoaderType::Fabric)),
                instance("b", Some(ModLoaderType::Forge)),
            ],
            GroupMode::Loader,
        );
        listing.toggle("forge");

        assert!(listing.select("b"));

        assert!(listing.expanded("forge"));
        assert!(!listing.expanded("fabric"));
        assert_eq!(listing.current_id(), Some("b"));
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
    fn the_saved_sort_round_trips_through_its_key() {
        for (mode, sort, key) in [
            (SortMode::Name, SortBy::Name, "name"),
            (SortMode::Version, SortBy::Version, "version"),
            (SortMode::LastPlay, SortBy::LastPlayed, "lastplay"),
            (SortMode::Playtime, SortBy::Playtime, "playtime"),
        ] {
            // `SortBy` is opaque: the key is what round-trips, so the key is
            // what the test can compare.
            assert_eq!(sort_key(sort_of(mode)), key);
            assert_eq!(sort_key(sort), key);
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
                listing.rows(Tokens::default(), Lang::default()).rows.len(),
                2,
                "'{query}' matches"
            );
        }

        let mut listing = listing;
        listing.set_search("forge");
        assert_eq!(
            listing.rows(Tokens::default(), Lang::default()).rows.len(),
            0,
            "a filter that matches nothing lists no group"
        );
    }
}
