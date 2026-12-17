use super::*;

// First 12 slots are the ordinary camp inventory. Refined masonry and
// planting seeds are kept in their own stores in the live workshop.
const GOODS: [&str; 17] = [
    "logs",
    "stone",
    "grass seed",
    "tree seed",
    "coal",
    "iron",
    "raw meat",
    "hide",
    "roast",
    "smoked meat",
    "fibre",
    "resin",
    "basalt",
    "ashlar",
    "bricks",
    "fittings",
    "planting seeds",
];
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Bill(pub(super) [u32; 17]);
impl Design {
    pub(super) fn cost(&self) -> Bill {
        let mut bill = Bill::default();
        for part in &self.parts {
            let k = part.k;
            let a = &mut bill.0;
            if k >= 254 {
                let [wood, stone, fibre, iron] = if k >= 344 {
                    furnish::spec(k).cost
                } else {
                    seafaring::price(k)
                };
                a[0] += wood;
                a[1] += stone;
                a[10] += fibre;
                a[5] += iron;
            } else if k >= 205 {
                let [wood, stone, basalt, ashlar, brick, ironwork] = stone::inputs(k);
                a[0] += wood;
                a[1] += stone;
                a[12] += basalt;
                a[13] += ashlar;
                a[14] += brick;
                a[15] += ironwork;
            } else {
                let (wood, stone) = homestead::cost(k);
                a[0] += wood;
                a[1] += stone;
                if (42..=79).contains(&k) {
                    let (j, extra) = camp::extra(k - 42);
                    a[j] += extra;
                }
                if (151..=162).contains(&k) {
                    a[16] += 1;
                }
            }
        }
        bill
    }
}
impl Bill {
    pub(super) fn describe(&self) -> String {
        self.0
            .iter()
            .zip(GOODS)
            .filter(|(n, _)| **n > 0)
            .map(|(n, s)| {
                let unit =
                    if *n == 1 && matches!(s, "logs" | "bricks" | "fittings" | "planting seeds") {
                        s.trim_end_matches('s')
                    } else {
                        s
                    };
                format!("{n} {unit}")
            })
            .collect::<Vec<_>>()
            .join(" + ")
    }
    pub(super) fn is_empty(self) -> bool {
        self.0 == [0; 17]
    }
    pub(super) fn subtract(&mut self, rhs: &Bill) {
        for (n, q) in self.0.iter_mut().zip(rhs.0) {
            *n = n.saturating_sub(q);
        }
    }
    pub(super) fn refund(&mut self, paid: Bill) -> bool {
        if self
            .0
            .iter()
            .zip(paid.0)
            .any(|(&a, b)| a.checked_add(b).is_none())
        {
            return false;
        }
        for (n, b) in self.0.iter_mut().zip(paid.0) {
            *n += b;
        }
        true
    }
    pub(super) fn contribute(
        mut self,
        mut paid: Bill,
        mut wallet: Bill,
    ) -> Result<(Bill, Bill, Bill), String> {
        let mut changed = false;
        for ((n, b), q) in self.0.iter_mut().zip(&mut paid.0).zip(&mut wallet.0) {
            *n = n
                .checked_sub(*b)
                .ok_or("Recipe changed. Cancel to recover your deposit.")?;
            let delta = (*n).min(*q);
            *n -= delta;
            *b += delta;
            *q -= delta;
            changed |= delta > 0;
        }
        if !changed && !self.is_empty() {
            return Err(format!("Bring {}", self.describe()));
        }
        Ok((wallet, paid, self))
    }
}
impl Workshop {
    pub(super) fn bp_wallet(&self) -> Bill {
        let mut stock = Bill::default();
        stock.0[..12].copy_from_slice(&self.stock());
        stock.0[12..16].copy_from_slice(&self.stone.goods);
        stock.0[16] = self.garden.seeds;
        stock
    }
    pub(super) fn bp_balance(&mut self, b: Bill) {
        self.apply_stock(b.0[..12].try_into().unwrap());
        self.stone.goods.copy_from_slice(&b.0[12..16]);
        self.garden.seeds = b.0[16];
    }
}
