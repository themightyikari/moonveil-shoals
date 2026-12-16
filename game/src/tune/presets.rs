//! User presets are independent of the last-used settings and factory defaults.
use super::*;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use winit::keyboard::{Key, NamedKey};

const ALL: &str = "All tuning";
const DLSS: &str = "DLSS 5";
const DLSS_FIELDS: &[usize] = &[ENABLE, STAGE, PASSES, NR, STRUCTURE, TONE];

fn profile_path() -> Option<PathBuf> {
    crate::cove::profile::presets_path()
}
// Zero means follow last-used settings. A numbered slot only supplies its DLSS fields.
fn pinned(path: &Path) -> Option<usize> {
    fs::read_to_string(path.with_file_name("wallpaper-dlss5.txt"))
        .ok()?
        .trim()
        .parse::<usize>()
        .ok()?
        .checked_sub(1)
        .filter(|&i| i < 6)
}
fn set_pin(path: &Path, slot: Option<usize>) -> io::Result<()> {
    let target = path.with_file_name("wallpaper-dlss5.txt");
    let tmp = target.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, slot.map_or(0, |i| i + 1).to_string())?;
    fs::rename(tmp, target)
}
fn apply_pin(path: &Path, t: &mut Tune) -> Option<String> {
    let index = pinned(path)?;
    let book = library(path).ok()?;
    let (name, values) = book.get(DLSS)?[index].as_ref()?;
    let restored = Tune::parse(&Tune(values.as_slice().try_into().unwrap()).save());
    for &i in DLSS_FIELDS {
        t.0[i] = restored.0[i];
    }
    Some(name.clone())
}
pub fn wallpaper_default(t: &mut Tune) {
    if let Some(name) = profile_path().and_then(|p| apply_pin(&p, t)) {
        eprintln!("Wallpaper DLSS 5 default: {name}");
    }
}

type Slots = [Option<(String, Vec<u32>)>; 6];
type Library = BTreeMap<String, Slots>;

fn decode_library(bytes: &[u8]) -> io::Result<Library> {
    // Extend only known historical formats, including pre-VSync presets.
    // Leave the original file alone until the user saves a slot.
    let mut book: serde_json::Value = serde_json::from_slice(bytes)?;
    if let Some(pages) = book.as_object_mut() {
        for page in pages.values_mut() {
            if let Some(slots) = page.as_array_mut() {
                for record in slots {
                    if let Some(tune) = record.get_mut(1).and_then(|v| v.as_array_mut()) {
                        let size = tune.len();
                        if ![GIANTS, GIANT_KIND, WRECK, VSYNC, FIELDS.len()].contains(&size) {
                            return Err(io::Error::new(io::ErrorKind::InvalidData,"Unknown preset length"));
                        }
                        tune.extend(Tune::default().0[size..].iter().map(|&n|serde_json::Value::from(n)));
                    }
                }
            }
        }
    }
    Ok(serde_json::from_value(book)?)
}
fn library(path: &Path) -> io::Result<Library> {
    match fs::read(path) {
        Ok(bytes) => decode_library(&bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Library::new()),
        Err(e) => Err(e),
    }
}
fn write_slot(path: &Path, group: &str, index: usize, name: String, t: Tune, seen: &Slots) -> io::Result<Slots> {
    let mut book = library(path)?;
    let slots = book.entry(group.into()).or_default();
    if slots[index] != seen[index] {
        return Err(io::Error::other("Preset changed on disk"));
    }
    slots[index] = Some((name, t.0.to_vec()));
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(&tmp, serde_json::to_vec_pretty(&book)?)?;
    fs::rename(tmp, path)?;
    Ok(book.remove(group).unwrap())
}

