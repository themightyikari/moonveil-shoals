//! Menu navigation keeps stable recipe IDs for workshop, saves, and blueprints.
//! Only the visible tile index is transient (pinned, filtered and recent lists).
use super::*;
use std::borrow::Cow;

mod icons;
#[cfg(test)]
mod tests;
mod view;

const START: usize = PLAN_PAGES;
const PINNED: usize = START + 1;
const RECENT: usize = START + 2;
const GROUND: usize = START + 3;
const TREES: usize = START + 4;
const PAGES: usize = TREES + 1;
const START_LIST: &[usize] = &[5, 4, 26, 39, 10, 7, 8, 24];
pub(super) const TERRAIN: &[usize] = &[1, 2, 3, 35, garden::PATH, garden::GRADE];
const SOIL: &[usize] = &[garden::TILL, 37, 38];
const CAMP: &[usize] = &[39, 26, 40];
const SAPLINGS: &[usize] = &[38, 154, 155, 156];
const CROPS: &[usize] = &[151, 152, 153, 157];
const HERBS: &[usize] = &[158, 159, 160, 161, 162];
const LIMIT: usize = 10;

#[derive(Clone, Copy)]
pub(in crate::island::pilot) enum Event {
    Groups,
    Pin,
    Filter,
    Step(i32),
    Scroll(i32),
}

struct Section(&'static str, &'static [usize], usize);
const SECTIONS: &[Section] = &[
    Section("First camp", &[START], 26),
    Section(
        "Structure",
        &[
            1, 2, 3, 64, 65, 16, 17, 56, 57, 67, 58, 59, 60, 61, 62, 63, 18, 19, 10, 11, 12, 13,
            14, 15,
        ],
        514,
    ),
    Section(
        "Home",
        &[
            4, 6, 8, 9, 42, 43, 44, 45, 47, 48, 49, 50, 51, 52, 53, 54, 55,
        ],
        24,
    ),
    Section("Stations", &[5, 7, 20, 26, 27, 30, 31, 68], 40),
    Section("Farm", &[23, 24, 25], 182),
    Section("Stone & iron", &[28, 29, 32, 33, 34, 66], 456),
    Section("Harbour", &[35, 36, 37, 38, 39, 40, 41, 46], 263),
    Section("Blueprints", &[BOOK_TAB], BOOK),
    Section("Favourites", &[PINNED], 0),
    Section("Recent", &[RECENT], 0),
    Section("Terrain", &[0], 35),
    Section("Planting", &[GROUND, 21, 22, TREES], 152),
];
fn section(tab: usize) -> usize {
    SECTIONS
        .iter()
        .position(|s| s.1.contains(&tab))
        .unwrap_or(0)
}
fn title(tab: usize) -> &'static str {
    match tab {
        0 => "Earthworks",
        21 => "Crops",
        22 => "Herbs & cuttings",
        43 => "Writing desk",
        54 => "Library",
        64 => "Roof 26°",
        65 => "Roof 45°",
        START => "Essentials",
        PINNED => "Pinned plans",
        RECENT => "Last used",
        GROUND => "Soil & seeds",
        TREES => "Trees",
        _ => TABS[tab],
    }
}
fn short_name(id: usize) -> &'static str {
    match id {
        1 => "Dig",
        3 => "Level at feet",
        35 => "Clear plants",
        garden::GRADE => "Level at aim",
        38 => "Plant sapling",
        _ => workshop::name(id),
    }
}
fn regular(tab: usize) -> &'static [usize] {
    match tab {
        START => START_LIST,
        GROUND => SOIL,
        TREES => SAPLINGS,
        0 => TERRAIN,
        5 => CAMP,
        21 => CROPS,
        22 => HERBS,
        _ => GROUPS.get(tab).copied().unwrap_or_default(),
    }
}
fn page_for(id: usize) -> Option<usize> {
    (0..PAGES).find(|&p| regular(p).contains(&id))
}
fn gardening(id: usize) -> bool {
    homestead::planting(id)
}
fn building(id: usize) -> bool {
    id < BOOK && !homestead::hand(id) && id != 9
}
fn valid(id: usize) -> bool {
    building(id) || gardening(id) || TERRAIN.contains(&id)
}
fn kind(k: usize) -> usize {
    if TERRAIN.contains(&k) {
        1
    } else if gardening(k) {
        2
    } else {
        0
    }
}

