use super::*;
pub(super) fn finds(ui: &mut Controls, w: f32, h: f32, c: Camera, course: Option<usize>) {
    let (x, y) = ((w - 798.) * 0.5, (h - 580.) * 0.5);
    ui.panel(x, y, 798., 580.);
    ui.label(x + 22., y + 17., 23., true, 0xe6fffc, "Landmarks");
    ui.button(
        x + 677.,
        y + 13.,
        104.,
        34.,
        "Close   Esc",
        Action::Panel(Menu::Finds),
        false,
    );
    ui.button(
        x + 20.,
        y + 51.,
        320.,
        30.,
        "Dives and wildlife    F12",
        Action::Panel(Menu::Expedition),
        false,
    );
    ui.label(
        x + 355.,
        y + 57.,
        14.,
        false,
        0xa6cec9,
        "Q   Lagoon     F2   Pacific     F6   Ruins     F7   Next district",
    );
    ui.button(
        x + 199.,
        y + 13.,
        208.,
        34.,
        "Regional sites    I",
        Action::VisitDeep,
        false,
    );
    ui.button(
        x + 418.,
        y + 13.,
        248.,
        34.,
        "Visit a crab or lobster    K",
        Action::Forage,
        false,
    );
    ui.button(
        x + 20.,
        y + 402.,
        205.,
        38.,
        "Nearby reef life    X",
        Action::Feature(false),
        false,
    );
    ui.button(
        x + 233.,
        y + 402.,
        173.,
        38.,
        "Ember vents    Z",
        Action::Feature(true),
        false,
    );
    ui.button(
        x + 20.,
        y + 449.,
        128.,
        36.,
        "Next bay   E",
        Action::NextCove,
        false,
    );
    for (i, name) in coast::NAMES.iter().enumerate() {
        ui.button(
            x + 156. + i as f32 * 212.,
            y + 449.,
            200.,
            36.,
            name,
            Action::Lagoon(i),
            false,
        );
    }
    ui.button(
        x + 20.,
        y + 495.,
        128.,
        36.,
        "Next bank   F3",
        Action::NextBank,
        false,
    );
    for (i, name) in passage::NAMES.iter().enumerate() {
        ui.button(
            x + 156. + i as f32 * 158.,
            y + 495.,
            150.,
            36.,
            name,
            Action::Pacific(i),
            false,
        );
    }
    let on = course == Some(passage::GUIDE);
    ui.button(
        x + 630.,
        y + 495.,
        150.,
        36.,
        if on {
            "End guide   F4"
        } else {
            "Swim guide   F4"
        },
        Action::Traverse,
        on,
    );
    ui.button(
        x + 414.,
        y + 402.,
        186.,
        38.,
        "Lanternfish   F8",
        Action::Watch(false),
        false,
    );
    ui.button(
        x + 608.,
        y + 402.,
        172.,
        38.,
        "Giants   F9",
        Action::Watch(true),
        false,
    );
    ui.button(
        x + 20.,
        y + 538.,
        147.,
        34.,
        "Next district  F7",
        Action::Ruins(0, true),
        false,
    );
    for i in 0..3 {
        ui.button(
            x + 174. + i as f32 * 157.,
            y + 538.,
            151.,
            34.,
            ["Courtyard", "Buried street", "Monument"][i],
            Action::Ruins(i, false),
            false,
        );
    }
    let guiding = course == Some(streets::GUIDE);
    ui.button(
        x + 645.,
        y + 538.,
        135.,
        34.,
        if guiding {
            "End guide  F10"
        } else {
            "Guide  F10"
        },
        Action::RuinGuide,
        guiding,
    );
    let sites = discoveries::all();
    for i in 0..7 {
        let top = y + 86. + 45. * i as f32;
        ui.label(x + 20., top + 9., 15., true, atlas::INK[i], atlas::NAMES[i]);
        for j in 0..2 {
            let k = i + 7 * j;
            let left = x + 156. + j as f32 * 318.;
            if let Some(s) = sites.iter().find(|p| p.key == k) {
                let on = Some(k + 11) == course;
                let label = format!(
                    "{}    {:.0} m",
                    discoveries::NAMES[k],
                    s.eye.distance(c.eye)
                );
                ui.button(left, top, 222., 37., &label, Action::Visit(k, false), false);
                ui.button(
                    left + 227.,
                    top,
                    79.,
                    37.,
                    if on { "Guiding" } else { "Guide" },
                    Action::Visit(k, true),
                    on,
                );
            } else {
                ui.label(
                    left + 24.,
                    top + 9.,
                    14.,
                    false,
                    0x88a7b7,
                    "No suitable site in this world",
                );
            }
        }
    }
}
pub(super) fn expedition(ui: &mut Controls, w: f32, h: f32, course: Option<usize>, notes: bool) {
    let x = (w - 798.) * 0.5;
    let y = (h - 556.) * 0.5;
    ui.panel(x, y, 798., 556.);
    ui.button(
        x + 20.,
        y + 9.,
        201.,
        32.,
        "Habitats    Page Down",
        Action::Panel(Menu::Habitats),
        false,
    );
    ui.button(
        x + 232.,
        y + 9.,
        224.,
        32.,
        "Reef residents    '",
        Action::Residents,
        false,
    );
    ui.button(
        x + 467.,
        y + 9.,
        174.,
        32.,
        "Landmarks   L",
        Action::Panel(Menu::Finds),
        false,
    );
    ui.button(
        x + 650.,
        y + 9.,
        129.,
        32.,
        "Close   Esc",
        Action::Panel(Menu::Expedition),
        false,
    );
    for (row, (area, names, guide, next)) in [
        ("Moonveil", nacre::NAMES, nacre::GUIDE, "Next garden   ="),
        ("Abyss", midnight::NAMES, midnight::GUIDE, "Next basin   ."),
        ("Ember", caldera::NAMES, caldera::GUIDE, "Next field   ]"),
    ]
    .into_iter()
    .enumerate()
    {
        let dy = y + 51. + row as f32 * 39.;
        let moon = row == 0;
        let deep = row == 1;
        ui.label(
            x + 12.,
            dy + 7.,
            15.,
            true,
            if moon {
                0x89fff0
            } else if deep {
                0xc8b4ff
            } else {
                0xffba87
            },
            area,
        );
        let visit = |k, n| {
            if moon {
                Action::Moon(k, n)
            } else if deep {
                Action::Abyss(k, n)
            } else {
                Action::Ember(k, n)
            }
        };
        for (j, name) in names.iter().enumerate() {
            ui.button(
                x + 92. + j as f32 * 149.,
                dy,
                143.,
                35.,
                name,
                visit(j, false),
                false,
            );
        }
        ui.button(x + 539., dy, 130., 35., next, visit(0, true), false);
        let on = course == Some(guide);
        ui.button(
            x + 675.,
            dy,
            104.,
            35.,
            if on {
                "Guide off"
            } else if moon {
                "Guide   `"
            } else if deep {
                "Guide   /"
            } else {
                "Guide   \\"
            },
            if moon {
                Action::MoonGuide
            } else if deep {
                Action::AbyssGuide
            } else {
                Action::EmberGuide
            },
            on,
        );
    }
    ui.label(x + 22., y + 171., 21., true, 0x9df1dc, "Wildlife");
    ui.label(
        x + 164.,
        y + 177.,
        14.,
        false,
        0xbad6d1,
        "Home returns to your saved view.",
    );
    ui.button(
        x + 532.,
        y + 161.,
        247.,
        35.,
        "Baitfish school    End",
        Action::Shoal,
        false,
    );
    for (j, (name, a)) in [
        ("Sharks    9", Action::Pursuit(false)),
        ("Dolphins    0", Action::Pursuit(true)),
        ("Coral close-up    ;", Action::Coral),
    ]
    .into_iter()
    .enumerate()
    {
        ui.button(
            x + 20. + j as f32 * 256.,
            y + 201.,
            247.,
            35.,
            name,
            a,
            false,
        );
    }
    for i in 0..15 {
        let label = if i < 8 {
            shoal::VISITORS[i]
        } else {
            tidepool::NAMES[i - 8]
        };
        ui.button(
            x + 20. + (i % 3) as f32 * 256.,
            y + 241. + (i / 3) as f32 * 42.,
            247.,
            35.,
            label,
            Action::Scout(i),
            false,
        );
    }
    for (i, (label, action)) in [
        ("Crabs and lobsters   K", Action::Forage),
        ("Lanternfish   F8", Action::Watch(false)),
        ("Whale or megalodon   F9", Action::Watch(true)),
    ]
    .into_iter()
    .enumerate()
    {
        ui.button(
            x + 20. + i as f32 * 256.,
            y + 453.,
            247.,
            36.,
            label,
            action,
            false,
        );
    }
    ui.label(
        x + 24.,
        y + 498.,
        14.,
        false,
        0xa6cec9,
        &format!("Animal memory    ·    {}", shoal::memory::summary()),
    );
    ui.label(
        x + 24.,
        y + 523.,
        14.,
        false,
        0xbfd7f4,
        "Xbox    X opens this panel. Use the D-pad to select, A to visit and B to close.",
    );
    ui.button(
        x + 592.,
        y + 503.,
        185.,
        36.,
        if notes {
            "Hide notes    Ins"
        } else {
            "Field notes    Ins"
        },
        Action::Notes,
        notes,
    );
}

