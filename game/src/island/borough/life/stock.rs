//! A house keeps its own stock, conversation and commission even when another
//! settlement has a resident in the same profession. Only visited houses save.
use super::{Trader, TRADERS};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub(in crate::island) const GOODS: [&str; 9] = [
    "Talk",
    "Sell 2 logs",
    "Sell 3 stones",
    "Sell 1 hide",
    "Sell 2 kelp",
    "Buy supplies",
    "Buy tonic",
    "Specialty",
    "Work order",
];

#[derive(Clone, Copy)]
pub(in crate::island) enum Cargo {
    Log,
    Grass,
    Coal,
    Meat,
    Seed,
    Stone,
    Herb,
    Resin,
    Fibre,
    Harvest,
    Loaf,
    Roast,
    Smoked,
    Arrow,
    Tea,
    Flower,
    Hide,
    Kelp,
    Shell,
    Rough,
}
use Cargo::*;
impl Cargo {
    fn label(self) -> &'static str {
        match self {
            Log => "wood",
            Grass => "grass seed",
            Coal => "charcoal",
            Meat => "raw meat",
            Seed => "tree seed",
            Stone => "stone",
            Herb => "bog myrtle",
            Resin => "resin",
            Fibre => "palm fibre",
            Harvest => "garden produce",
            Loaf => "bread (hearty meal)",
            Roast => "roast meat",
            Smoked => "smoked meat",
            Arrow => "arrows",
            Tea => "mana tea",
            Flower => "sunbloom",
            Hide => "hide",
            Kelp => "kelp",
            Shell => "shell",
            Rough => "rough crystal",
        }
    }
}
#[derive(Clone, Copy)]
pub(in crate::island) struct Bundle(pub Cargo, pub u32);
impl std::fmt::Display for Bundle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.1, self.0.label())
    }
}

