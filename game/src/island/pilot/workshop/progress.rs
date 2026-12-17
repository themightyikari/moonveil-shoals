use super::*;
use crate::island::{walking,world};
use glam::vec3;
use crate::island::borough::life::{self,stock::{Ledger, Cargo, TraderInfo, TRADES, DayBook}};
pub(in crate::island) use crate::island::borough::life::stock::GOODS;
pub(in crate::island) const ORES:[&str;3]=["Malachite","Hematite","Star silver"];
pub(in crate::island) const PLANS:[(&str,&str,&str);10]=[
("Smelt copper","Forge    1 malachite + 1 charcoal","Look for green deposits on the lower slopes."),
("Fit a tool rack","Bench    2 logs + hide + fang + 2 fish bones","Hunt common fish. Opens joinery and bronze tools."),
("Bronze pick","Bench II    2 copper + 1 log","Opens rusty hematite deposits."),
("Bronze axe","Bench II    2 copper + 1 log","Cuts ironwood. Check the trunk with the axe."),
("Smelt iron","Forge    1 hematite + 1 charcoal","Dig beside the red flecks to expose a deeper vein."),
("Install bellows","Bench II    2 iron + 2 hardwood + 2 fangs","Level 3 unlocks roofs, fine walls and heavy tools."),
("Iron pick","Bench III    2 iron + 1 hardwood","Opens star silver in high ground."),
("Iron axe","Bench III    2 iron + 1 hardwood","Cuts old ironwood. One more log on felling."),
("Silver machete","Forge + III    3 star silver + 2 charcoal","Permanently adds 2 damage against guards."),
("Knight's lining","Bench III    3 fangs + 2 hide + 1 silver","Inlays the mantle. Reduces incoming damage.")
];
#[derive(Clone,Copy)]
pub(in crate::island) struct Lode{pub p:Vec3,pub kind:usize,pub left:u8}
#[derive(Default)]
pub(in crate::island) struct Progress{
 pub ore:[u32;3],pub coins:u32,pub copper:u32,pub wood:u32,pub fang:u32,pub level:u32,pub pick:u32,pub axe:u32,
 pub silver:bool,pub lined:bool,pub rested:f32,pub talk:[usize;life::TRADERS.len()],pub veins:Vec<Lode>,pub next:usize,pub comfort:u32,
 shops: Ledger,
 towns_checked: bool,
}
impl Progress{
 pub(in crate::island) fn pending(&self,id:u64)->bool { self.shops.pending(id) }
 pub fn save(&self)->Value{
    json!({"ore":self.ore,"cash":self.coins,"copper":self.copper,"wood":self.wood,"fang":self.fang,"level":self.level,"pick":self.pick,"axe":self.axe,"silver":self.silver,"lined":self.lined,"rested":self.rested,"comfort":self.comfort,"talk":self.talk,
    "shops":self.shops.save(),"shipments":self.shops.shipments(),"veins":self.veins.iter().map(|v|(v.p.to_array(),v.kind,v.left)).collect::<Vec<_>>()})
 }
 pub fn load(v:&Value)->Self{
    let n=|k:&str|v[k].as_u64().unwrap_or(0).min(1000000) as u32;
    // The first three indices are shared by older saves. Each new trader
    // starts with their own greeting even if another shop was visited.
    let talk=std::array::from_fn(|i:usize| (v["talk"][i].as_u64().unwrap_or(0)%3)as usize);
    let mut p=Self{ore:serde_json::from_value(v["ore"].clone()).unwrap_or_default(),coins:n("cash"),copper:n("copper"),wood:n("wood"),fang:n("fang"),level:n("level").min(2),pick:n("pick").min(2),axe:n("axe").min(2),silver:v["silver"]==true,lined:v["lined"]==true,rested:v["rested"].as_f64().unwrap_or_default().clamp(0.,1800.) as f32,comfort:n("comfort").min(10),talk,..Default::default()};
    p.shops=Ledger::load(&v["shops"]);
    p.shops.load_shipments(&v["shipments"]);
    for row in v["veins"].as_array().into_iter().flatten().take(360){
        if let Ok((xyz,kind,left))=serde_json::from_value::<([f32;3],usize,u8)>(row.clone()){
            let pos=Vec3::from_array(xyz);if kind<3&&left<=4&&pos.is_finite()&&pos.abs().max_element()<256.{p.veins.push(Lode{p:pos,kind,left});}
        }
    }
    p
 }
 pub(in crate::island::pilot) fn deliveries(&mut self, c:Camera, day:u32)->bool {
    life::settle(c,day,&mut self.shops,&self.talk)
 }
 pub fn seed(&mut self){
    if self.towns_checked && !self.veins.is_empty() { return }
    let spec = world::active();
    if spec.generator < 10 {return}
    let districts = if spec.generator >= 12 { terrain::districts() } else { vec![] };
    // An existing save can contain exposed and buried ore under a new street.
    // Check it once after the active island is loaded. Preserve mined counts.
    self.towns_checked = true;
    self.veins.retain(|v| !districts.iter().any(|d| d.distance(v.p) <= 0.75));
    if !self.veins.is_empty() {return}
    for m in crate::island::atoll::islands(spec.seed) {
      let mut rng=crate::util::Rng::new(world::key(m.seed,0x5330,m.id as i32,1,0));
      let mut candidates=vec![];
      for _ in 0..440{
        let p=m.o+vec3(rng.range(-69.,69.),0.,rng.range(-69.,69.));
        // Three deposits run up to 1.78 m from the exposed end of a seam.
        if p.abs().max_element()>246. || districts.iter().any(|d| d.distance(p) <= 2.55) {continue}
        let h=terrain::height(p.x,p.z);
        if h<1.4||h>88. {continue}
        let p=p.with_y(h);
        if terrain::in_temple(p)||(terrain::rock_top(p.x,p.z)-h).abs()>0.18||!walking::room(p+Vec3::Y*walking::EYE){continue}
        candidates.push(p)
      }
      candidates.sort_by(|a,b|a.y.total_cmp(&b.y));
      for (k,n) in [(2,5),(1,8),(0,10)]{
        let mut count=0;
        let end=if k==2{candidates.len()}else if k==1{candidates.len()*3/4}else{candidates.len()/2};
        for &p in candidates[..end].iter().rev(){
            if self.veins.iter().any(|v|(v.p-p).length()<5.5){continue}
            let a=rng.range(0.,6.28);
            let vein=vec3(a.cos(),0.,a.sin());
            for i in 0..3{
                let mut here=p+vein*(i as f32*0.89);
                let y=terrain::height(here.x,here.z);
                if (y-p.y).abs()>0.69{continue}
                here.y=y-[0.04,0.36,0.66][i];
                self.veins.push(Lode{p:here,kind:k,left:4});
            }
            count+=1;if count==n{break}
        }
      }
    }
 }
 pub fn focus(&self,c:Camera)->Option<usize>{
    let ground=dig::first_surface(c.eye,c.dir())?;
    self.veins.iter().enumerate().filter(|(_,v)|v.left>0&&v.p.distance(c.eye)<4.85&&(v.p-ground).length()<0.78&&terrain::floor(v.p.x,v.p.z)<v.p.y+0.27)
      .min_by(|(_,a),(_,b)|a.p.distance_squared(ground).total_cmp(&b.p.distance_squared(ground))).map(|(i,_)|i)
 }
 pub fn mine(&mut self,i:usize)->Result<String,String>{
    let v=&mut self.veins[i];
    if v.left==0{return Err("Seam worked out".into())}
    if self.pick<v.kind as u32{return Err(format!("{} needs a {} pick",ORES[v.kind],["stone","bronze","iron"][v.kind]))}
    let n=v.left.min(if self.pick>v.kind as u32{2}else{1});v.left-=n;self.ore[v.kind]=self.ore[v.kind].saturating_add(n as u32);
    Ok(format!("{}  +{}     {} left in this seam",ORES[v.kind],n,v.left))
 }
 pub fn draw(&self,m:&mut Mesh,c:Camera){
    for v in self.veins.iter().filter(|v|v.left>0&&v.p.distance_squared(c.eye)<26.*26.){
        if terrain::floor(v.p.x,v.p.z)>v.p.y+0.27{continue}
        let color=[vec3(0.08,0.87,0.51),vec3(0.96,0.25,0.06),vec3(0.37,0.79,1.39)][v.kind];
        for j in 0..v.left*4{
            let a=j as f32*2.39+v.p.x;
            let s=0.089+(a*13.).sin().abs()*0.085;
            let p=v.p+vec3(a.cos()*0.32,0.024,a.sin()*0.24);
            garrison::mineral(m,p,glam::Mat3::from_rotation_y(a)*glam::Mat3::from_rotation_z(a.sin()*0.66),vec3(s,s*2.43,s),color*(0.49+s*3.7),if j%5==0{110.}else{20.25});
        }
    }
 }
}
#[cfg(test)]
#[test]
fn settlement_dialogue_upgrades_three_trader_save() {
    let mut p=Progress::load(&json!({"talk":[2,0,1]}));
    assert_eq!(p.talk[..6],[2,0,1,0,0,0]);
    p.talk[3]=1;
    p.talk[4]=2;
    p.talk[5]=2;
    assert_eq!(Progress::load(&p.save()).talk[..6],[2,0,1,1,2,2]);
    assert_eq!(Progress::load(&json!({})).talk,[0;life::TRADERS.len()]);
}
impl Workshop {
 fn ledger(&self, trader: life::Trader) -> DayBook {
    self.progress.shops.book(trader, self.bag.day, self.progress.talk[trader.role])
 }
 pub(in crate::island) fn trade_info(&self, eye:Vec3,focus:usize)->Option<TraderInfo> {
    let t=life::nearby(eye)?;
    Some(TraderInfo::new(t,self.ledger(t),focus))
 }
 pub(in crate::island) fn order_locator(&self,eye:Vec3)->Option<String> {
    self.progress.shops.locator(self.bag.day,eye)
 }
 fn goods_mut(&mut self,k:Cargo)->&mut u32 {
    use Cargo::*;
    match k {
        Harvest=>&mut self.garden.food, Loaf=>&mut self.garden.meals,
        Log=>&mut self.timber, Grass=>&mut self.bag.grass, Coal=>&mut self.bag.coal,
        Meat=>&mut self.herd.meat, Seed=>&mut self.bag.seeds, Stone=>&mut self.bag.stone,
        Herb=>&mut self.arms.goods[1], Resin=>&mut self.camp.meals[3], Fibre=>&mut self.camp.meals[2],
        Roast=>&mut self.camp.meals[0], Smoked=>&mut self.camp.meals[1], Arrow=>&mut self.arms.arrows,
        Tea=>&mut self.arms.goods[7], Flower=>&mut self.arms.goods[3], Hide=>&mut self.herd.hide,
        Kelp=>&mut self.tides[0], Shell=>&mut self.tides[1], Rough=>&mut self.gems.rough,
    }
 }
 pub(in crate::island) fn market(&mut self,i:usize,eye:Vec3)->String {
    let Some(t)=life::nearby(eye) else {
        return if life::night(){"Shops open at 06:00."}else{"Visit a trader first. Use View + Down."}.into()
    };
    self.exchange(i,t)
 }
 fn exchange(&mut self,i:usize,t:life::Trader)->String {
    let mut b=self.ledger(t);
    let trade=&TRADES[t.role];
    let message = match i {
        0=>{b.talk=(b.talk+1)%3;String::new()}
        1..=4=>{
            let (cargo,n,price)=match i {
                1=>(Cargo::Log,2,3),2=>(Cargo::Stone,3,2),3=>(Cargo::Hide,1,5),_=>(Cargo::Kelp,2,3)
            };
            let stock=self.goods_mut(cargo);
            if *stock<n {return "You lack the goods for that sale".into()}
            *stock-=n;
            self.progress.coins=self.progress.coins.saturating_add(price);
            format!("Sold    +{} coins",price)
        }
        _ if !t.housed=>return "No bed here. Production is suspended.".into(),
        _ if !t.stock=>return "Workshop damaged. Only sales and talk.".into(),
        5..=7=>{
            let price=[4,6,8][i-5];
            if b.left(i-5)==0 {return "Sold out. Fresh supplies tomorrow.".into()}
            if self.progress.coins<price {return format!("Need {price} coins")}
            let receipt = if i==6 {
                if self.herd.hp>=100 {return "Health is already full".into()}
                let gain=12.min(100-self.herd.hp);
                self.herd.hp+=gain;
                format!("Drank tonic. Restored {gain} health.")
            } else {
                let bundle=if i==5 {trade.basic}else{trade.specialty};
                let stock=self.goods_mut(bundle.0);
                *stock=stock.saturating_add(bundle.1);
                format!("Bought {bundle}")
            };
            b.sold[i-5]+=1;
            self.progress.coins-=price;
            receipt
        }
        8=>if let Some((k,_))=b.order {
            if !b.due() {return "Order in progress. Come back tomorrow.".into()}
            let bundle=TRADES[k].output;
            let stock=self.goods_mut(bundle.0);
            *stock=stock.saturating_add(bundle.1);
            b.order=None;
            format!("Collected {bundle}")
        } else {
            let cost=trade.input;
            let stock=self.goods_mut(cost.0);
            if *stock<cost.1 {return format!("Bring {cost} to place this order")}
            *stock-=cost.1;
            b.order=Some((t.role,self.bag.day.saturating_add(1)));
            format!("Return here tomorrow for {}",trade.output)
        }
        _=>return "Choose goods".into()
    };
    self.progress.shops.store(t.id,b);
    message
 }
 pub(in crate::island) fn metal(&mut self,i:usize,eye:Vec3)->&'static str{
    let [_,bench,forge]=self.bag.stations(eye);
    let a=&mut self.progress;
    if matches!(i,0|4|8) {if !forge{return "Stand beside a forge"}}
    else if !bench{return "Stand beside a workbench"}
    if matches!(i,2|3|5)&&a.level<1||i>=6&&a.level<2{return "Upgrade your bench first"}
    match i{
      0|4=>{let k=usize::from(i==4); if self.bag.coal<1||a.ore[k]<1{return "Need ore and charcoal"}
       self.bag.coal-=1;a.ore[k]-=1;if k==0{a.copper+=1;"Cast a copper bar"}else{self.bag.ingots+=1;"Cast an iron bar"}},
      1 if a.level>0=>"Tool rack already fitted",
      1 if self.bones<2=>"Hunt common fish for 2 fish bones",
      1 if self.timber>=2&&self.herd.hide>0&&a.fang>0=>{self.bones-=2;self.timber-=2;self.herd.hide-=1;a.fang-=1;a.level=1;"Level 2 joinery learned at every bench"},
      2|3 if (if i==2{a.pick}else{a.axe})>0=>"Already upgraded",
      2|3 if a.copper>=2&&self.timber>=1=>{a.copper-=2;self.timber-=1;if i==2{a.pick=1;self.arms.levels[7]=2;"Bronze pick equipped"}else{a.axe=1;self.arms.levels[8]=2;self.bag.edge=true;"Bronze axe equipped"}},
      5 if a.level>1=>"Bellows already fitted",
      5 if self.bag.ingots>=2&&a.wood>=2&&a.fang>=2=>{self.bag.ingots-=2;a.wood-=2;a.fang-=2;a.level=2;"Level 3 metalwork learned at every bench"},
      6|7 if (if i==6{a.pick}else{a.axe})>1=>"Already upgraded",
      6|7 if a.wood>0&&self.bag.ingots>=2&&(if i==6{a.pick}else{a.axe})==1=>{a.wood-=1;self.bag.ingots-=2;if i==6{a.pick=2;self.arms.levels[7]=3;self.bag.tempered=true;"Iron pick equipped"}else{a.axe=2;self.arms.levels[8]=3;"Iron axe equipped"}},
      8 if a.silver=>"Silver edge already fitted",
      8 if a.ore[2]>=3&&self.bag.coal>=2=>{a.ore[2]-=3;self.bag.coal-=2;a.silver=true;"Silver edge fitted"},
      9 if a.lined=>"Lining already fitted",
      9 if a.fang>=3&&self.herd.hide>=2&&a.ore[2]>=1=>{a.fang-=3;self.herd.hide-=2;a.ore[2]-=1;a.lined=true;self.camp.mantle=true;"Armour lining equipped"},
      _=>"Missing materials or prior tool tier"
    }
 }
 pub(in crate::island) fn comfort(&self,p:Vec3)->u32{
    let mut types=construction::comfort(p);
    for part in &self.camp.list{if part.p.distance(p)<7. {types|=match part.k {0..=9=>1,10..=18=>2,25=>4,30..=37=>8,_=>0}}}
    let fire=self.bag.sites.iter().any(|(q,f)|!*f&&p.distance(*q)<7.);
    1+types.count_ones()+u32::from(fire)+u32::from(self.camp.covered(p))
 }
}

