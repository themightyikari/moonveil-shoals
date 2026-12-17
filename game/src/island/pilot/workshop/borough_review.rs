include!("crew_review.rs");
include!("awakening_review.rs");
fn borough_review(p: &mut Pilot, r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    if std::env::args().any(|a|a=="--dawn-check"){return awakening_review(p,r,out)}
    use crate::island::borough as town;
    let photos = !std::env::args().any(|s| s == "--no-photos");
    let seed = world::active().seed;
    let (lots, parts, hash) = town::census();
    let homes = town::homes();
    eprintln!(
        "BOROUGH seed={seed} lots={lots} parts={parts} homes={} layout={hash:016x}",
        homes.len()
    );
    check(
        terrain::districts().len() == 3 && lots == town::expected_total(seed) && homes.len() == 31,
        "Incomplete settlements",
    )?;
    p.book.current.drift = false;
    p.hud = false;
    p.workshop.open = false;
    weather::scene(&mut p.cam, world::active(), 1, 10.45, 28.);
    p.cam.sky.locked = true;
    p.cam.rain = 0.;
    p.cam.t = 88.;
    p.workshop.camp.first = true;
    town::life::set_clock(p.cam);
    let house=town::player_home().ok_or("Missing player house")?;
    if std::env::args().any(|s| matches!(s.as_str(), "--motion-film" | "--portraits" | "--door-rain")) {
        return crew_review(p, r, out, &homes, house);
    }
    check(town::roof_at(house.bed),"Exposed home bed")?;
    let residence=walking::home(p.cam).ok_or_else(||{
        let p=house.spawn+Vec3::Y*walking::EYE;
        format!("Home blocked eye={p:?}, construction={} terrain={} floor={} clearance={:?}",construction::room(p),terrain::safe(p),terrain::step_surface(p).0,[0.,0.52,1.1].map(|d|clearance::swimmable(p-Vec3::Y*d,0.19)))
    })?;
    let at=residence.eye;
    p.cam=residence;
    for (target,k,hgt) in [(house.chest,361,0.34),(house.rack,548,1.03),(house.bed,357,0.41)] {
        p.cam=aim_from(residence,at,target+Vec3::Y*hgt);
        let (t,_) = p.local_action().ok_or_else(||format!("Unreachable home piece {k}"))?;
        check(t.owned&&t.k()==k,&format!("Home piece {k} hit {} owned {}", t.k(),t.owned))?;
        if k==361 {
            p.use_property(t);
            let mut stock=p.workshop.stock();
            let old=stock;
            p.workshop.camp.transfer(&mut stock,0,true)?;
            p.workshop.camp.transfer(&mut stock,0,false)?;
            check(stock==old,"Storage contents drift")?;
            p.sheet(None);
        }
    }
    if photos {
        p.cam=residence;p.hud=true;
        shot(p,r,out,"home-spawn",true)?;
        p.open_bag(0,0);shot(p,r,out,"inventory",true)?;p.sheet(None);
        let food=p.workshop.camp.meals[0];
        p.workshop.camp.meals[0]=2;
        let hp=p.workshop.herd.hp;
        p.workshop.herd.hp=65;
        p.open_bag(11,3);shot(p,r,out,"food-menu",true)?;p.sheet(None);
        p.workshop.herd.hp=hp;p.workshop.camp.meals[0]=food;
        p.hud=false;
    }
    eprintln!("HOME PASS seed={seed} bed / storage / stand / spawn");
    let mut names = std::collections::BTreeSet::new();
    let mut beds = std::collections::BTreeSet::new();
    for h in &homes {
        check(
            names.insert(town::owner(h.id, h.role)),
            "Duplicate resident",
        )?;
        check(
            beds.insert(h.bed.to_array().map(f32::to_bits)),
            "Duplicate bed",
        )?;
        if !h.housed || !h.stock {
            return Err(format!("Missing equipment for {}", h.role));
        }
        if !town::room(h.door + Vec3::Y * walking::EYE, walking::EYE) {
            return Err(format!("Door is obstructed for {}", h.role));
        }
        check(town::roof_at(h.bed), "Uncovered resident bed")?;
        check(
            town::claim_bed(h.bed).is_err() && town::save()["bed"].is_array(),
            "Claimed a resident bed",
        )?;
        if town::life::vendor(h.door + Vec3::Y * walking::EYE) != Some(h.role) {
            return Err(format!("Shop inaccessible at {} {:?}", h.role, h.door));
        }
    }
    // A valid interactive station can still be missing from the town mesh.
    for (district, role, k) in [
        (1, 24, furnish::LAPIDARY),
        (0, 3, furnish::BREW),
        (0, 7, furnish::ENCHANT),
    ] {
        let (anchor, _, sites) = town::survey(district, role).ok_or("Missing workshop")?;
        let s = sites
            .into_iter()
            .find(|s| s.k == k)
            .ok_or("Missing station")?;
        let mut model = Mesh::default();
        furnish::draw(
            &mut model,
            &furnish::Item {
                s,
                open: false,
                text: String::new(),
            },
        );
        let mut seen = false;
        for (i, _) in town::visible(anchor) {
            let mut mesh = Mesh::default();
            town::scene(&mut mesh, i, 0);
            if model.vtx.len() > 120
                && mesh.vtx.windows(model.vtx.len()).any(|window| {
                    window[0].p == model.vtx[0].p
                        && window.iter().zip(&model.vtx).all(|(a, b)| a.p == b.p)
                })
            {
                seen = true;
                break;
            }
        }
        check(seen, &format!("Missing rendered station {k} in {role}"))?;
    }
    // Place the player at the actual shop entrance. Use the real ledger, a
    // generated worktop and one independent bag for this transaction.
    let jeweller = homes.iter().find(|h| h.role == 16).ok_or("Missing Suri")?;
    let mut kit = Workshop::default();
    kit.progress.coins = 8;
    let eye = jeweller.door + Vec3::Y * walking::EYE;
    let sale = kit.market(7, eye);
    check(kit.progress.coins == 0 && kit.gems.rough == 2, &sale)?;
    let mut at_shop = p.cam;
    at_shop.eye = jeweller.counter + Vec3::Y * walking::EYE;
    kit.arms.goods[4] = 1;
    kit.bones = 1;
    for row in [4, 5, 6] {
        kit.gem_action(row, at_shop)?;
    }
    kit.gems = gems::Gems::load(&kit.gems.save());
    check(
        kit.gem_damage() == 1 && kit.bones == 0 && kit.arms.goods[4] == 0,
        "Cutting or fitting ruby failed",
    )?;
    kit.gem_action(7, at_shop)?;
    check(
        kit.gem_damage() == 0 && kit.gem_action(7, at_shop).is_err(),
        "Removing ruby left an effect or paid twice",
    )?;
    kit.gem_action(6, at_shop)?;
    for (role, piece) in [(3, furnish::BREW), (7, furnish::ENCHANT)] {
        let (anchor, f, _) = town::survey(0, role).ok_or("No workshop in castle")?;
        let eye = anchor + f * 1.12 + Vec3::Y * walking::EYE;
        check(
            town::room(eye, walking::EYE) && station_near(piece, eye),
            "Missing castle station",
        )?;
    }
    eprintln!("LAPIDARY PASS seed={seed} gemologist / sale / cut / drill / set / reload / remove / refit / castle stations");
    let districts=std::env::args().any(|s|s=="--districts");
    if photos && districts {
        let old=p.cam;
        if let Some(beach)=terrain::lagoon::arrival(old){
            p.cam=beach;
            shot(p,r,out,"landing",false)?;
            let c=terrain::lagoon::CENTRE;
            p.cam=aim_from(old,c+vec3(19.,39.,22.),c);
            shot(p,r,out,"island",false)?;
        }
        for d in terrain::districts(){
            let f=[Vec3::Z,Vec3::X,-Vec3::Z,-Vec3::X][d.turn as usize];
            let side = Vec3::Y.cross(f);
            let scale=[68.,40.,39.][d.kind];
            p.cam=aim_from(old,d.p+scale*(Vec3::Y*1.10+f*0.56+side*0.1),d.p);
            p.cam.fov=73.;
            shot(p,r,out,["fort-plan","port-plan","green-plan"][d.kind],false)?;
            if let Some((hub,forward))=town::courtyard(seed,d) {
                p.cam=aim_from(old,hub+forward*6.9+Vec3::Y*2.87+Vec3::Y.cross(forward)*1.92,hub+Vec3::Y*1.18);
                shot(p,r,out,["inner-court","port-garden","village-garden"][d.kind],false)?;
            }
            if d.kind==0 {
                let (a,_,_)=town::survey(0,19).ok_or("castle gate")?;
                p.cam=aim_from(old,a+f*24.+Vec3::Y*14.+side*8.,a+f*7.+Vec3::Y*2.);
                shot(p,r,out,"gate-farms",false)?;
                let edge = d.p + side * (town::shape(seed,0).walls.0 as f32*9.6) - f*8.;
                p.cam = aim_from(old,edge + side*19.+f*32.+Vec3::Y*14.,edge + Vec3::Y*2.);
                shot(p,r,out,"outer-wall",false)?;
                p.cam=aim_from(old,a+f*7.1+Vec3::Y*1.66,a+f*8.35+side*16.+Vec3::Y*1.8);
                shot(p,r,out,"orchard-road",false)?;
            }
        }
        p.cam=old;
        if std::env::args().any(|s|s=="--plans-only"){return Ok(())}
    }
    let shots = [
        ("keep-stair",0,13,[0.48,4.29,2.62],[0.03,5.23,-1.25]),
        ("keep-loft",0,13,[0.31,6.95,-2.95],[-0.3,6.77,1.2]),
        ("keep-high",0,13,[8.95,14.95,12.15],[0.,5.42,-1.18]),
        ("west-transept",0,12,[10.85,13.74,11.1],[0.,5.38,0.]),
        ("court-garden",0,16,[-1.46,6.17,6.68],[0.,1.0,0.29]),
        ("croft-lane",2,23,[4.55,4.58,0.38],[2.69,2.04,19.4]),
        ("reed-end",2,23,[13.42,23.40,28.83],[2.71,1.02,9.52]),
        ("port-court",1,22,[-2.15,3.64,4.91],[6.16,2.06,0.1]),
        ("lookout",0,19,[6.4,4.32,-0.68],[20.6,4.45,-0.08]),
        ("house",0,25,[1.36,1.63,2.83],[0.24,1.18,-1.23]),
        ("covered-entry",0,25,[0.18,1.68,7.24],[0.57,1.60,2.8]),
        ("bakehouse",1,6,[2.25,4.57,7.1],[0.,2.93,0.]),
        ("bakehouse-high",1,6,[-4.1,8.03,10.75],[0.,2.52,0.]),
        ("stair-foot",1,6,[-1.92,1.57,2.47],[-3.46,1.85,0.04]),
        ("upper-room",1,6,[-3.1,4.16,-1.60],[0.72,3.74,0.42]),
        ("inn-gallery",0,3,[-1.27,4.18,1.67],[2.11,3.75,-0.67]),
        ("rampart",0,20,[4.2,4.20,0.],[0.,4.07,0.]),
        ("wardens",0,19,[-10.2,9.72,16.3],[0.,3.17,-0.4]),
        ("chapter",0,12,[0.,1.54,3.24],[0.,2.15,-2.2]),
        ("castle", 0, 19, [24., 37., 31.], [0., 1., -29.]),
        ("gate", 0, 19, [0.24, 2.25, 9.], [0., 2.75, 0.]),
        ("street", 0, 19, [0., 1.84, -6.], [0., 2.25, -41.]),
        ("cathedral", 0, 12, [-5.4, 1.75, 10.4], [0., 4.0, 0.]),
        ("baker-close", 0, 6, [-0.17, 1.51, 2.07], [0., 1.41, 1.15]),
        ("baker-side", 0, 6, [0.79, 1.61, 1.88], [0., 1.46, 1.15]),
        ("baker", 0, 6, [-0.18, 1.56, 2.7], [0.43, 1.19, 0.]),
        ("gemologist", 1, 24, [-0.76, 1.60, 2.85], [2.42, 1.06, 0.80]),
        ("brewhouse", 0, 3, [-0.53, 1.57, 0.62], [-3.15, 1.02, 2.11]),
        ("enchanting", 0, 7, [-0.53, 1.57, 0.62], [-3.15, 1.02, 2.11]),
        ("forge", 0, 2, [-0.76, 1.60, 2.85], [2.05, 1.05, 0.47]),
        ("stocks", 0, 14, [2.55, 1.42, -0.39], [3.24, 1.08, -2.72]),
        ("gaol", 0, 14, [0., 1.70, 4.01], [0.42, 1.22, 0.]),
        ("garden", 0, 16, [1.46, 2.72, 3.9], [0., 0.1, -1.]),
        ("chapel", 1, 11, [0., 1.95, 7.5], [0., 2.62, 0.]),
        ("sign", 1, 22, [-0.50, 0.97, 2.8], [-0.61, 0.59, 0.96]),
        ("port-lane",1,22,[9.,1.58,16.7],[7.8,1.13,6.3]),
        ("fish-market",1,22,[9.15,1.64,10.15],[6.24,1.19,6.44]),
        ("market-pavers",1,22,[9.,3.72,11.5],[7.52,0.23,7.81]),
        ("port-overview",1,22,[13.,16.,20.],[4.,0.,4.]),
        ("hamlet", 2, 17, [0., 9.5, 18.], [0., 0., 6.]),
        ("ruin", 2, 17, [1.72, 1.61, 6.7], [0., 1.23, 0.]),
    ];
    if photos {
        for (name, district, role, from, to) in shots {
            if districts && !matches!(name,"keep-stair"|"court-garden"|"bakehouse-high"|"port-overview"|"port-court"|"wardens"|"castle"|"street"|"gate"|"port-lane"|"reed-end"|"croft-lane"|"west-transept"|"covered-entry"){continue}
            if std::env::args().any(|s|s=="--sections") &&
                matches!(name,"baker-close"|"baker-side"|"baker"|"gemologist"|"brewhouse"|"enchanting"|"forge"|"stocks"|"gaol"|"sign"|"market-pavers") {continue}
            let (anchor, f, _) = town::survey(district, role).ok_or("Missing lot")?;
            let at = |[x, y, z]: [f32; 3]| anchor + f * z + Vec3::Y * y + Vec3::Y.cross(f) * x;
            p.cam = aim_from(p.cam, at(from), at(to));
            p.cam.t = 88.;
            if name.starts_with("baker") || name == "gemologist" || name == "forge" {
                let h = homes.iter().find(|h| h.counter.distance(at([0.,0.,1.15])) < 0.02)
                    .ok_or("No worker on this plot")?;
                p.cam.t = town::life::shift_start(h) + if name == "forge" {3.89}
                    else if name == "gemologist" {9.} else {0.};
            }
            eprintln!("Render {name} {:?}", p.cam.eye);
            shot(p, r, out, name, false)?;
        }
    }
    if photos && std::env::args().any(|s|s=="--life-shots") {
        let old = p.cam;
        let mut weather_cam = residence;
        weather::scene(&mut weather_cam,world::active(),4,12.,48.);
        weather_cam.sky.locked = true;
        let origin = house.spawn + Vec3::Y * walking::EYE;
        let forward = (house.face - Vec3::Y * house.face.y).normalize();
        for (name,d) in [("spawn",0.),("porch",5.6),("street",6.4),("return",0.)] {
            let eye = origin + forward * d;
            p.cam = aim_from(weather_cam,eye,eye+house.face*4.);
            check(construction::roof_at(eye) == (name!="street"), "Weather coverage at home, porch and street")?;
            shot(p,r,out,&format!("storm-{name}"),false)?;
        }
        for (role,name,beats) in [(2,"smith",[0.8,1.4,3.3,3.87,3.93,4.17,6.45,22.2]),
                                  (6,"baker",[1.4,3.2,4.1,6.6,8.,10.2,11.5,22.2])] {
            let h = homes.iter().find(|h| h.role == role).ok_or("Missing worker")?;
            let right = Vec3::Y.cross(h.face);
            p.cam = aim_from(old,h.counter+h.face*1.68+right*1.14+Vec3::Y*1.54,
                             h.counter+right*2.23+Vec3::Y*1.08);
            for (i,beat) in beats.into_iter().enumerate() {
                p.cam.t = town::life::shift_start(h)+beat;
                shot(p,r,out,&format!("job-{name}-{i:02}"),false)?;
            }
        }
        let (palm,f,start) = town::life::handover().ok_or("No customer route")?;
        p.cam = aim_from(old,palm+Vec3::Y*1.53+Vec3::Y.cross(f)*2.53,palm+Vec3::Y);
        for (i,t) in [-0.9,0.5,1.63,1.68,3.4,4.08,4.12,5.30,7.45].into_iter().enumerate() {
            p.cam.t=start+t;
            shot(p,r,out,&format!("trade-{i:02}"),false)?;
        }
        p.cam = old;
    }
    for i in 0..3 {
        let (c, _) = town::district_visit(p.cam, i).ok_or("Missing arrival")?;
        check(construction::room(c.eye), "Town arrival inside a building")?;
        if photos {
            p.cam = c;
            shot(p, r, out, ["arrival", "port", "lane"][i], false)?
        }
    }
    if photos {
        let old=p.cam;
        let (gate,_) = town::district_visit(residence,0).ok_or("Missing castle arrival")?;
        p.cam=gate;
        p.workshop.open=true;p.workshop.choose(36,p.cam);
        p.workshop.camp.first=false;
        for _ in 0..24{p.workshop.actor.tick(1./60.,p.cam);}
        p.workshop.controls.guarding=true;
        shot(p,r,out,"guard",false)?;
        p.workshop.camp.first=true;
        shot(p,r,out,"weapon",false)?;
        p.workshop.controls=Default::default();
        p.workshop.open=false;
        if seed==693417 {
            p.cam=aim_from(gate,vec3(158.425,6.975,-162.322),vec3(158.425,3.30,-172.322));
            p.cam.fov=64.;
            shot(p,r,out,"road",false)?;
        }
        p.cam=old;
    }
    if std::env::args().any(|s|s=="--path-view") {
        let old=p.cam;
        let (eye,yaw,pitch)=match seed {
            405=>(vec3(-212.702,8.063,108.560),0.594,-0.481),
            408=>(vec3(-199.160,8.270,-23.652),std::f32::consts::FRAC_PI_2,-0.463),
            _=>(vec3(158.425,6.975,-162.322),0.,-0.353),
        };
        p.cam=aim_from(old,eye,eye-Vec3::Z);
        p.cam.yaw=yaw;p.cam.pitch=pitch;p.cam.fov=64.;
        shot(p,r,out,"trail",false)?;
        p.cam=old;
    }
    weather::scene(&mut p.cam, world::active(), 1, 23.2, 28.);
    town::life::set_clock(p.cam);
    for h in &homes {
        check(
            town::life::vendor(h.door + Vec3::Y * walking::EYE).is_none(),
            "Shop open after hours",
        )?
    }
    let baker = homes.iter().find(|h| h.role == 6).ok_or("Missing baker")?;
    let h = baker;
    if photos {
        p.cam = aim_from(
            p.cam,
            h.counter + h.face * 0.7 + Vec3::Y * 1.72,
            h.bed + Vec3::Y * 0.79,
        );
        shot(p, r, out, "night", false)?;
    }
    p.cam.sky.hour = 10.45;
    town::life::set_clock(p.cam);
    // Walk up to a real piece. Confirm the buyer cannot take a pending order
    // or salvage twice, then pass the journal through the workshop save codec.
    let property = |district, role| -> Result<Camera, String> {
        let (anchor, face, sites) = town::survey(district, role).ok_or("No property")?;
        for s in sites.iter().filter(|s| {
            s.k >= 344
                && matches!(
                    furnish::spec(s.k).mode,
                    furnish::Mode::Sign | furnish::Mode::Wall
                )
        }) {
            let center = s.p + Vec3::Y * furnish::spec(s.k).dims.y * 0.5;
            for dir in [face, -face, Vec3::Y.cross(face), face.cross(Vec3::Y)] {
                let eye = (center + dir * 2.35).with_y(anchor.y + 1.56);
                if !town::room(eye, 1.56) {
                    continue;
                }
                let c = aim_from(p.cam, eye, center);
                if town::hit(c, 4.3).is_some_and(|t| t.deed() && t.role == role) {
                    return Ok(c);
                }
            }
        }
        Err("Could not aim at a deed".into())
    };
    let abandoned = property(2, 17)?;
    let shop = property(0, 6)?;
    p.cam = abandoned;
    let t = town::hit(p.cam, 4.3).ok_or("Missing wall")?;
    check(t.price == 0, "Abandoned property not free")?;
    check(
        p.workshop.recover_town_piece(t).is_err(),
        "Dismantled an unowned building",
    )?;
    p.interact();
    p.cam.t += 1.;
    p.interact();
    let target = town::hit(p.cam, 4.3).ok_or("Missing acquired piece")?;
    check(target.owned, "Failed to transfer deed")?;
    let site = target.item.s;
    let stock = p.workshop.stock();
    p.workshop.equip_hammer(p.cam);
    p.workshop.tool = 9;
    let msg = p.workshop.use_at(p.cam)?;
    eprintln!("Salvage {msg}");
    check(stock != p.workshop.stock(), "No salvage credit")?;
    check(
        town::hit(p.cam, 4.3).is_none_or(|t| t.item.s != site),
        "Double salvage",
    )?;
    p.cam = shop;
    p.workshop.progress.coins = 100;
    let t = town::hit(p.cam, 4.3).ok_or("No shop target")?;
    check(
        t.buy(p.cam.t, &mut p.workshop.progress.coins, |_| true)
            .is_err(),
        "Pending job was lost",
    )?;
    p.interact();
    p.cam.t += 1.;
    p.interact();
    check(
        p.workshop.progress.coins == 100 - t.price && town::homes().len() == 30,
        "Occupied deed not transferred",
    )?;
    check(town::save()["bed"].is_array(), "Lost the home bed")?;
    check(
        town::claim_bed(h.bed).is_err() && town::claim_bed(h.bed).is_ok(),
        "Player bed claim",
    )?;
    let mut count = 0;
    town::capture(|_, _| count += 1);
    check(count > 18, "No parts available for blueprints")?;
    let data: serde_json::Value =
        serde_json::from_slice(&serde_json::to_vec(&p.workshop.save()).unwrap()).unwrap();
    p.workshop.load(&data);
    check(
        town::homes().len() == 30 && town::claim_bed(h.bed).is_ok(),
        "Lost owner after load",
    )?;
    check(
        town::hit(abandoned, 4.3).is_none_or(|t| t.item.s != site),
        "Removed wall returned",
    )?;
    check(
        town::save() == data["borough"],
        "Journal changed across save",
    )?;
    // Exercise the real stations on the generated lots. Supply measured
    // starting ingredients so this check does not depend on garden growth.
    let at = |role, k| -> Result<Camera, String> {
        let (_, f, sites) = town::survey(0, role).ok_or("Missing trade plot")?;
        let bench = sites
            .iter()
            .find(|s| s.k == k)
            .ok_or_else(|| format!("No station {k}"))?;
        for d in [f, Vec3::Y.cross(f), -f, f.cross(Vec3::Y)] {
            for n in [1.7, 2.15, 1.25, 2.7] {
                let eye = bench.p + Vec3::Y * 1.52 + d * n;
                if town::room(eye, walking::EYE) {
                    let cam = aim_from(p.cam, eye, bench.p + Vec3::Y * 0.85);
                    if town::hit(cam, 4.3).is_some_and(|hit| hit.k() == k) {
                        return Ok(cam);
                    }
                }
            }
        }
        Err(format!("Unreachable station {k}"))
    };
    let still = at(3, furnish::BREW)?;
    let table = at(7, furnish::ENCHANT)?;
    let bench = at(5, 26)?;
    check(construction::bench_distance(bench.eye, 16.).is_some(), "Town bench did not enable construction")?;
    p.cam = still;
    p.hud = true;
    p.interact();
    check(
        p.desk.tab == 8 && p.workshop.brew.page == 0,
        "Brew house did not open",
    )?;
    p.workshop.bag.grass = 1;
    p.workshop.garden.flask = 1;
    p.workshop.brew_action(0, still);
    let msg = p.workshop.brew_action(3, still);
    check(p.workshop.brew.save()["cask"].is_array(), &msg)?;
    p.workshop.brew_tick(9.);
    p.workshop.brew = brewing::Brewing::load(&p.workshop.brew.save());
    if photos {
        p.open_bag(8, 3);
        shot(p, r, out, "brew-menu", true)?;
    }
    p.sheet(None);
    check(
        p.workshop.brew_tick(15.).is_some(),
        "Saved beer did not finish",
    )?;
    let msg = p.workshop.brew_action(3, still);
    check(p.workshop.brew.save()["stock"][1] == 3, &msg)?;
    p.cam = table;
    p.interact();
    check(
        p.desk.tab == 8 && p.workshop.brew.page == 2,
        "Enchanting contact",
    )?;
    p.workshop.tides[0] = 4;
    let msg = p.workshop.brew_action(1, table);
    check(p.workshop.brew.guard() == 2, &msg)?;
    if photos {
        p.open_bag(8, 1);
        shot(p, r, out, "enchant-menu", true)?;
        p.cam = at_shop;
        p.workshop.gems = kit.gems;
        p.open_bag(9, 6);
        shot(p, r, out, "gem-menu", true)?;
    }
    p.sheet(None);
    p.workshop.bag.stone = 4;
    p.workshop.timber = 5;
    p.workshop.rig_harpoon(false, bench)?;
    check(
        p.workshop.timber == 3 && p.workshop.harpoon.ready(),
        "Harpoon cost",
    )?;
    let cam = p
        .workshop
        .skills
        .prism_site(p.cam)
        .ok_or("No reachable tide prism")?;
    p.cam = cam;
    let before = p.workshop.skills.prisms;
    p.interact();
    check(p.workshop.skills.prisms > before, "Prism interaction")?;
    let save = p.workshop.save();
    p.workshop.load(&save);
    check(
        p.workshop.harpoon.ready()
            && p.workshop.skills.prisms > before
            && p.workshop.skills.gather(cam).is_none()
            && p.workshop.brew.guard() == 2,
        "Artisan save mismatch",
    )?;
    if photos {
        p.open_bag(10, 4);
        shot(p, r, out, "skills-menu", true)?;
        p.sheet(None);
    }
    eprintln!(
        "CRAFT PASS seed={seed} beer / cask reload / enchant / harpoon / prism / no duplicate"
    );
    p.cam=residence;
    p.workshop.camp.refuge=None;
    p.workshop.timber=12;p.workshop.herd.hp=0;
    p.workshop.open=true;p.workshop.choose(36,p.cam);
    p.workshop.camp.first=false;
    p.hud=true;
    let stock=p.workshop.stock();
    p.advance_survival(1./60.,Vec2::ZERO,0.);
    check(p.workshop.recovery.left>2. && p.workshop.timber<12,"No pack on defeat")?;
    p.death_tick(1.);
    check(p.workshop.herd.hp==0,"Death too short")?;
    if photos{shot(p,r,out,"defeat",true)?;}
    let wounded=p.workshop.save();
    p.workshop.load(&wounded);
    p.death_tick(1.5);
    check(p.workshop.herd.hp==55&&p.cam.eye.distance(residence.eye)<0.06,"Home respawn")?;
    p.interact();
    check(p.workshop.stock()==stock&&p.workshop.recovery.distance(p.cam).is_none(),"Pack recovery")?;
    if photos{
        p.workshop.controls.connect();p.workshop.controls.connect();p.workshop.controls.connect();
        p.workshop.controls.hurt=0.76;p.workshop.controls.flash=1.;p.workshop.controls.harm=19;
        shot(p,r,out,"damage-hud",true)?;
        p.sheet(Some(dashboard::Sheet::Pause));
        p.desk.focus=7;
        shot(p,r,out,"report",true)?;
        p.sheet(None);
    }
    eprintln!("DEATH PASS seed={seed} delay / partial loss / save / home / recovery");
    eprintln!("BOROUGH PASS seed={seed} daytime trade / night closure / beds / deeds / salvage / {count} blueprint parts / reload");
    Ok(())
}
