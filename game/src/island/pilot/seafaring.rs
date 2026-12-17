//! Set sail from a built pier or launch from shore. Cargo belongs to a hull ID.
//! Camera, weather and world time continue to use the world's normal clock.
use super::*;
use serde_json::{json, Value};
pub(super) mod freight;
mod helm;
mod logbook;
pub(super) const TOOLS: [usize; 6] = [0, 1, 34, 35, 36, 41];
#[rustfmt::skip]
const TABLE:[(&str,[u32;4],&str);46]=[
    ("Beach slip",[3,0,0,0],"Start on a shallow bank. Save two logs when building a hull nearby."),
    ("Keel blocks",[3,1,0,0],"Prop up a keel. Nearby boat plans cost one less log."),
    ("Boat cradle",[4,0,2,0],"A braced stand for hull work. Save two logs on a nearby hull."),
    ("Plank bender",[3,2,0,0],"Shape hull boards over steam. A nearby hull costs one less log."),
    ("Sail loft",[5,0,3,0],"Work beside the loft to save two palm fibres on a new boat."),
    ("Oar rack",[2,0,0,0],"Keep oars by the launch. Save one log on a nearby paddle boat."),
    ("Boat repair frame",[3,1,1,0],"Brace the ribs. Nearby hull work uses one less log."),
    ("Outrigger canoe",[6,0,0,0],"Light and easy to launch. Aim just offshore. Best for shallow reefs."),
    ("Fishing punt",[7,0,1,0],"Work the shallows. Slow down, then cast beyond the bow."),
    ("Lagoon skiff",[9,0,3,0],"A light sailboat for sheltered water and trips between beaches."),
    ("Freight hull",[14,0,3,1],"Carry more supplies. Check the loaded draft before leaving the dock."),
    ("Reef cutter",[16,0,5,2],"Fast under sail. Watch the wind and leave room to turn."),
    ("Tide stair",[3,1,0,0],"Rotate so the lower steps face the water."),
    ("Swim ladder",[2,0,1,0],"Place along an edge where swimmers can climb out."),
    ("Floating finger",[3,0,2,0],"Extend the pier alongside a boat. Check clearance at low water."),
    ("Slipway ramp",[4,0,0,0],"Face the ramp down the bank towards the sea."),
    ("Bow post",[2,0,0,0],"Tie a nearby bow to hold the boat alongside the pier."),
    ("Deck cleat",[1,0,1,0],"Place on a dock. Slow down alongside it and tie up."),
    ("Spring line",[1,0,2,0],"Give a moored boat a spring line along the dock."),
    ("Coir fender",[1,0,2,0],"Hang a coir pad between the quay and hull."),
    ("Loading boom",[4,0,1,1],"Load supplies near the boom in batches of five."),
    ("Quay winch",[3,0,1,1],"Transfer up to ten supplies per lift near a winch."),
    ("Gangway",[3,0,1,0],"Span an opening between two parts of the harbor."),
    ("Bridge float",[4,0,1,0],"Add a floating section beside the water."),
    ("Reef buoy",[1,0,1,0],"Mark safe water off a reef. Cycle the helm bearing to this marker."),
    ("Channel pole",[1,0,0,0],"Mark a channel. Use a pair of poles to frame the approach."),
    ("Bell float",[2,0,1,0],"Mark a shoal or the edge of an anchorage."),
    ("Windsock",[2,0,1,0],"Read the wind from the quay before setting out."),
    ("Tide staff",[1,0,0,0],"Check the waterline against the marks."),
    ("Warning pennant",[1,0,1,0],"Mark a hazard beside a channel."),
    ("Signal mirror",[1,0,0,1],"Catch the light at the harbor entrance."),
    ("Fog bell",[2,1,0,1],"Mark the quay in poor visibility."),
    ("Beacon basket",[2,1,0,0],"Give the last turn into port a warm signal."),
    ("Beacon tower",[4,2,1,0],"Build a high landmark for the approach from sea."),
    ("Chart desk",[2,0,1,0],"Use the chart desk to check routes and bearings."),
    ("Route sign",[1,0,0,0],"Point toward an approach by rotating the sign."),
    ("Basket pot",[1,0,1,0],"Set a woven trap in the shallows."),
    ("Shallow corral",[3,0,1,0],"Set a fish corral near shore."),
    ("Lift net",[2,0,2,0],"Haul up a submerged net."),
    ("Line frame",[2,0,0,0],"Fish from a fixed line."),
    ("Bait box",[1,0,0,0],"Prepare bait for the next cast."),
    ("Shellfish string",[1,0,1,0],"Hang a shellfish string."),
    ("Kelp rope",[1,0,1,0],"Grow kelp on a rope."),
    ("Reef nursery",[2,0,1,0],"Shelter a young reef."),
    ("Rope drying rail",[2,0,0,0],"Dry nets and coir."),
    ("Sorting bench",[2,1,0,0],"Sort the catch on shore."),
];
pub(in crate::island) fn name(k: usize) -> &'static str {
    if k>=300{return settlement::name(k)}
    TABLE[k - 254].0
}
pub(in crate::island) fn help(k: usize) -> &'static str {
    if k>=300{return settlement::help(k)}
    if k >= 290 {
        fishery::help(k)
    } else {
        TABLE[k - 254].2
    }
}
pub(in crate::island) fn price(k: usize) -> [u32; 4] {
    if k>=furnish::END{return [0;4]}
    if k>=furnish::FIRST{return furnish::spec(k).cost}
    if k>=300{return settlement::price(k)}
    TABLE[k - 254].1
}
pub(in crate::island) fn bill(cost: [u32; 4]) -> String {
    let labels = ["log", "stone", "fibre", "iron"];
    cost.iter()
        .enumerate()
        .filter(|(_, n)| **n > 0)
        .map(|(i, n)| {
            format!(
                "{n} {}{}",
                labels[i],
                if i == 0 && *n > 1 { "s" } else { "" }
            )
        })
        .collect::<Vec<_>>()
        .join(" + ")
}
pub(super) fn price_here(k: usize, eye: Vec3) -> [u32; 4] {
    let mut cost = price(k);
    if (261..=265).contains(&k) {
        let near = |n| harbor::nearest(eye, n, 6.).is_some();
        let discount = if near(254) || near(256) {
            2
        } else if near(255) || near(257) || near(260) || (k < 263 && near(259)) {
            1
        } else {
            0
        };
        cost[0] -= discount;
        if near(258) {
            cost[2] = cost[2].saturating_sub(2)
        }
    }
    cost
}
#[derive(Default)]
pub(super) struct Sea {
    pub fleet: voyage::Fleet,
    pub trial: Option<u64>,
    pub selected: Option<u64>,
    pub destination: Option<Vec3>,
    pub outbound: Option<Vec3>,
    pub origin: Option<Vec3>,
    log: logbook::Logbook,
    pub look: Vec2,
    pub message_time: f32,
}
fn decode_pos(q: &Value) -> Option<Vec3> {
    let a: [f32; 3] = serde_json::from_value(q.clone()).ok()?;
    let p = Vec3::from_array(a);
    (p.is_finite() && p.abs().max_element() < 5000.).then_some(p)
}
impl Sea {
    pub fn load(v: &Value) -> Self {
        harbor::load(&v["harbor"]);
        fishery::load(&v["fishery"]);
        let mut fleet = voyage::Fleet::load(&v["fleet"]);
        let mut seen = Vec::new();
        for b in &mut fleet.boats {
            if let Some(k) = b.tool {
                if !TOOLS.contains(&k) || seen.contains(&k) {
                    b.tool = None
                } else {
                    seen.push(k)
                }
            }
        }
        Self {
            fleet,
            trial: v["trial"].as_u64(),
            selected: v["selected"].as_u64(),
            destination: decode_pos(&v["to"]),
            outbound: decode_pos(&v["end"]),
            origin: decode_pos(&v["start"]),
            log: logbook::Logbook::decode(&v["log"]),
            ..Default::default()
        }
    }
    pub fn save(&self) -> Value {
        let pos = |p: Option<Vec3>| p.map(|a| a.to_array());
        json!({"fleet":self.fleet.save(),"harbor":harbor::save(),"fishery":fishery::save(),"trial":self.trial,"selected":self.selected,"start":pos(self.origin),"end":pos(self.outbound),"to":pos(self.destination),"log":self.log.encode()})
    }
    pub fn cutter_course(&self) -> Option<(Vec3, &'static str)> {
        let b = self.helm()?;
        if self.trial != Some(b.id) {
            return None;
        }
        let start = self.origin?;
        let end = self.outbound?;
        if b.p.distance(end) <= 9. || (b.p.distance(start) > 9. && self.destination == Some(end)) {
            Some((start, "Plot return to launch"))
        } else {
            Some((end, "Plot course to far shore"))
        }
    }
    pub fn sailing(&self) -> bool {
        self.fleet.helm.is_some()
    }
    pub fn helm(&self) -> Option<&voyage::Boat> {
        self.fleet.helm.and_then(|id| self.fleet.get(id))
    }
    pub fn holder(&self, k: usize) -> Option<&voyage::Boat> {
        self.fleet.boats.iter().find(|b| b.tool == Some(k))
    }
    pub fn vessel(&self) -> Option<&voyage::Boat> {
        self.helm()
            .or_else(|| self.selected.and_then(|id| self.fleet.get(id)))
            .or_else(|| self.fleet.boats.last())
    }
    pub fn alongside(&self, p: Vec3) -> Option<u64> {
        self.fleet.helm.or_else(|| self.fleet.nearest(p))
    }
    pub fn tied(&self, s: harbor::Site) -> bool {
        self.fleet
            .boats
            .iter()
            .any(|b| b.moor.is_some_and(|p| harbor::tied_site(p, s)))
    }
}
impl workshop::Workshop {
    fn marine_resources(&self) -> [u32; 4] {
        [
            self.timber,
            self.bag.stone,
            self.camp.meals[2],
            self.bag.ingots,
        ]
    }
    pub(super) fn payable(&self, cost: [u32; 4]) -> Result<(), String> {
        for (i, n) in self.marine_resources().into_iter().enumerate() {
            if n < cost[i] {
                return Err(format!(
                    "Need {} more {}",
                    cost[i] - n,
                    ["logs", "stone", "fibre", "iron"][i]
                ));
            }
        }
        Ok(())
    }
    pub(super) fn pay_marine(&mut self, cost: [u32; 4], refund: bool) {
        for (n, q) in [
            &mut self.timber,
            &mut self.bag.stone,
            &mut self.camp.meals[2],
            &mut self.bag.ingots,
        ]
        .into_iter()
        .zip(cost)
        {
            *n = if refund { n.saturating_add(q) } else { *n - q };
        }
    }
    fn marine_check(&self, s: harbor::Site, error: Option<&str>) -> Result<(), String> {
        if let Some(m) = error {
            return Err(m.into());
        }
        if self.bag.protects(s.p, 0.54)
            || self.camp.protected(s.p, 0.54)
            || garden::protects(s.p, 0.44)
            || routes::protects(s.p, 0.34)
        {
            return Err("Leave space beside the settlement".into());
        }
        self.payable(price(s.k))
    }
    pub(super) fn marine_preview(&mut self, c: Camera) -> String {
        let k = self.tool;
        if (261..=265).contains(&k) {
            let (b, res) = self.sea.fleet.preview(c, k, self.turn);
            b.draw(&mut self.ghost, c);
            let cost = price_here(k, c.eye);
            let ok = res.map_err(str::to_owned).and_then(|_| self.payable(cost));
            camp::color(&mut self.ghost, ok.is_ok());
            return format!(
                "Draft {:.2} m    /    {}",
                b.draft(),
                ok.err().unwrap_or_else(|| "Launch".into())
            );
        }
        let (s, err) = harbor::plan(c, k, self.turn, self.snap);
        s.draw(&mut self.ghost, c);
        let result = self.marine_check(s, err);
        camp::color(&mut self.ghost, result.is_ok());
        result.err().unwrap_or_else(|| "Place".into())
    }
    pub(super) fn marine_build(&mut self, c: Camera) -> Result<String, String> {
        let k = self.tool;
        let cost = price_here(k, c.eye);
        let note = if (261..=265).contains(&k) {
            let (b, res) = self.sea.fleet.preview(c, k, self.turn);
            res?;
            self.payable(cost)?;
            let id = self.sea.fleet.launch(b, c)?;
            self.sea.selected = Some(id);
            self.open = false;
            format!("{} launched    /    Interact to board", name(k))
        } else {
            let (s, err) = harbor::plan(c, k, self.turn, self.snap);
            self.marine_check(s, err)?;
            harbor::place(s)?;
            format!("Placed {}", name(k))
        };
        self.pay_marine(cost, false);
        self.sound = 7;
        self.bag.invalidate();
        Ok(note)
    }
    pub(super) fn marine_remove(&mut self, s: harbor::Site) -> Result<String, String> {
        if self.sea.tied(s) {
            return Err("Cast off before removing this mooring".into());
        }
        harbor::remove(s)?;
        self.pay_marine(price(s.k), true);
        self.sound = 8;
        Ok(format!("Recovered {}", bill(price(s.k))))
    }
    pub(super) fn fish(&mut self, c: Camera, k: usize, p: Vec3) -> String {
        let mut stock = self.stock();
        match fishery::use_at(k, p, c, &mut stock, &mut self.tides) {
            Err(e) => e.into(),
            Ok(v) => {
                let fish=stock[6].saturating_sub(self.herd.meat);
                self.arms.goods[6]+=fish;
                self.apply_stock(stock);
                self.sound = 9;
                if fish>0{format!("{v}    +{fish} swim bladder")}else{v}
            }
        }
    }
}
