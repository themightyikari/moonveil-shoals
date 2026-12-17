//! The same site, spacing and stock checks drive the preview and the commit.
use super::*;

struct CropRow {
    sites: Vec<(garden::Plot, Result<&'static str, &'static str>)>,
    issue: Option<&'static str>,
}

fn offsets(rot: u8, count: u8) -> impl Iterator<Item = Vec3> {
    let axis = [Vec3::X, -Vec3::Z, -Vec3::X, Vec3::Z][(rot % 4) as usize];
    let n = count.clamp(1, 3);
    (0..n).map(move |i| axis * ((i as f32 - (n - 1) as f32 * 0.5) * 1.64))
}

impl Workshop {
    pub(super) fn save_fieldwork(&self) -> Value {
        json!({
            "row": self.row_count.clamp(1,3),
            "direction": if (151..=162).contains(&self.tool) { self.turn % 4 } else { 0 },
            "reference_mm": self.datum.map(|h| (h * 1000.).round() as i32)
        })
    }
    pub(super) fn restore_fieldwork(&mut self, data: &Value) {
        self.row_count = data["row"].as_u64().unwrap_or(1).clamp(1, 3) as u8;
        if (151..=162).contains(&self.tool) {
            self.turn = (data["direction"].as_u64().unwrap_or(0) % 4) as u8;
        }
        if matches!(self.tool, 3 | garden::GRADE) {
            self.datum = data["reference_mm"]
                .as_i64()
                .filter(|h| (-16000..=112000).contains(h))
                .map(|h| h as f32 / 1000.);
        }
    }
    pub(super) fn sample_grade(&mut self, c: Camera) {
        self.datum = if c.motion.foot {
            dig::target(c.eye, c.dir()).map(|p| p.y)
        } else {
            None
        };
    }

    fn crop_row(&self, c: Camera) -> CropRow {
        let (centre, ok) = camp::ground(c);
        let count = self.row_count.clamp(1, 3);
        let mut sites = Vec::with_capacity(count as usize);
        let mut candidates = Vec::with_capacity(count as usize);
        let mut issue = if self
            .sea
            .holder(homestead::equipment_for(self.tool))
            .is_some()
        {
            Some("Retrieve your planting tool from the boat")
        } else if self.garden.seeds < count as u32 {
            Some("Need more seeds. Cut grass or use the nursery")
        } else {
            None
        };
        let stock = self.stock();
        for (i, off) in offsets(self.turn, count).enumerate() {
            let mut q = centre + off;
            if off != Vec3::ZERO {
                q.y = terrain::rock_top(q.x, q.z);
            }
            let (mut plot, result) = self.garden.preview_at(
                c,
                self.tool,
                self.turn,
                self.bag.day,
                stock,
                &self.bag,
                &self.camp,
                (q, ok),
            );
            plot.id = plot.id.saturating_add(i as u64);
            candidates.push(plot);
            sites.push((plot, result));
        }
        if issue.is_none() && sites.iter().all(|(_, r)| r.is_ok()) {
            issue = self.garden.check_plan(&candidates, c.eye).err();
        }
        CropRow { sites, issue }
    }
    pub(super) fn plant_row(&mut self, c: Camera) -> Result<String, String> {
        let row = self.crop_row(c);
        if let Some(why) = row.issue {
            return Err(why.into());
        }
        if let Some(msg) = row.sites.iter().find_map(|(_, r)| r.err()) {
            return Err(msg.into());
        }
        // No material or growth change until every site and the total cost pass.
        let mut stock = self.stock();
        let n = row.sites.len();
        for (b, _) in row.sites {
            self.garden.place(b, &mut stock);
        }
        self.apply_stock(stock);
        self.sound = 7;
        self.bag.invalidate();
        Ok(format!(
            "Planted {n}   /   {}   /   {} seeds left",
            name(self.tool),
            self.garden.seeds
        ))
    }

