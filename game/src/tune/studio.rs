//! Complete scene memories, separate from page-specific tuning presets.
use super::{camera::CameraSettings, creatures::Creatures, *};
use crate::{
    app::Core,
    hud::Labels,
    scene::{Reef, Studio},
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extras {
    pub link: live::Link,
    pub camera: CameraSettings,
    pub creatures: Creatures,
    pub volume: u32,
    pub glows: glow::Glows,
    slots: [Option<Memory>; 3],
}
#[derive(Clone, Debug, PartialEq)]
struct Memory {
    reef: Reef,
    flags: u8,
    time: Option<usize>,
    labels: Labels,
    camera: CameraSettings,
    creatures: Creatures,
    volume: u32,
    glows: glow::Glows,
    tune: Tune,
}
impl Memory {
    fn encode(&self) -> String {
        let labels = match self.labels {
            Labels::Off => 0,
            Labels::Big => 1,
            Labels::All => 2,
        };
        format!(
            "1|{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.glows.save(),
            self.reef.name(),
            self.flags,
            self.time.unwrap_or(4),
            labels,
            self.camera.save(),
            self.creatures.save(),
            self.volume,
            self.tune.save()
        )
    }
    fn decode(s: &str) -> Option<Self> {
        let ["1", glows, reef, flags, time, labels, cam, fish, volume, tune]: [&str; 10] =
            s.split('|').collect::<Vec<_>>().try_into().ok()?
        else {
            return None;
        };
        let m = Self {
            glows: glow::Glows::parse(glows),
            reef: Reef::parse(reef)?,
            flags: flags.parse().ok()?,
            time: match time.parse::<usize>().ok()? {
                4 => None,
                t @ 0..=3 => Some(t),
                _ => return None,
            },
            labels: match labels {
                "0" => Labels::Off,
                "1" => Labels::Big,
                "2" => Labels::All,
                _ => return None,
            },
            camera: CameraSettings::parse(cam),
            creatures: Creatures::parse(fish),
            volume: volume.parse().ok()?,
            tune: Tune::parse(tune),
        };
        (m.flags <= 7 && m.volume <= 100 && m.encode() == s).then_some(m)
    }
}
impl Extras {
    pub fn save(&self) -> String {
        let mut text = format!(
            "glows={}\ncamera={}\ncreatures={}\nvolume={}\n",
            self.glows.save(),
            self.camera.save(),
            self.creatures.save(),
            self.volume
        );
        text.push_str(&format!("load_link={},{}\n", self.link.mode, self.link.limit));
        for (i, slot) in self.slots.iter().enumerate() {
            if let Some(m) = slot {
                text.push_str(&format!("scene{}={}\n", i + 1, m.encode()));
            }
        }
        text
    }
    pub fn read(&mut self, key: &str, v: &str) {
        match key {
            "load_link" => self.link=live::Link::parse(v).unwrap_or_default(),
            "glows" => self.glows = glow::Glows::parse(v),
            "volume" => self.volume = v.parse::<u32>().ok().filter(|n| *n <= 100).unwrap_or(0),
            "camera" => self.camera = CameraSettings::parse(v),
            "creatures" => self.creatures = Creatures::parse(v),
            "scene1" | "scene2" | "scene3" => {
                self.slots[(key.as_bytes()[5] - b'1') as usize] = Memory::decode(v)
            }
            _ => {}
        }
    }
}
#[derive(Default)]
pub struct Scenes {
    pub hour: f32,
    pub glow: bool,
    pub garden: bool,
    pub reef: Reef,
    pub(super) confirm: Option<usize>,
    slots: [Option<Memory>; 3],
    request: Option<(usize, bool)>,
    unmute: u32,
    undo: Option<Memory>,
}

const STARTERS: [&str; 3] = ["Moonveil", "Pacific", "Ruins"];
impl Memory {
    // Starter looks change art direction, never the hardware profile, audio
    // level, visitor rules or per-species choices.
    fn starter(i: usize, mut m: Self) -> Self {
        let (reef, time, camera, values) = match i {
            0 => (
                Reef::Moonveil,
                3,
                "2,110,0,0,75,0,0",
                [60, 25, 65, 85, 105, 115, 85, 115, 155, 0],
            ),
            1 => (
                Reef::Pacific,
                0,
                "1,105,0,0,85,0,0",
                [55, 35, 80, 65, 96, 75, 130, 95, 80, 0],
            ),
            _ => (
                Reef::Ruins,
                2,
                "3,115,0,-5,100,0,0",
                [65, 20, 60, 65, 107, 95, 125, 115, 110, 2],
            ),
        };
        m.reef = reef;
        m.flags = 7;
        m.time = Some(time);
        m.labels = Labels::Off;
        m.camera = CameraSettings::parse(camera);
        for (idx, v) in [
            FISH, DENSITY, SPEED, JELLY, LIGHT, BLOOM, RAYS, HAZE, GLOW, WRECK,
        ]
        .into_iter()
        .zip(values)
        {
            m.tune.0[idx] = v;
        }
        m
    }
}
impl Core {
    pub fn process_scene(&mut self) -> bool {
        let Some((idx, save)) = self.hud.dock.scenes.request.take() else {
            return false;
        };
        let tod = self.tod();
        let d = &mut self.hud.dock;
        let name = ["A", "B", "C", "undo"][idx];
        let Studio {
            reef,
            life,
            glow,
            garden,
        } = self.studio;
        let current = Memory {
            reef,
            flags: life as u8 | (glow as u8) << 1 | (garden as u8) << 2,
            time: tod,
            labels: self.hud.labels,
            glows: d.glows,
            camera: d.camera,
            creatures: d.creatures,
            volume: d.volume,
            tune: d.tune,
        };
        if save {
            d.scenes.slots[idx] = Some(current);
            d.dirty = true;
            self.hud
                .say(format!("Saved scene {name}   /   {}", reef.name()));
            return false;
        }
        let mut m = if idx == 3 {
            let Some(prev) = d.scenes.undo.take() else {
                return false;
            };
            prev
        } else {
            d.scenes.undo = Some(current.clone());
            d.scenes.slots[idx]
                .clone()
                .unwrap_or_else(|| Memory::starter(idx, current))
        };
        if d.cove {
            // Memories imported from the flat reefs supply their look only.
            // Retain this habitat's own floor, terrain, collisions and resident.
            m.reef = Reef::Moonveil;
        }
        self.studio = Studio {
            reef: m.reef,
            life: m.flags & 1 != 0,
            glow: m.flags & 2 != 0,
            garden: m.flags & 4 != 0,
        };
        self.hud.labels = m.labels;
        d.glows = m.glows;
        d.camera = m.camera;
        d.creatures = m.creatures;
        d.volume = m.volume;
        d.tune = m.tune;
        d.dirty = true;
        self.recall_time(m.time);
        self.hud
            .say(format!("Loaded scene {name}   /   {}", m.reef.name()));
        true
    }
}
impl Dock {
    pub fn extras(&self) -> Extras {
        Extras {
            link:self.live.link,
            glows: self.glows,
            camera: self.camera,
            creatures: self.creatures,
            volume: self.volume,
            slots: self.scenes.slots.clone(),
        }
    }
    pub fn restore_extras(&mut self, e: &Extras) {
        self.live.link=e.link;
        self.glows = e.glows;
        self.camera = e.camera;
        self.creatures = e.creatures;
        self.volume = e.volume;
        self.scenes.slots = e.slots.clone();
    }
    pub(super) fn scene_press(&mut self, id: usize) {
        let old = self.scenes.confirm.take();
        match id {
            163..=169 => self.action = Some(TrayCmd::SetReef(Reef::ALL[id - 163])),
            170..=172 => {
                let i = id - 170;
                if self.scenes.slots[i].is_some() && old != Some(i) {
                    self.scenes.confirm = Some(i);
                } else {
                    self.scenes.request = Some((i, true));
                }
            }
            173..=175 => self.scenes.request = Some((id - 173, false)),
            179 => self.scenes.request = Some((3, false)),
            176..=178 => {
                if self.volume > 0 {
                    self.scenes.unmute = self.volume;
                }
                self.volume = match id {
                    176 => self.volume.saturating_sub(5),
                    177 if self.volume == 0 => self.scenes.unmute.max(5),
                    177 => 0,
                    _ => (self.volume + 5).min(100),
                };
                self.dirty = true;
            }
            _ => {}
        }
    }
    pub(super) fn draw_scenes(
        &mut self,
        p: &mut Painter,
        [x, y, w, _]: [f32; 4],
        s: f32,
        mouse: Option<(f32, f32)>,
    ) {
        if !self.cove { p.preview_hour = Some((self.scenes.hour, self.glows)); }
        let left = x + 12. * s;
        let ink = rgba(0xc4dfe9, 1.);
        let accent = rgba(0x76efdc, 1.);
        let pitch = (w - 19. * s) / 4.;
        if self.cove {
            p.text(left, y + 74.*s, 12.*s, true, accent, if self.shore_reef==crate::scene::Reef::Abyss {"Abyss   /   Swim to a landmark"} else if self.shore_reef==crate::scene::Reef::Ember {"Ember Reef   /   Swim to a landmark"} else if self.shore_reef==crate::scene::Reef::Lagoon {"Tropical Lagoon   /   Swim to a landmark"} else if self.shore_reef==crate::scene::Reef::Pacific {"Mid-Pacific   /   Swim to a landmark"} else if self.shore_reef==crate::scene::Reef::Kelp {"Kelp   /   Swim to a landmark"} else if self.cove_ruins {"Ruins   /   Swim to a landmark"} else {"Moonveil   /   Swim to a landmark"});
            let span = (w - 19.*s) / 3.;
            let places=if self.shore_reef==crate::scene::Reef::Abyss {crate::dive::ABYSS_STOPS} else if self.shore_reef==crate::scene::Reef::Ember {crate::dive::EMBER_STOPS} else if self.shore_reef==crate::scene::Reef::Lagoon {crate::dive::LAGOON_STOPS} else if self.shore_reef==crate::scene::Reef::Pacific {crate::dive::PACIFIC_STOPS} else if self.shore_reef==crate::scene::Reef::Kelp {crate::dive::KELP_STOPS} else if self.cove_ruins {crate::dive::COURT_STOPS} else {crate::dive::STOPS};
            for (i,site) in places.into_iter().enumerate() {
                self.button(p,[left + (i%3) as f32*span,y+(98.+32.*(i/3) as f32)*s,span-5.*s,27.*s],s,site,600+i,false,mouse);
            }
            self.button(p,[left,y+167.*s,span*2.-5.*s,27.*s],s,"Guided tour",606,false,mouse);
            if self.scenes.undo.is_some() {
                self.button(p,[left+span*2.,y+167.*s,span-5.*s,27.*s],s,"Undo",179,true,mouse);
            }
        } else {
        p.text(left, y + 72. * s, 12. * s, true, accent, "Live habitats");
        p.text(
            x + w - 99. * s,
            y + 73. * s,
            10. * s,
            true,
            ink,
            concat!("MOONVEIL  ", env!("CARGO_PKG_VERSION")),
        );
        for (i, reef) in Reef::ALL.into_iter().enumerate() {
            let l = left + (i % 4) as f32 * pitch;
            let top = y + (94. + 56. * (i / 4) as f32) * s;
            let wide = pitch - 5. * s;
            let r = [l, top, wide, 52. * s];
            let selected = reef == self.scenes.reef;
            let col = if selected {
                0x154a52
            } else if mouse.is_some_and(|a| inside(r, a)) {
                0x285069
            } else {
                0x132d42
            };
            p.rect(l, top, wide, 52. * s, 6. * s, rgba(col, 1.));
            if selected {
                p.rect(l, top, wide, 35. * s, 6. * s, accent);
            }
            p.preview([l + 1.5 * s, top + 1.5 * s, wide - 3. * s, 32. * s], i);
            let tw = p.measure(10.5 * s, true, reef.name());
            p.text(
                l + (wide - tw) * 0.5,
                top + 35. * s,
                10.5 * s,
                true,
                if selected { accent } else { ink },
                reef.name(),
            );
            self.hits.push((r, 163 + i));
        }
        let lx = left + 3. * pitch;
        if self.scenes.undo.is_some() {
            self.button(
                p,
                [lx, y + 158. * s, pitch - 5. * s, 27. * s],
                s,
                "Undo",
                179,
                true,
                mouse,
            );
        } else {
            p.text(lx + 4. * s, y + 158. * s, 10.5 * s, true, ink, "Tap any");
            p.text(lx + 4. * s, y + 172. * s, 10.5 * s, true, ink, "reef to");
            p.text(lx + 4. * s, y + 186. * s, 10.5 * s, true, accent, "switch");
        }
        }
        p.text(left, y + 213. * s, 12. * s, true, accent, "My scenes");
        p.text(
            left + 85. * s,
            y + 215. * s,
            10. * s,
            false,
            ink,
            "Look, fish, time, sound & GPU",
        );
        for i in 0..3 {
            let top = y + (237. + 31. * i as f32) * s;
            let text = self.scenes.slots[i]
                .as_ref()
                .map(|m| m.reef.name())
                .unwrap_or(if self.cove {["Night","Dawn","Sunset"][i]} else { STARTERS[i] });
            p.text(
                left,
                top + 4. * s,
                12. * s,
                true,
                accent,
                ["A", "B", "C"][i],
            );
            p.text(left + 20. * s, top + 4. * s, 12. * s, true, ink, text);
            let replace = self.scenes.confirm == Some(i);
            self.button(
                p,
                [left + 107. * s, top, 72. * s, 25. * s],
                s,
                if replace { "Replace?" } else { "Save" },
                170 + i,
                replace,
                mouse,
            );
            self.button(
                p,
                [left + 184. * s, top, 70. * s, 25. * s],
                s,
                if self.scenes.slots[i].is_some() {
                    "Load"
                } else {
                    "Try"
                },
                173 + i,
                true,
                mouse,
            );
        }
        p.rect(left, y + 337. * s, w - 24. * s, s, 0., rgba(0x28465a, 1.));
        p.text(
            left,
            y + 349. * s,
            12. * s,
            true,
            accent,
            "Underwater sound",
        );
        let label = if self.sound_error {
            "Unavailable".to_string()
        } else if self.volume == 0 {
            "Off".into()
        } else {
            format!("{}%", self.volume)
        };
        p.text(left + 172. * s, y + 349. * s, 12. * s, true, ink, &label);
        for (i, (l, width, label)) in [
            (0., 54., "-"),
            (60., 134., if self.volume > 0 { "Mute" } else { "Sound on" }),
            (200., 54., "+"),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                p,
                [left + l * s, y + 375. * s, width * s, 26. * s],
                s,
                label,
                176 + i,
                i == 1 && self.volume > 0,
                mouse,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scenes_survive_restart() {
        let mut e = Extras {
            volume: 30,
            camera: CameraSettings::demo(),
            ..Default::default()
        };
        e.slots[2] = Some(Memory {
            reef: Reef::Kelp,
            flags: 5,
            time: Some(1),
            labels: Labels::All,
            glows: e.glows,
            camera: e.camera,
            creatures: e.creatures,
            volume: e.volume,
            tune: Tune::default(),
        });
        let mut copy = Extras::default();
        for line in e.save().lines() {
            let (k, v) = line.split_once('=').unwrap();
            copy.read(k, v);
        }
        assert_eq!(e, copy);
        copy.read("scene3", "1|Kelp|bad");
        copy.read("volume", "110");
        assert_eq!(copy.volume, 0);
        assert!(copy.slots[2].is_none());
    }
    #[test]
    fn starter_preserves_pipeline() {
        for i in 0..3 {
            let m = Memory {
                reef: Reef::Kelp,
                flags: 0,
                time: None,
                labels: Labels::Big,
                camera: CameraSettings::default(),
                creatures: Creatures::default(),
                glows: Default::default(),
                volume: 0,
                tune: Tune::default(),
            };
            let look = Memory::starter(i, m.clone());
            assert_eq!(look.reef.name(), STARTERS[i]);
            assert_eq!(look.volume, 0);
            for k in [
                CAP, RT_ON, RT_SAMPLES, ENABLE, PASSES, STAGE, DYNAMIC, POWER, ADAPT,
            ] {
                assert_eq!(look.tune.0[k], m.tune.0[k]);
            }
            assert_eq!(Memory::decode(&look.encode()), Some(look));
        }
    }
    #[test]
    fn volume_and_switch() {
        let mut d = Dock::default();
        d.scene_press(177);
        d.scene_press(178);
        d.scene_press(177);
        assert_eq!(d.volume, 0);
        d.scene_press(177);
        assert_eq!(d.volume, 10);
        d.scene_press(165);
        assert!(matches!(d.action, Some(TrayCmd::SetReef(Reef::Moonveil))));
    }
}