// Every filter denotes an actual ingredient. Mixed recipes can appear in more
// than one view. Regional boat discounts affect the bill, not these tags.
const FILTERS: &[&str] = &[
    "All materials",
    "Wood",
    "Stone",
    "Fibre",
    "Metal",
    "Wood only",
];
fn requires(id: usize, filter: usize) -> bool {
    if filter == 0 {
        return true;
    }
    if !building(id) {
        return false;
    }
    let [logs, stone, fibre, metal] = match id {
        254..BOOK => seafaring::price(id),
        205..=253 => {
            let [a, b, c, d, e, f] = stone::inputs(id);
            [a, b + c + d + e, 0, f]
        }
        _ => {
            let (a, b) = homestead::cost(id);
            let c = if (42..=79).contains(&id) {
                let (i, n) = camp::extra(id - 42);
                if i == 10 {
                    n
                } else {
                    0
                }
            } else {
                0
            };
            [a, b, c, 0]
        }
    };
    if filter == 5 {
        return logs > 0
            && stone == 0
            && fibre == 0
            && metal == 0
            && (!(42..=79).contains(&id) || camp::extra(id - 42).1 == 0);
    }
    [0, logs, stone, fibre, metal][filter] > 0
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Picker {
    #[default]
    Closed,
    Sections,
    Families(usize),
    Filters,
}

pub(super) struct Catalogue {
    pinned: Vec<usize>,
    recent: Vec<usize>,
    last: [usize; 3],
    last_page: [usize; 3],
    cursor: [usize; PAGES],
    picker: Picker,
    return_focus: usize,
    filter: usize,
    save_failed: bool,
}
impl Default for Catalogue {
    fn default() -> Self {
        Self {
            pinned: vec![],
            recent: vec![],
            last: [5, 35, garden::TILL],
            last_page: [START, 0, GROUND],
            cursor: [0; PAGES],
            picker: Picker::Closed,
            return_focus: 0,
            filter: 0,
            save_failed: false,
        }
    }
}
impl Catalogue {
    pub(super) fn load() -> Self {
        library::directory()
            .ok()
            .and_then(|dir| std::fs::read(dir.join("build-menu.json")).ok())
            .and_then(|v| serde_json::from_slice(&v).ok())
            .map(|v| Self::decode(&v))
            .unwrap_or_default()
    }
    fn decode(v: &serde_json::Value) -> Self {
        let mut state = Self::default();
        for (name, target, limit) in [
            ("pins", &mut state.pinned, BOOK),
            ("recent", &mut state.recent, LIMIT * 2),
        ] {
            if let Some(data) = v[name].as_array() {
                for id in data
                    .iter()
                    .take(limit)
                    .filter_map(|v| usize::try_from(v.as_u64()?).ok())
                {
                    if valid(id) && !target.contains(&id) {
                        target.push(id);
                    }
                }
            }
        }
        for index in 0..3 {
            if let Some(id) = v["last"][index]
                .as_u64()
                .and_then(|v| usize::try_from(v).ok())
                .filter(|&k| valid(k) && kind(k) == index)
            {
                let preferred = v["pages"][index].as_u64().unwrap_or(u64::MAX) as usize;
                state.last[index] = id;
                state.last_page[index] =
                    if preferred < PAGES && state.items(preferred).contains(&id) {
                        preferred
                    } else {
                        page_for(id).unwrap_or(START)
                    };
            }
        }
        if let Some(memory) = v["tiles"].as_array() {
            for (tab, val) in memory.iter().take(PAGES).enumerate() {
                if let Some(id) = val.as_u64() {
                    state.cursor[tab] = state
                        .items(tab)
                        .iter()
                        .position(|&k| k as u64 == id)
                        .unwrap_or(0)
                }
            }
        }
        state
    }
    fn encode(&self) -> serde_json::Value {
        let tiles: Vec<_> = (0..PAGES)
            .map(|tab| self.items(tab).get(self.cursor[tab]).copied())
            .collect();
        serde_json::json!({"pins":self.pinned,"recent":self.recent,"last":self.last,"pages":self.last_page,"tiles":tiles})
    }
    fn save(&mut self) {
        let Ok(dir) = library::directory() else {
            return;
        };
        let path = dir.join("build-menu.json");
        let tmp = dir.join("build-menu.tmp");
        self.save_failed = std::fs::create_dir_all(dir)
            .and_then(|_| std::fs::write(&tmp, self.encode().to_string()))
            .and_then(|_| std::fs::rename(tmp, path))
            .is_err();
    }
    fn items(&self, tab: usize) -> &[usize] {
        match tab {
            PINNED => &self.pinned,
            RECENT => &self.recent,
            _ => regular(tab),
        }
    }
    fn visible(&self, tab: usize) -> Cow<'_, [usize]> {
        if self.filter == 0 {
            return Cow::Borrowed(self.items(tab));
        }
        Cow::Owned(
            self.items(tab)
                .iter()
                .copied()
                .filter(|&id| requires(id, self.filter))
                .collect(),
        )
    }
    fn filters(&self, tab: usize) -> Vec<usize> {
        let items = self.items(tab);
        (0..FILTERS.len())
            .filter(|&f| {
                if f == 0 {
                    return true;
                }
                if f == 5 && !items.iter().any(|&k| requires(k, 1) && !requires(k, 5)) {
                    return false;
                }
                let n = items.iter().filter(|&&id| requires(id, f)).count();
                n > 0 && n < items.len()
            })
            .collect()
    }
    fn choices(&self, tabs: &[usize]) -> usize {
        // The seed page also carries the common sapling shortcut.
        let mut seen = [false; garden::GRADE + 1];
        tabs.iter()
            .flat_map(|&t| self.items(t))
            .filter(|&&k| !std::mem::replace(&mut seen[k], true))
            .count()
    }
    fn record(&mut self, id: usize, tab: usize) {
        let ix = kind(id);
        self.last[ix] = id;
        self.last_page[ix] = tab;
        self.recent.retain(|&k| k != id);
        self.recent.insert(0, id);
        self.recent.truncate(LIMIT * 2);
        self.cursor[RECENT] = 0;
        self.save()
    }
}