#[cfg(test)]
#[test]
fn orders_survive_reload_and_require_the_original_working_shop() {
    let mut w=Workshop::default();
    let smith=life::Trader{id:u64::MAX-7,role:2,stock:true,housed:true};
    let other=life::Trader{id:33,..smith};
    w.bag.day=7;
    w.timber=3;
    let coal=w.bag.coal;
    w.exchange(8,smith);
    assert!(w.progress.pending(smith.id));
    assert_eq!(w.timber,0);
    w.exchange(8,smith);
    assert_eq!(w.bag.coal,coal);
    w.progress=Progress::load(&w.progress.save());
    w.bag.day+=1;
    w.exchange(8,other);
    w.exchange(8,life::Trader{housed:false,..smith});
    w.exchange(8,life::Trader{stock:false,..smith});
    assert_eq!(w.bag.coal,coal);
    assert!(w.progress.pending(smith.id));
    w.exchange(8,smith);
    w.exchange(8,smith);
    assert_eq!(w.bag.coal,coal+5);
    assert!(!w.progress.pending(smith.id));
}

#[cfg(test)]
#[test]
fn distinct_homes_share_no_stock_or_dialogue_and_have_daily_production() {
    let mut w=Workshop::default();
    let a=life::Trader{id:7,role:15,housed:true,stock:true};
    let b=life::Trader{id:8,..a};
    w.progress.coins=50;
    w.exchange(0,a);
    for _ in 0..5 {w.exchange(5,a);}
    assert_eq!(w.progress.coins,34);
    assert_eq!(w.arms.arrows,20);
    assert_eq!(w.ledger(a).left(0),0);
    assert_eq!(w.ledger(b).left(0),4);
    assert_eq!(w.ledger(b).talk,0);
    w.progress=Progress::load(&w.progress.save());
    assert_eq!(w.ledger(a).talk,1);
    assert_eq!(w.ledger(a).left(0),0);
    w.bag.day+=1;
    w.exchange(5,life::Trader{stock:false,..a});
    assert_eq!(w.progress.coins,34);
    w.exchange(5,a);
    assert_eq!(w.ledger(a).left(0),3);
    assert_eq!(w.arms.arrows,25);
}

