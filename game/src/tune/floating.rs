//! Panel anchors use a fraction of the free space on the active display.
use super::{inside, rgba, Dock, Painter};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub rows: u8,
    position: [u16; 2],
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            rows: 0,
            position: [10000, 0],
        }
    }
}
impl Layout {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split(',');
        let rows = parts.next()?.parse().ok()?;
        let position = [parts.next()?.parse().ok()?, parts.next()?.parse().ok()?];
        (rows <= 2 && position.iter().all(|v| *v <= 10000) && parts.next().is_none())
            .then_some(Self { rows, position })
    }
    pub fn encode(self) -> String {
        format!("{},{},{}", self.rows, self.position[0], self.position[1])
    }
}

#[derive(Default)]
pub struct Floating {
    pub layout: Layout,
    grip: Option<[f32; 4]>,
    origin: [f32; 2],
    travel: [f32; 2],
    offset: Option<[f32; 2]>,
}
impl Floating {
    pub fn place(&mut self, area: [f32; 4], w: f32, h: f32, scale: f32) -> [f32; 4] {
        let mut rect = [0., 0., w, h];
        for i in 0..2 {
            let free = (area[i + 2] - area[i] - rect[i + 2]).max(0.);
            let margin = (8. * scale).min(free * 0.5);
            self.origin[i] = area[i] + margin;
            self.travel[i] = free - 2. * margin;
            rect[i] = self.origin[i] + self.travel[i] * f32::from(self.layout.position[i]) / 10000.;
        }
        rect
    }
    pub fn begin(&mut self, at: (f32, f32)) -> bool {
        if let Some(r) = self.grip.filter(|r| inside(*r, at)) {
            self.offset = Some([at.0 - r[0], at.1 - r[1]]);
            return true;
        }
        false
    }
    pub(super) fn set_live_grip(&mut self, rect:[f32;4]) {self.grip=Some(rect);}
    pub fn moving(&self) -> bool {
        self.offset.is_some()
    }
    pub fn motion(&mut self, at: (f32, f32)) {
        if let Some(offset) = self.offset {
            for (i, coord) in [at.0, at.1].into_iter().enumerate() {
                if self.travel[i] > 0. {
                    let value = (coord - offset[i] - self.origin[i]) / self.travel[i];
                    self.layout.position[i] = (value.clamp(0., 1.) * 10000.).round() as u16;
                }
            }
        }
    }
}