// Menu order also defines Page Up / Page Down and the survey track.
pub(super) const HABITATS: [(&str, &str, &str); 7] = [
    (
        "Lagoon",
        "Flood channels",
        "Follow the grass between the banks to find juvenile fish.",
    ),
    (
        "Pacific",
        "Feeding fronts",
        "Look past the salps for diving hunters and baitfish.",
    ),
    (
        "Kelp",
        "Raft edges",
        "Swim under the raft and watch for a passing seal.",
    ),
    (
        "Ember",
        "Cold margins",
        "Follow the shell beds around the cooled chimneys.",
    ),
    (
        "Moonveil",
        "Twilight chambers",
        "Look for light spreading as fish pass the walls.",
    ),
    (
        "Ruins",
        "Silted courtyards",
        "Follow the broken masonry to a half-buried entrance.",
    ),
    (
        "Abyss",
        "Whale falls",
        "Look along the ribs for scavengers on the bone bed.",
    ),
];
pub(super) fn habitat(k: usize, c: Camera) -> Option<Camera> {
    match k {
        0..=2 => driftbeds::view(k, c),
        3..=6 => hollows::view(k - 3, c),
        _ => None,
    }
}
pub(super) fn habitats(ui: &mut Controls, w: f32, h: f32) {
    let x = (w - 802.) * 0.5;
    let y = (h - 504.) * 0.5;
    ui.panel(x, y, 802., 504.);
    ui.label(x + 23., y + 18., 23., true, 0xd4fff8, "Habitats");
    for (i, (reef, name, detail)) in HABITATS.iter().enumerate() {
        let top = y + 68. + i as f32 * 54.;
        ui.button(x + 20., top, 218., 43., name, Action::Habitat(i), false);
        ui.label(x + 256., top + 1., 15., true, 0x97ebda, reef);
        ui.label(x + 256., top + 21., 14., false, 0xd3e4ef, detail);
    }
    ui.button(
        x + 484.,
        y + 13.,
        176.,
        36.,
        "Dives + wildlife",
        Action::Panel(Menu::Expedition),
        false,
    );
    ui.button(
        x + 669.,
        y + 13.,
        113.,
        36.,
        "Close   Esc",
        Action::Panel(Menu::Habitats),
        false,
    );
    ui.label(
        x + 23.,
        y + 456.,
        14.,
        true,
        0xb2ebde,
        "Page Up / Down changes habitat. Choose the same habitat again to try another site.",
    );
}

