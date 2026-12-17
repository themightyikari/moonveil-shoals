use super::*;

fn schooner(ui: &mut Controls, x: f32, y: f32) {
    // Cut-paper profile in the same ochre and sea glass as the gauges.
    let stripe = |ui: &mut Controls, a: f32, b: f32, r: f32, h: f32, col: u32| {
        let s = ui.s;
        ui.p.rect((x + a) * s, (y + b) * s, r * s, h * s, 0., rgba(col, 1.));
    };
    for (i, col) in [0x965336, 0xca8250, 0xf9c17a, 0xffe0a4]
        .into_iter()
        .enumerate()
    {
        let r = 29. - i as f32 * 3.5;
        for j in -28..=28 {
            let w = (r * r - (j * j) as f32).max(0.).sqrt();
            if w > 0. {
                stripe(ui, 108. - w, 36. + j as f32, 2. * w, 1.3, col);
            }
        }
    }
    for i in 0..55 {
        let q = i as f32 / 55.;
        stripe(
            ui,
            63. - 44. * q * q,
            8. + i as f32,
            43. * q * q + 1.,
            1.4,
            if i % 13 == 0 { 0xb06d46 } else { 0xe6c68d },
        );
        stripe(
            ui,
            70.,
            13. + i as f32,
            2. + 39. * q,
            1.25,
            if i % 13 == 0 { 0x915132 } else { 0xc1633f },
        );
    }
    stripe(ui, 65., 1., 3., 76., 0x805436);
    stripe(ui, 68., 1., 13., 6., 0xcf6341);
    for i in 0..14 {
        let q = i as f32;
        stripe(
            ui,
            5. + q * 1.6,
            68. + q,
            131. - q * 3.,
            1.35,
            if i < 3 { GOLD } else { 0x915637 },
        );
    }
    for i in 0..3 {
        stripe(
            ui,
            10. + 9. * i as f32,
            84. + i as f32 * 4.,
            124. - 20. * i as f32,
            1.4,
            0x75c5b6,
        )
    }
}
impl Desk {
    pub(super) fn sailing(
        &self,
        ui: &mut Controls,
        x: f32,
        y: f32,
        eye: Vec3,
        w: &workshop::Workshop,
    ) {
        let sea = &w.sea;
        for (i, &s) in seafaring::freight::ROUTES.iter().enumerate() {
            let label = if i == 0 && sea.trial.is_some() {
                sea.cutter_course()
                    .map_or("Return to the cutter", |(_, label)| label)
            } else {
                s
            };
            inventory::row(ui,
                x + 25.,
                y + 119. + 30. * i as f32,
                267.,
                27.,
                label,
                Action::Desk(Cmd::Row(i)),
                i == self.focus,
            )
        }
        let a = x + 318.;
        let vessel = sea
            .selected
            .and_then(|id| sea.fleet.get(id))
            .or_else(|| sea.vessel());
        schooner(ui, x + 649., y + 126.);
        if let Some(b) = vessel {
            ui.label(
                a,
                y + 134.,
                22.,
                true,
                LIGHT,
                &format!("{}  #{}", seafaring::name(b.k), b.id),
            );
            ui.label(
                a,
                y + 170.,
                16.,
                true,
                SEA,
                &format!(
                    "Hold  {} / {}      Draft  {:.2} m",
                    b.load(),
                    b.capacity(),
                    b.draft()
                ),
            );
            ui.label(
                a,
                y + 198.,
                15.,
                true,
                MUTED,
                &if Some(b.id) == sea.fleet.helm {
                    let status = match b.moor {
                        Some(q) if q.y < -4. => "At anchor",
                        Some(_) => "Made fast",
                        None if b.speed.abs() < 0.1 => "Stopped",
                        None => "Under way",
                    };
                    format!("At the helm    /    {status}")
                } else {
                    let loc = sea.helm().map_or(eye, |v| v.p);
                    format!(
                        "{:.0} m away    /    {}",
                        (b.p - loc).with_y(0.).length(),
                        if b.moor.is_some() {
                            "Secured"
                        } else {
                            "Afloat"
                        }
                    )
                },
            );
        } else {
            ui.label(a, y + 134., 24., true, LIGHT, "First crossing");
            ui.label(
                a,
                y + 173.,
                16.,
                false,
                MUTED,
                "Borrow a cutter for this world",
            );
            ui.label(
                a,
                y + 197.,
                16.,
                false,
                MUTED,
                "or build a canoe with logs.",
            );
        }
        let lines: [&str; 3] = match self.focus {
            0 if sea.cutter_course().is_some() => [
                "Set the bearing to the other end of this crossing.",
                "Cast off if tied up. Turn toward the cyan marker.",
                "The log keeps your best time in each direction.",
            ],
            0 if sea.trial.is_some() => [
                "Board the cutter where you left it.",
                "Cycle courses for the return trip or another island.",
                "Watch the depth gauge as you approach land.",
            ],
            0 => [
                "Start at sea with a course to another island.",
                "Follow the blue mark. Slow down near the beach.",
                "You can return to this boat from here at any time.",
            ],
            1 => [
                "Move alongside a boat or take the helm.",
                "Load supplies and stow one hand tool on the rack.",
                "A heavy boat needs deeper water.",
            ],
            2 => [
                "Select among your boats. This leaves you in place.",
                "The number beside the name identifies each hull.",
                "Each boat keeps its own cargo.",
            ],
            3 => [
                "Board your selected boat wherever it is.",
                "The boat and its cargo stay at their last position.",
                "Cast off before getting under way.",
            ],
            4 => [
                "Start on a shallow strand and fit out a boatyard.",
                "A plank bender and sail loft reduce building costs.",
                "Use the green preview to check the site.",
            ],
            5 => [
                "Face open water. Rotate the bow before launch.",
                "Walk or swim alongside and interact to board.",
                "Start with the canoe or carry freight under sail.",
            ],
            6 => [
                "Extend a jetty and fit a cleat or post.",
                "Approach slowly and tie up beside the dock.",
                "Release the line before removing the mooring.",
            ],
            7 => [
                "Fit a boom to move up to five items at a time.",
                "A winch can move up to ten near the quay.",
                "Add a gangway to bridge the tide line.",
            ],
            8 => [
                "Mark a safe path past shallow reefs.",
                "Cycle courses to aim for your markers at sea.",
                "Read the tide before loading a deep hull.",
            ],
            9 => [
                "Light the way home with a beacon.",
                "Sound a bell or flash the signal mirror.",
                "Place a chart desk beside the landing.",
            ],
            _ => [
                "Fish from a boat or set gear on shore.",
                "Wait for the bite before pulling the line.",
                "Try another patch when the school scatters.",
            ],
        };
        for (i, line) in lines.iter().enumerate() {
            ui.label(a, y + 249. + 28. * i as f32, 16., false, LIGHT, line)
        }
        ui.label(
            a,
            y + 354.,
            15.,
            true,
            GOLD,
            "Steer with the left stick or A / D.   Drive with RT or W.",
        );
        ui.label(
            a,
            y + 381.,
            15.,
            true,
            MUTED,
            "LB / Space   Tie or cast off       X / E   Leave the boat",
        );
        if sea.trial.is_some() && w.bag.notice.is_empty() {
            ui.label(a, y + 423., 15., true, SEA, &sea.log_summary());
        } else {
            ui.label(a, y + 423., 15., true, SEA, &w.bag.notice);
        }
    }
    pub(super) fn cargo(
        &self,
        ui: &mut Controls,
        x: f32,
        y: f32,
        w: &workshop::Workshop,
        pad: bool,
    ) {
        let Some(b) = w.sea.selected.and_then(|id| w.sea.fleet.get(id)) else {
            return;
        };
        let pack = w.stock();
        let cmd = |c| Action::Desk(c);
        ui.panel(x, y, 838., 524.);
        ui.label(
            x + 25.,
            y + 17.,
            24.,
            true,
            LIGHT,
            &format!("{}  #{}", seafaring::name(b.k), b.id),
        );
        ui.label(
            x + 358.,
            y + 24.,
            16.,
            true,
            GOLD,
            &format!(
                "Hold  {} / {}       Draft  {:.2} m",
                b.load(),
                b.capacity(),
                b.draft()
            ),
        );
        ui.button(x + 675., y + 13., 138., 38., "Back", cmd(Cmd::Back), false);
        for (i, label) in ["Load", "Unload", "Tool rack"].iter().enumerate() {
            ui.button(
                x + 25. + 264. * i as f32,
                y + 65.,
                257.,
                41.,
                label,
                cmd(Cmd::Tab(i)),
                i == self.tab,
            );
        }
        let tool = self.tab == 2;
        for i in 0..if tool { 6 } else { 12 } {
            let a = x + 26. + 264. * (i % 3) as f32;
            let top = y + 123. + 75. * (i / 3) as f32;
            let on = i == self.focus;
            let (label, count) = if tool {
                let k = seafaring::TOOLS[i];
                (
                    workshop::name(k),
                    match w.sea.holder(k) {
                        Some(h) if h.id == b.id => "In rack   /   Retrieve".into(),
                        Some(h) => format!("On boat #{}", h.id),
                        None => "In pack   /   Stow".into(),
                    },
                )
            } else {
                (
                    camp::STOCK[i],
                    format!("Pack  {}          Hold  {}", pack[i], b.cargo[i]),
                )
            };
            ui.button(a, top, 255., 68., "", cmd(Cmd::Row(i)), on);
            ui.label(
                a + 16.,
                top + 8.,
                17.,
                true,
                if on { INK } else { LIGHT },
                label,
            );
            ui.label(
                a + 16.,
                top + 37.,
                14.,
                false,
                if on { INK } else { GOLD },
                &count,
            );
        }
        if tool {
            ui.label(
                x + 26.,
                y + 308.,
                17.,
                true,
                GOLD,
                "The tool rack takes one slot in the hold.",
            );
            ui.label(
                x + 26.,
                y + 341.,
                16.,
                false,
                MUTED,
                "Retrieve a tool from its boat before equipping it on shore.",
            );
        }
        ui.label(x + 26., y + 435., 16., true, SEA, &w.bag.notice);
        ui.label(
            x + 26.,
            y + 481.,
            15.,
            true,
            MUTED,
            if pad {
                "LB / RB    Tabs       D-pad    Move        A    Transfer        B    Back"
            } else {
                "Q / E    Tabs       Arrows    Move       Enter    Transfer       Esc    Back"
            },
        );
    }
}
