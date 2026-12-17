//! Full extent habitat and depth chart. Markers refer to the validated dive cameras.
use super::*;
const BANKS: [&str; 4] = [
    "Violet Banks",
    "Kelp Narrows",
    "Sunlit Shoals",
    "Ember Spires",
];
const TINT: [usize; 4] = [0, 2, 1, 3];
pub(super) fn visited(s: Spec, cell: u32) -> Vec3 {
    let (n, m) = if s.generator >= 4 {
        (128, 16.)
    } else {
        (64, 8.)
    };
    let pos = |k: u32| ((k % n) as f32 + 0.5 - n as f32 * 0.5) * m;
    vec3(pos(cell), 0., pos(cell / n))
}
pub(super) fn chart_sea(wide: bool) -> Vec<u8> {
    let step = if wide { 2000. } else { 512. } / 272.;
    let s = world::active();
    let mut map = vec![0; 384 * 272 * 4];
    let mut height = vec![0.; 384 * 272];
    for j in 0..272 {
        for i in 55..329 {
            let x = (i as f32 - 192.) * step;
            let z = (j as f32 - 136.) * step;
            let h = terrain::preview(s.seed, s.generator, s.relief, x, z);
            height[j * 384 + i] = h;
            let a = height[j * 384 + i - 1];
            let b = height[j.saturating_sub(1) * 384 + i];
            let grad = (1. + (2. * h - a - b) * 0.096).clamp(0.61, 1.3);
            let col = if h >= 0. {
                if a < 0. || b < 0. || h < 1.4 {
                    vec3(251., 227., 161.)
                } else {
                    vec3(118., 180., 121.).lerp(vec3(31., 71., 58.), (h / 32.).min(1.)) * grad
                }
            } else {
                let t = habitat::column(x, z);
                let mut rgb = Vec3::ZERO;
                for (k, ink) in atlas::INK.into_iter().enumerate() {
                    rgb += vec3(
                        (ink >> 16) as f32,
                        ((ink >> 8) & 255) as f32,
                        (ink & 255) as f32,
                    ) * t.weights[k];
                }
                let sand = (-h / 16.).clamp(0., 1.);
                let shade = 0.43 + 0.57 * (h * 0.033).exp();
                let line = if (h / 10.).floor() != (a / 10.).floor()
                    || (h / 10.).floor() != (b / 10.).floor()
                {
                    0.072
                } else {
                    0.
                };
                let graticule = if i % 34 == 22 || j % 34 == 0 {
                    0.032
                } else {
                    0.
                };
                let tint = vec3(37., 174., 179.).lerp(vec3(6., 34., 63.), sand);
                (tint.lerp(rgb, 0.52 + line + graticule) * shade * grad + vec3(0., 5., 15.))
                    .lerp(vec3(194., 240., 207.), (1. - sand).powi(6) * 0.65)
            };
            let at = (j * 384 + i) * 4;
            map[at..at + 4].copy_from_slice(&[col.x as u8, col.y as u8, col.z as u8, 255]);
        }
    }
    map
}
fn card(ui: &mut Controls, x: f32, y: f32, col: u32, body: &str) {
    let w = ui.p.measure(14. * ui.s, true, body) / ui.s;
    ui.boxfill(x, y, w + 28., 32., 7., 0x061923, 0.94);
    ui.label(x + 14., y + 7., 14., true, col, body);
}
impl Book {
    pub(in crate::island::pilot) fn navigation_bar(
        &mut self,
        ui: &mut Controls,
        w: f32,
        h: f32,
        c: Camera,
    ) {
        if self.current.spec.generator < 3 {
            return;
        }
        let Some(sites) = atlas::points() else { return };
        let t = habitat::sample(c.eye);
        let id = t.dominant();
        if self
            .label_id
            .is_none_or(|v| t.weights[id] > t.weights[v] + 0.084 || t.weights[v] < 0.16)
        {
            self.label_id = Some(id);
        }
        let k = self.label_id.unwrap_or(id);
        let x = 21.;
        let y = if self.transient && w < 1110. {
            174.
        } else {
            74.
        };
        ui.panel(x, y, 267., 43.);
        ui.link(
            x + 5.,
            y + 5.,
            100.,
            33.,
            "Atlas   Tab",
            Cmd::Tab(Tab::Atlas),
            false,
        );
        ui.boxfill(x + 119., y + 18., 8., 8., 4., atlas::INK[k], 1.);
        ui.label(
            x + 135.,
            y + 13.,
            14.,
            true,
            WHITE,
            if c.motion.foot {
                if crate::island::temples::nearby(c.eye).is_some() {
                    "Temple"
                } else {
                    "Island"
                }
            } else {
                atlas::NAMES[k]
            },
        );
        let outer = c.eye.x.abs().max(c.eye.z.abs())
            > if self.current.spec.generator >= 4 {
                932.
            } else {
                212.
            };
        let touring = matches!(
            self.course,
            Some(passage::GUIDE | streets::GUIDE | caldera::GUIDE | midnight::GUIDE | nacre::GUIDE)
        );
        if touring {
            if self.traverse.last().is_some_and(|(dest, name)| {
                let v = *dest - c.eye;
                if *name == "Reef passage" {
                    v.length() < 2.8
                } else {
                    v.with_y(0.).length() < 4. && v.y.abs() < 3.
                }
            }) {
                self.traverse.pop();
            }
            if self.traverse.is_empty() {
                self.course = None;
            }
        }
        let outer = outer && !touring;
        if outer || self.course.is_some() {
            let (dest, tag) = if outer {
                (
                    self.current.spec.start(0).eye,
                    "Open ocean    •    Return to bay",
                )
            } else {
                let i = self.course.unwrap();
                if touring {
                    let Some(&waypoint) = self.traverse.last() else {
                        return;
                    };
                    waypoint
                } else if i >= 11 {
                    let Some(s) = discoveries::all().iter().find(|s| s.key == i - 11).copied()
                    else {
                        self.course = None;
                        return;
                    };
                    (s.eye, discoveries::NAMES[s.key])
                } else if i >= 7 {
                    (world::outer()[i - 7], BANKS[i - 7])
                } else {
                    (sites[i].eye, atlas::NAMES[i])
                }
            };
            let v = dest - c.eye;
            let (compass, deg) = atlas::bearing(v);
            let turn = (deg - c.yaw.to_degrees() + 180.).rem_euclid(360.) - 180.;
            let along = if turn.abs() < 8. {
                "Ahead".to_owned()
            } else {
                format!(
                    "{} {:.0}°",
                    if turn < 0. { "Left" } else { "Right" },
                    turn.abs()
                )
            };
            let d = v.with_y(0.).length();
            let aim = if tag == "Reef passage" { 1.75 } else { 4. };
            let text = if d < aim && v.y.abs() < 2. {
                format!("{tag}    •    Arrived")
            } else if d < aim {
                format!(
                    "{tag}    •    {} {:.0} m",
                    if v.y < 0. { "Dive" } else { "Rise" },
                    v.y.abs()
                )
            } else {
                format!(
                    "{tag}    •    {d:.0} m {compass}    •    {along}    •    Depth {:.0} m",
                    -dest.y
                )
            };
            let tw = ui.p.measure(14. * ui.s, true, &text) / ui.s;
            card(
                ui,
                (w - tw - 28.) * 0.5,
                h - 116.,
                if outer { GOLD } else { MINT },
                &text,
            );
        }
    }
    pub(super) fn atlas_panel(&self, ui: &mut Controls, x: f32, y: f32, c: Camera) {
        let Some(sites) = atlas::points() else { return };
        let off = world::active().generator >= 4 && self.wide;
        let wide = if off { 2000. } else { 512. };
        let sites: Vec<_> = if off {
            world::offshore().to_vec()
        } else {
            sites.to_vec()
        };
        let names = |i: usize| if off { BANKS[i] } else { atlas::NAMES[i] };
        let ink = |i: usize| atlas::INK[if off { TINT[i] } else { i }];
        let pin = self.place_pin.min(sites.len() - 1);
        if self.current.spec.generator >= 4 {
            ui.link(
                x + 438.,
                y + 15.,
                143.,
                36.,
                if off { "Inner reefs" } else { "Outer ocean" },
                Cmd::Wide,
                true,
            );
        }
        let here = habitat::sample(c.eye);
        ui.label(x + 24., y + 15., 26., true, WHITE, "Atlas");
        ui.label(
            x + 105.,
            y + 24.,
            15.,
            false,
            PALE,
            &format!(
                "Seed {}     /     {}",
                self.current.spec.seed,
                terrain::coast_type(self.current.spec.seed)
            ),
        );
        ui.link(
            x + 589.,
            y + 15.,
            136.,
            36.,
            "Saved worlds",
            Cmd::Tab(Tab::Library),
            false,
        );
        ui.link(x + 733., y + 15., 81., 36., "Close", Cmd::Close, false);
        let left = x + 24.;
        let top = y + 66.;
        let side = 423.;
        let k = ui.s;
        let mark = |v: Vec3| {
            (
                left + side * (0.5 + v.x / wide),
                top + side * (0.5 + v.z / wide),
            )
        };
        ui.p.image(
            left * k,
            top * k,
            side * k,
            side * k,
            [56. / 384., 0., 328. / 384., 1.],
            rgba(0xffffff, 1.),
            false,
        );
        for &cell in &self.current.explored {
            let point = visited(self.current.spec, cell);
            if point.x.abs().max(point.z.abs()) > wide * 0.5 {
                continue;
            }
            let (a, b) = mark(point);
            ui.boxfill(a - 2., b - 2., 4., 4., 2., 0xf3fff3, 0.32);
        }
        let mut pacific_tip = None;
        if off && self.current.spec.generator >= 5 {
            let sites = discoveries::graveyards();
            for bank in pacific::banks(self.current.spec.seed) {
                let has_wrecks = sites.iter().any(|g| {
                    (bank.basin - g.centre).with_y(0.).length() < 42. && g.sites.len() >= 2
                });
                let place = if has_wrecks { bank.basin } else { bank.tower };
                let (a, b) = mark(place);
                let hot = ui.hot(
                    a - 9.,
                    b - 9.,
                    18.,
                    18.,
                    Cmd::PacificBank(place, usize::from(has_wrecks)),
                );
                let col = if has_wrecks { 0xffbc64 } else { 0x7de5ff };
                let r = if hot { 8.5 } else { 6.4 };
                ui.boxfill(a - r, b - r, r * 2., r * 2., r, 0x031721, 0.95);
                ui.boxfill(
                    a - r + 1.8,
                    b - r + 1.8,
                    r * 2. - 3.6,
                    r * 2. - 3.6,
                    r - 1.8,
                    col,
                    1.,
                );
                if !has_wrecks {
                    ui.boxfill(a - 2., b - 2., 4., 4., 2., 0x0d3645, 1.);
                }
                if hot {
                    pacific_tip = Some(format!(
                        "{}    {:.0} m",
                        passage::NAMES[usize::from(has_wrecks)],
                        (place - c.eye).with_y(0.).length()
                    ));
                }
            }
        }
        if off && self.current.spec.generator >= 5 {
            for (i, d) in ruins::districts(self.current.spec.seed).iter().enumerate() {
                let (a, b) = mark(d.court);
                let hot = ui.hot(a - 8., b - 8., 16., 16., Cmd::District(i));
                let r = if hot { 7.5 } else { 5.4 };
                ui.boxfill(a - r, b - r, r * 2., r * 2., 1.5, 0x111832, 0.98);
                ui.boxfill(
                    a - r + 1.,
                    b - r + 1.,
                    r * 2. - 2.,
                    r * 2. - 2.,
                    1.2,
                    0xffb4d0,
                    1.,
                );
                ui.boxfill(a - 1.8, b - 1.5, 3.6, r + 0.6, 1.7, 0x312233, 1.);
                if hot {
                    pacific_tip = Some(format!(
                        "Ruins {}    {:.0} m",
                        i + 1,
                        (d.court - c.eye).with_y(0.).length()
                    ));
                }
            }
        }
        if off && self.current.spec.generator >= 5 {
            for (i, f) in nacre::fields(self.current.spec.seed).iter().enumerate() {
                let (a, b) = mark(f.garden);
                let hot = ui.hot(a - 8., b - 8., 16., 16., Cmd::Garden(i));
                let r = if hot { 8. } else { 6. };
                ui.boxfill(a - r, b - r, r * 2., r * 2., r, 0x161432, 0.99);
                for j in -2i32..=2 {
                    let dy = (3 - j.abs()) as f32 * 1.54;
                    ui.boxfill(
                        a - 0.92 + j as f32 * 1.95,
                        b - dy,
                        1.84,
                        dy * 2.,
                        0.9,
                        0x83fff0,
                        1.,
                    );
                }
                if hot {
                    pacific_tip = Some(format!(
                        "Pearl garden {}    {:.0} m",
                        i + 1,
                        (f.garden - c.eye).with_y(0.).length()
                    ));
                }
            }

            for (i, f) in midnight::fields(self.current.spec.seed).iter().enumerate() {
                let (a, b) = mark(f.fall);
                let hot = ui.hot(a - 8., b - 8., 16., 16., Cmd::Basin(i));
                let r = if hot { 8. } else { 6. };
                ui.boxfill(a - r, b - r, r * 2., r * 2., r, 0x161432, 0.99);
                for j in -2i32..=2 {
                    let dy = (3 - j.abs()) as f32 * 1.54;
                    ui.boxfill(
                        a - 0.92 + j as f32 * 1.95,
                        b - dy,
                        1.84,
                        dy * 2.,
                        0.9,
                        0xbda7ff,
                        1.,
                    );
                }
                if hot {
                    pacific_tip = Some(format!(
                        "Abyss basin {}    {:.0} m",
                        i + 1,
                        (f.fall - c.eye).with_y(0.).length()
                    ));
                }
            }
            for (i, f) in ember::fields(self.current.spec.seed).iter().enumerate() {
                let (a, b) = mark(f.fissure);
                let hot = ui.hot(a - 8., b - 8., 16., 16., Cmd::Volcano(i));
                let r = if hot { 7.8 } else { 6. };
                ui.boxfill(a - r, b - r, 2. * r, 2. * r, r, 0x22131a, 0.98);
                for j in 0..4 {
                    let w = 1.6 + j as f32 * 1.05;
                    ui.boxfill(
                        a - w,
                        b - 4.4 + j as f32 * 2.1,
                        w * 2.,
                        2.45,
                        0.75,
                        if j == 0 { 0xffd089 } else { 0xff8058 },
                        1.,
                    );
                }
                if hot {
                    pacific_tip = Some(format!(
                        "Ember field {}    {:.0} m",
                        i + 1,
                        (f.fissure - c.eye).with_y(0.).length()
                    ));
                }
            }
        }
        let (u, v) = mark(c.eye);
        let u = u.clamp(left + 3., left + side - 3.);
        let v = v.clamp(top + 3., top + side - 3.);
        let (m, n) = mark(sites[pin].eye);
        let ticks = ((m - u).hypot(n - v) / 9.) as usize;
        for i in 1..ticks {
            let a = i as f32 / ticks as f32;
            ui.boxfill(
                u + (m - u) * a - 1.35,
                v + (n - v) * a - 1.35,
                2.7,
                2.7,
                1.35,
                WHITE,
                0.77,
            );
        }
        ui.label(left + 13., top + 10., 15., true, WHITE, "N");
        ui.boxfill(
            left + 12.,
            top + side - 12.,
            side * if off { 200. } else { 50. } / wide,
            2.,
            0.,
            WHITE,
            0.9,
        );
        ui.label(
            left + 12.,
            top + side - 31.,
            12.,
            true,
            WHITE,
            if off { "200 m" } else { "50 m" },
        );
        let right = x + 468.;
        ui.label(
            right,
            top + 1.,
            18.,
            true,
            WHITE,
            if off { "Offshore dives" } else { "Dive sites" },
        );
        ui.label(
            right + 193.,
            top + 5.,
            13.,
            false,
            PALE,
            "Distance      Depth",
        );
        for (i, site) in sites.iter().enumerate() {
            let color = ink(i);
            let selected = pin == i;
            let (a, b) = mark(site.eye);
            let row = top + 32. + i as f32 * 41.;
            let hot = ui.hot(a - 13., b - 13., 26., 26., Cmd::Locate(i))
                | ui.hot(right, row, 346., 36., Cmd::Locate(i));
            if hot || selected {
                ui.boxfill(a - 15., b - 15., 30., 30., 15., WHITE, 0.92);
            }
            ui.boxfill(a - 12., b - 12., 24., 24., 12., 0x031927, 1.);
            ui.boxfill(a - 9., b - 9., 18., 18., 9., color, 1.);
            ui.label(a - 4., b - 8., 13., true, 0x041621, &(i + 1).to_string());
            ui.boxfill(
                right,
                row,
                346.,
                36.,
                7.,
                if selected {
                    0x215354
                } else if hot {
                    0x214354
                } else {
                    0x102f3c
                },
                1.,
            );
            ui.label(
                right + 13.,
                row + 8.,
                15.,
                true,
                color,
                &(i + 1).to_string(),
            );
            ui.label(right + 37., row + 8., 15., true, WHITE, names(i));
            let dist = (site.eye - c.eye).with_y(0.).length();
            ui.label(
                right + 200.,
                row + 9.,
                14.,
                true,
                PALE,
                &format!("{dist:.0} m"),
            );
            ui.label(
                right + 278.,
                row + 9.,
                14.,
                true,
                color,
                &format!("{:.0} m", -site.eye.y),
            );
        }
        if off && self.current.spec.generator >= 5 {
            ui.label(
                right,
                top + 207.,
                16.,
                true,
                MINT,
                pacific_tip
                    .as_deref()
                    .unwrap_or("Click a Pacific site to dive"),
            );
            ui.boxfill(right, top + 240., 10., 10., 5., 0x7de5ff, 1.);
            ui.boxfill(right + 3., top + 243., 4., 4., 2., 0x0d3645, 1.);
            ui.label(right + 15., top + 235., 14., true, PALE, "Coral towers");
            ui.boxfill(right + 132., top + 240., 10., 10., 5., 0xffbc64, 1.);
            ui.label(
                right + 147.,
                top + 235.,
                14.,
                true,
                PALE,
                "Aircraft graveyards",
            );
            ui.label(
                right,
                top + 267.,
                14.,
                false,
                PALE,
                "Space switches to the inner reefs.",
            );
            ui.label(
                right,
                top + 289.,
                14.,
                false,
                PALE,
                "F4 starts the swim guide after you arrive.",
            );
        } else if off {
            ui.label(right, top + 220., 17., true, MINT, "2 km across");
            ui.label(
                right,
                top + 251.,
                14.,
                false,
                PALE,
                "Set a bearing to swim there, or choose",
            );
            ui.label(
                right,
                top + 274.,
                14.,
                false,
                PALE,
                "Dive here to jump to the selected reef.",
            );
        }
        ui.boxfill(u - 6., v - 6., 12., 12., 6., 0x061021, 1.);
        ui.boxfill(u - 4., v - 4., 8., 8., 4., 0xffffff, 1.);
        for i in 0..4 {
            let r = 9. + i as f32 * 2.;
            ui.boxfill(
                u + r * c.yaw.sin() - 1.5,
                v - r * c.yaw.cos() - 1.5,
                3.,
                3.,
                1.5,
                WHITE,
                1.,
            );
        }
        ui.label(
            left,
            y + 498.,
            13.,
            false,
            PALE,
            "White dot    You      •      Dots show the bearing to the dive",
        );
        let site = habitat::sample(sites[pin].eye);
        let (way, deg) = atlas::bearing(sites[pin].eye - c.eye);
        ui.label(
            right,
            top + 330.,
            16.,
            true,
            ink(pin),
            &format!("{}     /     {}  {:03.0}°", names(pin), way, deg),
        );
        ui.label(
            right,
            top + 358.,
            14.,
            false,
            PALE,
            &format!(
                "Light {:.0}%      Shelter {:.0}%      Current {:.0}%",
                site.light * 100.,
                site.shelter * 100.,
                site.current * 100.
            ),
        );
        ui.label(
            right,
            top + 381.,
            14.,
            false,
            PALE,
            &format!(
                "Here    {}   /   {:.1} m deep",
                atlas::NAMES[here.dominant()],
                (-c.eye.y).max(0.)
            ),
        );
        ui.link(
            right,
            y + 471.,
            168.,
            41.,
            if self.course == Some(pin + if off { 7 } else { 0 }) {
                "Clear bearing"
            } else {
                "Set bearing"
            },
            Cmd::Guide,
            false,
        );
        ui.link(
            right + 176.,
            y + 471.,
            170.,
            41.,
            "Dive here",
            Cmd::Dive,
            true,
        );
    }
}
