//! One signed 64 m address per water column. The horizon is immutable.
//! Each replacement is published only after its last aligned queue write.
//! Queued commands retain the old wgpu buffers until the GPU is finished.
use super::*;
mod route;
mod travel;
use route::Route;
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Mutex,
    },
    thread::{self, JoinHandle},
};
const SIDE: i32 = 32;
const N: usize = 1024;
const MIB: usize = 1 << 20;
const TRANSFER: usize = 4 * MIB;
// One queue write is still at most 4 MiB. At low frame rates allow extra
// writes while there is CPU time left, independently of the worker pool.
const BURST: usize = 4 * TRANSFER;
const WRITE_TIME: std::time::Duration = std::time::Duration::from_millis(3);
const WORK: usize = 5;
const GUARD: f32 = 26.;
// A stationary viewer can need several full-detail tiles just outside
// the swim guard. Do not evict one while ensure() is awaiting another.
fn arrival_ring(low: bool) -> f32 {
    if low {
        GUARD
    } else {
        42.
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Address(usize);
impl Address {
    fn ij(self) -> (i32, i32) {
        (self.0 as i32 % SIDE - 16, self.0 as i32 / SIDE - 16)
    }
    fn origin(self) -> Vec3 {
        let (x, z) = self.ij();
        vec3(x as f32 * 64., 0., z as f32 * 64.)
    }
    fn id(self) -> u32 {
        self.0 as u32 + 1
    }
    fn dist(self, eye: Vec3) -> f32 {
        let c = self.origin() + vec3(32., 0., 32.);
        ((vec2(c.x - eye.x, c.z - eye.z).abs() - Vec2::splat(32.)).max(Vec2::ZERO)).length()
    }
    fn local(self, m: &mut Mesh) {
        let o = self.origin();
        for v in &mut m.vtx {
            v.p = (Vec3::from(v.p) - o).into();
        }
    }
}
struct Horizon {
    all: Draw,
    slices: Vec<Shelf>,
}
pub(super) struct Shelf {
    address: Address,
    range: std::ops::Range<u32>,
    bounds: Option<(Vec3, Vec3)>,
}
// Measure after coarse trench strips have been attached. These strips can
// extend into the adjacent column. A 64 m tile guess would miss their tips.
fn shelf_bounds(m: &Mesh) -> Option<(Vec3, Vec3)> {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for v in &m.vtx {
        // The rigid branch of vs_land applies only the instance origin.
        // Fall back to the column if future content can sway or swim.
        if v.mat >= 3.5 {
            return None;
        }
        let p = Vec3::from(v.p);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let margin = Vec3::splat(0.1);
    (!m.vtx.is_empty()).then_some((lo - margin, hi + margin))
}
impl Horizon {
    fn build() -> (Mesh, Vec<Shelf>) {
        let threads: Vec<_> = (0..4)
            .map(|t| {
                thread::spawn(move || {
                    let mut sea = Mesh::default();
                    let mut ranges = Vec::new();
                    for id in t * N / 4..(t + 1) * N / 4 {
                        let a = Address(id);
                        let (i, j) = a.ij();
                        let mut m = terrain::tile(i, j, false);
                        if m.idx.is_empty() {
                            continue;
                        }
                        botany::seabed_light(&mut m);
                        super::super::coast::sand(&mut m);
                        super::super::trenches::horizon(&mut m, i, j);
                        let bounds = shelf_bounds(&m);
                        a.local(&mut m);
                        let start = sea.idx.len() as u32;
                        append(&mut sea, m);
                        ranges.push(Shelf {
                            address: a,
                            range: start..sea.idx.len() as u32,
                            bounds,
                        });
                    }
                    (sea, ranges)
                })
            })
            .collect();
        let mut all = Mesh::default();
        let mut slices = Vec::new();
        for t in threads {
            let (m, r) = t.join().expect("ocean horizon");
            let base = all.idx.len() as u32;
            slices.extend(r.into_iter().map(|mut s| {
                s.range = s.range.start + base..s.range.end + base;
                s
            }));
            append(&mut all, m);
        }
        (all, slices)
    }
}
fn append(m: &mut Mesh, mut extra: Mesh) {
    let base = m.vtx.len() as u32;
    for mut site in extra.harvest.drain(..) {
        site.shift(base as usize);
        m.harvest.push(site);
    }
    m.idx.extend(extra.idx.into_iter().map(|n| base + n));
    m.vtx.append(&mut extra.vtx);
}
#[derive(Copy, Clone, Debug)]
struct Job {
    a: Address,
    fine: bool,
    epoch: u64,
}
struct Product {
    batches: Vec<sectors::Batch>,
    original: u32,
    job: Job,
    mesh: Mesh,
    swimmers: Vec<shoal::Swimmer>,
    shape: Option<clearance::Tile>,
}
fn produce(job: Job, epoch: &AtomicU64) -> Option<Product> {
    if epoch.load(Ordering::Acquire) != job.epoch {
        return None;
    }
    let (i, j) = job.a.ij();
    let mut m = if job.fine {
        let mut ground = terrain::tile(i, j, true);
        botany::seabed_light(&mut ground);
        super::super::coast::sand(&mut ground);
        ground
    } else {
        Mesh::default()
    };
    if epoch.load(Ordering::Acquire) != job.epoch {
        return None;
    }
    let mut flora = botany::tile(i, j, job.fine);
    if job.fine {
        discoveries::populate(&mut flora, i, j);
        super::super::hollows::populate(&mut flora, i, j, super::super::world::active().seed);
        super::super::driftbeds::populate(&mut flora, i, j, super::super::world::active().seed);
    }
    if epoch.load(Ordering::Acquire) != job.epoch {
        return None;
    }
    let mut shape = job.fine.then(|| {
        let mut t = clearance::build(&flora);
        let mut colonies = Mesh::default();
        mantle::fill(&mut colonies, i, j, &flora);
        t.add_blocks(&colonies.blocks);
        t.add_soft_blocks(&colonies.soft);
        t.jets = std::mem::take(&mut colonies.jets);
        t.features = std::mem::take(&mut colonies.features);
        t.features.append(&mut flora.features);
        super::super::hollows::foragers(&mut t, &flora);
        botany::benthic::settle(&mut colonies, &mut t, &flora, i, j);
        super::super::tidepool::settle(&mut colonies, &mut t, &flora, i, j);
        append(&mut m, colonies);
        t
    });
    let mut swimmers = shoal::take(&mut flora);
    if job.fine {
        shoal::visitors(&mut swimmers, i, j);
    }
    if job.fine {
        super::super::terns::build(&mut m, i, j);
        let mineral = super::super::trenches::dress(&mut m, i, j);
        if let Some(t) = &mut shape {
            t.add_blocks(&mineral);
        }
    }
    append(&mut m, flora);
    job.a.local(&mut m);
    let (batches, original) = if world::active().generator >= 11 && !m.idx.is_empty() {
        sectors::partition(&mut m, job.a.origin())
    } else {
        (Vec::new(), m.idx.len() as u32)
    };
    Some(Product {
        batches,
        original,
        job,
        mesh: m,
        swimmers,
        shape,
    })
}
struct Transfer {
    data: Product,
    draw: Option<Draw>,
    sent: usize,
    total: usize,
}
impl Transfer {
    fn new(d: &wgpu::Device, mut data: Product) -> Self {
        let m = &data.mesh;
        let alloc = |size: usize, usage| {
            d.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Reef tile"),
                size: size as u64,
                usage: wgpu::BufferUsages::COPY_DST | usage,
                mapped_at_creation: false,
            })
        };
        let vb = m.vtx.len() * std::mem::size_of::<Vertex>();
        let ib = m.idx.len() * 4;
        let draw = (!m.idx.is_empty()).then(|| Draw {
            batches: std::mem::take(&mut data.batches),
            vb: alloc(
                vb,
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_SRC,
            ),
            ib: alloc(ib, wgpu::BufferUsages::INDEX),
            count: data.original,
        });
        let total = if draw.is_some() { vb + ib } else { 0 };
        Self {
            data,
            draw,
            sent: 0,
            total,
        }
    }
    fn write(&mut self, q: &wgpu::Queue, left: &mut usize) -> bool {
        if let Some(gpu) = &self.draw {
            let m = &self.data.mesh;
            let mut base = 0;
            for (buf, src) in [
                (&gpu.vb, bytemuck::cast_slice::<_, u8>(&m.vtx)),
                (&gpu.ib, bytemuck::cast_slice::<_, u8>(&m.idx)),
            ] {
                let from = self.sent - base;
                if from < src.len() {
                    let count = (src.len() - from).min(*left);
                    if count > 0 {
                        q.write_buffer(buf, from as u64, &src[from..from + count]);
                    }
                    self.sent += count;
                    *left -= count;
                    if *left == 0 {
                        break;
                    }
                }
                base += src.len();
            }
        }
        self.sent == self.total
    }
}
struct Live {
    swimmers: Vec<shoal::Swimmer>,
    draw: Option<Draw>,
    fine: bool,
    bytes: usize,
}
pub(super) struct Stream {
    recycle: Option<mpsc::SyncSender<(Mesh, Option<clearance::Tile>)>>,
    horizon: Horizon,
    live: Vec<Option<Live>>,
    waiting: [bool; N],
    used: usize,
    limit: usize,
    partial: Option<Transfer>,
    pending: Vec<Product>,
    sizes: Vec<[usize; 2]>,
    send: Option<mpsc::SyncSender<Job>>,
    done: mpsc::Receiver<(Job, Result<Option<Product>, ()>)>,
    pool: Vec<JoinHandle<()>>,
    epoch: Arc<AtomicU64>,
    queued: usize,
    goal: Vec3,
    safe: Vec3,
    quota: usize,
    peak: usize,
    published: u64,
    retired: u64,
    aborted: u64,
}
impl Drop for Stream {
    fn drop(&mut self) {
        self.stop()
    }
}
impl Stream {
    fn new(horizon: Horizon, p: Vec3) -> Self {
        let (send, rx) = mpsc::sync_channel::<Job>(WORK);
        let (tx, done) = mpsc::channel();
        let epoch = Arc::new(AtomicU64::new(1));
        let rx = Arc::new(Mutex::new(rx));
        let mut pool = Vec::new();
        // A crossing can expose all four corners of a cell at once.
        // Leave smaller CPUs with the original worker count.
        let workers = if thread::available_parallelism().map_or(0, |n| n.get()) >= 12 {
            4
        } else {
            3
        };
        for _ in 0..workers {
            let (tx, rx, epoch) = (tx.clone(), rx.clone(), epoch.clone());
            pool.push(thread::spawn(move || loop {
                let job = { rx.lock().unwrap().recv() };
                let Ok(job) = job else { break };
                let res = std::panic::catch_unwind(|| produce(job, &epoch)).map_err(|_| ());
                if tx.send((job, res)).is_err() {
                    break;
                }
            }));
        }
        let (release, old) = mpsc::sync_channel::<(Mesh, Option<clearance::Tile>)>(12);
        pool.push(thread::spawn(move || {
            while let Ok(data) = old.recv() {
                drop(data)
            }
        }));
        Self {
            recycle: Some(release),
            horizon,
            live: (0..N).map(|_| None).collect(),
            waiting: [false; N],
            used: 0,
            limit: 580 * MIB,
            partial: None,
            pending: Vec::with_capacity(WORK),
            sizes: vec![[0; 2]; N],
            send: Some(send),
            done,
            pool,
            epoch,
            queued: 0,
            goal: p,
            safe: p,
            quota: BURST,
            peak: 0,
            published: 0,
            retired: 0,
            aborted: 0,
        }
    }
    pub(super) fn stop(&mut self) {
        self.epoch.fetch_add(1, Ordering::AcqRel);
        self.send.take();
        self.recycle.take();
        for h in self.pool.drain(..) {
            let _ = h.join();
        }
    }
    fn discard(&mut self, a: Address) {
        if let Some(v) = self.live[a.0].take() {
            crate::island::salvage::retire(a.0);
            self.used -= v.bytes;
            if v.fine {
                let (i, j) = a.ij();
                let old = clearance::retire(i, j);
                let _ = self
                    .recycle
                    .as_ref()
                    .unwrap()
                    .try_send((Mesh::default(), old));
            }
            self.retired += 1;
        }
    }
    fn ready(&self, eye: Vec3, r: f32) -> bool {
        (0..N).all(|k| Address(k).dist(eye) > r || self.live[k].as_ref().is_some_and(|t| t.fine))
    }
    fn cancel(&mut self, data: Product) {
        self.waiting[data.job.a.0] = false;
        self.aborted += 1;
        let _ = self
            .recycle
            .as_ref()
            .unwrap()
            .try_send((data.mesh, data.shape));
    }
    fn advance(
        &mut self,
        d: &wgpu::Device,
        q: &wgpu::Queue,
        eye: Vec3,
        vel: Vec3,
    ) -> Result<bool, String> {
        if eye.distance_squared(self.goal) > 96. * 96. {
            self.epoch.fetch_add(1, Ordering::AcqRel);
            if let Some(x) = self.partial.take() {
                self.cancel(x.data);
            }
            while let Some(p) = self.pending.pop() {
                self.cancel(p);
            }
        }
        self.goal = eye;
        let version = self.epoch.load(Ordering::Acquire);
        let low = self.limit < 220 * MIB;
        let route = Route::new(eye, vel, low);
        let near = if low {
            32.
        } else {
            66. + (vel.y.abs() * 2.).min(22.)
        };
        // Worker completion order says nothing about which tile the player
        // will reach first. Keep finished jobs inside the existing WORK cap.
        while let Ok((job, res)) = self.done.try_recv() {
            self.queued -= 1;
            if job.epoch != version {
                if let Ok(Some(data)) = res {
                    self.cancel(data);
                } else {
                    self.waiting[job.a.0] = false;
                    self.aborted += 1;
                }
            } else if let Some(data) =
                res.map_err(|_| format!("Reef tile {:?} stopped", job.a.ij()))?
            {
                self.pending.push(data);
            } else {
                self.waiting[job.a.0] = false;
            }
        }
        let limit = self.quota;
        let mut left = limit;
        let start = Instant::now();
        for _ in 0..WORK {
            if self.partial.is_none() {
                let Some((index, _)) = self.pending.iter().enumerate().min_by(|(_, a), (_, b)| {
                    route
                        .priority(a.job.a, a.job.fine)
                        .total_cmp(&route.priority(b.job.a, b.job.fine))
                }) else {
                    break;
                };
                let data = self.pending.swap_remove(index);
                self.partial = Some(Transfer::new(d, data));
            }
            let t = self.partial.as_mut().unwrap();
            let job = t.data.job;
            let a = job.a;
            // A reversal can invalidate an in-flight demotion. Never replace
            // the detailed terrain or its collider while either end needs it.
            if !job.fine
                && (route.protected(a)
                    || self.live[a.0].as_ref().is_some_and(|t| t.fine)
                        && (route.score(a) <= near + 12. || a.dist(self.safe) <= GUARD + 3.))
            {
                let t = self.partial.take().unwrap();
                self.cancel(t.data);
                continue;
            }
            loop {
                let chunk = left.min(TRANSFER);
                let mut unused = chunk;
                let complete = t.write(q, &mut unused);
                left -= chunk - unused;
                if complete || left == 0 || start.elapsed() >= WRITE_TIME {
                    break;
                }
            }
            if t.sent < t.total {
                break;
            }
            let mut t = self.partial.take().unwrap();
            let (i, j) = a.ij();
            self.waiting[a.0] = false;
            self.discard(a);
            let mut bytes = t.total + std::mem::size_of_val(t.data.swimmers.as_slice());
            bytes += std::mem::size_of_val(t.data.mesh.harvest.as_slice());
            crate::island::salvage::publish(
                a.0,
                job.fine,
                std::mem::take(&mut t.data.mesh.harvest),
            );
            if let Some(shape) = t.data.shape {
                bytes += shape.bytes();
                clearance::publish(i, j, shape);
            }
            self.live[a.0] = Some(Live {
                swimmers: t.data.swimmers,
                draw: t.draw,
                fine: job.fine,
                bytes,
            });
            self.sizes[a.0][usize::from(job.fine)] = bytes;
            self.used += bytes;
            self.published += 1;
            let _ = self.recycle.as_ref().unwrap().try_send((t.data.mesh, None));
            if left == 0 || start.elapsed() >= WRITE_TIME {
                break;
            }
        }
        crate::island::salvage::flush(d, q, |k| {
            self.live[k].as_ref()?.draw.as_ref().map(|g| &g.vb)
        });
        self.peak = self.peak.max(limit - left);
        let arrival = eye.distance(self.safe) > 28. && self.limit >= 220 * MIB;
        let can_move = self.ready(eye, if arrival { arrival_ring(low) } else { GUARD });
        if can_move {
            self.safe = eye;
        }
        let far = if low { 74. } else { 152. };
        // While the protected neighborhood is incomplete, distant scenery
        // must not block one of the few outstanding uploads.
        let urgent = !self.ready(eye, arrival_ring(low));
        let mut candidates = Vec::with_capacity(70);
        let mut evict = Vec::new();
        for k in 0..N {
            let a = Address(k);
            let dist = a.dist(eye);
            let score = route.score(a);
            let needed = route.protected(a);
            let pin = needed || a.dist(self.safe) <= GUARD + 3.;
            let fine = needed || score <= near;
            if let Some(v) = &self.live[k] {
                let detail = v.fine;
                if !pin && score > far + 34. {
                    self.discard(a);
                    continue;
                }
                // Keep an already-resident fine neighbor through a turn.
                // A directional prediction alone drops the rear diagonal
                // whenever the swimmer slows or reverses at a corner.
                let coasting = !low && detail && vel.length_squared() > 0.01 && dist < 64.;
                if !pin && !coasting && self.used > self.limit {
                    evict.push((score, a));
                }
                if detail == fine || (detail && (pin || score <= near + 23.)) || score > far {
                    continue;
                }
            }
            // A single detailed column can exceed half the cache. Remember its
            // actual size so evicting it does not immediately queue it again.
            let extra = self.sizes[k][usize::from(fine)]
                .saturating_sub(self.live[k].as_ref().map_or(0, |v| v.bytes));
            if (!urgent || needed)
                && score <= far
                && !self.waiting[k]
                && (needed || self.used + extra < self.limit)
            {
                candidates.push((route.priority(a, fine), a, fine));
            }
        }
        evict.sort_unstable_by(|x, y| y.0.total_cmp(&x.0));
        for (_, a) in evict {
            if self.used <= self.limit {
                break;
            }
            self.discard(a);
        }
        candidates.sort_unstable_by(|x, y| x.0.total_cmp(&y.0));
        for (_, a, fine) in candidates {
            let outstanding =
                self.queued + self.pending.len() + usize::from(self.partial.is_some());
            // Leave capacity for a turn even when background scenery is busy.
            if outstanding >= WORK || (outstanding >= WORK - 2 && !route.protected(a)) {
                break;
            }
            let job = Job {
                a,
                fine,
                epoch: version,
            };
            self.send
                .as_ref()
                .unwrap()
                .try_send(job)
                .map_err(|_| "Ocean worker unavailable")?;
            self.queued += 1;
            self.waiting[a.0] = true;
        }
        Ok(can_move)
    }
    pub(super) fn shadow(
        &self,
        p: &mut wgpu::RenderPass<'_>,
        cam: Camera,
        view: &sectors::SunView,
    ) {
        let h = &self.horizon;
        p.set_vertex_buffer(0, h.all.vb.slice(..));
        p.set_index_buffer(h.all.ib.slice(..), wgpu::IndexFormat::Uint32);
        for s in &h.slices {
            let a = s.address;
            if a.dist(cam.eye) < 420.
                && !self.live[a.0].as_ref().is_some_and(|t| t.fine)
                && s.bounds.is_none_or(|(lo, hi)| view.touches(lo, hi))
            {
                p.draw_indexed(s.range.clone(), 0, a.id()..a.id() + 1);
            }
        }
        for (k, t) in self.live.iter().enumerate() {
            let Some(g) = t.as_ref().and_then(|v| v.draw.as_ref()) else {
                continue;
            };
            let a = Address(k);
            g.shadows(p, view, a.id());
        }
    }
    pub(super) fn swimmers(&self) -> impl Iterator<Item = &shoal::Swimmer> {
        self.live.iter().flatten().flat_map(|t| t.swimmers.iter())
    }
    pub(super) fn draw(
        &self,
        p: &mut wgpu::RenderPass<'_>,
        cam: Camera,
        view: &sectors::View,
        distant: bool,
    ) -> u64 {
        let split = world::active().generator >= 5;
        let dir = cam.dir();
        let far = if cam.eye.y < -2. { 310. } else { 1090. };
        let visible = |a: Address| {
            let c = a.origin() + vec3(32., -42., 32.) - cam.eye;
            dir.dot(c) > -113.
                && a.dist(cam.eye) < far
                && view.sees(
                    a.origin() - vec3(18., 134., 18.),
                    a.origin() + vec3(82., 80., 82.),
                )
        };
        if !distant {
            let mut nearby: Vec<_> = self
                .live
                .iter()
                .enumerate()
                .filter_map(|(k, t)| {
                    let g = t.as_ref()?.draw.as_ref()?;
                    let a = Address(k);
                    visible(a).then(|| (a.dist(cam.eye), a, g))
                })
                .collect();
            nearby.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            for (_, a, g) in nearby {
                g.visible(p, view, a.id());
            }
        }
        let h = &self.horizon;
        p.set_vertex_buffer(0, h.all.vb.slice(..));
        p.set_index_buffer(h.all.ib.slice(..), wgpu::IndexFormat::Uint32);
        let mut horizon_count = 0;
        for s in &h.slices {
            let a = s.address;
            if (!split || (a.dist(cam.eye) >= 260.) == distant)
                && !self.live[a.0].as_ref().is_some_and(|t| t.fine)
                && visible(a)
                && s.bounds.is_none_or(|(lo, hi)| view.surface_visible(lo, hi))
            {
                horizon_count += u64::from((s.range.end - s.range.start) / 3);
                p.draw_indexed(s.range.clone(), 0, a.id()..a.id() + 1);
            }
        }
        horizon_count
    }
}

pub(super) type Skyline = JoinHandle<(Mesh, Vec<Shelf>)>;
pub(super) fn skyline() -> Option<Skyline> {
    (world::active().generator >= 4).then(|| thread::spawn(Horizon::build))
}
impl Render {
    pub fn stop_stream(&mut self) {
        if let Some(s) = self.stream.as_mut() {
            s.stop();
        }
    }
    pub(super) fn start_stream(&mut self, cam: Camera, sky: Option<Skyline>) -> Result<(), String> {
        self.stream = None;
        crate::island::salvage::clear_stream();
        self.waiting = false;
        self.previous = cam;
        if let Some(h) = sky {
            let (m, slices) = h.join().map_err(|_| "Horizon build stopped")?;
            eprintln!(
                "Horizon: {} sectors, {} triangles",
                slices.len(),
                m.idx.len() / 3
            );
            let all = Draw::new(&self.gpu.device, &m.vtx, &m.idx);
            self.stream = Some(Stream::new(Horizon { all, slices }, cam.eye));
            complete(Step::Geometry);
            self.ensure(cam)?;
        }
        Ok(())
    }
    pub fn advance(&mut self, cam: Camera, v: Vec3) -> Result<bool, String> {
        if crate::island::salvage::changed() {
            self.shadow_day = -1.;
        }
        if let Some(flora) = self.objects.get(1) {
            crate::island::salvage::resident_flush(&self.gpu.device, &self.gpu.queue, &flora.vb);
        }
        let Some(stream) = self.stream.as_mut() else {
            return Ok(true);
        };
        let ready = stream.advance(&self.gpu.device, &self.gpu.queue, cam.eye, v)?;
        if ready {
            if self.previous.eye.distance(cam.eye) > 56. {
                self.shadow_day = -1.;
            }
            self.previous = cam;
        }
        Ok(ready)
    }
    pub fn ensure(&mut self, cam: Camera) -> Result<(), String> {
        let start = Instant::now();
        while self.stream.is_some() {
            if self.advance(cam, Vec3::ZERO)? {
                let live = self.stream.as_ref().unwrap();
                if live.ready(cam.eye, arrival_ring(live.limit < 220 * MIB)) {
                    break;
                }
            }
            self.gpu.queue.submit(std::iter::empty());
            if start.elapsed().as_secs() > 45 {
                return Err("Ocean tile preparation timed out".into());
            }
            thread::sleep(std::time::Duration::from_millis(1));
        }
        Ok(())
    }
}

impl Render {
    // Run in the real renderer with an isolated save library. This deliberately
    // starves queue writes, then changes destination with a half-written buffer.
    pub fn crossings(&mut self, out: &wgpu::Texture) -> Result<(), String> {
        if self.stream.is_none() {
            return Err("Choose an ocean world".into());
        }
        if std::env::args().any(|s| s == "--reef-travel") {
            return self.travel_crossings(out);
        }
        let bookmark = self.previous;
        let far = world::offshore()[0];
        self.stream.as_mut().unwrap().quota = 4096;
        self.stream.as_mut().unwrap().peak = 0;
        let until = Instant::now();
        loop {
            if self.advance(far, Vec3::ZERO)? || self.previous.eye != bookmark.eye {
                return Err("Exposed incomplete destination".into());
            }
            self.gpu.queue.submit(std::iter::empty());
            if self.stream.as_ref().unwrap().partial.is_some() {
                break;
            }
            if until.elapsed().as_secs() > 8 {
                return Err("No test transfer".into());
            }
            thread::sleep(std::time::Duration::from_millis(3));
        }
        if !self.advance(bookmark, Vec3::ZERO)? {
            return Err("Lost the last complete view".into());
        }
        let s = self.stream.as_mut().unwrap();
        if s.aborted == 0 {
            return Err("No cancellation".into());
        }
        s.limit = 168 * MIB;
        s.quota = 2 * MIB;
        eprintln!("Interrupted at 4 KiB and returned to start. Limiting stream cache to 168 MiB.");
        for cam in world::offshore().into_iter().chain([bookmark]) {
            self.ensure(cam)?;
            if !world::can_swim(cam, &self.blocks) {
                return Err(format!("Blocked location {:?}", cam.eye));
            }
            let cmd = self.draw(cam, &gfx::view(out), false);
            self.gpu.queue.submit(Some(cmd.finish()));
            self.gpu.device.poll(wgpu::Maintain::Wait);
            self.check()?;
            eprintln!(
                "Restored {:?} with {} MiB in local geometry",
                cam.eye,
                self.stream.as_ref().unwrap().used / MIB
            );
        }
        let s = self.stream.as_mut().unwrap();
        s.limit = 480 * MIB;
        s.quota = TRANSFER;
        let mut samples = vec![];
        let mut holds = 0;
        let mut total = 0.;
        for (x, z) in [
            (0., 64.),
            (256., 320.),
            (-512., -576.),
            (704., 640.),
            (-832., 832.),
        ] {
            let mut cam = bookmark;
            let mut line = None;
            for dz in [0., 64., -64., 128., -128., 192., -192.] {
                let center = vec3(x, if x == 0. { -1.5 } else { -0.38 }, z + dz);
                let r = if x == 0. { 7 } else { 44 };
                if (-r..=r).all(|i| {
                    terrain::safe(center + vec3(i as f32, 0., i as f32))
                        && terrain::rock_top(x + i as f32, z + dz + i as f32) < -4.5
                }) {
                    line = Some((center, r));
                    break;
                }
            }
            let Some((center, r)) = line else { continue };
            let start = center - vec3(r as f32, 0., r as f32);
            let end = center * 2. - start;
            cam.eye = start;
            self.ensure(cam)?;
            let mut steps = 0;
            for target in [end, start] {
                while cam.eye.distance(target) > 0.01 {
                    let delta = (target - cam.eye).clamp_length_max(0.65);
                    cam.yaw = delta.x.atan2(-delta.z);
                    let before = Instant::now();
                    let ok = self.advance(cam, delta * 20.)?;
                    samples.push(before.elapsed().as_secs_f64() * 1000.);
                    if !ok {
                        holds += 1;
                    } else {
                        let old = cam.eye;
                        cam.swim(delta, &self.blocks);
                        if !world::can_swim(cam, &self.blocks) {
                            return Err(format!("Unsafe at {:?}", cam.eye));
                        }
                        if old.distance(cam.eye) < 0.01 {
                            return Err(format!("Stalled at {:?}", cam.eye));
                        }
                        total += old.distance(cam.eye);
                    }
                    if steps % 6 == 0 {
                        let cmd = self.draw(self.previous, &gfx::view(out), false);
                        self.gpu.queue.submit(Some(cmd.finish()));
                        self.gpu.device.poll(wgpu::Maintain::Wait);
                    } else {
                        self.gpu.queue.submit(std::iter::empty());
                    }
                    thread::sleep(std::time::Duration::from_millis(3));
                    steps += 1;
                    if steps > 1100 {
                        return Err(format!(
                            "Could not cross {center:?}, at {:?} aiming at {target:?}, {holds} cumulative waits, {total:.1} m",
                            cam.eye
                        ));
                    }
                }
            }
            eprintln!("Crossed {:?} both ways in {steps} samples", center);
        }
        if total < 400. {
            return Err(format!("Insufficient distance {total}"));
        }
        samples.sort_by(f64::total_cmp);
        let s = self.stream.as_ref().unwrap();
        eprintln!("Swam {total:.1} m. {} probes, {holds} waits. CPU scheduler incl transfers (ms) p50 {:.3} p99 {:.3} max {:.3}. Published {}, retired {}, cancelled {}, peak {} bytes/pump.",samples.len(),samples[samples.len()/2],samples[samples.len()*99/100],samples.last().unwrap(),s.published,s.retired,s.aborted,s.peak);
        if s.peak > TRANSFER || s.retired == 0 {
            return Err("Streaming limits".into());
        }
        self.check()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "CPU mesh profile, run separately with --ignored --nocapture --test-threads=1"]
    fn profile_travel_tiles() {
        world::activate(world::Spec {
            seed: 693417,
            ..world::DEFAULT
        });
        let cam = travel::coast().unwrap();
        eprintln!("Spawn {:?}", cam.eye);
        let epoch = AtomicU64::new(1);
        // Prime the world-wide discoveries and wrecks before timing any leg.
        drop(
            produce(
                Job {
                    a: Address(13 * 32 + 20),
                    fine: true,
                    epoch: 1,
                },
                &epoch,
            )
            .unwrap(),
        );
        for column in 5..=7 {
            for row in [-4, -3] {
                let a = Address(((row + 16) * 32 + column + 16) as usize);
                let time = Instant::now();
                let data = produce(
                    Job {
                        a,
                        fine: true,
                        epoch: 1,
                    },
                    &epoch,
                )
                .unwrap();
                eprintln!(
                    "{:?} {:?} {:.2} MiB geometry + {:.2} MiB collision",
                    a.ij(),
                    time.elapsed(),
                    (data.mesh.vtx.len() * std::mem::size_of::<Vertex>() + data.mesh.idx.len() * 4)
                        as f32
                        / MIB as f32,
                    data.shape.as_ref().map_or(0, |s| s.bytes()) as f32 / MIB as f32,
                );
            }
        }
    }
    #[test]
    fn horizon_tracks_overhanging_stone_and_declines_mobile_content() {
        let mut mesh = Mesh::default();
        assert!(shelf_bounds(&mesh).is_none());
        mesh.v(vec3(-7., -43., 0.), Vec3::Y, Vec3::ONE, 1., 0.);
        mesh.v(vec3(78., -6., 76.), Vec3::Y, Vec3::ONE, 2., 0.);
        let (lo, hi) = shelf_bounds(&mesh).unwrap();
        assert!(lo.x < -7. && hi.z > 76. && hi.x > 78. && hi.y < -5.);
        mesh.v(vec3(0., -8., 0.), Vec3::Y, Vec3::ONE, 10., 0.);
        assert!(shelf_bounds(&mesh).is_none());
    }
    #[test]
    fn signed_addresses() {
        for k in 0..N {
            let a = Address(k);
            let (i, j) = a.ij();
            assert_eq!(a.id(), ((i + 16) + 32 * (j + 16) + 1) as u32);
            assert_eq!(a.dist(a.origin() + vec3(62., -60., 63.)), 0.);
            assert_eq!(a.dist(a.origin() - vec3(3., 9., 4.)), 5.);
        }
    }
}
