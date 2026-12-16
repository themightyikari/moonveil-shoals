//! Native field guide. Process species always come first in ALL_SPECIES
//! order. The visitor and ambient rows never get a process key.
use super::*;
use crate::gfx::Globals;

pub(crate) const VISITOR: usize = 13;
pub(crate) const LANTERN: usize = 19;
pub(crate) const CLEANER: usize = 20;
const TOTAL: usize = 21;
const AUTO: u8 = u8::MAX;
const PALETTE: [(&str, u32, [f32; 3]); 6] = [
    ("Natural", 0xb7cfdb, [1.; 3]),
    ("Glacier", 0x86bcff, [0.66, 0.95, 1.56]),
    ("Jade", 0x50ecc1, [0.58, 1.43, 1.12]),
    ("Honey", 0xf6be64, [1.46, 1.12, 0.57]),
    ("Coral", 0xff867a, [1.61, 0.71, 0.66]),
    ("Iris", 0xcaa0ff, [1.24, 0.69, 1.60]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Look {
    pub cap: u8,
    size: u8,
    hue: u8,
}

fn visitor(id: usize) -> bool {
    (VISITOR..LANTERN).contains(&id)
}
fn single(id: usize) -> bool {
    matches!(id, 11 | 12 | CLEANER)
}
fn maximum(id: usize) -> u8 {
    if single(id) {
        1
    } else if visitor(id) {
        3
    } else if id == LANTERN {
        7
    } else {
        AUTO
    }
}
impl Look {
    pub(crate) fn new(id: usize) -> Self {
        Self {
            cap: if visitor(id) { 1 } else { maximum(id) },
            size: 100,
            hue: 0,
        }
    }
    pub(crate) fn scale(self) -> f32 {
        self.size as f32 * 0.01
    }
    pub(crate) fn rgb(self) -> [f32; 3] {
        PALETTE[self.hue as usize].2
    }
    pub(crate) fn tint(self, rgba: &mut [f32; 4]) {
        for (channel, k) in rgba.iter_mut().zip(self.rgb()) {
            *channel *= k;
        }
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Count {
    pub shown: u16,
    pub total: u16,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    #[default]
    Collection,
    Customize,
    Guide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Creatures {
    pub(crate) looks: [Look; TOTAL],
    pub(crate) counts: [Count; TOTAL],
    pub(crate) life: bool,
    selected: usize,
    page: Page,
}
impl Default for Creatures {
    fn default() -> Self {
        Self {
            looks: std::array::from_fn(Look::new),
            counts: [Count::default(); TOTAL],
            life: false,
            selected: 0,
            page: Page::default(),
        }
    }
}
impl Creatures {
    // Only appearance and population are persistent. The current census
    // is read directly from the simulation, even after restoring a preset.
    pub fn save(&self) -> String {
        self.looks
            .iter()
            .map(|l| format!("{}-{}-{}", l.cap, l.size, l.hue))
            .collect::<Vec<_>>()
            .join(",")
    }
    pub fn parse(s: &str) -> Self {
        let mut book = Self::default();
        for (id, chunk) in s.trim().split(',').take(TOTAL).enumerate() {
            let mut parts = chunk.split('-').map(|x| x.parse::<u8>().ok());
            let (Some(Some(cap)), Some(Some(size)), Some(Some(hue)), None) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            if cap <= maximum(id) && (50..=150).contains(&size) && (hue as usize) < PALETTE.len() {
                book.looks[id] = Look { cap, size, hue };
            }
        }
        book
    }

    pub fn style_visitors(&self, g: &mut Globals) {
        let weights = std::array::from_fn(|i| self.looks[VISITOR + i].cap);
        let mode = g.ocean[1] as u32;
        let choice = crate::gfx::visitors::scheduled(
            mode,
            g.ocean[2] > 0.5,
            g.cam_right[3],
            g.cam_pos[3],
            weights,
        );
        // 8..=13 represent a resolved automatic slot. A direct preview still
        // works when the visitor is excluded from the regular rotation.
        if mode == 1 {
            g.ocean[1] = choice.map_or(0., |n| 8. + n as f32);
        }
        if let Some(n) = choice {
            let look = self.looks[VISITOR + n as usize];
            let [red, green, blue] = look.rgb();
            g.visitor_style = [look.scale(), red, green, blue];
        } else {
            g.visitor_style = [1.; 4];
        }
    }
}

// Portraits are indexed in assets/portraits.png, left to right and top to bottom.
// Biology references: Monterey Bay Aquarium Animals A to Z, NOAA Fisheries
// species profiles, Waikiki Aquarium (Moorish idol), Oceana (whale shark),
// and the Natural History Museum's fossil marine life collection. These are
// group-level observations where the artwork represents several species.
struct Card {
    name: &'static str,
    kind: &'static str,
    fact: &'static str,
    role: &'static str,
}

const fn card(
    name: &'static str,
    kind: &'static str,
    fact: &'static str,
    role: &'static str,
) -> Card {
    Card {
        name,
        kind,
        fact,
        role,
    }
}
const GUIDE:[Card;TOTAL]=[
    card("Sardine","Schooling fish",
        "Thousands can turn together. A dense, shifting school makes it hard to pick out one fish.",
        "Small background programs and system hosts form the silver shoal."),
    card("Gilthead bream","Coastal fish",
        "Many bream forage near the seabed. Strong jaws help them crush small shelled prey.",
        "Office apps can become bream. Watch them dip toward the sand to forage."),
    card("Clownfish","Anemonefish",
        "A host anemone shelters this small fish among its stinging tentacles.",
        "Chat apps can appear as clownfish. Look for short trips back to the anemone."),
    card("Blue tang","Reef grazer",
        "This flat-bodied fish can slip between corals. It feeds on algae and tiny drifting animals.",
        "One of three media fish. Watch for grazing near the reef as daylight grows."),
    card("Yellow tang","Reef grazer",
        "Its narrow snout lets it crop algae from uneven rock and coral surfaces.",
        "Media apps can take this form. Look for short grazing stops and nighttime shelter."),
    card("Moorish idol","Tropical reef fish",
        "A long dorsal streamer and pointed snout stand out as it picks food from the reef.",
        "A possible media fish. It can pause near a coral cleaning station."),
    card("Bonito","Open-water fish",
        "A forked tail and streamlined body help this fast relative of tuna pursue smaller fish.",
        "Developer tools can appear as bonito. Busier programs swim with more effort."),
    card("Grouper","Reef predator",
        "A broad mouth opens quickly to draw prey in. Many groupers hunt close to cover.",
        "Core system programs appear as groupers. Watch for visits to shelter."),
    card("Blacktip reef shark","Cartilaginous fish",
        "Five gill slits sit just behind the head. The tail sweeps side to side for thrust.",
        "Security software takes this form. Its identity stays the same even at high RAM use."),
    card("Humpback whale","Baleen whale",
        "Some humpbacks blow a ring of bubbles to gather small fish, then lunge up through the middle.",
        "Browsers and memory-heavy apps can appear as whales. Size follows RAM use."),
    card("Manta ray","Filter feeder",
        "Broad pectoral fins act like wings. Two lobes by the mouth guide plankton-rich water inside.",
        "Graphics programs take this form. Watch its wingtips follow each downward stroke."),
    card("Orca","Marine mammal",
        "Orcas belong to the dolphin family. Different groups specialize in different kinds of prey.",
        "One eligible app at 2,000 MB can claim the giant slot. Orca and megalodon share it."),
    card("Megalodon","Extinct shark",
        "Large fossil teeth and bite marks on whale bones offer clues to this shark’s diet.",
        "Shares the orca’s RAM gate and single giant slot. Prehistory mode is independent."),
    card("Sea turtle","Marine reptile",
        "Long front flippers propel a sea turtle through the water. It must surface for air.",
        "An ambient visitor. Watch its front flippers drive a stroke while the rear pair steers."),
    card("Giant squid","Deep-sea cephalopod",
        "Eight arms surround the mouth. Two longer feeding tentacles end in expanded clubs.",
        "An ambient visitor. Watch the mantle contract and the two long clubs trail behind."),
    card("Octopus","Cephalopod",
        "Pigment sacs in the skin expand and contract to change its color and pattern.",
        "An ambient visitor. Its colors respond to the reef, the seafloor and its height above it."),
    card("Hammerhead","Cartilaginous fish",
        "Eyes sit near the ends of its wide head. Sensory organs help it locate hidden prey.",
        "An ambient visitor. Its bank reveals a curved mouth under the broad head."),
    card("Whale shark","Filter feeder",
        "The largest living fish strains plankton and other tiny prey from seawater.",
        "An ambient visitor. The lower jaw opens to expose the filter basket inside its mouth."),
    card("Plesiosaur","Extinct marine reptile",
        "Four flippers propelled these air-breathing reptiles. Some had remarkably long necks.",
        "A reconstruction. Enable Prehistory for visits or choose Preview to see one up close."),
    card("Lanternfish","Deep-sea fish",
        "Light organs called photophores create distinct patterns on the sides of these small fish.",
        "Ambient life adds a school of up to seven. Click one to feed it without opening an app."),
    card("Cleaner wrasse","Reef fish",
        "Other fish pause at cleaning stations so the wrasse can pick parasites from their skin.",
        "Ambient life adds a cleaner near coral. It waits for a client before leaving shelter."),
];
const GROUPS: [(&str, usize, usize); 4] = [
    ("Reef", 0, 7),
    ("Large", 7, 13),
    ("Visitors", 13, 19),
    ("Ambient", 19, 21),
];

fn group_for(id: usize) -> usize {
    GROUPS
        .iter()
        .position(|&(_, a, b)| (a..b).contains(&id))
        .unwrap_or(0)
}

// Wrap on word boundaries at the actual font size, including noninteger
// desktop scales. Each paragraph owns a fixed height inside the dock.
fn paragraph(p: &mut Painter, rect: [f32; 4], s: f32, text: &str) {
    let [x, y, w, h] = rect;
    let mut px = 12.5 * s;
    let mut lines = Vec::<&str>::with_capacity(4);
    loop {
        lines.clear();
        let mut rest = text;
        while !rest.is_empty() {
            let mut end = rest.len();
            while end > 0 && p.measure(px, false, &rest[..end]) > w {
                end = rest[..end].rfind(' ').unwrap_or(0);
            }
            if end == 0 {
                end = rest.find(' ').unwrap_or(rest.len());
            }
            lines.push(&rest[..end]);
            rest = rest[end..].trim_start();
        }
        if lines.len() as f32 * p.line_height(px) <= h || px <= 10. * s {
            break;
        }
        px -= 0.5 * s;
    }
    let line = p.line_height(px);
    for (n, label) in lines.iter().enumerate() {
        p.text(x, y + n as f32 * line, px, false, rgba(0xc7dbe8, 1.), label);
    }
}

impl Dock {
    pub(super) fn creature_press(&mut self, id: usize) {
        let book = &mut self.creatures;
        let i = book.selected;
        let mut look = book.looks[i];
        match id {
            200..=203 => {
                book.selected = GROUPS[id - 200].1;
                book.page = Page::Collection;
            }
            210..=230 => {
                book.selected = id - 210;
                book.page = Page::Customize;
            }
            240..=260 => {
                book.selected = id - 240;
                book.page = Page::Guide;
            }
            270 => book.selected = (i + TOTAL - 1) % TOTAL,
            271 => book.selected = (i + 1) % TOTAL,
            272 => book.page = Page::Collection,
            273 => book.page = Page::Customize,
            274 => book.page = Page::Guide,
            280 => {
                look.cap = if look.cap == AUTO {
                    book.counts[i].shown.saturating_sub(1).min(254) as u8
                } else {
                    look.cap.saturating_sub(1)
                }
            }
            281 => {
                look.cap = if look.cap == AUTO {
                    book.counts[i].shown.saturating_add(1).min(254) as u8
                } else {
                    look.cap.saturating_add(1).min(maximum(i)).min(254)
                }
            }
            282 => look.cap = Look::new(i).cap,
            283 => look.size = look.size.saturating_sub(5).max(50),
            284 => look.size = (look.size + 5).min(150),
            285 => look.size = 100,
            290..=295 => look.hue = (id - 290) as u8,
            296 => look = Look::new(i),
            297 => look.cap = if look.cap == 0 { Look::new(i).cap } else { 0 },
            298 if visitor(i) => {
                let mode = (i - VISITOR + 2) as u32;
                if self.tune.0[VISITORS] == mode {
                    self.tune.0[VISITORS] = 1;
                } else {
                    self.tune.0[VISITORS] = mode;
                    if i == 18 {
                        self.tune.0[PREHISTORY] = 1;
                    }
                }
                self.dirty = true;
            }
            299 if i >= LANTERN && !book.life => self.action = Some(TrayCmd::Life),
            _ => return,
        }
        if look != book.looks[i] {
            book.looks[i] = look;
            self.dirty = true;
        }
        if id <= 274 {
            self.clear();
        }
    }

    fn collection(
        &mut self,
        p: &mut Painter,
        [x, y, w, _]: [f32; 4],
        s: f32,
        mouse: Option<(f32, f32)>,
    ) {
        let l = x + 16. * s;
        let width = w - 32. * s;
        let chosen = group_for(self.creatures.selected);
        let step = (width + 4. * s) / 4.;
        for (k, (title, _, _)) in GROUPS.iter().enumerate() {
            self.button(
                p,
                [l + step * k as f32, y + 73. * s, step - 4. * s, 24. * s],
                s,
                title,
                200 + k,
                chosen == k,
                mouse,
            );
        }
        let (_, start, end) = GROUPS[chosen];
        for i in start..end {
            let card = &GUIDE[i];
            let top = y + (103. + 43. * (i - start) as f32) * s;
            let row = [l, top, width - 30. * s, 39. * s];
            let hover = mouse.is_some_and(|point| inside(row, point));
            p.rect(
                l,
                top,
                width,
                39. * s,
                6. * s,
                rgba(if hover { 0x245066 } else { 0x162f45 }, 0.93),
            );
            p.photo([l + 2. * s, top + 2. * s, 62.2 * s, 35. * s], i);
            let at = l + 71. * s;
            p.text(
                at,
                top + 3. * s,
                12.5 * s,
                true,
                rgba(0xedf8ff, 1.),
                card.name,
            );
            let cap = self.creatures.looks[i].cap;
            let count = self.creatures.counts[i];
            let status = if visitor(i) {
                if self.tune.0[VISITORS] == (i - VISITOR + 2) as u32 {
                    "Previewing".into()
                } else if i == 18 && self.tune.0[PREHISTORY] == 0 {
                    "Prehistory off".into()
                } else if cap == 0 {
                    "Visits off".into()
                } else {
                    format!("{cap} per round")
                }
            } else if i >= LANTERN && !self.creatures.life {
                "Life off".into()
            } else if cap == 0 {
                "Hidden".into()
            } else if i == CLEANER && count.shown == 0 {
                "At shelter".into()
            } else if i >= LANTERN {
                format!("Ambient   ·   {} shown", count.shown)
            } else if single(i) && count.total == 0 {
                "No eligible app".into()
            } else {
                format!("Apps   ·   {} of {} shown", count.shown, count.total)
            };
            p.text(
                at,
                top + 20. * s,
                10.7 * s,
                false,
                rgba(if cap == 0 { 0x97b2c3 } else { 0x8cd9d3 }, 1.),
                &status,
            );
            self.hit(row, 210 + i);
            self.button(
                p,
                [l + width - 29. * s, top + 7. * s, 25. * s, 25. * s],
                s,
                "i",
                240 + i,
                false,
                mouse,
            );
        }
        if end - start < 7 {
            let yy = y + (106. + 43. * (end - start) as f32) * s;
            let text=match chosen {
                1=>"Orca and megalodon share one RAM-based giant slot.",
                2=>"Choose a visitor to change its schedule or preview it up close.",
                _=>"Ambient life does not represent programs. Lanternfish school together. The cleaner visits fish near coral.",
            };
            paragraph(
                p,
                [l, yy, width, if chosen == 3 { 88. * s } else { 38. * s }],
                s,
                text,
            );
            if chosen == 3 && !self.creatures.life {
                self.button(
                    p,
                    [l, yy + 95. * s, width, 25. * s],
                    s,
                    "Enable ambient life",
                    299,
                    false,
                    mouse,
                );
            }
        }
    }

    pub(super) fn draw_creatures(
        &mut self,
        p: &mut Painter,
        r: [f32; 4],
        s: f32,
        mouse: Option<(f32, f32)>,
    ) {
        let book = self.creatures;
        if book.page == Page::Collection {
            self.collection(p, r, s, mouse);
            return;
        }
        let [x, y, w, _] = r;
        let l = x + 16. * s;
        let width = w - 32. * s;
        let i = book.selected;
        let card = &GUIDE[i];
        let look = book.looks[i];
        let count = book.counts[i];
        let aqua = rgba(0x7eecdc, 1.);
        let white = rgba(0xe4f3ff, 1.);
        let muted = rgba(0xabcbdb, 1.);
        let yy = |offset: f32| y + offset * s;
        self.button(p, [l, yy(73.), 30. * s, 25. * s], s, "‹", 270, false, mouse);
        self.button(
            p,
            [l + 34. * s, yy(73.), width - 68. * s, 25. * s],
            s,
            card.name,
            272,
            true,
            mouse,
        );
        self.button(
            p,
            [l + width - 30. * s, yy(73.), 30. * s, 25. * s],
            s,
            "›",
            271,
            false,
            mouse,
        );
        let pw = (width - 86. * s).min(176. * s);
        let ph = pw * 9. / 16.;
        p.rect(
            l - s,
            yy(103.),
            pw + 2. * s,
            101. * s,
            5. * s,
            rgba(0x17364d, 1.),
        );
        p.photo([l, yy(153.5) - ph / 2., pw, ph], i);
        let info = l + pw + 8. * s;
        let right = width - pw - 8. * s;
        let group = if i >= LANTERN {
            "AMBIENT"
        } else if visitor(i) {
            "VISITOR"
        } else {
            "APP FISH"
        };
        let status = if visitor(i) {
            if self.tune.0[VISITORS] == (i - VISITOR + 2) as u32 {
                "Preview".into()
            } else if self.tune.0[VISITORS] == 0 {
                "Visits off".into()
            } else if i == 18 && self.tune.0[PREHISTORY] == 0 {
                "Theme off".into()
            } else {
                format!("{} / round", look.cap)
            }
        } else if i >= LANTERN && !book.life {
            "Life off".into()
        } else if single(i) && i != CLEANER && count.total == 0 {
            "Inactive".into()
        } else {
            format!("{} / {} shown", count.shown, count.total)
        };
        p.text(info, yy(107.), 11. * s, true, aqua, group);
        p.text(info, yy(126.), 11. * s, false, white, &status);
        p.text(
            info,
            yy(147.),
            11. * s,
            false,
            muted,
            &format!("{:02} of {TOTAL}", i + 1),
        );
        self.button(
            p,
            [info, yy(174.), right, 25. * s],
            s,
            "Browse",
            272,
            false,
            mouse,
        );
        let half = (width - 4. * s) * 0.5;
        for (j, label) in ["Customize", "Field guide"].iter().enumerate() {
            self.button(
                p,
                [l + j as f32 * (half + 4. * s), yy(211.), half, 25. * s],
                s,
                label,
                273 + j,
                (j == 1) == (book.page == Page::Guide),
                mouse,
            );
        }
        if book.page == Page::Guide {
            p.text(l, yy(245.), 12.5 * s, true, aqua, card.kind);
            paragraph(p, [l, yy(265.), width, 57. * s], s, card.fact);
            p.text(l, yy(325.), 12.5 * s, true, aqua, "In your aquarium");
            paragraph(p, [l, yy(345.), width, 62. * s], s, card.role);
            return;
        }
        let cap = match look.cap {
            0 => "Off".to_string(),
            AUTO => "Auto".into(),
            n => n.to_string(),
        };
        let limit = if visitor(i) {
            "Visits / round"
        } else {
            "Population"
        };
        let rows = [
            (limit, cap, 280, 281, 282),
            ("Size", format!("{}%", look.size), 283, 284, 285),
        ];
        for (j, (label, value, down, up, reset)) in rows.iter().enumerate() {
            let top = yy(244. + 31. * j as f32);
            let anchor = l + width - 126. * s;
            p.text(l, top + 4. * s, 12. * s, true, white, label);
            self.button(
                p,
                [anchor, top, 29. * s, 25. * s],
                s,
                "−",
                *down,
                false,
                mouse,
            );
            self.button(
                p,
                [anchor + 33. * s, top, 60. * s, 25. * s],
                s,
                value,
                *reset,
                true,
                mouse,
            );
            self.button(
                p,
                [anchor + 97. * s, top, 29. * s, 25. * s],
                s,
                "+",
                *up,
                false,
                mouse,
            );
        }
        p.text(
            l,
            yy(310.),
            12. * s,
            true,
            white,
            PALETTE[look.hue as usize].0,
        );
        for (j, &(_, color, _)) in PALETTE.iter().enumerate() {
            let left = l + width - 6. * 24. * s + j as f32 * 24. * s;
            let hit = [left, yy(305.), 24. * s, 26. * s];
            let active = j == look.hue as usize;
            if active || mouse.is_some_and(|point| inside(hit, point)) {
                p.rect(
                    left + s,
                    yy(307.),
                    22. * s,
                    22. * s,
                    11. * s,
                    rgba(if active { 0xffffff } else { 0x55819a }, 1.),
                );
            }
            p.rect(
                left + 4. * s,
                yy(310.),
                16. * s,
                16. * s,
                8. * s,
                rgba(color, 1.),
            );
            self.hit(hit, 290 + j);
        }
        let tip = if visitor(i) {
            if self.cove {
                if i == 18 && self.tune.0[PREHISTORY] == 0 {
                    "Preview enables Prehistory. Look toward the pearl from Home."
                } else {
                    "Preview near the pearl from Home. Roaming uses your visit counts."
                }
            } else if i == 18 && self.tune.0[PREHISTORY] == 0 {
                "Preview turns on Prehistory. Roaming uses your visit counts."
            } else {
                "Roaming uses these counts. Preview shows one visitor up close."
            }
        } else if i >= LANTERN {
            if !book.life {
                "Enable ambient life to see this animal."
            } else if i == CLEANER {
                "One cleaner appears when a client visits a coral station."
            } else {
                "This school swims independently of your programs."
            }
        } else if single(i) {
            "Orca and megalodon share one slot for an app using at least 2,000 MB."
        } else if look.cap == AUTO {
            "Auto follows fish density. Use + or − to choose a count from real apps."
        } else {
            "Limited to available apps. Click the number to return to Auto."
        };
        paragraph(p, [l, yy(335.), width, 39. * s], s, tip);
        self.button(
            p,
            [l, yy(380.), half, 25. * s],
            s,
            "Reset species",
            296,
            false,
            mouse,
        );
        let (action, label) = if visitor(i) {
            (
                298,
                if self.tune.0[VISITORS] == (i - VISITOR + 2) as u32 {
                    "Resume roaming"
                } else {
                    "Preview"
                },
            )
        } else if i >= LANTERN && !book.life {
            (299, "Enable life")
        } else {
            (
                297,
                if look.cap == 0 {
                    "Show species"
                } else {
                    "Hide species"
                },
            )
        };
        self.button(
            p,
            [l + half + 4. * s, yy(380.), half, 25. * s],
            s,
            label,
            action,
            look.cap == 0,
            mouse,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn species_settings_survive_a_round_trip_without_recording_the_live_census() {
        let mut dock = Dock::default();
        dock.creatures.counts[0] = Count {
            shown: 3,
            total: 22,
        };
        for action in [210, 281, 283, 294, 223, 281, 284, 292, 230, 280] {
            dock.creature_press(action);
        }
        let saved = dock.creatures.save();
        let restored = Creatures::parse(&saved);
        assert!(dock.dirty);
        assert_eq!(restored.looks, dock.creatures.looks);
        assert_eq!(
            restored.looks[0],
            Look {
                cap: 4,
                size: 95,
                hue: 4
            }
        );
        assert_eq!(
            restored.looks[VISITOR],
            Look {
                cap: 2,
                size: 105,
                hue: 2
            }
        );
        assert_eq!(restored.looks[CLEANER].cap, 0);
        assert_eq!(restored.counts[0], Count::default());
        assert_eq!(
            Creatures::parse("999-100-3,2-50-6,garbage"),
            Creatures::default()
        );
    }

    #[test]
    fn every_species_is_browsable_and_controls_fit_the_dock() {
        let mut p = Painter::new();
        let mut dock = Dock::default();
        dock.tab = 5;
        for s in [0.8, 1., 1.5] {
            for i in 0..TOTAL {
                for id in [200 + group_for(i), 210 + i, 240 + i] {
                    dock.creature_press(id);
                    dock.clear();
                    p.begin();
                    dock.draw_creatures(&mut p, [0., 0., 278. * s, 420. * s], s, None);
                    for &([x, y, w, h], _) in &dock.hits {
                        assert!(x >= 0. && x + w <= 278. * s && y >= 72. * s && y + h <= 412. * s);
                    }
                    let target = match dock.creatures.page {
                        Page::Collection => 240 + i,
                        Page::Customize => 274,
                        Page::Guide => 273,
                    };
                    let ([x, y, w, h], _) = *dock.hits.iter().find(|(_, n)| *n == target).unwrap();
                    dock.press((x + w / 2., y + h / 2.));
                    assert_eq!(dock.creatures.selected, i);
                    assert_eq!(
                        dock.creatures.page,
                        if target == 273 {
                            Page::Customize
                        } else {
                            Page::Guide
                        }
                    );
                }
            }
        }
    }

    #[test]
    fn names_match_process_models_in_atlas_order() {
        for (i, species) in crate::fish::species::ALL_SPECIES.iter().enumerate() {
            assert_eq!(
                GUIDE[i].name,
                crate::lang::in_lang(species.name(), crate::lang::Lang::En)
            );
        }
    }

    #[test]
    fn preview_and_custom_rounds_respect_prehistory() {
        use crate::gfx::visitors::scheduled;
        let weights = [2, 1, 0, 3, 0, 1];
        for prehistoric in [true, false] {
            let mut count = [0; 6];
            for k in 0..if prehistoric { 7 } else { 6 } {
                let id = scheduled(1, prehistoric, 0., k as f32 * 58., weights).unwrap();
                count[id as usize] += 1;
            }
            assert_eq!(count, [2, 1, 0, 3, 0, u8::from(prehistoric)]);
        }
        assert_eq!(scheduled(1, true, 0., 0., [0; 6]), None);
        let mut dock = Dock::default();
        for id in [225, 280, 283, 295, 298] {
            dock.creature_press(id);
        }
        let mut globals = <Globals as bytemuck::Zeroable>::zeroed();
        globals.ocean[1] = dock.tune.0[VISITORS] as f32;
        dock.creatures.style_visitors(&mut globals);
        assert_eq!(globals.visitor_style, [0.95, 1.24, 0.69, 1.60]);
        assert_eq!(globals.ocean[1], 4.);
        dock.creature_press(298);
        assert_eq!(dock.tune.0[VISITORS], 1);
    }
}