impl Dock {
    pub fn release_pointer(&mut self) {
        self.drag = None;
        if self.floating.offset.take().is_some() {
            self.layout_dirty = true;
        }
    }
    pub fn change_rows(&mut self, rows: u8) {
        self.release_pointer();
        // Returning from compact controls must not reuse another page's save slots.
        self.presets.open=false;
        self.floating.layout.rows = rows;
        self.layout_dirty = true;
        self.clear();
    }
    pub fn clear_grip(&mut self) {
        self.floating.grip = None;
    }
    pub fn panel_bar(
        &mut self,
        p: &mut Painter,
        rect: [f32; 4],
        s: f32,
        mouse: Option<(f32, f32)>,
        life: bool,
        glow: bool,
    ) {
        let [x, y, w, _] = rect;
        let rows = self.floating.layout.rows;
        let h = if rows == 2 { 64. } else { 34. } * s;
        p.rect(x, y, w, h, 11. * s, rgba(0x081d32, 0.96));
        let grip = [x, y, w - 245. * s, 34. * s];
        self.floating.grip = Some(grip);
        let hot = self.floating.moving() || mouse.is_some_and(|point| inside(grip, point));
        let ink = rgba(if hot { 0x91fce9 } else { 0x88c9df }, 1.);
        if rows != 0 && !hot && !self.paused && self.fps > 0. {
            let fps = if self.interpolating && self.measured>0. {self.measured} else {self.fps};
            let text = format!("{fps:.0} FPS");
            let size = (10.*s).min(10.*s*(grip[2]-4.*s)/p.measure(10.*s,true,&text).max(1.));
            let text_width = p.measure(size,true,&text);
            p.text(x+(grip[2]-text_width)*0.5,y+10.*s,size,true,ink,&text);
        } else {
            for j in 0..3 {
                for i in 0..2 {
                    p.rect(
                        x + (11. + i as f32 * 5.) * s,
                        y + (10.5 + j as f32 * 5.) * s,
                        2.8 * s,
                        2.8 * s,
                        1.4 * s,
                        ink,
                    );
                }
            }
        }
        let label = if self.paused { "Resume" } else { "Pause" };
        self.button(p,[x+w-244.*s,y+5.*s,52.*s,24.*s],s,label,500,self.paused,mouse);
        self.button(p,[x+w-189.*s,y+5.*s,40.*s,24.*s],s,"Live",501,true,mouse);
        for (i, (label, mode)) in [("1 row", 1), ("2 rows", 2), ("Full", 0)]
            .into_iter()
            .enumerate()
        {
            self.button(
                p,
                [
                    x + w - (146. - 48. * i as f32) * s,
                    y + 5. * s,
                    45. * s,
                    24. * s,
                ],
                s,
                label,
                70 + mode,
                rows == mode as u8,
                mouse,
            );
        }
        if rows == 2 {
            let width = (w - 28. * s) / 5.;
            for (i, (label, id, on)) in [
                (if self.cove { "Sites" } else { "Reef ›" }, if self.cove { 607 } else { 60 }, false),
                ("Time", 61, false),
                ("Life", 62, life),
                ("Glow", 63, glow),
                ("GPU", 23, false),
            ]
            .into_iter()
            .enumerate()
            {
                self.button(
                    p,
                    [
                        x + 6. * s + (width + 4. * s) * i as f32,
                        y + 34. * s,
                        width,
                        24. * s,
                    ],
                    s,
                    label,
                    id,
                    on,
                    mouse,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_works_in_every_layout_without_moving_or_saving_the_dock() {
        let mut p=Painter::new();
        for rows in 0..=2 {
            for scale in [0.75,1.,1.5,2.] {
                let mut dock=Dock::default();
                dock.floating.layout.rows=rows;
                for paused in [false,true] {
                    dock.paused=paused;
                    p.begin();
                    dock.clear();
                    dock.panel_bar(&mut p,[0.,0.,278.*scale,64.*scale],scale,None,true,true);
                    let center=(77.*scale,17.*scale);
                    assert!(dock.over_pause(center));
                    assert!(!dock.floating.begin(center));
                    assert!(!dock.over_pause((139.*scale,17.*scale)));
                    dock.press(center);
                    assert_eq!(dock.action.take(),Some(crate::sys::tray::TrayCmd::TogglePause));
                    assert!(!dock.layout_dirty && !dock.dirty);
                }
            }
        }
    }
    #[test]
    fn compact_buttons_drag_and_restore_are_independent() {
        let mut p = Painter::new();
        let mut d = Dock {
            tab: 2,
            ..Default::default()
        };
        for scale in [0.75, 1., 1.5, 2.] {
            d.clear();
            p.begin();
            d.panel_bar(
                &mut p,
                [0., 0., 278. * scale, 34. * scale],
                scale,
                None,
                true,
                true,
            );
            assert!(!d.floating.begin((192. * scale, 17. * scale)));
            d.press((192. * scale, 17. * scale));
            assert_eq!(d.floating.layout.rows, 2);
            d.panel_bar(
                &mut p,
                [0., 0., 278. * scale, 64. * scale],
                scale,
                None,
                true,
                true,
            );
            d.press((244. * scale, 45. * scale));
            assert_eq!((d.tab, d.floating.layout.rows), (3, 0));
            assert!(d.drag.is_none());
            d.panel_bar(
                &mut p,
                [0., 0., 278. * scale, 34. * scale],
                scale,
                None,
                true,
                true,
            );
            d.press((135. * scale, 17. * scale));
            assert_eq!(d.floating.layout.rows, 1);
            d.panel_bar(
                &mut p,
                [0., 0., 278. * scale, 34. * scale],
                scale,
                None,
                true,
                true,
            );
            d.press((245. * scale, 17. * scale));
            assert_eq!((d.tab, d.floating.layout.rows), (3, 0));
        }
    }
    #[test]
    fn drag_stays_in_display_and_survives_resize() {
        let mut d = Dock::default();
        let area = [1280., 0., 2560., 720.];
        let r = d.floating.place(area, 278., 34., 1.);
        d.panel_bar(&mut Painter::new(), r, 1., None, false, false);
        assert!(d.floating.begin((r[0] + 10., r[1] + 12.)));
        d.floating.motion((1510., 212.));
        let moved = d.floating.place(area, 278., 34., 1.);
        assert!((moved[0] - 1500.).abs() < 0.1 && (moved[1] - 200.).abs() < 0.1);
        d.floating.motion((-100., 900.));
        d.release_pointer();
        assert!(d.layout_dirty && !d.floating.moving());
        assert_eq!(
            d.floating.place([0., 0., 640., 480.], 278., 456., 1.),
            [8., 16., 278., 456.]
        );
        assert_eq!(
            Layout::parse(&d.floating.layout.encode()),
            Some(d.floating.layout)
        );
        assert_eq!(Layout::parse("3,0,0"), None);
        assert_eq!(Layout::parse("1,10100,5"), None);
    }
}
