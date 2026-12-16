//! Per-habitat coral lighting. A reef remembers its pulse independently.
//! Brightness remains the existing Light slider, shared with marine glow.
use super::*;
use crate::scene::Reef;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glows {
    mode: [u8; 7],
    rate: [u8; 7],
}
impl Default for Glows {
    fn default() -> Self {
        Self {
            mode: [0; 7],
            rate: [100; 7],
        }
    }
}
impl Glows {
    pub fn save(self) -> String {
        self.mode
            .into_iter()
            .zip(self.rate)
            .map(|(m, r)| format!("{m}-{r}"))
            .collect::<Vec<_>>()
            .join(",")
    }
    pub fn parse(raw: &str) -> Self {
        let mut g = Self::default();
        for (i, item) in raw.split(',').take(7).enumerate() {
            let Some((m, r)) = item.split_once('-') else {
                continue;
            };
            if let (Ok(m @ 0..=3), Ok(r @ 25..=200)) = (m.parse::<u8>(), r.parse::<u8>()) {
                g.mode[i] = m;
                g.rate[i] = r;
            }
        }
        g
    }
    pub fn uniforms(self, reef: Reef, strength: f32) -> [f32; 4] {
        let i = reef as usize;
        [
            strength,
            self.mode[i] as f32,
            self.rate[i] as f32 / 100.,
            0.,
        ]
    }
}
impl Dock {
    pub(super) fn glow_press(&mut self, id: usize) {
        let i = self.scenes.reef as usize;
        let r = &mut self.glows.rate[i];
        match id {
            180..=183 => self.glows.mode[i] = (id - 180) as u8,
            184 => *r = r.saturating_sub(25).max(25),
            185 => *r = 100,
            186 => *r = (*r + 25).min(200),
            _ => return,
        }
        self.dirty = true;
    }
    pub(super) fn draw_glows(
        &mut self,
        p: &mut Painter,
        [x, y, w, _]: [f32; 4],
        s: f32,
        mouse: Option<(f32, f32)>,
    ) {
        let i = self.scenes.reef as usize;
        let l = x + 12. * s;
        let width = w - 24. * s;
        let tint = rgba(
            [
                0x76edd9, 0xffb763, 0xbab3ff, 0x79dbff, 0xf7cca6, 0xd1f695, 0xffd58e,
            ][i],
            1.,
        );
        p.text(
            l,
            y + 273. * s,
            12. * s,
            true,
            tint,
            &format!("{}  /  Coral light", self.scenes.reef.name()),
        );
        self.button(
            p,
            [l + 143. * s, y + 269. * s, 49. * s, 23. * s],
            s,
            "Glow",
            63,
            self.scenes.glow,
            mouse,
        );
        self.button(
            p,
            [l + 196. * s, y + 269. * s, 58. * s, 23. * s],
            s,
            "Garden",
            64,
            self.scenes.garden,
            mouse,
        );
        let step = (width + 4. * s) / 4.;
        for (j, name) in ["Reef", "Steady", "Pulse", "Wave"].into_iter().enumerate() {
            self.button(
                p,
                [l + j as f32 * step, y + 298. * s, step - 4. * s, 24. * s],
                s,
                name,
                180 + j,
                self.glows.mode[i] as usize == j,
                mouse,
            );
        }
        if self.glows.mode[i] != 1 {
            p.text(
                l,
                y + 332. * s,
                12. * s,
                true,
                rgba(0xc1dbe9, 1.),
                "Pulse speed",
            );
            let value = format!("{}%", self.glows.rate[i]);
            for (j, (dx, bw, label)) in [
                (124., 27., "-"),
                (156., 66., value.as_str()),
                (227., 27., "+"),
            ]
            .into_iter()
            .enumerate()
            {
                self.button(
                    p,
                    [l + dx * s, y + 327. * s, bw * s, 24. * s],
                    s,
                    label,
                    184 + j,
                    false,
                    mouse,
                );
            }
        }
        let desc = if !self.scenes.garden {
            "Turn on Garden to see coral."
        } else if !self.scenes.glow || self.tune.0[GLOW] == 0 {
            "Turn on Glow and raise Reef glow."
        } else {
            match self.glows.mode[i] {
                1 => "Steady light, no pulse.",
                2 => "Slow pulses across each colony.",
                3 => "Bands of light travel across the reef.",
                _ => [
                    "Pearl Tide   /   Mint and pearl",
                    "Cinder Rise   /   Crimson and amber",
                    "Opal Veil   /   Violet and cyan",
                    "Twin Pulse   /   Electric blue",
                    "Sun Lace   /   Rose and ivory",
                    "Fireflies   /   Lime and honey",
                    "Gilded Echo   /   Gold and turquoise",
                ][i],
            }
        };
        p.text(l, y + 357. * s, 11.5 * s, false, tint, desc);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seven_independent_patterns() {
        let mut d = Dock::default();
        d.scenes.reef = Reef::Abyss;
        d.glow_press(183);
        d.glow_press(186);
        let g = Glows::parse(&d.glows.save());
        assert_eq!(g.uniforms(Reef::Abyss, 1.3), [1.3, 3., 1.25, 0.]);
        assert_eq!(g.uniforms(Reef::Kelp, 0.), [0., 0., 1., 0.]);
        assert_eq!(Glows::parse("1-0,3-255,-,8-150"), Glows::default());
    }
}
