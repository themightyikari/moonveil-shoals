use super::*;

impl Pilot {
    pub(super) fn coral_view(&mut self) {
        const SPECIES: [&str; 6] = [
            "Staghorn",
            "Lace fan",
            "Soft coral",
            "Anemone",
            "Button colony",
            "Sun polyps",
        ];
        let here = self.cam.eye;
        let mut sites = clearance::features();
        let fans: Vec<_> = sites.iter().copied().filter(|a| a.3 == 38).collect();
        sites.retain(|p| (32..38).contains(&p.3) && p.0.distance_squared(here) < 105. * 105.);
        sites.sort_by(|a, b| {
            let score = |p: &clearance::Feature| {
                p.0.distance(here) - 1.7 * p.2
                    + if self.coral_seen.contains(&p.0) {
                        200.
                    } else {
                        0.
                    }
            };
            score(a).total_cmp(&score(b))
        });
        for (p, n, r, k) in sites {
            let (mut s, mut u) = n.any_orthonormal_pair();
            if k == 33 {
                if let Some(t) = fans.iter().find(|t| t.0 == p) {
                    s = n.cross(t.1).normalize_or(s);
                    u = n.cross(s);
                }
            }
            let at = p + n * r * 0.42;
            for j in 0..12 {
                let a = if k == 33 {
                    (j % 2) as f32 * std::f32::consts::PI
                        + [0., 0.21, -0.21, 0.4, -0.4, 0.62][j / 2]
                } else {
                    j as f32 * 2.4
                };
                let d = s * a.cos() + u * a.sin();
                let eye = at + (d * 1.56 + n * (0.56 + 0.29 * (j % 4) as f32)) * r.max(0.67);
                let mut view = self.cam;
                view.look(eye, at);
                view.fov = 49.;
                if eye.y < -0.65
                    && world::can_swim(view, &[])
                    && (0..6).all(|t| {
                        let p = eye.lerp(at, t as f32 * 0.082);
                        clearance::clear(p, 0.135)
                    })
                    && (0..7).all(|j| {
                        let pt = eye.lerp(at, j as f32 / 10.);
                        terrain::sphere_clear(pt, 0.14) && clearance::swimmable(pt, 0.12)
                    })
                {
                    self.travel(view);
                    self.coral_seen.push(p);
                    if self.coral_seen.len() > 14 {
                        self.coral_seen.remove(0);
                    }
                    self.tell(format!(
                        "{}     ·     Press ; for another colony",
                        SPECIES[k - 32]
                    ));
                    return;
                }
            }
        }
        self.tell("No clear coral view nearby. Try the edge of a reef.".into());
    }
}
impl WindowState {
    fn memory_check(&mut self, mut cam: Camera, i: usize) -> Result<(), String> {
        // Only exercise on-disk round trips in an explicit isolated test root.
        if !self.smoke || std::env::var_os("MOONVEIL_WORLD_DIR").is_none() {
            return Err("Use an isolated review world".into());
        }
        let frame = self.ctrl.book.current.clone();
        let seed = frame.spec.seed;
        if let Some((v, _, _)) = botany::benthic::encounter(cam, &[]) {
            cam = v;
        }
        self.render.ensure(cam)?;
        self.ctrl.travel(cam);
        self.frame()?;
        for _ in 0..15 {
            self.ctrl.cam.t += 0.066;
            self.frame()?;
        }
        self.ctrl
            .key(winit::keyboard::KeyCode::Insert, true, &self.w);
        self.ctrl
            .key(winit::keyboard::KeyCode::Insert, false, &self.w);
        self.frame()?;
        if !self.ctrl.show_notes {
            return Err("Field notes stayed closed".into());
        }
        let note = shoal::memory::field(self.ctrl.cam, &mut self.ctrl.focus_key);
        eprintln!("Field reef {i} {}", note.join(" / "));
        self.ctrl
            .key(winit::keyboard::KeyCode::Insert, true, &self.w);
        self.ctrl
            .key(winit::keyboard::KeyCode::Insert, false, &self.w);
        let observed = shoal::memory::snapshot(&frame.id).ok_or("No active memory")?;
        let animals = observed["animals"].as_array().ok_or("No swimmers")?.len();
        let beds = observed["beds"].as_array().ok_or("No seabed")?.len();
        let encounters = observed["encounters"].as_u64().unwrap_or(0);
        if animals + beds == 0 || encounters == 0 {
            return Err(format!("No memories at reef {i}"));
        }
        self.ctrl.write_current_world()?;
        shoal::memory::restore("unrelated", seed, &observed);
        if shoal::memory::snapshot(&frame.id).is_some()
            || shoal::memory::snapshot("unrelated").unwrap()["encounters"] != 0
        {
            return Err("World isolation failed".into());
        }
        let restored = library::load(&frame.id)?;
        if restored.wildlife != observed {
            return Err("Corrupt animal data on disk".into());
        }
        shoal::memory::restore(&frame.id, seed, &restored.wildlife);
        if shoal::memory::snapshot(&frame.id).as_ref() != Some(&observed) {
            return Err("Animal data round trip failed".into());
        }
        self.ctrl.book.current = restored;
        eprintln!("Recall reef {i} seed {seed} swimmers {animals} beds {beds} encounters {encounters} saved and restored");
        Ok(())
    }
    pub(super) fn abyss_check(&mut self) -> Result<(), String> {
        let moon = std::env::args().any(|a| a == "--moon-check");
        let (turn, step, route, names, id) = if moon {
            (K::Minus, K::Equal, K::Backquote, nacre::NAMES, nacre::GUIDE)
        } else {
            (
                K::Comma,
                K::Period,
                K::Slash,
                midnight::NAMES,
                midnight::GUIDE,
            )
        };
        use K::*;
        self.frame()?;
        let start = self.ctrl.cam;
        self.check_controller()?;
        self.ctrl.cam = start;
        if !moon {
            self.render.ensure(start)?;
        }
        if moon && std::env::var_os("MOONVEIL_WORLD_DIR").is_some() {
            self.ctrl.key(KeyU, true, &self.w);
            self.ctrl.key(KeyU, false, &self.w);
            self.frame()?;
            if self.ctrl.menu != Menu::Water
                || !self
                    .ctrl
                    .hits
                    .iter()
                    .any(|h| matches!(h.a, Action::Water(3)))
            {
                return Err("Missing particle setting".into());
            }
            let start_mode = surface::particles();
            for offset in 1..=3 {
                self.ctrl.action(Action::Water(3), &self.w);
                surface::restore();
                self.frame()?;
                if surface::particles() != (start_mode + offset) % 3 {
                    return Err("Particle setting failed".into());
                }
            }
            self.ctrl.key(KeyU, true, &self.w);
            self.ctrl.key(KeyU, false, &self.w);
            eprintln!("Particle modes round trip verified");
            self.ctrl.key(KeyK, true, &self.w);
            self.ctrl.key(KeyK, false, &self.w);
            self.frame()?;
            eprintln!("Garden K {}", self.ctrl.notice);
            self.ctrl.travel(start);
            self.ctrl.key(Quote, true, &self.w);
            self.ctrl.key(Quote, false, &self.w);
            self.frame()?;
            eprintln!("Garden residents {}", self.ctrl.notice);
            self.ctrl.travel(start);
            self.render.ensure(start)?;
        }
        if !world::can_swim(start, &self.render.blocks) {
            return Err("Blocked dive start".into());
        }
        self.ctrl.key(F12, true, &self.w);
        self.ctrl.key(F12, false, &self.w);
        self.frame()?;
        if !self
            .ctrl
            .hits
            .iter()
            .any(|h| matches!(h.a, Action::Residents))
            || !self.ctrl.hits.iter().any(|h| matches!(h.a, Action::Notes))
            || self.ctrl.menu != Menu::Expedition
            || self
                .ctrl
                .hits
                .iter()
                .filter(|h| matches!(h.a, Action::Scout(_)))
                .count()
                != 15
        {
            return Err("Wildlife panel missing controls".into());
        }
        self.ctrl.key(F12, true, &self.w);
        self.ctrl.key(F12, false, &self.w);
        self.ctrl.key(route, true, &self.w);
        self.ctrl.key(route, false, &self.w);
        if self.ctrl.book.course != Some(id) || self.ctrl.book.traverse.len() < 4 {
            return Err("Missing Dive bearings".into());
        }
        let mut p = start.eye;
        let mut probes = 0;
        let mut blocked = 0;
        for &(q, name) in self.ctrl.book.traverse.iter().rev() {
            let steps = (p.distance(q) * 3.).ceil() as usize;
            for i in 1..=steps {
                let pt = p.lerp(q, i as f32 / steps as f32);
                if !terrain::sphere_clear(pt, 0.21) || !clearance::swimmable(pt, 0.21) {
                    if blocked < 3 {
                        eprintln!("Obstruction on {name} at {pt:?}");
                    }
                    blocked += 1;
                }
                probes += 1;
            }
            p = q;
        }
        eprintln!("Dive guide {probes} samples {blocked} blocked");
        if blocked != 0 {
            return Err("Obstructed guide".into());
        }
        self.ctrl.key(route, true, &self.w);
        self.ctrl.key(route, false, &self.w);
        for (j, key) in [turn, turn, turn, step, turn, turn].into_iter().enumerate() {
            self.ctrl.key(key, true, &self.w);
            self.ctrl.key(key, false, &self.w);
            self.render.ensure(self.ctrl.cam)?;
            self.frame()?;
            let v = self.ctrl.cam;
            eprintln!(
                "Dive stop {j} {:?} {:?} {} {}",
                v.eye,
                v.eye + v.dir() * 10.,
                v.fov,
                self.ctrl.notice
            );
            if !world::can_swim(v, &self.render.blocks)
                || !self.ctrl.notice.contains(names[[1, 2, 0, 0, 1, 2][j]])
                || j == 3 && start.eye.distance(v.eye) < 30.
            {
                return Err(format!("Unreachable Dive site {j}"));
            }
        }

        if std::env::args().any(|a| a == "--reef-check" || a == "--memory-check") {
            for site in discoveries::all().iter() {
                let c = site.camera();
                eprintln!(
                    "Relic {} {:?} {:?} {}",
                    site.key,
                    c.eye,
                    c.eye + c.dir() * 10.,
                    c.fov
                );
            }
            for stop in 0..3 {
                if let Some((c, _, _)) = streets::visit(self.ctrl.cam, stop, false, Some(0)) {
                    eprintln!(
                        "Street {stop} {:?} {:?} {}",
                        c.eye,
                        c.eye + c.dir() * 10.,
                        c.fov
                    );
                }
            }
            let points = atlas::points().ok_or("Atlas missing")?;
            for (i, site) in points.into_iter().enumerate().take(7) {
                self.ctrl.travel(site);
                self.render.ensure(site)?;
                self.frame()?;
                let v = self.ctrl.cam;
                eprintln!("Reef {i} {:?} {:?} {}", v.eye, v.eye + v.dir() * 10., v.fov);
                for dolphin in [false, true] {
                    let _ = self.render.school.pursuit(self.ctrl.cam, dolphin);
                }
                for j in 0..6 {
                    self.ctrl.cam = site;
                    self.ctrl.coral_view();
                    let m = self.ctrl.cam;
                    if m.eye != site.eye {
                        eprintln!(
                            "Polyp {i} {j} {:?} {:?} {} {}",
                            m.eye,
                            m.eye + m.dir() * 10.,
                            m.fov,
                            self.ctrl.notice
                        );
                    }
                }
                self.ctrl.cam = site;
                if let Some(resident) = self.render.school.neighborhood(site) {
                    eprintln!(
                        "Resident check {i} {:?} {:?} {}",
                        resident.eye,
                        resident.eye + resident.dir() * 10.,
                        resident.fov
                    );
                }
                if std::env::args().any(|a| a == "--memory-check") {
                    self.memory_check(site, i)?;
                }
                for _ in 0..3 {
                    self.ctrl.cam = site;
                    self.ctrl.action(Action::Forage, &self.w);
                }
            }
        }
        Ok(())
    }
}