    pub(super) fn crop_preview(&mut self, c: Camera) -> String {
        let row = self.crop_row(c);
        let first_issue = row
            .issue
            .or_else(|| row.sites.iter().find_map(|(_, r)| r.err()));
        let info = row
            .sites
            .first()
            .and_then(|(_, r)| r.ok())
            .unwrap_or("Ready");
        let n = row.sites.len();
        for (mut b, r) in row.sites {
            b.growth = 0.52;
            let from = self.ghost.vtx.len();
            b.render(&mut self.ghost);
            let valid = row.issue.is_none() && r.is_ok();
            for v in &mut self.ghost.vtx[from..] {
                v.aux = if valid { 1. } else { 0. };
            }
            self.soil_ring(b.p, 0.72, valid);
        }
        let hint = first_issue.unwrap_or(info);
        if first_issue.is_some() && n > 1 {
            format!("Row blocked   {n}/{} seeds   {hint}", self.garden.seeds)
        } else {
            format!("{n}/{} seeds   {hint}", self.garden.seeds)
        }
    }

    fn soil_ring(&mut self, at: Vec3, radius: f32, valid: bool) {
        let color = if valid {
            vec3(0.17, 1.86, 0.64)
        } else {
            vec3(2.7, 0.16, 0.06)
        };
        let base = self.guide.vtx.len() as u32;
        for i in 0..40 {
            let a = i as f32 * std::f32::consts::TAU / 40.;
            for r in [radius - 0.042, radius] {
                let p = at + vec3(a.sin(), 0., a.cos()) * r;
                let h = terrain::floor(p.x, p.z).clamp(at.y - 0.64, at.y + 0.64);
                self.guide.v(p.with_y(h + 0.069), Vec3::Y, color, 2., 0.);
            }
            let j = base + 2 * i;
            let k = base + 2 * ((i + 1) % 40);
            self.guide.quad(j, k, k + 1, j + 1);
            self.guide.quad(j + 1, k + 1, k, j);
        }
    }

