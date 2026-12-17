//! Relative stick motion, target selection and keeping the player's body on the correct side of a contact.
use super::*;
use survival::Controls as Combat;
use wildlife::colonies::roost;
use workshop::Workshop;

#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    #[default]
    Boar,
    Crab,
    Sentry,
    Spider,
    Guard,
    Wild,
}
use Kind::*;
const ACQUIRE: f32 = 7.0;
const RETAIN: f32 = 9.0;
fn within_range(delta: Vec3, following: bool) -> bool {
    let m = if following { RETAIN } else { ACQUIRE };
    delta.length_squared() <= m * m
}
type Mark = (Vec3, f32, bool);

impl Kind {
    pub fn track(self, w: &foragers::Herd, id: u64, c: Camera) -> Option<Mark> {
        match self {
            Boar => w.tracked(id, c),
            Crab => salvage::tracked(id, c),
            Sentry => roost::tracked(id, c),
            Guard => garrison::tracked(id, c),
            Spider => spider::tracked(id, c),
            Wild => quarry::tracked(id, c),
        }
    }
    pub fn label(self, id: u64) -> &'static str {
        match self {
            Boar => "Shore boar",
            Crab => "Crab",
            Sentry => roost::title(),
            Guard => garrison::name(id),
            Spider => "Venomfang",
            Wild => quarry::name(id),
        }
    }
    pub fn alert(self, id: u64) -> &'static str {
        match self {
            Sentry => "Dive!",
            Crab => "Pinch!",
            Guard => garrison::alert(id),
            Spider => spider::alert(id),
            _ => "Rush!",
        }
    }
}
impl Combat {
    pub fn focus(&self) -> Option<Vec3> {
        self.lock.and(self.aim)
    }
    pub fn facing(&self, c: Camera) -> Vec3 {
        self.focus()
            .and_then(|p| (p - c.eye).with_y(0.).try_normalize())
            .unwrap_or(vec3(c.yaw.sin(), 0., -c.yaw.cos()))
    }
    // A short dive tap needs to clear the trough of the next wave. Down
    // remains continuous when held, and an explicit rise interrupts at once.
    pub fn dive(&mut self, c: &Camera, z: &mut f32, dt: f32) {
        if c.motion.foot || *z > 0.05 {
            self.dive_left = 0.;
        } else if *z < -0.12 && c.float {
            self.dive_left = 0.42;
        }
        if self.dive_left > 0. {
            *z = -1.;
            self.dive_left = (self.dive_left - dt).max(0.);
        }
    }
    pub fn travel_step(&self, c: Camera, v: Vec3, axis: Vec2, dt: f32) -> Vec3 {
        let raw = v * dt;
        let Some(p) = self.focus() else { return raw };
        if self.rolling > 0. || self.lost > 0. {
            return raw;
        }
        let h = (p - c.eye).with_y(0.);
        let r = h.length();
        if r < 0.08 {
            return raw;
        }
        let f = h / r;
        let t = f.cross(Vec3::Y);
        // Remove the inward component from the previous tangent. Radial
        // stick input and weapon lunges still close the distance normally.
        let amount = raw.dot(t);
        let turn = (amount / r).clamp(-0.49, 0.49);
        let (sn, cs) = turn.sin_cos();
        let radial = if axis.y.abs() < 0.035 && self.attack_motion().1 < 0.01 {
            0.
        } else {
            raw.dot(f)
        };
        let new_r = (r - radial).max(r.min(0.48));
        (f * (r - new_r * cs) + t * (new_r * sn)).with_y(raw.y)
    }
    pub fn turn_after_step(&self, c: &mut Camera, old: Vec3) {
        if let Some(p) = self.focus() {
            let h = (p - old).with_y(0.);
            let k = (p - c.eye).with_y(0.);
            if h.length_squared() > 0.04 && k.length_squared() > 0.04 {
                let a = h.x.atan2(-h.z);
                let b = k.x.atan2(-k.z);
                let turn = b - a;
                c.yaw += turn.sin().atan2(turn.cos()).clamp(-0.40, 0.40);
            }
        }
    }
    pub fn follow_lock(&mut self, w: &foragers::Herd, c: &mut Camera, dt: f32) {
        let Some(id) = self.lock else {
            self.aim = None;
            return;
        };
        if let Some((p, _, _)) = self.kind.track(w, id, *c) {
            if !within_range(p - c.eye, true) {
                self.release();
                return;
            }
            self.lost = 0.;
            self.aim = Some(p);
            let offset = p - c.eye;
            let h = offset.with_y(0.).length();
            let t = 1. - (-14. * dt).exp();
            if h > 0.10 {
                let a = offset.x.atan2(-offset.z) - c.yaw;
                c.yaw += a.sin().atan2(a.cos()) * t;
            }
            c.pitch += (offset.y.atan2(h).clamp(-1.35, 1.35) - c.pitch) * t;
        } else {
            self.lost += dt;
            if self.lost > 0.19 {
                self.release()
            }
        }
    }
    pub fn release(&mut self) {
        self.lock = None;
        self.aim = None;
        self.lost = 0.;
    }
}