#[derive(Default)]
pub struct Presets {
    pub(super) open: bool,
    pinned: Option<usize>,
    all: bool,
    path: Option<PathBuf>,
    slots: Slots,
    edit: Option<usize>,
    name: String,
    message: &'static str,
}
impl Dock {
    fn section(&self) -> (&'static str, &'static [usize]) {
        match (self.tab, self.page) {
            (1, _) => ("Fish", Tune::indices(1)),
            (2, _) => ("Light", Tune::indices(2)),
            (3, 1) if self.standalone => ("DLSS SR", &[ENABLE]),
            (3, 1) => (DLSS, DLSS_FIELDS),
            (3, 2) => ("Pacing", &[DYNAMIC, FG, CAP, VSYNC]),
            (3, 3) => ("Rays", Tune::indices(4)),
            (4, _) => ("Ocean and power", Tune::indices(5)),
            _ => ("Display", &[RENDER, SCALE, OUTPUT]),
        }
    }
    fn group(&self) -> &'static str {
        if self.presets.all {
            ALL
        } else {
            self.section().0
        }
    }
    fn open_presets(&mut self, all: bool) {
        self.drag = None;
        self.presets.open = true;
        self.presets.all = all;
        self.presets.edit = None;
        let group = self.group();
        let p = &mut self.presets;
        if p.path.is_none() {
            p.path = profile_path();
        }
        let source = p.path.as_ref().ok_or_else(|| io::Error::other("Missing AppData folder"));
        match source.and_then(|path| library(path)) {
            Ok(mut book) => {
                p.slots = book.remove(group).unwrap_or_default();
                p.message = "Select Save to capture your settings.";
                if group == DLSS {
                    p.pinned = p.path.as_deref().and_then(pinned).filter(|&i| p.slots[i].is_some());
                    p.message = "Tap Wallpaper to cycle the default.";
                }
            }
            Err(_) => {
                p.slots = Slots::default();
                p.message = "Cannot read presets.json.";
            }
        }
    }
    fn save_slot(&mut self) {
        let group = self.group();
        let p = &mut self.presets;
        let Some(i) = p.edit else { return };
        let name = if p.name.trim().is_empty() {
            p.slots[i]
                .as_ref()
                .map(|s| s.0.clone())
                .unwrap_or_else(|| format!("{group} {}", i + 1))
        } else {
            p.name.trim().to_owned()
        };
        let Some(path) = &p.path else {
            p.message = "AppData is unavailable.";
            return;
        };
        match write_slot(path, group, i, name, self.tune, &p.slots) {
            Ok(slots) => {
                p.slots = slots;
                p.edit = None;
                p.message = "Saved on this PC.";
            }
            Err(e) => {
                eprintln!("Could not save preset: {e}");
                p.message = "Save failed. Reopen and retry.";
            }
        }
    }
    pub(super) fn preset_press(&mut self, id: usize) {
        self.clear();
        match id {
            80 | 81 => self.open_presets(false),
            82 => self.open_presets(true),
            83 => self.presets.open = false,
            84 => self.save_slot(),
            85 => {
                self.presets.edit = None;
                self.presets.message = "Save cancelled.";
            }
            86 if self.group() == DLSS => {
                let p = &mut self.presets;
                let Some(path) = p.path.as_deref() else { return };
                let next = (p.pinned.map_or(0, |i| i + 1)..p.slots.len()).find(|&i| p.slots[i].is_some());
                match set_pin(path, next) {
                    Ok(()) => {
                        p.pinned = next;
                        p.message = "Saved for next wallpaper start.";
                    }
                    Err(_) => p.message = "Could not save wallpaper default.",
                }
            }
            90..=95 => {
                let p = &mut self.presets;
                p.edit = Some(id - 90);
                p.name.clear();
                p.message = "";
            }
            100..=105 => {
                if let Some((_, values)) = &self.presets.slots[id - 100] {
                    let restored = Tune::parse(&Tune(values.as_slice().try_into().unwrap()).save());
                    if self.presets.all {
                        self.tune = restored;
                    } else {
                        for &field in self.section().1 {
                            self.tune.0[field] = restored.0[field];
                        }
                    }
                    self.drag = None;
                    self.dirty = true;
                    self.presets.open = false;
                }
            }
            _ => {}
        }
    }
    pub fn preset_key(&mut self, key: Key<&str>, text: Option<&str>) -> bool {
        if !self.presets.open || self.floating.layout.rows != 0 || self.tab == 0 {
            return false;
        }
        let editing = self.presets.edit.is_some();
        if key == Key::Named(NamedKey::Escape) {
            self.preset_press(if editing { 85 } else { 83 });
            return true;
        }
        if !editing {
            return matches!(key, Key::Character(_));
        }
        match key {
            Key::Named(NamedKey::Enter) => self.preset_press(84),
            Key::Named(NamedKey::Backspace) => {
                self.presets.name.pop();
            }
            _ => {
                for c in text.unwrap_or("").chars() {
                    if (c.is_ascii_graphic() || c == ' ') && self.presets.name.len() < 12 {
                        self.presets.name.push(c);
                    }
                }
            }
        }
        true
    }
    pub(super) fn draw_presets(&mut self, p: &mut Painter, r: [f32; 4], s: f32, mouse: Option<(f32, f32)>) -> bool {
        if !self.presets.open {
            return false;
        }
        let l = r[0] + 16. * s;
        let w = r[2] - 32. * s;
        let y = |n: f32| r[1] + s * n;
        let teal = rgba(0x74efdb, 1.);
        let white = rgba(0xebf6ff, 1.);
        let dim = rgba(0xa8c5db, 1.);
        let bw = (w - 6. * s) * 0.5;
        self.button(p, [l, y(40.), bw, 26. * s], s, self.section().0, 81, !self.presets.all, mouse);
        self.button(p, [l + bw + 6. * s, y(40.), bw, 26. * s], s, ALL, 82, self.presets.all, mouse);
        if let Some(i) = self.presets.edit {
            let old = self.presets.slots[i].as_ref();
            let title = match old {
                Some((n, _)) => format!("Replace {}?", n),
                None => format!("Save {} preset", self.group()),
            };
            p.text(l, y(100.), 14. * s, true, white, &title);
            p.text(l, y(144.), 12. * s, false, dim, "Preset name");
            p.rect(l, y(168.), w, 36. * s, 6. * s, rgba(0x183954, 1.));
            let name = if self.presets.name.is_empty() {
                old.map(|v| v.0.clone()).unwrap_or_else(|| format!("{} {}", self.group(), i + 1))
            } else {
                format!("{}|", self.presets.name)
            };
            p.text(l + 9. * s, y(175.), 14. * s, true, teal, &name);
            p.text(l, y(222.), 12. * s, false, dim, "Keep this name or type a new one");
            p.text(l, y(240.), 12. * s, false, dim, "while swimming (12 characters).");
            self.button(
                p,
                [l, y(291.), bw, 30. * s],
                s,
                if old.is_some() { "Replace" } else { "Save" },
                84,
                true,
                mouse,
            );
            self.button(p, [l + bw + 6. * s, y(291.), bw, 30. * s], s, "Cancel", 85, false, mouse);
        } else {
            if self.group() == DLSS {
                let slot = self.presets.pinned.and_then(|i| self.presets.slots[i].as_ref());
                let title = format!("Wallpaper   ·   {}    ›", slot.map_or("Last used", |s| s.0.as_str()));
                self.button(p, [l, y(73.), w, 26. * s], s, &title, 86, slot.is_some(), mouse);
            } else {
                p.text(
                    l,
                    y(79.),
                    12. * s,
                    true,
                    teal,
                    if self.presets.all {
                        "Fish, Light and every GPU page"
                    } else {
                        "Only this page will change."
                    },
                );
            }
            for i in 0..6 {
                let top = y(110. + i as f32 * 37.);
                let slot = self.presets.slots[i].as_ref();
                let name = slot.map_or("Empty", |v| v.0.as_str());
                let mut label = format!("{}   {}", i + 1, name);
                while p.measure(11.6 * s, true, &label) > w - 116. * s && !label.is_empty() {
                    label.pop();
                }
                p.text(l, top + 5. * s, 11.6 * s, true, if slot.is_some() { white } else { dim }, &label);
                if slot.is_some() {
                    self.button(p, [l + w - 110. * s, top, 52. * s, 26. * s], s, "Load", 100 + i, true, mouse);
                }
                self.button(p, [l + w - 52. * s, top, 52. * s, 26. * s], s, "Save", 90 + i, false, mouse);
            }
        }
        p.text(l, y(342.), 11.5 * s, false, teal, self.presets.message);
        self.button(p, [l, y(382.), w, 25. * s], s, "Back to controls", 83, false, mouse);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temporary(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "moonveil-{}-{}-{:?}.json",
            name,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }
    fn tap(d: &mut Dock, x: f32, y: f32) {
        let mut painter = Painter::new();
        painter.begin();
        d.clear();
        d.draw(&mut painter, [0., 0., 278., 420.], 1., None, 3, 5, "Moonveil");
        d.press((x, y));
    }
    #[test]
    fn named_page_and_full_saves_survive_restart() {
        let path = temporary("slots");
        let mut d = Dock {
            tab: 2,
            ..Default::default()
        };
        d.presets.path = Some(path.clone());
        d.tune.0[LIGHT] = 123;
        d.tune.0[FISH] = 31;
        tap(&mut d, 221., 396.);
        tap(&mut d, 230., 121.);
        assert!(d.preset_key(Key::Character("Night"), Some("Night")));
        assert!(d.preset_key(Key::Named(NamedKey::Enter), None));
        assert_eq!(library(&path).unwrap()["Light"][0].as_ref().unwrap().0, "Night");
        tap(&mut d, 230., 121.);
        d.tune.0[LIGHT] = 112;
        tap(&mut d, 205., 305.); // cancel overwrite
        tap(&mut d, 210., 54.);
        tap(&mut d, 230., 121.);
        tap(&mut d, 74., 305.);
        let mut second = Dock {
            tab: 2,
            ..Default::default()
        };
        second.presets.path = Some(path.clone());
        tap(&mut second, 226., 395.);
        tap(&mut second, 180., 123.);
        assert!(second.dirty);
        assert_eq!(second.tune.0[LIGHT], 123);
        assert_eq!(second.tune.0[FISH], Tune::default().0[FISH]);
        tap(&mut second, 226., 395.);
        tap(&mut second, 215., 51.);
        tap(&mut second, 180., 123.);
        assert_eq!(second.tune, d.tune);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn each_control_has_one_page_and_saves_do_not_leak() {
        let mut coverage = [0; FIELDS.len()];
        for (tab, page) in [(1, 0), (2, 0), (3, 0), (3, 1), (3, 2), (3, 3), (4, 0)] {
            let mut d = Dock {
                tab,
                page,
                ..Default::default()
            };
            let mut expected = d.tune;
            let values = FIELDS.map(|(_, min, _, _)| min);
            for &i in d.section().1 {
                coverage[i] += 1;
                expected.0[i] = values[i];
            }
            d.presets.slots[1] = Some(("Demo".to_string(), values.to_vec()));
            d.preset_press(101);
            assert_eq!(d.tune, expected);
        }
        assert_eq!(coverage, [1; FIELDS.len()]);
    }
    #[test]
    fn pre_vsync_presets_migrate_and_pacing_round_trips() {
        let mut saved = Tune::default();
        saved.0[DYNAMIC] = 1;
        saved.0[ADAPT] = 2;
        let old = serde_json::json!({"Pacing":[["Legacy", &saved.0[..VSYNC]],null,null,null,null,null]});
        let book = decode_library(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(book["Pacing"][0].as_ref().unwrap().1, saved.0);
        let path = temporary("vsync");
        saved.0[VSYNC] = 0;
        write_slot(&path, "Pacing", 1, "Unsynced".into(), saved, &Slots::default()).unwrap();
        let mut dock = Dock { tab: 3, page: 2, ..Dock::default() };
        dock.presets.path = Some(path.clone());
        dock.open_presets(false);
        dock.preset_press(101);
        assert!(!dock.tune.vsync());
        assert_eq!(dock.tune.0[DYNAMIC], 1);
        assert_eq!(dock.tune.0[ADAPT], Tune::default().0[ADAPT]);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn upgrades_the_previous_32_value_library() {
        let mut saved=Tune::default();
        saved.0[STAGE]=2;
        let old=serde_json::json!({"DLSS 5":[null,["Vivid pre",&saved.0[..32]],null,null,null,null]});
        let book=decode_library(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(book["DLSS 5"][1].as_ref().unwrap().1,saved.0);
    }
    #[test]
    fn upgrades_legacy_slots_including_pinned_dlss() {
        let mut saved = Tune::default();
        saved.0[TONE] = 99;
        let old = serde_json::json!({"DLSS 5":[null,["Vivid pre",&saved.0[..GIANTS]],null,null,null,null]});
        let book = decode_library(&serde_json::to_vec(&old).unwrap()).unwrap();
        assert_eq!(book["DLSS 5"][1].as_ref().unwrap().1, saved.0);
    }

    #[test]
    fn refuse_stale_writes_or_invalid_library() {
        let path = temporary("fail");
        let save = || write_slot(&path, "Fish", 3, "Reef".into(), Tune::default(), &Slots::default());
        save().unwrap();
        assert!(save().is_err());
        fs::write(&path, b"bad").unwrap();
        assert!(save().is_err());
        assert_eq!(fs::read(&path).unwrap(), b"bad");
        fs::remove_file(path).unwrap();
    }
}

#[cfg(test)]
mod wallpaper_tests {
    use super::*;
    #[test]
    fn wallpaper_cycles_occupied_slots_and_keeps_other_settings() {
        let dir = std::env::temp_dir().join(format!(
            "moonveil-pin-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = dir.join("presets.json");
        let mut vivid = Tune::default();
        for &i in &[NR, STRUCTURE, TONE] {
            vivid.0[i] = 100;
        }
        vivid.0[STAGE] = 1;
        vivid.0[ENABLE] = 1;
        let mut current = Tune::default();
        current.0[FISH] = 23;
        current.0[STAGE] = 2;
        current.0[ENABLE] = 0;
        assert!(apply_pin(&path, &mut current).is_none());
        write_slot(&path, DLSS, 1, "Vivid pre".into(), vivid, &Slots::default()).unwrap();
        let mut d = Dock {
            tab: 3,
            page: 1,
            ..Default::default()
        };
        d.presets.path = Some(path.clone());
        d.open_presets(false);
        d.preset_press(86);
        assert_eq!(apply_pin(&path, &mut current).as_deref(), Some("Vivid pre"));
        assert_eq!(current.0[FISH], 23);
        assert_eq!(current.neural(), vivid.neural());
        d.open_presets(false);
        assert_eq!(d.presets.pinned, Some(1));
        d.preset_press(86);
        assert!(apply_pin(&path, &mut current).is_none());
        d.change_rows(2);
        assert!(!d.presets.open);
        fs::remove_file(path).unwrap();
        fs::remove_file(dir.join("wallpaper-dlss5.txt")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