    fn open_ground(&self, c: Camera, r: f32) -> Result<Vec3, &'static str> {
        if !c.motion.foot {
            return Err("Stand on dry ground first");
        }
        if self
            .sea
            .holder(homestead::equipment_for(self.tool))
            .is_some()
        {
            return Err("Retrieve the tool from your boat");
        }
        let p = dig::aim(c.eye, c.dir())?;
        if p.distance(c.eye) > 6.6 {
            return Err("Move closer to this patch");
        }
        if self.bag.protects(p, r)
            || self.camp.protected(p, r)
            || garden::protects(p, r)
            || construction::plot(p, r)
            || borough::reserved(p)
        {
            return Err("Leave space around structures and garden beds");
        }
        Ok(p)
    }
    fn planting_site(&self, c: Camera) -> Result<Vec3, &'static str> {
        let tree = self.tool == 38;
        if tree && self.bag.seeds == 0 {
            return Err("Fell trees to find seeds");
        }
        if !tree && self.bag.grass == 0 {
            return Err("Cut grass with the machete or axe");
        }
        let p = self.open_ground(c, if tree { 0.90 } else { 0.60 })?;
        husbandry::preview(p, tree)?;
        Ok(p)
    }

    pub(super) fn sow(&mut self, c: Camera) -> Result<String, String> {
        let p = self.planting_site(c)?;
        let tree = self.tool == 38;
        husbandry::plant(p, tree)?;
        self.sound = 7;
        if tree {
            self.bag.seeds -= 1;
            Ok(format!(
                "Planted a sapling   /   {} seeds left",
                self.bag.seeds
            ))
        } else {
            self.garden.erase_surface(p, 1.12);
            self.bag.grass -= 1;
            Ok(format!("Sowed grass   /   {} seeds left", self.bag.grass))
        }
    }

    pub(super) fn seed_preview(&mut self, c: Camera) -> String {
        let check = self.planting_site(c);
        let tree = self.tool == 38;
        if let Some(at) = check.ok().or_else(|| dig::target(c.eye, c.dir())) {
            self.soil_ring(at, if tree { 1.225 } else { 0.48 }, check.is_ok());
        }
        match check {
            Ok(_) if tree => format!(
                "1/{} tree seeds   Leave space for the crown",
                self.bag.seeds
            ),
            Ok(_) => format!("1/{} grass seeds   Restore this patch", self.bag.grass),
            Err(why) => why.into(),
        }
    }

    fn surface_site(&self, c: Camera) -> Result<Vec3, &'static str> {
        let path = self.tool == garden::PATH;
        let radius = garden::Garden::ground_radius(path);
        // The fringe extends past the 1.28 m bed, including beneath
        // irrigation hardware. Check the working area against fittings.
        let p = self.open_ground(c, radius.min(0.68))?;
        if p.y < 0.23 {
            return Err("Work above the tide line");
        }
        if logging::protects(p, radius.min(0.68)) {
            return Err("Clear nearby roots first");
        }
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let q = p + vec3(a.sin(), 0., a.cos()) * (radius * 0.82).min(0.64);
            let h = terrain::floor(q.x, q.z);
            if h < 0.10 || (h - p.y).abs() > if path { 0.48 } else { 0.35 } {
                return Err("Find dry soil or level the ground first");
            }
            if (h - terrain::rock_top(q.x, q.z)).abs() > 0.18 {
                return Err("Choose open ground away from stone");
            }
        }
        self.garden.check_surface(p, path)?;
        Ok(p)
    }

    pub(super) fn prepare_surface(&mut self, c: Camera) -> Result<String, String> {
        let p = self.surface_site(c)?;
        let path = self.tool == garden::PATH;
        self.garden.prepare(p, path);
        self.sound = 6;
        self.bag.invalidate();
        Ok(if path {
            "Pressed a dirt path"
        } else {
            "Soil tilled   /   Choose a crop to plant"
        }
        .into())
    }

    pub(super) fn surface_preview(&mut self, c: Camera) -> String {
        let check = self.surface_site(c);
        let path = self.tool == garden::PATH;
        if let Some(at) = check.ok().or_else(|| dig::target(c.eye, c.dir())) {
            self.soil_ring(at, garden::Garden::ground_radius(path), check.is_ok());
        }
        check.err().unwrap_or_else(|| help(self.tool)).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fieldwork_reference_is_explicit_and_bounded() {
        let mut w = Workshop::default();
        w.tool = garden::GRADE;
        w.datum = Some(-1.245);
        let data = w.save_fieldwork();
        w.restore_fieldwork(&Value::Null);
        assert_eq!(w.datum, None);
        w.restore_fieldwork(&data);
        assert_eq!(w.datum, Some(-1.245));
        w.restore_fieldwork(&json!({"reference_mm":i64::MAX,"row":200}));
        assert_eq!(w.datum, None);
        assert_eq!(w.row_count, 3);
        w.tool = 152;
        w.turn = 3;
        let data = w.save_fieldwork();
        w.restore_fieldwork(&Value::Null);
        assert_eq!((w.row_count, w.turn), (1, 0));
        w.restore_fieldwork(&data);
        assert_eq!((w.row_count, w.turn), (3, 3));
    }
    #[test]
    fn rows_rotate_around_the_cursor_and_keep_the_beds_apart() {
        for rotation in 0..4 {
            for count in 1..=3 {
                let placed: Vec<_> = offsets(rotation, count).collect();
                assert_eq!(placed.len(), count as usize);
                assert!(placed.iter().copied().sum::<Vec3>().length() < 0.0001);
                assert!(placed.windows(2).all(|s| s[0].distance(s[1]) > 1.28));
            }
        }
        assert_eq!(offsets(0, 0).count(), 1);
        assert_eq!(offsets(1, 255).count(), 3);
        assert!(offsets(1, 3).all(|p| p.x == 0.));
    }
}