// Only enumerate on a switch edge. A best-per-species ray query can hide a
// second enemy behind the score of the current one even when both are visible.
fn switch_cost(delta:Vec3, forward:Vec3, dir:f32) -> Option<f32> {
    if !within_range(delta,false) { return None; }
    let unit=delta.try_normalize()?;
    let side=dir*unit.dot(forward.cross(Vec3::Y));
    let front=unit.dot(forward);
    if side<0.012 || front < -0.04 {return None}
    Some(side.atan2(front) + 0.035 * delta.length() + 0.14 * unit.y.abs())
}
impl Workshop {
    fn adjacent(&self,c:Camera,dir:f32)->Option<(Kind,u64,Vec3)> {
        let forward=self.controls.facing(c);
        let mut pool=Vec::new();
        let mut add=|kind,id,pos| {
            if self.controls.kind==kind && self.controls.lock==Some(id) {return}
            if let Some(cost)=switch_cost(pos-c.eye,forward,dir) {
                pool.push((cost,kind,id));
            }
        };
        self.herd.lock_candidates(|id,p|add(Boar,id,p));
        salvage::lock_candidates(|id,p|add(Crab,id,p));
        garrison::lock_candidates(|id,p|add(Guard,id,p));
        spider::lock_candidates(|id,p|add(Spider,id,p));
        quarry::lock_candidates(c.eye,|id,p|add(Wild,id,p));
        if let Some(id)=roost::acquire(c) {
            if let Some((p,_,_))=Sentry.track(&self.herd,id,c) {add(Sentry,id,p)}
        }
        pool.sort_by(|a,b|a.0.total_cmp(&b.0));
        pool.into_iter().find_map(|(_,kind,id)| {
            let (p,hp,_)=kind.track(&self.herd,id,c)?;
            (hp>0. && within_range(p-c.eye,false)).then_some((kind,id,p))
        })
    }
    fn pick(&self, c: Camera, dir: f32) -> Option<(Kind, u64, Vec3)> {
        if dir!=0. {return self.adjacent(c,dir)}
        let mut best = None;
        let mut score = f32::NEG_INFINITY;
        let aim=c;
        for (kind, id) in [
            (Boar, self.herd.acquire(aim)),
            (Crab, salvage::acquire(aim)),
            (Sentry, roost::acquire(aim)),
            (Guard, garrison::acquire(aim)),
            (Spider, spider::acquire(aim)),
            (Wild, quarry::acquire(aim)),
        ] {
            let Some(id) = id else { continue };
            if self.controls.lock == Some(id) && kind == self.controls.kind {
                continue;
            }
            let Some((p, _, warning)) = kind.track(&self.herd, id, c) else {
                continue;
            };
            let d = p - c.eye;
            if !within_range(d, false) {
                continue;
            }
            let n = d.normalize_or_zero();
            let s = n.dot(c.dir()) * 11. - d.length() * 0.34
                + if warning {
                    2.6
                } else if kind == Sentry {
                    1.2
                } else {
                    0.
                };
            if s > score {
                best = Some((kind, id, p));
                score = s
            }
        }
        best
    }
}
impl Pilot {
    pub(super) fn find_vault(&mut self){
        if self.workshop.sea.sailing(){self.tell("Disembark before visiting a vault".into());return;}
        for &site in terrain::sites().iter(){
            let c=garrison::sites::visit(self.cam,climbing::approach(site),climbing::treasure(site));
            if walking::valid(c){
                self.workshop.controls.release();
                self.workshop.controls.cancel();
                self.workshop.bag.sitting=None;
                self.travel(c);
                self.workshop.camp.first=false;
                self.tell("Hold LB or left Ctrl toward the wall. Jump lunges. Rest on gold.".into());
                return;
            }
        }
        self.tell("No accessible temple in this world".into());
    }
    pub(super) fn find_trader(&mut self){
        if self.workshop.sea.sailing(){return}
        if let Some((c,k))=garrison::sites::next_vendor(self.cam){
            self.travel(c);
            self.workshop.controls=Default::default();
            self.workshop.bag.sitting=None;
            self.workshop.open=true;
            let hint=if crate::island::borough::life::night(){"Opens at 06:00"}else{"X or E to talk"};
            let owner=borough::life::nearby(c.eye).map_or(garrison::sites::TRADERS[k],|t|borough::owner(t.id,t.role));
            self.tell(format!("{owner}    /    {hint}"))
        }else{self.tell("No suitable homes in this world".into())}
    }
    pub(super) fn find_vein(&mut self){
        if self.workshop.sea.sailing(){return}
        let p=&mut self.workshop.progress;
        p.seed();
        for _ in 0..p.veins.len()*3 {
            let kind=[0,1,2][p.next%3];let cursor=p.next/3;
            p.next+=1;
            let mut seams=p.veins.iter().filter(|v|v.kind==kind&&v.left>0&&terrain::floor(v.p.x,v.p.z)<=v.p.y+0.27).cycle();
            let Some(v)=seams.nth(cursor%p.veins.len().max(1))else{continue};
            for j in 0..12{
                let a=j as f32*0.5236;
                let mut feet=v.p+glam::vec3(a.cos(),0.,a.sin())*1.81;
                feet.y=terrain::rock_top(feet.x,feet.z);
                let c=garrison::sites::visit(self.cam,feet,v.p);
                if walking::valid(c)&&(feet.y-v.p.y).abs()<0.89&&p.focus(c).is_some(){
                    self.travel(c);
                    self.workshop.controls=Default::default();self.workshop.open=true;
                    self.workshop.choose(34,c);self.workshop.bag.sitting=None;
                    self.tell(format!("{}   /   Strike with pick. Dig for deeper ore.",workshop::progress::ORES[kind]));
                    return
                }
            }
        }
        self.tell("No exposed ore in walking range".into())
    }
    pub(super) fn find_fort(&mut self) {
        if self.workshop.sea.sailing() {
            return;
        }
        if let Some((c, label)) = garrison::sites::tour(self.cam) {
            self.workshop.controls.release();
            self.workshop.controls.cancel();
            self.workshop.bag.sitting = None;
            self.travel(c);
            if self.workshop.sea.holder(36).is_none() {
                self.workshop.open = true;
                self.workshop.choose(36, c)
            }
            self.workshop.camp.first = false;
            self.tell(format!(
                "{label}    /    View + Left or Shift+G for next site"
            ));
        } else {
            self.tell("No open outpost approach on this island".into())
        }
    }
    pub(super) fn find_hunter(&mut self) {
        if self.workshop.sea.sailing() {
            return;
        }
        if let Some(c) = spider::focus(self.cam) {
            self.workshop.controls.release();
            self.workshop.bag.sitting = None;
            self.workshop.controls.cancel();
            self.travel(c);
            if self.workshop.sea.holder(36).is_none() {
                self.workshop.open = true;
                self.workshop.choose(36, c);
            }
            self.workshop.camp.first = false;
            self.tell("Venomfang    /    Click RS or press L to lock on".into());
        } else {
            self.tell("No clear approach to a living spider right now".into())
        }
    }
    pub(super) fn switch_target(&mut self, dir: f32) {
        let w = &mut self.workshop;
        if w.sea.holder(36).is_some() {
            self.tell("Retrieve your machete from the boat".into());
            return;
        }
        if let Some((kind, id, p)) = w.pick(self.cam, dir) {
            w.controls.kind = kind;
            w.controls.lock = Some(id);
            w.controls.aim = Some(p);
            w.controls.lost = 0.;
            w.bag.sitting = None;
            w.open = true;
            if w.tool != 36 {
                w.choose(36, self.cam)
            }
            self.book.current.drift = false;
            self.hud = true;
            self.tell(format!(
                "{}    /    Flick RS left / right to switch     RS or L to release",
                kind.label(id)
            ))
        } else if dir == 0. {
            self.tell("Face a visible animal within 7 m".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flick_prefers_the_adjacent_visible_side_and_respects_depth() {
        let right=|p|switch_cost(p,-Vec3::Z,1.);
        assert!(right(vec3(1.,0.,-3.)).unwrap()<right(vec3(3.,0.,-2.)).unwrap());
        assert!(right(vec3(-1.,0.,-3.)).is_none());
        assert!(right(vec3(1.,0.,3.)).is_none());
        assert!(right(vec3(1.,7.,-1.)).is_none());
        assert!(switch_cost(vec3(-1.,0.,-3.),-Vec3::Z,-1.).is_some());
    }
    #[test]
    fn lock_limits_include_depth_and_allow_retreat() {
        for axis in [Vec3::X, Vec3::Y, -Vec3::Z] {
            assert!(within_range(axis * 7., false));
            assert!(!within_range(axis * 7.01, false));
            assert!(within_range(axis * 9., true));
            assert!(!within_range(axis * 9.01, true));
        }
        assert!(!within_range(vec3(5., 5., 0.), false));
        assert!(!within_range(Vec3::NAN, true));
    }
    #[test]
    fn lock_orbit_and_release() {
        for hz in [30, 60, 120] {
            let dt = 1. / hz as f32;
            let mut c = Camera::new();
            c.eye = vec3(0., 0., 2.5);
            c.yaw = 0.;
            let mut old = c;
            let mut w = Combat::default();
            w.lock = Some(8);
            w.aim = Some(Vec3::ZERO);
            let mut v = Vec3::ZERO;
            let mut last = Vec3::ZERO;
            let mut deviation = 0.0_f32;
            for _ in 0..hz * 6 {
                let prev = c.eye;
                v = v.lerp(w.facing(c).cross(Vec3::Y) * 3., 1. - (-9. * dt).exp());
                c.eye += w.travel_step(c, v, Vec2::X, dt);
                w.turn_after_step(&mut c, prev);
                deviation = deviation.max((c.eye.length() - 2.5).abs());
                assert!(c.eye.normalize().dot(vec3(c.yaw.sin(), 0., -c.yaw.cos())) < -0.9999);
                let turn = (-old.eye.x).atan2(old.eye.z) - old.yaw;
                old.yaw += turn.sin().atan2(turn.cos()) * (1. - (-11. * dt).exp());
                last = last.lerp(
                    vec3(old.yaw.cos(), 0., old.yaw.sin()) * 3.,
                    1. - (-9. * dt).exp(),
                );
                old.eye += last * dt;
            }
            eprintln!(
                "ORBIT {hz}Hz max {deviation:.7} m camera-relative end drift {:.4} m",
                old.eye.length() - 2.5
            );
            assert!(deviation < 0.0001 && (old.eye.length() - 2.5) > 0.1);
            let forward = w.facing(c);
            assert!(w.travel_step(c, forward, Vec2::Y, dt).dot(forward) > 0.);
            w.release();
            assert_eq!(w.travel_step(c, forward, Vec2::X, dt), forward * dt);
        }
    }
    #[test]
    fn dive_aborts_on_ascent_or_land() {
        let mut w = Combat::default();
        let mut c = Camera::new();
        c.motion = Default::default();
        c.float = true;
        let mut z = -1.;
        w.dive(&c, &mut z, 0.03);
        z = 0.;
        c.float = false;
        w.dive(&c, &mut z, 0.03);
        assert_eq!(z, -1.);
        z = 1.;
        w.dive(&c, &mut z, 0.03);
        assert_eq!((z, w.dive_left), (1., 0.));
        c.motion.foot = true;
        c.float = true;
        z = -1.;
        w.dive(&c, &mut z, 0.03);
        assert_eq!(w.dive_left, 0.);
    }
}