pub(super) fn options(ui: &mut Controls, w: f32, h: f32) {
    let (x, y) = ((w - 634.) * 0.5, (h - 472.) * 0.5);
    ui.panel(x, y, 634., 472.);
    ui.label(x + 23., y + 20., 24., true, 0xecfffb, "Water");
    ui.button(
        x + 512.,
        y + 16.,
        104.,
        34.,
        "Close   Esc",
        Action::Panel(Menu::Water),
        false,
    );
    for (i, (label, detail, text, on)) in [
        (
            "Surface motion",
            "Choose how closely your view follows each wave.",
            ["Full swell", "Gentle", "Steady"][surface::mode() as usize],
            false,
        ),
        (
            "Waterline effects",
            "Droplets drain as you rise. Bubbles follow a dive.",
            if surface::effects() { "On" } else { "Off" },
            surface::effects(),
        ),
        (
            "Ocean sound",
            "Surf and rain fade into muffled sound at depth.",
            if surface::enabled() { "On" } else { "Off" },
            surface::enabled(),
        ),
        (
            "Suspended particles",
            "Set how much plankton drifts across your view.",
            ["Sparse", "Off", "Dense"][surface::particles() as usize],
            surface::particles() != 1,
        ),
        (
            "Caustic light",
            "Moving bands of sunlight on the rocks and sand.",
            ["Natural", "Soft", "Off"][surface::caustics() as usize],
            surface::caustics() != 2,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let top = y + 76. + 69. * i as f32;
        ui.label(x + 23., top, 17., true, 0xdef4f4, label);
        ui.label(x + 23., top + 24., 14., false, 0xa5c9ce, detail);
        ui.button(
            x + 462.,
            top + 2.,
            152.,
            38.,
            text,
            Action::Water(i as u8),
            on,
        );
    }
    ui.label(
        x + 23.,
        y + 429.,
        15.,
        true,
        0x95e7d7,
        "Hold Space to float. Swim with WASD. Press C to dive.",
    );
}
