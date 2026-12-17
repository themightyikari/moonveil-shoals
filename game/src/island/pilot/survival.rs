use super::*;
pub(super) mod duel;
use camp::Focus;
use wildlife::colonies::roost;
use workshop::Workshop;
pub(super) struct Controls {
    pub grip: climbing::Grip,
    pub lock: Option<u64>,
    pub lens: Option<Camera>,
    pub kind: tactics::Kind,
    pub aim: Option<Vec3>,
    pub lost: f32,
    pub dive_left: f32,
    pub combo: usize,
    pub(super) chain:u16,
    chain_left:f32,
    pub(super) guarding:bool,
    guard_break:f32,
    block_flash:f32,
    pub(super) air_step:bool,
    pub(super) heavy:bool,
    queued_heavy:bool,
    pub(super) attack: f32,
    impact: f32,
    queued: bool,
    parry:f32,
    evade:Option<Vec2>,
    follow: f32,
    stagger: f32,
    counter: f32,
    collect: f32,
    hit: f32,
    step: f32,
    pub rolling: f32,
    pub stamina: f32,
    pub direction: Vec3,
    pub fatigue: f32,
    pub flash: f32,
    stop: f32,
    pub(super) hurt: f32,
    pub(super) harm: u32,
    push: Vec3,
    pub(super) iframe: f32,
    pub turn: Vec2,
    pub jump_queue: f32,
    pub coyote: f32,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            grip: Default::default(),
            lock: None,
            lens: None,
            kind: Default::default(),
            aim: None,
            lost: 0.,
            dive_left: 0.,
            combo: 0,
            chain:0, chain_left:0., guarding:false,guard_break:0.,block_flash:0.,
            air_step:false,heavy:false,queued_heavy:false,
            attack: 0.,
            impact: 0.,
            queued: false,
            parry:0.,evade:None,
            follow: 0.,
            stagger: 0.,
            counter: 0.,
            collect: 0.,
            hit: 0.,
            step: 0.,
            rolling: 0.,
            direction: Vec3::ZERO,
            stamina: 100.,
            fatigue: 0.,
            flash: 0.,
            stop: 0.,
            hurt: 0.,
            harm: 0,
            push: Vec3::ZERO,
            iframe: 0.,
            turn: Vec2::ZERO,
            jump_queue: 0.,
            coyote: 0.,
        }
    }
}
impl Controls {
    pub(super) fn hit_time(&mut self, dt: f32) -> f32 {
        let held = dt.min(self.stop);
        self.stop -= held;
        dt - held
    }
    pub(super) fn recoil(&self, dt: f32) -> Vec3 {
        self.push * ((self.hurt - 0.58) / 0.24).clamp(0., 1.).powi(2) * dt
    }
    pub fn cancel(&mut self) {
        self.attack = 0.;
        self.step = 0.;
        self.impact = 0.;
        self.queued = false;
        self.evade=None;self.parry=0.;self.guarding=false;self.queued_heavy=false;self.heavy=false;
        self.follow = 0.;
        self.counter = 0.;
    }
    pub(super) fn avoided(&mut self) -> bool {
        if !(0.19..0.55).contains(&self.rolling) {
            return false;
        }
        if (0.30..0.55).contains(&self.rolling) {
            self.counter = self.rolling + 1.0;
        }
        true
    }
    fn blade_cost(&self) -> (usize, f32) {
        if self.counter > 0. {
            return (2, 8.);
        }
        let n = if self.follow > 0. {
            (self.combo + 1) % 3
        } else {
            0
        };
        (n, [15., 17., 21.][n])
    }
    pub fn attack_motion(&self) -> (f32, f32) {
        if self.stagger > 0. {
            return (0.26, 0.);
        }
        if self.attack <= 0. {
            return (if self.guarding{0.44}else{1.}, 0.);
        }
        let phase = ((self.impact + 0.055) / 0.215).clamp(0., 1.);
        let control = if self.step == 0. && self.follow == 0. {
            0.35
        } else {
            0.14 + 0.66 * (1. - self.attack / 0.19).clamp(0., 1.)
        };
        (control, (phase * std::f32::consts::PI).sin() * self.step)
    }
    fn advance(&mut self, dt: f32) -> bool {
        self.guard_break=(self.guard_break-dt).max(0.);
        self.block_flash=(self.block_flash-dt).max(0.);
        self.chain_left=(self.chain_left-dt).max(0.);
        if self.chain_left<=0.{self.chain=0;}
        self.parry=(self.parry-dt).max(0.);
        self.hurt = (self.hurt - dt).max(0.);
        self.iframe = (self.iframe - dt).max(0.);
        self.hit = (self.hit - dt).max(0.);
        self.counter = (self.counter - dt).max(0.);
        self.stagger = (self.stagger - dt).max(0.);
        self.follow = (self.follow - dt).max(0.);
        self.attack = (self.attack - dt).max(0.);
        let old = self.impact;
        self.impact -= dt;
        old > 0. && self.impact <= 0.
    }
}
impl Workshop {
    pub(super) fn gather(&mut self, c: Camera, auto: bool) -> Option<String> {
        if let Some((hide, coins, fibre)) = garrison::take(c, auto) {
            self.progress.fang+=1;
            self.herd.hide = self.herd.hide.saturating_add(hide);
            self.progress.coins = self.progress.coins.saturating_add(coins);
            self.camp.meals[2] = self.camp.meals[2].saturating_add(fibre);
            return Some(
                [(1,"fang"),(hide, "hide"), (coins, "coins"), (fibre, "fibre")]
                    .into_iter()
                    .filter(|a| a.0 > 0)
                    .map(|(n, k)| format!("+{n} {k}"))
                    .collect::<Vec<_>>()
                    .join("   "),
            );
        }
        if let Some((hide, fibre)) = spider::take(c, auto) {
            self.progress.fang+=1;
            self.herd.hide = self.herd.hide.saturating_add(hide);
            self.camp.meals[2] = self.camp.meals[2].saturating_add(fibre);
            return Some(format!("Venomfang   +1 fang   +{hide} hide   +{fibre} fibre"));
        }
        if let Some(n) = quarry::take(c, auto) {
            self.herd.meat = self.herd.meat.saturating_add(n);
            return Some(format!("Raw meat   +{n}"));
        }
        let wood = logging::pickup(c, auto);
        if wood > 0 {
            self.timber = self.timber.saturating_add(wood);
            return Some(format!("Wood  +{wood}     /    {} logs", self.timber));
        }
        if let Some((kelp, shell, meat)) = salvage::take(c, auto) {
            self.tides[0] = self.tides[0].saturating_add(kelp);
            self.tides[1] = self.tides[1].saturating_add(shell);
            self.herd.meat = self.herd.meat.saturating_add(meat);
            let drops = [(kelp, "kelp"), (shell, "shell"), (meat, "meat")];
            return Some(
                drops
                    .into_iter()
                    .filter(|d| d.0 > 0)
                    .map(|(n, k)| format!("+{n} {k}"))
                    .collect::<Vec<_>>()
                    .join("    "),
            );
        }
        if auto {
            if let Some(msg) = self.herd.take(c) {
                return Some(msg);
            }
            let feet = c.eye - Vec3::Y * if c.motion.foot { 1.62 } else { 0.2 };
            if let Some(i) = self.bag.loose.iter().position(|(_, p, _)| {
                p.distance_squared(feet) < 1.65 * 1.65
                    && foragers::visible(c.eye, *p + Vec3::Y * 0.2)
            }) {
                return Some(self.bag.pickup(i));
            }
        }
        None
    }
    fn tracked(&self, id: u64, cam: Camera) -> Option<(Vec3, f32, bool)> {
        self.controls.kind.track(&self.herd, id, cam)
    }
    pub(super) fn stock(&self) -> [u32; 12] {
        let b = &self.bag;
        let x = &self.camp.meals;
        [
            self.timber,
            b.stone,
            b.grass,
            b.seeds,
            b.coal,
            b.ingots,
            self.herd.meat,
            self.herd.hide,
            x[0],
            x[1],
            x[2],
            x[3],
        ]
    }
    pub(super) fn apply_stock(&mut self, s: [u32; 12]) {
        self.timber = s[0];
        self.bag.stone = s[1];
        self.bag.grass = s[2];
        self.bag.seeds = s[3];
        self.bag.coal = s[4];
        self.bag.ingots = s[5];
        self.herd.meat = s[6];
        self.herd.hide = s[7];
        self.camp.meals.copy_from_slice(&s[8..]);
    }
    fn show_chart(&self, ui: &mut super::Controls, site: harbor::Site) {
        let (count, selected) = settlement::ledger(site);
        let s = ui.s;
        ui.panel(14., 132., 253., 282.);
        ui.label(
            27.,
            142.,
            16.,
            true,
            0xffe4b1,
            &format!("Field notes    /    {count}"),
        );
        ui.label(231., 142., 15., true, 0xe9be75, "N");
        let extent = world::bound().max(1.);
        let mut mark = |x: f32, y: f32, w: f32, h: f32, c: u32| {
            ui.p.rect(x * s, y * s, w * s, h * s, 0., rgba(c, 1.))
        };
        mark(49., 169., 182., 182., 0xb38a59);
        mark(50., 170., 180., 180., 0x142c32);
        for i in 1..6 {
            let a = i as f32 * 30.;
            mark(50. + a, 170., 1., 180., 0x2c4544);
            mark(50., 170. + a, 180., 1., 0x2c4544);
        }
        let mut pin = None;
        settlement::charted(|key, p, k| {
            let x = 140. + p.x / extent * 87.;
            let y = 260. + p.z / extent * 87.;
            let c = if k == 7 { 0xffc763 } else { atlas::INK[k] };
            mark(x - 2., y - 2., 5., 5., c);
            if selected.map(|v| v.0) == Some(key) {
                pin = Some((x, y, c))
            }
        });
        if let Some((x, y, c)) = pin {
            mark(x - 6., y - 6., 13., 13., 0xffd990);
            mark(x - 5., y - 5., 11., 11., 0x0e161a);
            mark(x - 3., y - 3., 7., 7., c);
        }
        let name = match selected {
            Some((_, 7)) => "Temple rubbing",
            Some((_, k)) => atlas::NAMES[k],
            None => "No samples yet",
        };
        ui.label(27., 358., 15., true, 0xffde9f, name);
        ui.label(
            27.,
            382.,
            13.,
            false,
            0xefceb1,
            if count > 0 {
                "X or E     Next entry"
            } else {
                "View + Up or Shift+E at a reef"
            },
        );
    }
    pub(super) fn hud(&self, ui: &mut super::Controls, w: f32, _h: f32, cam: Camera) {
        let s = ui.s;
        self.skill_hud(ui,cam);
        self.duel_hud(ui,w,_h,cam);
        if self.open&&self.tool==36&&w>820.{
            let a=&self.arms;
            let msg=if a.active==5{format!("{}    {:.0} MP    {:.0}s",a.label(),a.mana,a.fed)}else if a.active==4{format!("Bow   {} plain   {} poison",a.arrows,a.venom)}else{format!("{}{}",a.label(),if a.shield{"   + shield"}else{""})};
            ui.panel(14.,171.,314.,32.);ui.label(23.,178.,15.,true,0xffde93,&msg);
        }
        if self.controls.lock.is_none()
            && self.controls.hurt <= 0.
            && garrison::sites::local(cam).is_none()
        {
            if let Some(site) =
                harbor::hit(cam, 4.3).filter(|s| matches!(s.k,308..=310|324..=326|331..=333))
            {
                self.show_chart(ui, site);
            }
        }
        if self.progress.rested>0. && w>830.{
            ui.label(24.,165.,14.,true,0xffdc89,&format!("Rested  {}m {}s    Comfort {}",self.progress.rested as u32 /60,self.progress.rested as u32 %60,self.progress.comfort));
        }
        if let Some((name, num, looted)) = garrison::sites::local(cam) {
            if _h > 420. && w > 770. {
                ui.panel(14., 125., 253., 33.);
                let status = if num > 0 {
                    format!("{num} guards")
                } else if looted {
                    "looted".into()
                } else {
                    "cleared".into()
                };
                ui.label(
                    24.,
                    132.,
                    14.,
                    true,
                    0xffce8a,
                    &format!("{name}   /   {status}"),
                );
            }
        }
        if let Some(note) = self.controls.grip.hint(cam) {
            let x = w * 0.5 - 204.;
            ui.panel(x, 145., 408., 34.);
            ui.label(x + 10., 151., 14., true, 0xffdd94, note);
        } else if self.controls.parry>0. {
            let x=w*0.5-92.;ui.panel(x,145.,184.,32.);
            ui.label(x+13.,151.,15.,true,0xffde93,if (0.30..0.53).contains(&self.controls.parry){"Parry"}else{"Recovering"});
        } else if self.controls.counter > 0. {
            let x = w * 0.5 - 134.;
            ui.panel(x, 145., 268., 42.);
            ui.label(
                x + 15.,
                150.,
                15.,
                true,
                0xffdd94,
                "Counter     /     Strike for 8 stamina",
            );
            ui.p.rect(
                (x + 15.) * s,
                176. * s,
                self.controls.counter.min(1.) * 238. * s,
                3. * s,
                1. * s,
                rgba(0xffc563, 1.),
            );
        } else if let Some(call) = garrison::warning()
            .or_else(spider::warning)
            .or_else(roost::warning)
            .or_else(|| self.herd.warning())
        {
            let x = w * 0.5 - 157.;
            ui.panel(x, 145., 314., 32.);
            ui.label(x + 11., 151., 15., true, 0xffc07a, call);
        }
        let a = &self.controls;
        if a.hurt > 0. {
            let t = a.hurt / 0.82;
            let dir = -a.push.normalize_or_zero();
            let side = dir.dot(vec3(cam.yaw.cos(), 0., cam.yaw.sin()));
            for j in 0..15 {
                let u = j as f32 / 15.;
                let v = (1. - u).powi(2) * a.flash;
                let r = u * w * 0.12;
                for k in [-1., 1.] {
                    let x = if k < 0. { r } else { w - r - w * 0.008 };
                    ui.p.rect(
                        x * s,
                        0.,
                        (w * 0.008 + 0.35) * s,
                        _h * s,
                        0.,
                        rgba(0xba140a, v * (0.49 + 0.32 * k * side)),
                    );
                }
                for y in [u * _h * 0.12, _h * (1. - u * 0.12 - 0.008)] {
                    ui.p.rect(
                        0.,
                        y * s,
                        w * s,
                        (_h * 0.008 + 0.3) * s,
                        0.,
                        rgba(0x9e1507, v * 0.44),
                    );
                }
            }
            let x = w * 0.5 + side * 92. - 28.;
            let y = _h * 0.5 - 91. - (1. - t) * 40.;
            ui.p.rect(
                x * s,
                y * s,
                62. * s,
                32. * s,
                5. * s,
                rgba(0x51130a, t.sqrt()),
            );
            ui.label(x + 9., y + 2., 21., true, 0xffd9b6, &format!("-{}", a.harm));
        }
        if self.controls.grip.active()
            || self.controls.stamina < 99.9
            || self.controls.lock.is_some()
        {
            ui.panel(14., 89., 253., 27.);
            ui.p.rect(
                29. * s,
                100. * s,
                221. * s,
                5. * s,
                1. * s,
                rgba(0x1d1006, 1.),
            );
            ui.p.rect(
                29. * s,
                100. * s,
                2.21 * s * self.controls.stamina,
                5. * s,
                1. * s,
                rgba(0xaee285, 1.),
            );
        }
        if self.controls.hit > 0. {
            let t = self.controls.hit / 0.21;
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    for i in 0..4 {
                        let r = 6. + (i as f32) * 2. + (1. - t) * 6.;
                        ui.p.rect(
                            (w * 0.5 + a * r - 1.) * s,
                            (_h * 0.5 + b * r - 1.) * s,
                            2.8 * s,
                            2.8 * s,
                            1. * s,
                            rgba(0xffdb96, t),
                        );
                    }
                }
            }
        }
        if let Some((p, hp, warn)) = self.controls.lock.and_then(|id| self.tracked(id, cam)) {
            // Project through the rendered lens, which can pull in against walls.
            let lens = self.controls.lens.unwrap_or(cam);
            let f = lens.dir();
            let right = f.cross(Vec3::Y).normalize_or_zero();
            let up = right.cross(f);
            let d = p - lens.eye;
            let z = d.dot(f);
            if z > 0.08 {
                let k = 0.5 * _h / ((lens.fov * 0.5).to_radians().tan() * z);
                let x = w * 0.5 + k * d.dot(right);
                let y = _h * 0.5 - k * d.dot(up);
                let color = if warn { 0xff883e } else { 0xffedb1 };
                let r = 10. + self.controls.hit * 26.;
                for i in 0..4 {
                    let a = (i as f32) * std::f32::consts::FRAC_PI_2;
                    let (sn, cs) = a.sin_cos();
                    for j in -3i32..=3 {
                        let dx = r + j.abs() as f32;
                        let u = x + cs * dx - sn * j as f32;
                        let v = y + sn * dx + cs * j as f32;
                        ui.p.rect(
                            (u - 1.9) * s,
                            (v - 1.9) * s,
                            3.8 * s,
                            3.8 * s,
                            s,
                            rgba(0x160c08, 0.85),
                        );
                    }
                    for j in -3i32..=3 {
                        let dx = r + j.abs() as f32;
                        let u = x + cs * dx - sn * j as f32;
                        let v = y + sn * dx + cs * j as f32;
                        ui.p.rect(
                            (u - 1.) * s,
                            (v - 1.) * s,
                            2. * s,
                            2. * s,
                            0.7 * s,
                            rgba(color, 1.),
                        );
                    }
                }
            }
            let x = w * 0.5 - 112.;
            ui.panel(x, 83., 224., 53.);
            ui.label(
                x + 14.,
                90.,
                14.,
                true,
                0xffe4b1,
                &format!(
                    "{}    {:.1} m   {}",
                    self.controls.kind.label(self.controls.lock.unwrap()),
                    p.distance(cam.eye),
                    if warn {
                        self.controls.kind.alert(self.controls.lock.unwrap())
                    } else {
                        "Locked"
                    }
                ),
            );
            ui.p.rect(
                (x + 13.) * s,
                117. * s,
                198. * s,
                7. * s,
                1. * s,
                rgba(0x190905, 1.),
            );
            ui.p.rect(
                (x + 13.) * s,
                117. * s,
                198. * s * hp,
                7. * s,
                s,
                rgba(0xf06f47, 1.),
            );
        }
    }
}
impl Pilot {
    pub(super) fn shown(&self) -> Camera {
        if awakening::in_pod(self.cam){return self.cam}
        if self.workshop.sea.sailing() {
            return self.cam;
        }
        if self.book.current.spec.generator < 10 {
            return self.cam;
        }
        let w = &self.workshop;
        let target = w
            .controls
            .lock
            .and_then(|id| w.tracked(id, self.cam))
            .map(|t| t.0);
        w.actor
            .view(self.cam, !w.camp.first, w.bag.sitting.is_some(), target)
    }
    pub(super) fn camera_mode(&mut self) {
        let first = !self.workshop.camp.first;
        self.workshop.camp.first = first;
        self.workshop.save_at = Some(self.clock + 0.5);
        self.tell(
            if first {
                "First person"
            } else {
                "Third person"
            }
            .into(),
        );
    }
    pub(super) fn target(&mut self) {
        if self.workshop.controls.lock.is_some() {
            self.workshop.controls.release();
            self.tell("Released target".into());
        } else {
            self.switch_target(0.)
        }
    }
    pub(super) fn parry(&mut self) {
        let w=&mut self.workshop;
        if !self.cam.motion.foot||!w.open||w.tool!=36||w.bag.sitting.is_some()||w.arms.active>=4{return}
        let a=&mut w.controls;
        if a.grip.active()||a.rolling>0.||a.stagger>0.||a.attack>0.12||a.guard_break>0.||a.parry>0.||a.stamina<9.{return}
        a.cancel();a.parry=0.59;a.fatigue=0.74;a.stamina-=9.;a.queued=false;
        w.actor.parry();w.sound=17;
    }
    pub(super) fn dodge(&mut self, axes: Vec2) {
        let a=&mut self.workshop.controls;
        if a.parry>0.12{return}
        if a.attack>0.125&&a.attack<=0.31{a.evade=Some(axes);a.queued=false;return}
        if self.workshop.controls.grip.active() {
            return;
        }
        let w = &mut self.workshop;
        if w.controls.rolling > 0.
            || w.controls.attack > 0.125
            || w.controls.stagger > 0.
            || (self.cam.motion.foot && self.cam.motion.fall.abs() > 0.6)
        {
            return;
        }
        if w.controls.stamina < 28. {
            self.tell("Catch your breath".into());
            return;
        }
        let flat = w.controls.facing(self.cam);
        let d = if axes.length_squared() > 0.025 {
            (flat * axes.y + flat.cross(Vec3::Y) * axes.x).normalize()
        } else {
            -flat
        };
        w.bag.sitting = None;
        w.controls.cancel();
        w.controls.direction = d;
        w.controls.rolling = 0.6;
        w.controls.fatigue = 0.95;
        w.controls.stamina -= 28.;
        w.actor.roll(d);
        self.hud = true;
    }
    pub(super) fn station(&mut self, action: Focus) {
        let c = self.cam;
        let w = &mut self.workshop;
        match action {
            Focus::Store(id, k) => {
                w.camp.chest = Some((id, k));
                w.bag.notice.clear();
                self.sheet(Some(dashboard::Sheet::Store))
            }
            Focus::Sleep(p) => {
                if !c.motion.foot || !w.camp.covered(p) {
                    self.tell("Sleep under a roof, leaf shelter or canopy".into());
                    return;
                }
                if let Err(note)=borough::claim_bed(p){
                    w.save_at=Some(self.clock+0.25);
                    self.tell(note);return
                }
                let dusk=(6.0..18.).contains(&c.sky.hour);
                let target=if dusk{18.35}else{6.35};
                if c.sky.hour>=18. {w.bag.day+=1}
                let quality=w.comfort(p);
                w.progress.comfort=quality;
                w.progress.rested=120.+60.*quality as f32;
                let seconds = (target - c.sky.hour).rem_euclid(24.)
                    * weather::DAYS[c.sky.day_length as usize] as f32
                    * 2.5;
                salvage::rest(seconds, c);
                spider::rest(seconds);
                garrison::rest(seconds);
                quarry::advance(seconds);
                fishery::advance(seconds);
                roost::rest(seconds);
                w.herd.rest(seconds, c);
                w.garden.advance_scaled(
                    seconds,
                    c.rain,
                    target,
                    weather::DAYS[c.sky.day_length as usize] as f32 * 2.5,
                );
                self.cam.sky.hour = target;
                self.cam.sky.clock = 1;
                w.bag.seen_hour = Some(target);
                self.cam.sky.locked = false;
                self.cam.t += 0.1;
                w.camp.refuge = Some(c.eye);
                w.herd.hp = 100;
                w.controls.stamina = 100.;
                self.tell(format!("{}   /   Comfort {}   /   Rested {} min",if dusk{"Dusk"}else{"Morning"},quality,2+quality));
                self.save_now()
            }
            Focus::Sit(p) => {
                if c.motion.foot {
                    w.bag.sitting = Some(p);
                    self.vel = Vec3::ZERO;
                    self.book.current.drift = false;
                    self.tell("Resting".into())
                }
            }
            Focus::Cook(i) => {
                let msg = match w.camp.cook(i, c.rain, &w.bag, &mut w.herd.meat) {
                    Ok(msg) => {
                        w.save_at = Some(self.clock + 0.25);
                        msg
                    }
                    Err(msg) => msg,
                };
                self.tell(msg.into())
            }
        }
    }
    pub(super) fn queue_strike(&mut self) { self.strike_input(false) }
    pub(super) fn strike_input(&mut self,heavy:bool) {
        let saving=self.workshop.gem_stamina();
        if self.workshop.harpoon.busy() && self.workshop.tool==36 && self.workshop.arms.active==1 { return; }
        if self.workshop.controls.grip.active() {
            return;
        }
        let w = &mut self.workshop;
        let a = &mut w.controls;
        if !w.open||w.recovery.left>0.||a.guard_break>0.{return}
        if a.rolling > 0. && a.rolling < 0.22 && a.counter > 0. && w.tool == 36 {
            a.queued_heavy=heavy;
            a.queued = true;
            return;
        }
        if a.parry>0. || a.rolling > 0. || a.stagger > 0. || w.bag.sitting.is_some() {
            return;
        }
        if a.attack > 0. {
            if a.attack <= 0.26 && a.evade.is_none() {
                a.queued_heavy=heavy;
                a.queued = true
            }
            return;
        }
        let blade = w.tool == 36;
        a.queued = false;
        let heavy=blade && heavy && a.counter<=0.;
        let (next, cost) = if heavy { (2,[27.,23.,30.,34.,26.,28.][w.arms.active]) }
            else if blade { a.blade_cost() } else { (0, 5.) };
        let cost = if w.tool == 0 { cost * w.skills.chop_cost() } else if blade {cost*saving} else { cost };
        if a.stamina < cost {
            self.tell("Recover stamina".into());
            return;
        }
        a.stamina -= cost;
        a.combo = next;
        a.heavy=heavy;a.guarding=false;
        if blade {
            (a.impact, a.attack) = castaway::CUTS[next];
            w.sound = 17;
            let timing=castaway::attack_timing(w.arms.active,heavy);
            a.attack*=timing;a.impact*=timing;
            a.follow = a.attack + 0.34;
            let distance = a
                .lock
                .and_then(|id| a.kind.track(&w.herd, id, self.cam))
                .map(|t| t.0.distance(self.cam.eye));
            a.step = if w.arms.active>=4||distance.is_some_and(|d| d < 2.1) {
                0.
            } else if self.cam.motion.foot {
                [3.45, 3.1, 4.65][next]*[1.,1.21,0.85,0.72][w.arms.active]
            } else {
                1.5
            };
            w.actor.strike(next);
            if a.counter > 0. {
                w.actor.counter();
                a.counter = 0.;
                w.sound = 11;
            }
        } else {
            a.step = 0.;
            a.attack = 0.42;
            a.impact = 0.196;
            a.follow = 0.;
            w.actor.swing()
        }
        a.fatigue = a.attack + if blade { 0.23 } else { 0.03 };
    }
    pub(super) fn attack_tick(&mut self, dt: f32) {
        let w = &mut self.workshop;
        if w.controls.advance(dt) && w.open && matches!(w.tool, 0 | 36) {
            match w.use_at(self.cam) {
                Ok(note) => {
                    w.controls.hit = 0.21;
                    if w.tool == 36 {
                        let heavy = w.controls.combo == 2;
                        w.controls.stop = if heavy { 0.073 } else { 0.042 };
                        w.sound = if heavy { 15 } else { 14 };
                    }
                    w.save_at = Some(self.clock + 0.55);
                    self.tell(note);
                }
                Err(msg) => {
                    if w.tool != 36 || w.controls.lock.is_some() {
                        self.tell(msg)
                    }
                }
            }
        }
        if self.workshop.controls.attack<=0.125 {
            if let Some(dir)=self.workshop.controls.evade.take(){self.dodge(dir);return}
        }
        if self.workshop.open
            && self.workshop.controls.queued
            && self.workshop.controls.rolling <= 0.
            && self.workshop.controls.attack <= 0.
        {
            self.strike_input(self.workshop.controls.queued_heavy)
        }
    }
    pub(super) fn advance_survival(&mut self, dt: f32, axis: Vec2, lift: f32) {
        self.attack_tick(dt);
        self.workshop.skills.clock(dt);
        if let Some(msg)=self.workshop.brew_tick(dt){self.workshop.save_at=Some(self.clock+0.3);self.tell(msg)}
        if let Some(msg)=self.workshop.tick_line(dt,self.cam){self.workshop.save_at=Some(self.clock+0.25);self.tell(msg)}
        if let Some(note)=self.workshop.arms.tick(dt,self.cam){self.workshop.controls.connect();self.workshop.save_at=Some(self.clock+0.4);self.tell(note)}
        let gems=self.workshop.spoils();
        if gems>0{self.workshop.save_at=Some(self.clock+0.15);self.tell(format!("Recovered {gems} rough crystal"))}
        let gem_guard=self.workshop.gem_guard();
        if self.desk.auto_pickup
            && !self.workshop.sea.sailing()
            && self.workshop.bag.sitting.is_none()
        {
            let w = &mut self.workshop;
            w.controls.collect -= dt;
            if w.controls.collect <= 0. {
                w.controls.collect = 0.2;
                if let Some(note) = w.gather(self.cam, true) {
                    w.sound = 9;
                    w.save_at = Some(self.clock + 0.45);
                    self.tell(note);
                }
            }
        }
        let w = &mut self.workshop;
        let ctrl = &mut w.controls;
        if axis.length_squared() > 0.001 || lift.abs() > 0.01 {
            w.bag.sitting = None
        }
        ctrl.rolling = (ctrl.rolling - dt).max(0.);
        ctrl.flash = (ctrl.flash - dt * 2.9).max(0.);
        ctrl.fatigue = (ctrl.fatigue - dt).max(0.);
        w.progress.rested=(w.progress.rested-dt).max(0.);
        if ctrl.fatigue <= 0. && !ctrl.guarding {
            ctrl.stamina = (ctrl.stamina + dt * if w.progress.rested>0.{34.+w.progress.comfort as f32}else{26.}).min(100.)
        }
        let gain = logging::advance(dt);
        let seeds = logging::take_seeds();
        if gain > 0 || seeds > 0 {
            w.timber = w.timber.saturating_add(gain);
            w.bag.seeds += seeds;
            w.camp.meals[2] += 2;
            w.camp.meals[3] += 1;
            w.save_at = Some(self.clock + 0.45);
        }
        husbandry::tick(dt);
        w.bag.clock(dt, self.cam);
        if w.progress.deliveries(self.cam, w.bag.day) && w.save_at.is_none() {
            w.save_at = Some(self.clock + 0.45);
        }
        let hp = w.herd.hp;
        let ready = w.camp.advance(dt, self.cam.rain, &w.bag);
        w.garden.advance_scaled(
            dt,
            self.cam.rain,
            self.cam.sky.hour,
            weather::DAYS[self.cam.sky.day_length as usize] as f32 * 2.5,
        );
        if let Some(id) = w.herd.garden_tick(
            dt,
            self.cam,
            w.bag.sitting.is_some(),
            &w.garden.crops,
            &w.garden.fences,
        ) {
            w.garden.raid(id);
            w.save_at = Some(self.clock + 0.25);
            self.notice = "A boar raided a bed. Protect crops with a hoop or wattle.".into();
            self.expiry = self.clock + 3.;
        }
        if w.herd.warning_call() {
            w.sound = 10;
        }
        let play = !self.book.current.drift && !w.sea.sailing() && w.bag.sitting.is_none();
        let raid = garrison::tick(dt, self.cam, w.open && w.tool == 41, play);
        let sting = spider::tick(dt, self.cam, w.open && w.tool == 41, play);
        let bite = quarry::tick(dt, self.cam);
        if play {
            if raid.call != 0 {
                w.sound = raid.call;
            }
            if sting.call != 0 {
                w.sound = sting.call;
            }
            w.herd.hp = w.herd.hp.saturating_sub(
                sting
                    .damage
                    .saturating_add(bite)
                    .saturating_add(raid.damage),
            );
        }
        let pinch = salvage::tick(dt, self.cam);
        w.herd.hp = w.herd.hp.saturating_sub(pinch);
        let pass = roost::tick(
            dt,
            self.cam,
            w.open && w.tool == 41,
            !self.book.current.drift && w.bag.sitting.is_none(),
        );
        if pass.call != 0 {
            w.sound = pass.call;
        }
        w.herd.hp = w.herd.hp.saturating_sub(pass.damage);
        // A well-timed sidestep can leave the strike volume completely.
        // Give it the same counter as an evaded hit, once per roll.
        if w.herd.hp == hp
            && ctrl.counter <= 0.
            && (0.30..0.55).contains(&ctrl.rolling)
            && w.open
            && w.tool == 36
            && ctrl.lock.is_some_and(|id| match ctrl.kind {
                tactics::Kind::Sentry => pass.near,
                tactics::Kind::Crab => salvage::near_snap(id, self.cam),
                tactics::Kind::Guard => garrison::near_pass(id, self.cam),
                tactics::Kind::Spider => spider::near_pass(id, self.cam),
                tactics::Kind::Wild => quarry::near_snap(id, self.cam),
                _ => w.herd.near_pass(id, self.cam),
            })
        {
            ctrl.counter = ctrl.rolling + 1.;
            w.sound = 11;
        }
        let mut defended=false;
        if w.herd.hp<hp && ctrl.iframe<=0. && ctrl.rolling<=0. && w.tool==36 && w.open && self.cam.motion.foot {
            let from=if raid.damage>0 {garrison::threat(self.cam)}
                     else if sting.damage>0 {spider::threat(self.cam)}else{w.herd.threat(self.cam)};
            let front=from.is_some_and(|q|(q-self.cam.eye).with_y(0.).normalize_or_zero().dot(self.cam.dir().with_y(0.).normalize_or_zero())>0.29);
            if raid.damage>0 && (0.30..0.53).contains(&ctrl.parry) && garrison::parry(self.cam) {
                w.herd.hp=hp;ctrl.counter=1.15;ctrl.parry=0.;ctrl.stop=0.084;w.sound=11;
            }else if let Some(chip)=ctrl.defend(hp-w.herd.hp,w.arms.reduction()+gem_guard,front){
                w.herd.hp=hp.saturating_sub(chip);w.sound=11;defended=true;
            }
        }
        if w.herd.hp < hp && !defended {
            if ctrl.avoided() {
                if w.tool != 36 || !w.open {
                    ctrl.counter = 0.
                } else if ctrl.counter > 0. {
                    w.sound = 11;
                }
                w.herd.hp = hp
            } else if ctrl.iframe > 0. {
                w.herd.hp = hp;
            } else {
                ctrl.flash = 1.;
                ctrl.chain=0;ctrl.chain_left=0.;ctrl.cancel();
                ctrl.rolling = 0.;
                w.actor.flinch();
                if w.garden.guard {
                    w.herd.hp = (w.herd.hp + 3).min(hp.saturating_sub(1));
                }
                if w.camp.mantle {
                    w.herd.hp = hp.saturating_sub(((hp - w.herd.hp) * 7).div_ceil(10))
                }
                if w.progress.lined{w.herd.hp=hp.saturating_sub((hp-w.herd.hp).saturating_mul(4).div_ceil(5));}
                if w.open&&w.tool==36&&raid.damage>0&&garrison::threat(self.cam).is_some_and(|q|(q-self.cam.eye).normalize_or_zero().dot(self.cam.dir())>0.18){
                    w.herd.hp=(w.herd.hp+w.arms.reduction()).min(hp.saturating_sub(1));
                }
                let ward = w.brew.guard() + if w.open && w.tool==36 {gem_guard}else{0};
                w.herd.hp=w.herd.hp.saturating_add(ward).min(hp.saturating_sub(1));
                ctrl.harm = hp.saturating_sub(w.herd.hp);
                ctrl.stagger = if ctrl.harm >= 20 { 0.36 } else { 0.24 };
                ctrl.iframe = 0.54;
                ctrl.hurt = 0.82;
                ctrl.stop = if ctrl.harm >= 20 { 0.073 } else { 0.045 };
                let from = (raid.damage > 0)
                    .then(|| garrison::threat(self.cam))
                    .flatten()
                    .or_else(|| spider::threat(self.cam))
                    .or_else(|| w.herd.threat(self.cam))
                    .or(ctrl.aim);
                let away = from
                    .map_or(-self.cam.dir(), |p| self.cam.eye - p)
                    .with_y(0.)
                    .normalize_or_zero();
                ctrl.push = away * (4.20 + 0.16 * ctrl.harm as f32).min(11.);
                w.sound = 16;
            }
        }
        if w.herd.hp==0 {
            self.begin_death();
            return
        }
        if (hp != w.herd.hp || ready) && w.save_at.is_none() {
            w.save_at = Some(self.clock + 0.5)
        }
        ctrl.follow_lock(&w.herd, &mut self.cam, dt);
        if ready {
            self.tell("Food is ready to collect".into())
        } else if gain > 0 {
            self.tell(format!("Falling timber   +{gain} logs"))
        }
    }
    pub(super) fn begin_death(&mut self) {
        let w = &mut self.workshop;
        w.herd.hp=0;
        w.fall(self.cam);
        w.save_at=Some(self.clock+0.01);
        self.vel=Vec3::ZERO;
        self.keys.clear();
        self.pad.release();
        self.desk.sheet=None;
        self.book.current.drift=false;
    }
}

#[cfg(test)]
mod rhythm {
    use super::*;
    #[test]
    fn early_evade_opens_a_single_discounted_finisher() {
        let mut a = Controls::default();
        assert!(!a.avoided());
        a.rolling = 0.21;
        assert!(a.avoided());
        assert_eq!(a.blade_cost(), (0, 15.));
        a.rolling = 0.47;
        assert!(a.avoided());
        a.advance(0.48);
        assert_eq!(a.blade_cost(), (2, 8.));
        a.advance(1.);
        assert_eq!(a.blade_cost(), (0, 15.));
    }
    #[test]
    fn blade_has_one_contact_per_swing_and_stagger_cancels() {
        for impact in [0.196, 0.22, 0.23, 0.32] {
            for dt in [0.005, 0.016, 0.046, 0.099] {
                let mut a = Controls {
                    impact,
                    attack: 0.6,
                    ..Default::default()
                };
                assert_eq!((0..160).filter(|_| a.advance(dt)).count(), 1);
                a.impact = impact;
                a.queued = true;
                a.cancel();
                assert!(!a.advance(0.5) && !a.queued);
            }
        }
    }
}