fn scroll(index: usize, by: i32, len: usize) -> usize {
    (index as i32 + by).rem_euclid(len.max(1) as i32) as usize
}
fn move_tile(i: usize, dx: i32, dy: i32, width: usize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    if dx != 0 {
        return scroll(i, dx, len);
    }
    let rows = len.div_ceil(width);
    let row = scroll(i / width, dy, rows);
    (row * width + i % width).min(len - 1)
}
impl Desk {
    pub(super) fn palette_event(&mut self, evt: Event) {
        if self.sheet != Some(Sheet::Plans) {
            return;
        }
        match evt {
            Event::Step(dx) => self.cycle(dx),
            Event::Groups => self.palette_groups(),
            Event::Filter => self.palette_filter(),
            Event::Pin => self.palette_pin(),
            Event::Scroll(dir) => {
                let n = self.palette_size();
                self.focus = scroll(self.focus / LIMIT, dir, n.div_ceil(LIMIT)) * LIMIT;
                self.focus = self.focus.min(n.saturating_sub(1));
                self.remember_tile();
            }
        }
    }
    pub(super) fn palette_plan(&self) -> usize {
        let i = if self.catalogue.picker == Picker::Closed {
            self.focus
        } else {
            self.catalogue.return_focus
        };
        self.catalogue
            .visible(self.tab)
            .get(i)
            .copied()
            .unwrap_or(5)
    }
    pub(in crate::island::pilot) fn palette_preview(&self) -> bool {
        self.catalogue.picker == Picker::Closed && !self.catalogue.items(self.tab).is_empty()
    }
    pub(super) fn palette_size(&self) -> usize {
        match self.catalogue.picker {
            Picker::Closed => self.catalogue.visible(self.tab).len().max(1),
            Picker::Sections => SECTIONS.len(),
            Picker::Families(ix) => SECTIONS[ix].1.len(),
            Picker::Filters => self.catalogue.filters(self.tab).len(),
        }
    }
    fn remember_tile(&mut self) {
        if self.catalogue.picker == Picker::Closed && self.tab < PAGES && self.tab != BOOK_TAB {
            let id = self.palette_plan();
            self.catalogue.cursor[self.tab] = self
                .catalogue
                .items(self.tab)
                .iter()
                .position(|&k| k == id)
                .unwrap_or(0)
        }
    }
    pub(super) fn palette_move(&mut self, dx: i32, dy: i32) {
        let width = match self.catalogue.picker {
            Picker::Sections | Picker::Families(_) => 3,
            Picker::Filters => 1,
            _ => 2,
        };
        self.focus = move_tile(self.focus, dx, dy, width, self.palette_size());
        self.remember_tile();
        self.confirm_action = None;
        self.draft_notice.clear();
    }
    pub(in crate::island::pilot) fn palette_tab(&mut self, tab: usize) {
        self.tab = if tab < PAGES { tab } else { START };
        self.catalogue.picker = Picker::Closed;
        self.catalogue.filter = 0;
        self.confirm_action = None;
        self.draft_notice.clear();
        self.focus = self.catalogue.cursor[self.tab].min(self.palette_size() - 1);
        if self.tab == BOOK_TAB {
            self.focus = 0
        }
    }
    pub(in crate::island::pilot) fn palette_open(&mut self, tool: usize) {
        let index = kind(tool);
        if (BOOK..BOOK + 10).contains(&tool) {
            self.palette_tab(BOOK_TAB);
            self.focus = (tool - BOOK).min(1);
            return;
        }
        let id = if matches!(tool, 35 | garden::TILL) || !valid(tool) {
            self.catalogue.last[index]
        } else {
            tool
        };
        let preferred = self.catalogue.last_page[index];
        let page = if self.catalogue.items(preferred).contains(&id) {
            preferred
        } else {
            page_for(id).unwrap_or(START)
        };
        self.palette_tab(page);
        self.focus = self
            .catalogue
            .items(page)
            .iter()
            .position(|&k| k == id)
            .unwrap_or(0);
        self.remember_tile()
    }
    pub(super) fn palette_step(&mut self, delta: i32) {
        if self.catalogue.picker != Picker::Closed {
            self.palette_move(delta, 0);
            return;
        }
        if self.tab == 0 {
            self.palette_move(delta, 0);
            return;
        }
        let sec = section(self.tab);
        let pages = SECTIONS[sec].1;
        let current = pages.iter().position(|&t| t == self.tab).unwrap_or(0);
        let idx = current as i32 + delta;
        if let Some(&tab) = pages.get(idx as usize) {
            self.palette_tab(tab)
        } else if sec == SECTIONS.len() - 1 {
            self.palette_tab(pages[scroll(current, delta, pages.len())])
        } else {
            // The two tool palettes have their own shoulder cycles.
            let next = scroll(sec, delta, SECTIONS.len() - 2);
            let set = SECTIONS[next].1;
            self.palette_tab(if delta < 0 {
                set[set.len() - 1]
            } else {
                set[0]
            })
        }
    }
    pub(in crate::island::pilot) fn palette_groups(&mut self) {
        if self.variant.is_some() {
            return;
        }
        if self.catalogue.picker == Picker::Sections {
            self.palette_back();
            return;
        }
        if self.catalogue.picker == Picker::Closed {
            self.catalogue.return_focus = self.focus;
        }
        self.confirm_action = None;
        self.catalogue.picker = Picker::Sections;
        self.focus = section(self.tab);
    }
    pub(in crate::island::pilot) fn palette_filter(&mut self) {
        if self.variant.is_some() {
            return;
        }
        if self.catalogue.picker == Picker::Filters {
            self.palette_back();
            return;
        }
        let filters = self.catalogue.filters(self.tab);
        if self.catalogue.picker != Picker::Closed || filters.len() < 2 {
            return;
        }
        self.catalogue.return_focus = self.focus;
        self.catalogue.picker = Picker::Filters;
        self.focus = filters
            .iter()
            .position(|&f| f == self.catalogue.filter)
            .unwrap_or(0);
    }
    pub(in crate::island::pilot) fn palette_pin(&mut self) {
        if self.variant.is_some() || !self.palette_preview() {
            return;
        }
        let id = self.palette_plan();
        if !valid(id) {
            return;
        }
        let pins = &mut self.catalogue.pinned;
        if let Some(index) = pins.iter().position(|&k| k == id) {
            pins.remove(index);
            if self.tab == PINNED {
                self.catalogue.filter = 0;
                self.focus = index.min(pins.len().saturating_sub(1));
            }
        } else {
            pins.push(id)
        }
        self.remember_tile();
        self.catalogue.save();
    }
    pub(in crate::island::pilot) fn palette_back(&mut self) -> bool {
        match self.catalogue.picker {
            Picker::Closed => return false,
            Picker::Families(n) => {
                self.catalogue.picker = Picker::Sections;
                self.focus = n;
            }
            _ => {
                self.catalogue.picker = Picker::Closed;
                self.focus = self.catalogue.return_focus.min(self.palette_size() - 1);
            }
        }
        true
    }
    pub(in crate::island::pilot) fn palette_accept(&mut self, index: usize) -> Option<usize> {
        if index >= self.palette_size() {
            return None;
        }
        match self.catalogue.picker {
            Picker::Sections => {
                let pages = SECTIONS[index].1;
                if pages.len() == 1 {
                    self.palette_tab(pages[0])
                } else {
                    self.catalogue.picker = Picker::Families(index);
                    self.focus = pages.iter().position(|&p| p == self.tab).unwrap_or(0)
                }
            }
            Picker::Families(i) => self.palette_tab(SECTIONS[i].1[index]),
            Picker::Filters => {
                let last = self.palette_plan();
                self.catalogue.filter = self.catalogue.filters(self.tab)[index];
                self.catalogue.picker = Picker::Closed;
                self.focus = self
                    .catalogue
                    .visible(self.tab)
                    .iter()
                    .position(|&k| k == last)
                    .unwrap_or(0);
                self.remember_tile();
            }
            Picker::Closed => {
                let id = *self.catalogue.visible(self.tab).get(index)?;
                self.focus = index;
                if valid(id) {
                    self.remember_tile();
                    self.catalogue.record(id, self.tab);
                }
                return Some(id);
            }
        }
        None
    }
    pub(in crate::island::pilot) fn palette_recent(
        &self,
        current: usize,
        delta: i32,
    ) -> Option<usize> {
        let mut ids = Vec::new();
        let fallback = if gardening(current) { SOIL } else { START_LIST };
        for &id in self
            .catalogue
            .recent
            .iter()
            .chain(&self.catalogue.pinned)
            .chain(fallback)
        {
            if kind(id) == kind(current) && !ids.contains(&id) {
                ids.push(id)
            }
        }
        if ids.is_empty() {
            return None;
        }
        let i = ids.iter().position(|&id| id == current).unwrap_or_else(|| {
            if delta > 0 {
                ids.len() - 1
            } else {
                0
            }
        });
        Some(ids[scroll(i, delta, ids.len())])
    }
}