#[cfg(test)]
#[test]
fn specialty_and_order_recipes_match_all_occupations() {
    for (k,trade) in TRADES.iter().enumerate(){
        let t=life::Trader{id:k as u64,role:k,housed:true,stock:true};
        let mut w=Workshop::default();
        let input=trade.input;
        let output=trade.output;
        w.progress.coins=8;
        let goods=trade.specialty;
        let n=*w.goods_mut(goods.0);
        w.exchange(7,t);
        assert_eq!(*w.goods_mut(goods.0),n+goods.1);
        assert_eq!(w.progress.coins,0);
        *w.goods_mut(input.0)=input.1;
        w.exchange(8,t);
        assert_eq!(*w.goods_mut(input.0),0);
        let expected=*w.goods_mut(output.0)+output.1;
        w.bag.day+=1;
        w.exchange(8,t);
        assert_eq!(*w.goods_mut(output.0),expected);
    }
}

#[cfg(test)]
#[test]
fn buried_metal_requires_a_strong_pick_even_after_reload(){
    let mut a=Progress::default();
    for k in 0..3 {a.veins.push(Lode{p:Vec3::X*k as f32,kind:k,left:4});}
    for k in 0..3 {
        a.pick=k as u32;
        for j in (k+1)..3 {assert!(a.mine(j).is_err());assert_eq!(a.veins[j].left,4);}
        for _ in 0..4 {assert!(a.mine(k).is_ok());}
        a=Progress::load(&a.save());
        assert!(a.mine(k).is_err());
        assert_eq!(a.ore[k],4);
        assert_eq!(a.pick,k as u32);
    }
    let old=Progress::load(&Value::Null);
    assert_eq!(old.ore,[0;3]);assert_eq!(old.pick,0);assert!(old.veins.is_empty());
}
