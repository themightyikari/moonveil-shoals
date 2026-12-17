//! Controller-friendly path to plan groups and underground workshops.
use super::*;
pub(super) const ACTIONS: [&str; 11] = [
    "Crossings",
    "Tunnel gear",
    "Masonry",
    "Quarry and forge",
    "Split basalt",
    "Cut ashlar",
    "Fire brick",
    "Forge fittings",
    "Take survey kit",
    "Find a dry cave",
    "Return to landing",
];
impl Pilot {
    pub(in crate::island::pilot) fn stone_choice(&mut self, i: usize) {
        match i {
            0..=3 => {
                self.sheet(None);
                if !self.workshop.open {
                    self.build_action(Build::Toggle);
                }
                if self.workshop.open {
                    self.sheet(Some(Sheet::Plans));
                    self.desk.palette_tab([34, 33, 28, 30][i]);
                    self.desk.focus = 0;
                }
            }
            4..=8 => {
                let work = &mut self.workshop;
                let res = if i == 8 {
                    work.stone.issue().map(|note| {
                        work.bag.stone = work.bag.stone.saturating_add(6);
                        note
                    })
                } else {
                    work.stone.craft(i - 4, &mut work.bag, self.cam.eye)
                };
                work.bag.notice = match res {
                    Ok(s) => {
                        work.save_at = Some(self.clock + 0.25);
                        work.sound = 9;
                        s
                    }
                    Err(e) => e.into(),
                };
            }
            9 => {
                if self.workshop.bag.sitting.is_some() {
                    self.workshop.bag.notice = "Stand up before leaving camp".into();
                    return;
                }
                if let Some((cam, rot)) = routes::cave_test(self.cam) {
                    self.sheet(None);
                    self.travel(cam);
                    self.build_action(Build::Tool(248));
                    self.workshop.turn = rot;
                    self.workshop.snap = 5;
                    self.tell("Cave landing     Place here, then attach a grate to an edge".into());
                } else {
                    self.workshop.bag.notice =
                        "No clear landing here. Try Travel and select another cavern.".into()
                }
            }
            10 => {
                if self.workshop.bag.sitting.is_some() {
                    self.workshop.bag.notice = "Stand up before leaving camp".into();
                    return;
                }
                // Search newest to oldest. A pillar or a newly closed door can
                // occupy the original spawn point. Check the whole body.
                for s in routes::all()
                    .into_iter()
                    .rev()
                    .filter(|s| s.k == 248 && s.p.y > 0.)
                {
                    let forward = s.side();
                    let right = Vec3::Y.cross(forward);
                    for offset in [Vec3::ZERO, -forward, forward, right, -right] {
                        let eye = s.p
                            + Vec3::Y
                                * (walking::EYE
                                    + construction::cultivation::stonework::size(248).y)
                            + offset * 0.94;
                        let mut cam = self.cam;
                        cam.look(eye, eye + forward * 3.6 - Vec3::Y * 0.64);
                        cam.eye = eye;
                        cam.float = false;
                        cam.motion = Default::default();
                        cam.motion.foot = true;
                        if walking::valid(cam) {
                            self.sheet(None);
                            self.travel(cam);
                            self.build_action(Build::Tool(41));
                            self.tell("Returned to the last clear landing".into());
                            return;
                        }
                    }
                }
                self.workshop.bag.notice =
                    "Place a dry cave landing and leave room to stand on it.".into();
            }
            _ => {}
        }
    }
}
impl Desk {
    pub(super) fn stone_panel(
        &self,
        ui: &mut Controls,
        x: f32,
        y: f32,
        eye: Vec3,
        w: &workshop::Workshop,
    ) {
        let nearby = |k| routes::nearest(eye, k, 4.5).is_some();
        let rows = [
            (
                "Bridge the gap",
                "Start on stable rock with a cave landing.",
                "Face its edge to snap on a grate or a stair.",
            ),
            (
                "Light the shaft",
                "Use a glowpot near a low or flooded passage.",
                "Cover the lamp to let cave wildlife approach.",
            ),
            (
                "Lay the first course",
                "Start with rubble and build up in courses.",
                "Switch tabs for columns, capitals and arches.",
            ),
            (
                "Build a workshop",
                "Use a cradle for basalt and a saw for ashlar.",
                "The lime kiln is a forge that also fires bricks.",
            ),
            (
                "3 stone",
                "Split with the pickaxe anywhere.",
                "A quarry cradle improves the yield to 3 basalt.",
            ),
            (
                "2 basalt",
                "Dress a single block with the chisel.",
                "Work beside a saw for a second block.",
            ),
            (
                "2 stone and 1 charcoal",
                "Use a kiln, or a firing rack near a forge.",
                "A slag trough beside the kiln saves one brick.",
            ),
            (
                "1 iron and 1 charcoal",
                "Use a forge or a lime kiln to shape 4 fittings.",
                "Bellows and a rivet press improve the yield.",
            ),
            (
                "Optional playtest supplies",
                "6 stone, 4 basalt, 3 ashlar, 2 brick and 4 fittings.",
                "One kit per world. Skip it to start from scratch.",
            ),
            (
                "Travel to a cave",
                "Move to a dry passage and equip a landing.",
                "Use Return to camp to get back to your pier.",
            ),
            (
                "Revisit your route",
                "Travel to your latest clear, dry landing.",
                "If it is blocked, try the previous landing.",
            ),
        ];
        let items = [
            ("Basalt", 0x847e88, 0xc7b8be),
            ("Ashlar", 0x9e947d, 0xe6d7b6),
            ("Brick", 0xab5032, 0xfcaa61),
            ("Fittings", 0x58717d, 0xbfe7e7),
        ];
        let s = ui.s;
        for (i, label) in ACTIONS.iter().enumerate() {
            inventory::row(ui,
                x + 24.,
                y + 117. + i as f32 * 29.,
                258.,
                27.,
                if i == 8 && w.stone.issued {
                    "Kit collected"
                } else {
                    label
                },
                Action::Desk(Cmd::Row(i)),
                self.focus == i,
            );
        }
        let a = x + 307.;
        for (i, (label, body, edge)) in items.into_iter().enumerate() {
            let left = a + 127. * i as f32;
            let top = y + 120.;
            let mut rect = |dx, dy, width, height, r, col| {
                ui.p.rect(
                    (left + dx) * s,
                    (top + dy) * s,
                    width * s,
                    height * s,
                    r * s,
                    rgba(col, 1.),
                );
            };
            rect(0., 0., 118., 78., 7., 0x25140d);
            if i == 3 {
                for j in [0., 11.] {
                    rect(12. + j, 9. + j, 22., 22., 9., body);
                    rect(14. + j, 10. + j, 18., 17., 7., edge);
                    rect(17. + j, 13. + j, 12., 11., 5., 0x25140d);
                }
            } else {
                for row in 0..2 {
                    let yy = 14. + 12. * row as f32;
                    let d = if row == 1 { 0. } else { 4. };
                    for j in 0..=usize::from(i == 2) {
                        let l = if i == 2 { 16. } else { 33. };
                        let xx = 11. + d + j as f32 * (l + 1.);
                        rect(xx, yy, l, 11., if i == 0 { 4. } else { 2. }, body);
                        rect(xx + 2., yy + 1., l - 4., 2., 0.6, edge);
                    }
                }
            }
            ui.label(
                left + 58.,
                top + 10.,
                21.,
                true,
                LIGHT,
                &w.stone.goods[i].to_string(),
            );
            ui.label(left + 12., top + 46., 15., true, MUTED, label);
        }
        let (headline, line, more) = rows[self.focus];
        ui.label(a, y + 218., 21., true, SEA, headline);
        ui.label(a, y + 255., 16., false, LIGHT, line);
        ui.label(a, y + 280., 16., false, LIGHT, more);
        ui.label(a, y + 324., 14., true, MUTED, "Nearby equipment");
        let forge = w.bag.stations(eye)[2];
        for (j, (name, here)) in [
            ("Cradle", nearby(220)),
            ("Saw", nearby(221)),
            ("Kiln", nearby(222)),
            ("Forge", forge),
            ("Press", nearby(232)),
        ]
        .into_iter()
        .enumerate()
        {
            let left = a + 100. * j as f32;
            ui.label(
                left,
                y + 350.,
                15.,
                true,
                if here { SEA } else { MUTED },
                name,
            );
            ui.label(
                left,
                y + 373.,
                14.,
                false,
                if here { LIGHT } else { MUTED },
                if here { "Ready" } else { "Away" },
            );
        }
        let line = if w.bag.notice.is_empty() {
            "Use the inventory to refine materials. Interact with a placed station to work there."
        } else {
            &w.bag.notice
        };
        ui.label(x + 26., y + 444., 15., true, SEA, line);
    }
}