pub(in crate::island) struct Trade {
    pub basic: Bundle,
    pub specialty: Bundle,
    pub input: Bundle,
    pub output: Bundle,
    pub chat: [&'static str; 3],
}
macro_rules! trade {
    ($a:ident $m:literal,$b:ident $n:literal,$c:ident $x:literal => $d:ident $y:literal,$p:expr,$q:expr,$r:expr) => {
        Trade {
            basic: Bundle($a, $m),
            specialty: Bundle($b, $n),
            input: Bundle($c, $x),
            output: Bundle($d, $y),
            chat: [$p, $q, $r],
        }
    };
}
// No finished equipment, boss drops or rare metals on sale.
pub(in crate::island) const TRADES: [Trade; TRADERS.len()] = [
    trade!(Log 1,Fibre 4,Kelp 3=>Fibre 6,
        "My last boat is a market stall now.","Rinse the salt out before twisting kelp.","The dragon took two boats. I kept the oars."),
    trade!(Grass 2,Herb 2,Flower 2=>Tea 2,
        "Leave the roots. I need another crop.","Bring sunbloom and I can brew you mana tea.","The leaves bruise if you pack them wet."),
    trade!(Coal 1,Arrow 12,Log 3=>Coal 5,
        "I can hear a cracked pick across the square.","Bring timber. My kiln runs overnight.","Find green seams on the lower slopes."),
    trade!(Meat 1,Roast 2,Meat 2=>Smoked 2,
        "The bed by the window gets the first sun.","My smokehouse runs through the night.","I keep a chair for the last boat in."),
    trade!(Seed 1,Grass 6,Kelp 3=>Seed 4,
        "I save the best seed for the first warm rain.","Kelp makes a good dressing for the beds.","Never trust a goat near a new hedge."),
    trade!(Stone 3,Arrow 14,Log 2=>Arrow 18,
        "Walk the cliff before you pick a fight.","Bring wood. I'll fletch arrows for the climb.","Mist wolves hunt after dusk."),
    trade!(Harvest 1,Loaf 1,Harvest 2=>Loaf 3,
        "The oven draws well on a north wind.","Bring two portions from the garden. Pick up three loaves tomorrow.","The watch always buys the burnt ends."),
    trade!(Herb 1,Tea 1,Herb 2=>Tea 2,
        "I can smell a spell before I see it.","Drink mana tea before you draw your staff.","I let myrtle steep until the second bell."),
    trade!(Flower 1,Tea 1,Shell 3=>Flower 4,
        "The shells say you'll spend money today.","Bring three shells. I'll trade you flowers.","My best customer is still looking for gold."),
    trade!(Grass 3,Hide 1,Grass 4=>Fibre 6,
        "That gate has teeth marks for a reason.","I braid the long grasses for reins.","Keep your fingers flat when feeding them."),
    trade!(Seed 1,Fibre 5,Grass 3=>Seed 4,
        "Every orchard here began as a wager.","We exchange dry grass seed for tree stock.","The sea wind takes the first row every year."),
    trade!(Flower 1,Herb 2,Flower 2=>Tea 2,
        "The bell calls the fleet home through fog.","The infirmary needs a little sunbloom.","Come before dusk. We close at ten."),
    trade!(Resin 1,Tea 1,Herb 3=>Tea 3,
        "The roof leaks over the choir again.","The sisters steep herbs while the town sleeps.","The dragon's heart still carries the storm."),
    trade!(Stone 3,Smoked 2,Hide 2=>Arrow 22,
        "The watch lost three bows to the last storm.","Hides for our guards, arrows for your pack.","The dragon nests above the paths."),
    trade!(Coal 1,Resin 3,Log 3=>Coal 5,
        "That key goes to a door we no longer have.","I keep the braziers burning all night.","Bring offcuts. The kiln takes any wood."),
    trade!(Arrow 5,Smoked 2,Log 3=>Arrow 24,
        "On clear days I can see the next island.","Spare timber? We split our own shafts.","Look uphill for the roost."),
    trade!(Stone 3,Rough 2,Shell 2=>Rough 3,
        "That wheel takes malachite. First socket needs a fish bone.", "Leave two shells. I will sort three rough crystals by dawn.", "Save blue for a staff. Gold goes in a shield."),
];

const CAP: [u8; 3] = [4, 2, 2];
#[derive(Clone, Copy, Default)]
pub(in crate::island) struct DayBook {
    pub day: u32,
    pub sold: [u8; 3],
    pub talk: usize,
    pub order: Option<(usize, u32)>,
    // One wholesale lot per receiving shop per day. This is separate from
    // the two specialties reserved for player purchases.
    pub delivery: Option<usize>,
    pub restocked: bool,
}
impl DayBook {
    pub fn left(self, i: usize) -> u8 {
        (CAP[i] + u8::from(i == 0 && self.delivery.is_some())).saturating_sub(self.sold[i])
    }
    pub fn due(self) -> bool {
        self.order.is_some_and(|(_, due)| self.day >= due)
    }
}

#[derive(Default)]
pub(in crate::island) struct Ledger(BTreeMap<u64, DayBook>);
impl Ledger {
    pub fn locator(&self, day: u32, eye: glam::Vec3) -> Option<String> {
        let count = self.0.values().filter(|b| b.order.is_some()).count();
        if count == 0 {
            return None;
        }
        let (role, ready, delta, id) = super::addresses()
            .into_iter()
            .filter_map(|(id, door)| {
                let (role, due) = self.0.get(&id)?.order?;
                Some((role, day >= due, (door - eye).with_y(0.), id))
            })
            .min_by(|a, b| {
                b.1.cmp(&a.1)
                    .then_with(|| a.2.length_squared().total_cmp(&b.2.length_squared()))
            })?;
        let (bearing, _) = crate::island::atlas::bearing(delta);
        let owner = super::super::owner(id, role).split_whitespace().next()?;
        let status = if ready { "Ready" } else { "Tomorrow" };
        let place = if delta.length() < 8. {
            "here".into()
        } else {
            format!("{:.0} m {bearing}", delta.length())
        };
        Some(format!(
            "Orders   {count}      {status}    {owner}     {place}"
        ))
    }
    pub fn pending(&self, id: u64) -> bool {
        self.0.get(&id).is_some_and(|b| b.order.is_some())
    }
    pub fn book(&self, t: Trader, day: u32, initial: usize) -> DayBook {
        let mut b = self.0.get(&t.id).copied().unwrap_or(DayBook {
            talk: initial % 3,
            ..Default::default()
        });
        if b.day != day && t.ready() {
            b.day = day;
            b.sold = [0; 3];
            b.delivery = None;
            b.restocked = false;
        }
        b
    }
    pub fn store(&mut self, id: u64, b: DayBook) {
        self.0.insert(id, b);
    }
    pub(super) fn receive(&mut self, buyer: Trader, seller: Trader, day: u32, talk: usize) -> bool {
        if !buyer.ready() || !seller.ready() || buyer.id == seller.id {
            return false;
        }
        let mut book = self.book(buyer, day, talk);
        if book.delivery.is_some() {
            return false;
        }
        book.delivery = Some(seller.role);
        self.store(buyer.id, book);
        true
    }
    // A completed batch can replace one sold loaf or bundle of arrows.
    // Never take the player's materials or finish a commissioned order.
    pub(super) fn replenish(&mut self, id: u64, day: u32) -> bool {
        let Some(b) = self.0.get_mut(&id) else {
            return false;
        };
        if day != b.day || b.restocked || b.sold[2] == 0 {
            return false;
        }
        b.sold[2] -= 1;
        b.restocked = true;
        true
    }
    // Keep the 45.1 shops array readable by older builds. An old reader
    // can ignore the separate receipt list without losing commissions.
    pub fn shipments(&self) -> Value {
        json!(self
            .0
            .iter()
            .filter(|(_, b)| b.delivery.is_some() || b.restocked)
            .map(|(&id, b)| (id, b.day, b.delivery, b.restocked))
            .collect::<Vec<_>>())
    }
    pub fn load_shipments(&mut self, data: &Value) {
        for item in data.as_array().into_iter().flatten().take(8192) {
            if let Ok((id, day, role, made)) =
                serde_json::from_value::<(u64, u32, Option<usize>, bool)>(item.clone())
            {
                if let Some(b) = self.0.get_mut(&id) {
                    if b.day == day {
                        b.delivery = role.filter(|&k| k < TRADES.len());
                        b.restocked = made;
                    }
                }
            }
        }
    }
    pub fn save(&self) -> Value {
        json!(self
            .0
            .iter()
            .map(|(&id, b)| (id, b.day, b.sold, b.talk, b.order))
            .collect::<Vec<_>>())
    }
    pub fn load(data: &Value) -> Self {
        let mut ledger = Self::default();
        type Row = (u64, u32, [u8; 3], usize, Option<(usize, u32)>);
        for item in data.as_array().into_iter().flatten().take(8192) {
            if let Ok((id, day, sold, talk, order)) = serde_json::from_value::<Row>(item.clone()) {
                ledger.store(
                    id,
                    DayBook {
                        day,
                        sold,
                        talk: talk % 3,
                        order: order.filter(|(k, _)| *k < TRADES.len()),
                        delivery: None,
                        restocked: false,
                    },
                );
            }
        }
        ledger
    }
}

pub(in crate::island) struct TraderInfo {
    pub title: &'static str,
    pub greeting: &'static str,
    pub rows: [String; 9],
    pub detail: String,
    pub status: String,
    pub order: String,
}
impl TraderInfo {
    pub fn new(t: Trader, b: DayBook, focus: usize) -> Self {
        let trade = &TRADES[t.role];
        let mut rows = GOODS.map(str::to_owned);
        rows[5] = format!("Buy {}   (4)", trade.basic);
        rows[6] = "Buy tonic   (6)".into();
        rows[7] = format!("Buy {}   (8)", trade.specialty);
        let order = match b.order {
            Some((k, _)) if b.due() => {
                rows[8] = "Collect order".into();
                format!("Ready to collect    {}", TRADES[k].output)
            }
            Some((k, _)) => {
                rows[8] = "Order in progress".into();
                format!("Ready tomorrow    {}", TRADES[k].output)
            }
            None => format!("Bring {} for {} tomorrow.", trade.input, trade.output),
        };
        let status = if !t.housed {
            "No bed. Production is suspended.".into()
        } else if !t.stock {
            "Workshop damaged. Only sales and talk.".into()
        } else {
            format!(
                "In stock    {} supplies    {} tonic    {} specialty",
                b.left(0),
                b.left(1),
                b.left(2)
            )
        };
        let detail = match focus {
            0 => match b.delivery {
                Some(role) => format!(
                    "Received {} from the {} today. One extra supply lot.",
                    TRADES[role].specialty,
                    super::TRADERS[role]
                        .split('/')
                        .last()
                        .unwrap_or("market")
                        .trim()
                ),
                None => "Ask about the island.".into(),
            },
            1 => "Two logs earn three coins.".into(),
            2 => "Three stones earn two coins.".into(),
            3 => "One hide earns five coins.".into(),
            4 => "Two kelp earn three coins.".into(),
            5 => format!("{} for four coins.", trade.basic),
            6 => "Drink a tonic to restore up to 12 health.".into(),
            7 => format!("{} for eight coins.", trade.specialty),
            _ => "Leave materials here. Return to this shop.".into(),
        };
        Self {
            title: super::super::owner(t.id, t.role),
            greeting: trade.chat[b.talk % 3],
            rows,
            detail,
            status,
            order,
        }
    }
}
