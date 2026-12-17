use super::*;
fn heading(d: Vec3) -> f32 {
    d.x.atan2(-d.z)
}
fn degrees(x: f32) -> i32 {
    (x.to_degrees().round() as i32).rem_euclid(360)
}
fn dist(a: Vec3, b: Vec3) -> f32 {
    (a - b).with_y(0.).length()
}
fn bearing(x: f32) -> String {
    format!(
        "{} {:03}°",
        ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][((degrees(x) + 22) / 45 % 8) as usize],
        degrees(x)
    )
}
fn arrow(ui: &mut Controls, p: Vec2, angle: f32, col: u32) {
    let u = vec2(angle.sin(), -angle.cos());
    let v = vec2(-u.y, u.x);
    let s = ui.s;
    for j in -12..=14 {
        let h = j as f32;
        let radius = if h < 3. { 1.4 } else { (15. - h) * 0.51 };
        let mid = p + u * h;
        for side in -6..=6 {
            if (side as f32).abs() <= radius {
                let q = mid + v * side as f32;
                ui.p.rect(q.x * s, q.y * s, s * 1.5, s * 1.5, 0., rgba(col, 1.));
            }
        }
    }
}
impl Sea {
    pub(in crate::island::pilot) fn chart(
        &self,
        ui: &mut Controls,
        w: f32,
        h: f32,
        c: Camera,
        pad: bool,
        note: Option<&str>,
    ) {
        let Some(b) = self.helm() else { return };
        let gold = 0xffcb7e;
        let ivory = 0xfff2d4;
        let muted = 0xdcb993;
        let foam = 0x92e4d8;
        let depth = voyage::depth(b.p, c);
        let warning = depth < b.draft() + 0.55;
        let alert = if warning { 0xff9674 } else { foam };
        ui.panel(16., 16., 251., 106.);
        ui.label(30., 25., 19., true, gold, name(b.k));
        ui.label(
            30.,
            53.,
            15.,
            true,
            ivory,
            &format!(
                "{:.1} kn     Hold  {} / {}",
                b.speed.abs() * 1.94384,
                b.load(),
                b.capacity()
            ),
        );
        ui.label(
            30.,
            79.,
            14.,
            true,
            alert,
            &format!("Depth {:.1} m    Draft {:.2} m", depth, b.draft()),
        );
        let s = ui.s;
        for (width, col) in [
            (219., 0x563523),
            (219. * ((depth - b.draft()) / 3.).clamp(0., 1.), alert),
        ] {
            if width > 0.1 {
                ui.p.rect(31. * s, 105. * s, width * s, 4. * s, 2. * s, rgba(col, 1.))
            }
        }
        let x = w - 225.;
        let wind = voyage::wind(c);
        ui.panel(x, 16., 209., 76.);
        arrow(ui, vec2(x + 23., 38.), b.yaw, gold);
        arrow(ui, vec2(x + 23., 70.), heading(wind), foam);
        ui.label(
            x + 44.,
            26.,
            15.,
            true,
            ivory,
            &format!("Bow    {}", bearing(b.yaw)),
        );
        ui.label(
            x + 44.,
            58.,
            15.,
            true,
            foam,
            &format!("Wind   {}", bearing(heading(wind))),
        );
        let center = w * 0.5;
        let fixed = b
            .moor
            .map(|p| if p.y < -4. { "At anchor" } else { "Made fast" });
        if let Some(goal) = self.destination {
            let range = dist(goal, b.p);
            let turn = heading(goal - b.p) - b.yaw;
            let turn = turn.sin().atan2(turn.cos());
            ui.panel(center - 144., 16., 288., 63.);
            let desc = if range <= 9. {
                "Arrived"
            } else if turn.abs() < 0.075 {
                "On course"
            } else if turn > 0. {
                "Right"
            } else {
                "Left"
            };
            ui.label(
                center - 127.,
                25.,
                16.,
                true,
                gold,
                &format!("{}    {:.0} m", desc, range),
            );
            ui.label(
                center + 46.,
                25.,
                15.,
                true,
                ivory,
                &bearing(heading(goal - b.p)),
            );
            ui.p.rect(
                (center - 125.) * s,
                61. * s,
                250. * s,
                2. * s,
                s,
                rgba(muted, 0.72),
            );
            ui.p.rect(
                (center - 1.) * s,
                56. * s,
                2. * s,
                12. * s,
                s,
                rgba(ivory, 1.),
            );
            let off = turn / 1.70;
            ui.p.rect(
                (center + off.clamp(-1., 1.) * 121. - 4.) * s,
                57. * s,
                8. * s,
                10. * s,
                3. * s,
                rgba(foam, 1.),
            );
        }
        let message = fishery::hint()
            .or_else(|| note.map(str::to_owned))
            .or_else(|| {
                fixed.map(|v| format!("{v}   /   {} to cast off", if pad { "LB" } else { "Space" }))
            })
            .or_else(|| warning.then(|| "Shoal ahead    /    Ease off and turn seaward".into()));
        if let Some(msg) = message {
            let width = (ui.p.measure(16. * s, true, &msg) / s + 32.).min(w - 20.);
            ui.panel(center - width * 0.5, h - 111., width, 37.);
            ui.label(center - width * 0.5 + 16., h - 103., 16., true, ivory, &msg);
        }
        let bar = if pad {
            "LS   Steer     RT / LT   Drive / brake     LB   Tie     X   Leave     RB   Fish     Y   Cargo     B   Sailing     D-pad   Course"
        } else {
            "W S   Drive / brake     A D   Steer     Space   Tie     E   Leave     F   Fish     I   Cargo     Tab   Sailing     Q   Course"
        };
        let width = ui.p.measure(14. * s, true, bar) / s + 32.;
        ui.panel(center - width * 0.5, h - 60., width, 38.);
        ui.label(center - width * 0.5 + 16., h - 50., 14., true, muted, bar);
    }
    pub(in crate::island::pilot) fn cycle(&mut self, next: bool) -> String {
        let mut points = Vec::new();
        if let Some(p) = self.outbound {
            points.push((p, "Far shore".to_owned()))
        }
        if let Some(p) = self.origin {
            points.push((p, "Launch point".to_owned()))
        }
        for s in harbor::all()
            .into_iter()
            .filter(|s| matches!(s.k,270|271|278..=280|285..=287))
        {
            points.push((s.p, name(s.k).to_owned()));
        }
        points.push((
            Vec3::ZERO,
            "Home island    /    Approach by sight".to_owned(),
        ));
        for (i, m) in atoll::islands(world::active().seed).iter().enumerate() {
            points.push((m.o, format!("Island {}    /    Approach by sight", i + 1)));
        }
        let len = points.len();
        let old = points
            .iter()
            .position(|(p, _)| Some(*p) == self.destination)
            .unwrap_or(len);
        let ix = (old + if next { 1 } else { len }) % (len + 1);
        if let Some((p, label)) = points.get(ix) {
            self.destination = Some(*p);
            label.clone()
        } else {
            self.destination = None;
            "Course cleared".into()
        }
    }
}
impl Pilot {
    pub(in crate::island::pilot) fn take_helm(
        &mut self,
        id: u64,
        recall: bool,
    ) -> Result<(), &'static str> {
        if self.workshop.bag.sitting.is_some() {
            return Err("Stand up before boarding");
        }
        let w = &mut self.workshop;
        if recall {
            w.sea.fleet.recall(id, &mut self.cam)?;
        } else {
            w.sea.fleet.board(id, &mut self.cam)?;
        }
        w.sea.selected = Some(id);
        w.sea.look = Vec2::ZERO;
        w.controls.cancel();
        w.controls.lock = None;
        w.controls.jump_queue = 0.;
        w.open = false;
        self.book.current.drift = false;
        self.vel = Vec3::ZERO;
        self.show_notes = false;
        self.sheet(None);
        self.stop_replay();
        self.workshop.save_at = Some(self.clock + 0.5);
        self.tell("At the helm   /   Use the right stick or drag to look around".into());
        Ok(())
    }
    pub(in crate::island::pilot) fn first_voyage(&mut self) -> Result<(), &'static str> {
        if self.workshop.bag.sitting.is_some() {
            return Err("Stand up before taking the helm");
        }
        if let Some(id) = self
            .workshop
            .sea
            .trial
            .filter(|id| self.workshop.sea.fleet.get(*id).is_some())
        {
            return self.take_helm(id, true);
        }
        let Some((boat, end)) = voyage::review::passage(self.cam) else {
            return Err("No clear channel here. Try launching a canoe at the beach.");
        };
        let sea = &mut self.workshop.sea;
        let id = sea.fleet.launch(boat, self.cam)?;
        sea.trial = Some(id);
        sea.origin = Some(boat.p);
        sea.destination = Some(end);
        sea.outbound = Some(end);
        self.take_helm(id, true)?;
        self.tell("Aim for the blue mark. Slow down near the far shore.".into());
        Ok(())
    }
    pub(in crate::island::pilot) fn sea_course(&mut self, next: bool) {
        let line = self.workshop.sea.cycle(next);
        self.tell(line);
    }
    pub(in crate::island::pilot) fn sea_action(&mut self, key: K) {
        let w = &mut self.workshop;
        let Some(b) = w.sea.helm().copied() else {
            return;
        };
        let msg = match key {
            K::KeyI => {
                self.cargo_open();
                return;
            }
            K::Tab => {
                self.open_bag(4, 0);
                return;
            }
            K::KeyQ => {
                self.sea_course(true);
                return;
            }
            K::KeyE | K::KeyX => match w.sea.fleet.leave(&mut self.cam) {
                Ok(_) => {
                    self.vel = Vec3::ZERO;
                    self.keys.clear();
                    w.open = false;
                    "Went over the side. Interact near the hull to board.".into()
                }
                Err(e) => e.to_owned(),
            },
            K::Space => match w.sea.fleet.tie(self.cam) {
                Ok(true) => {
                    if w.sea
                        .helm()
                        .is_some_and(|b| b.moor.is_some_and(|p| p.y < -4.))
                    {
                        "Anchor set".into()
                    } else {
                        "Made fast to the dock".into()
                    }
                }
                Ok(false) => "Cast off".into(),
                Err(e) => e.into(),
            },
            K::KeyF => {
                if b.speed.abs() > 1.5 && !fishery::active() {
                    "Slow down or anchor before casting".into()
                } else {
                    fishery::bow(b.p + b.forward() * (0.48 * b.length()), b.forward());
                    let spot = b.p
                        + b.forward() * (0.5 * b.length() + 4.)
                        + b.forward().cross(Vec3::Y) * 2.25;
                    w.fish(self.cam, 0, spot.with_y(self.cam.sea()))
                }
            }
            _ => return,
        };
        w.save_at = Some(self.clock + 0.42);
        self.tell(msg);
    }
    pub(in crate::island::pilot) fn sail_tick(
        &mut self,
        dt: f32,
        axis: Vec2,
        turn: Vec2,
        boost: bool,
    ) {
        let sea = &mut self.workshop.sea;
        let mouse = std::mem::take(&mut sea.look);
        let look = turn * dt * 1.75 + mouse;
        let note = sea.fleet.tick(
            &mut self.cam,
            dt,
            (axis.y + self.pad.motion.lift).clamp(-1., 1.),
            axis.x.clamp(-1., 1.),
            vec2(look.x, -look.y),
            boost,
        );
        sea.message_time = (sea.message_time - dt).max(0.);
        if let Some(b) = sea.helm().copied() {
            if fishery::active() {
                fishery::bow(b.p + b.forward() * (0.48 * b.length()), b.forward());
            }
            self.vel = b.forward() * b.speed;
            if let Some(line) = sea.check_crossing(b, dt) {
                self.workshop.save_at = Some(self.clock + 0.4);
                self.tell(line);
            } else if let Some(msg) = note.filter(|_| sea.message_time <= 0.) {
                sea.message_time = 3.;
                self.tell(msg.into());
            }
        }
        self.track.sample(self.cam);
        self.remember()
    }
}
