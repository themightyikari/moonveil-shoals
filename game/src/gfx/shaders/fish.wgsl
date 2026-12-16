// Balıklar: köşe gölgelendiricisinde yüzme hareketi, parça gölgelendiricisinde
// pullu, ıslak, gümüşi deri.

struct Species {
    swim: vec4<f32>,   // x = kip (0 yanal, 1 dikey, 2 kanat), y = dalga sayısı, z = kuyruk genliği
    env: vec4<f32>,    // genlik zarfı c0, c1, c2; w = dönüş ekseni (vatozda yarı kanat açıklığı)
    fin: vec4<f32>,    // x = yüzgeç dalgası, y = kuyruk gecikmesi, z = göğüs yüzgeci genliği, w = ışık geçirgenliği
    mat: vec4<f32>,    // x = gümüş, y = pürüz, z = yanardönerlik, w = pul kabartısı
    eye: vec4<f32>,    // iris rgb, w = göz bebeği yarıçapı
    anatomy: vec4<f32>, // species, gill position, number of scales, gill travel
};

@group(1) @binding(0) var<uniform> S: Species;
@group(1) @binding(1) var albedo_tex: texture_2d<f32>;
@group(1) @binding(2) var detail_tex: texture_2d<f32>;
@group(1) @binding(3) var samp_fish: sampler;

struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) pf: vec2<f32>,     // parça, esneklik
    @location(4) aux: vec3<f32>,
    @location(5) m0: vec4<f32>,     // model matrisinin satırları (3x4)
    @location(6) m1: vec4<f32>,
    @location(7) m2: vec4<f32>,
    @location(8) swim: vec4<f32>,   // faz, efor, bükülme, göğüs yüzgeci fazı
    @location(10) l0:vec4<f32>,
    @location(11) l1:vec4<f32>,
    @location(12) l2:vec4<f32>,
    @location(13) last_swim:vec4<f32>,
    @location(15) life:vec4<f32>,
    @location(14) bite:vec2<f32>,   // current and previous jaw opening
    @location(9) tint: vec4<f32>,   // rgb çarpan, w = vurgu
};

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) wpos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) part: f32,
    @location(4) aux: vec3<f32>,
    @location(5) @interpolate(flat) tint: vec4<f32>,
    @location(6) old:vec4<f32>,
    @location(7) identity:vec2<f32>,
    @location(8) @interpolate(flat) lens:f32,
};

struct Deformed {
    pos: vec3<f32>,
    nrm: vec3<f32>,
};

fn rot_y(v: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec3<f32>(c * v.x + s * v.z, v.y, -s * v.x + c * v.z);
}

fn rot_x(v: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec3<f32>(v.x, c * v.y - s * v.z, s * v.y + c * v.z);
}

// The front of the spine is stiff. The envelope and its derivative
// transition together, so no hard crease appears at the shoulder.
fn spine(s:f32, phase:f32, effort:f32, part:f32, flex:f32)->vec2<f32> {
    let u=saturate((s-0.105)*1.9);
    let rear=select(0.57,0.89,S.anatomy.x==6.);
    let release=1.-rear+rear*u*u*(3.-2.*u);
    let dRelease=rear*1.9*6.*u*(1.-u);
    let e=max(S.env.x+s*(S.env.y+s*S.env.z),0.);
    let de=select(0.,S.env.y+2.*S.env.z*s,e>0.);
    let k=S.swim.y;
    let lag=select(0.,S.fin.y*flex*flex,part>0.5 && part<1.5);
    let ph=k*s-phase-lag;
    let w=sin(ph);
    let dw=cos(ph)*k;
    let amp=S.swim.z*effort;
    return amp*vec2<f32>(e*release*w, (release*de+e*dRelease)*w+e*release*dw);
}

// A circular turn shortens the spine in projection. Keep the mouth anchor
// fixed and take the length correction behind the pivot.
fn turn_arc(bend:f32,s:f32)->vec2<f32> {
    let behind=max(s,0.);
    let angle=clamp(behind*bend,-1.18,1.18);
    let sq=angle*angle;
    return vec2<f32>(behind*sq*(0.166667-sq*0.0083333),0.5*bend*s*s*(1.-sq*0.083333));
}

fn deform(p0: vec3<f32>, n0: vec3<f32>, part: f32, flex: f32, aux: vec3<f32>, swim: vec4<f32>, bite: f32, breath:f32) -> Deformed {
    var p = p0;
    var n = n0;
    let phase = swim.x;
    let effort = swim.y;
    let bend = swim.z;
    let pect = swim.w;
    let mode = S.swim.x;
    let species = S.anatomy.x;

    // Only non-hinged gill vertices carry a negative displacement mask.
    if part<0.5 && S.anatomy.x==7. && aux.z>=0. && aux.y>0.73 {
        let bellows = smoothstep(0.73,0.94,aux.y)*smoothstep(.162,.19,aux.x)*exp(-82.*(aux.x-.229)*(aux.x-.229));
        p.y-=bellows*(.032*bite+.005*breath);
        p.z*=1.+bellows*.092*bite;
    }
    if (part < 0.5 && aux.z < 0.) {
        p += n0 * (-aux.z * breath * S.anatomy.w);
    }
    if (part < 0.5 && aux.y < -0.5) {
        // Enamel rotates out from behind the lip during a strike.
        let exposed = smoothstep(0.14, 0.62, bite);
        p.y = mix(aux.x, p.y, exposed);
        p.z *= mix(0.73, 1., exposed);
    }
    // Articulated upper and lower jaws. Part 8 unfolds into a recessed lining,
    // with both edges attached to exactly the same hinges as the outer skin.
    if (bite > 0.0 && ((part < 0.5 && flex != 0.0) || part > 7.5)) {
        let pivot = vec2<f32>(aux.z, -0.23 * (0.5 - aux.z));
        let inset = select(0.0, aux.x * bite, part > 7.5);
        let a = flex * bite;
        let c = cos(a);
        let s = sin(a);
        let rotation = mat2x2<f32>(c, s, -s, c);
        p = vec3<f32>(pivot + rotation * ((p.xy - pivot) * (1.0 - inset * 0.70)), p.z * (1.0 - inset * 0.82));
        n = vec3<f32>(rotation * n.xy, n.z);
    }

    // Çift yüzgeçler menteşelerinin çevresinde döner.
    if (part > 3.5 && part < 6.5) {
        let side = select(-1.0, 1.0, aux.z >= 0.0);
        let rel = p - aux;
        if (part < 4.5) {
            // Paired pelvic fins fan independently. Inner fin brakes,
            // outer fin folds on the power stroke. The base stays attached.
            let sweep=pect*0.72+side*0.61-flex*0.65;
            let yaw=side*flex*(0.135*sin(sweep)+0.051*cos(phase-0.73*side));
            let roll=flex*(0.14*clamp(bend,-1.,1.)+side*0.11*cos(sweep));
            p=aux+rot_x(rot_y(rel,yaw),roll);
            n=rot_x(rot_y(n,yaw),roll);
        } else if (part < 5.5) {
            // Kürek hareketi: uçlar kökü gecikmeyle izler.
            // Keep the integrator's phase periodic across wraps.
            let scull=pect-flex*1.4+0.14*side;
            let fan=0.5+0.5*sin(scull+select(.0,.47*sin(scull),species==1.));
            let brake=select(.0,.38*clamp(bend,-1.,1.)*flex*sin(scull),species==3.);
            p=aux+rot_x(rel,brake);
            n=rot_x(n,brake);
            let a=(S.fin.z*fan+.27*bite*flex)*side + 0.11*clamp(bend,-1.,1.)*flex;
            p = aux + rot_y(p-aux, a);
            n = rot_y(n, a);
        } else {
            // Inside and outside wings trim in opposite directions on a turn.
            let trim = select(0.,0.115*clamp(bend,-1.,1.)*flex,mode<0.5);
            let a = S.fin.z * sin(pect - flex * 1.2) * side + trim;
            p = aux + rot_x(rel, a);
            n = rot_x(n, a);
        }
    }

    let s = 0.5 - p.x;
    if species==4. || species==2. {
        // The beak, jaws and eyes pitch as one in a peck or hover.
        let trim=select(.038*sin(pect)+.014*sin(phase*2.),-.162*bite+.052*sin(pect)*bite*(1.-bite),species==4.);
        let c=cos(trim);
        let b=sin(trim);
        let rot=mat2x2<f32>(c,b,-b,c);
        p=vec3<f32>(rot*p.xy,p.z);
        n=vec3<f32>(rot*n.xy,n.z);
    }
    if species==11. || species==8. || species==0. {
        let bank=clamp(bend,-.94,.94)*(1.-smoothstep(.205,.88,s));
        let roll=select(select(.061*bank,.265*bank,species==11.),.22*bank+.061*sin(pect),species==0.);
        p=rot_x(p,roll);
        n=rot_x(n,roll);
    }
    if (mode < 0.5) {
        // Yanal dalga: genlik baştan kuyruğa büyür.
        let wave=spine(s,phase,effort,part,flex);
        let sb=s-S.env.w;
        let curve=turn_arc(bend,sb);
        let ph=S.swim.y*s-phase;
        p.x+=curve.x;
        var off=wave.x+curve.y;
        let slope=wave.y+bend*sb;
        if (part > 1.5 && part < 3.5) {
            off += S.fin.x * flex * sin(ph+1.3) * (0.4 + effort);
            if species==5. && part<2.5 {
                let lag=phase-4.6*flex-aux.x*3.;
                let tip=flex*flex*(1.-smoothstep(.02,.26,aux.x));
                off+=tip*(.047*sin(lag)-.094*clamp(bend,-1.,1.));
                p.y+=tip*.024*cos(lag);
            }
        }
        let m = -slope;
        let inv = inverseSqrt(1.0 + m * m);
        let z = p.z;
        p = vec3<f32>(p.x - z * m * inv, p.y, off + z * inv);
        n = vec3<f32>((n.x - n.z * m) * inv, n.y, (n.x * m + n.z) * inv);
    } else if (mode < 1.5) {
        // Balina: kuyruk yukarı aşağı vurur.
        let wave=spine(s,phase,effort,part,flex);
        let curve=turn_arc(bend,s-S.env.w);
        p.x+=curve.x;
        let zoff=curve.y;
        let off=wave.x;
        let slope=wave.y;
        let m = -slope;
        let inv = inverseSqrt(1.0 + m * m);
        let y = p.y;
        p = vec3<f32>(p.x - y * m * inv, off + y * inv, p.z + zoff);
        n = vec3<f32>((n.x - n.y * m) * inv, (n.x * m + n.y) * inv, n.z);
    } else {
        // Vatoz: kanat çırpma dalgası kökten uca ilerler.
        let half = S.env.w;
        let span = abs(p.z) / half;
        let w = pow(saturate(span), 1.4);
        // Mantas reduce stroke on the inside wing when banking.
        let trim=clamp(bend,-0.7,0.7)*sign(p.z);
        let ph = phase - span * S.swim.y - s * 0.9 - 0.16*trim;
        let amp = S.swim.z * effort*(1.-0.24*trim);
        let off = amp * w * sin(ph);
        let dw = 1.4 * pow(max(saturate(span), 0.001), 0.4) / half;
        let dz = amp * (dw * sin(ph) - w * cos(ph) * S.swim.y / half) * sign(p.z);
        p = vec3<f32>(p.x, p.y + off, p.z * (1.0 - 0.1 * w * (0.5 + 0.5 * sin(ph))));
        n = normalize(n - vec3<f32>(0.0, 0.0, dz) * n.y);
    }
    return Deformed(p, n);
}

fn to_world(in: VIn, p: vec3<f32>) -> vec3<f32> {
    let v = vec4<f32>(p, 1.0);
    return vec3<f32>(dot(in.m0, v), dot(in.m1, v), dot(in.m2, v));
}

@vertex
fn vs_main(in: VIn) -> VOut {
    let d = deform(in.pos, in.nrm, in.pf.x, in.pf.y, in.aux, in.swim, in.bite.x, in.life.x);
    let wp = to_world(in, d.pos);
    var out: VOut;
    out.clip = G.view_proj * vec4<f32>(wp, 1.0);
    out.old=out.clip;
    if(G.jitter.z>0.0){
        let prior=vec4<f32>(deform(in.pos,in.nrm,in.pf.x,in.pf.y,in.aux,in.last_swim,in.bite.y,in.life.y).pos,1.0);
        out.old=G.previous*vec4<f32>(dot(in.l0,prior),dot(in.l1,prior),dot(in.l2,prior),1.0);
    }
    out.wpos = wp;
    let origin=vec3<f32>(in.m0.w,in.m1.w,in.m2.w);
    let axis=vec3<f32>(in.m0.x,in.m1.x,in.m2.x);
    let closest=origin+axis*clamp(dot(G.cam_pos.xyz-origin,axis)/max(0.0001,dot(axis,axis)),-.49,.49);
    let room=distance(closest,G.cam_pos.xyz)-.23*length(axis);
    out.lens=smoothstep(.17,.81,room);
    out.nrm = normalize(vec3<f32>(dot(in.m0.xyz, d.nrm), dot(in.m1.xyz, d.nrm), dot(in.m2.xyz, d.nrm)));
    out.uv = in.uv;
    out.part = in.pf.x;
    out.aux = in.aux;
    out.tint = in.tint;
    out.identity = in.life.zw;
    return out;
}

@fragment
fn fs_velocity(i:VOut)->@location(0) vec2<f32>{
    return screen_flow(i.old, i.clip.xy);
}
@vertex
fn vs_shadow(in: VIn) -> @builtin(position) vec4<f32> {
    let d = deform(in.pos, in.nrm, in.pf.x, in.pf.y, in.aux, in.swim, in.bite.x, in.life.x);
    return G.light_vp * vec4<f32>(to_world(in, d.pos), 1.0);
}

// Pigment follows body UVs through turns. Keep the lips, eyes, rays' underside
// and the distinctive high-contrast boundaries of each species readable.
fn natural_pigment(in:VOut, color:vec3<f32>)->vec3<f32> {
    let tag = in.identity.x;
    let age = in.identity.y;
    let q = in.uv * vec2<f32>(1.0,2.0);
    let pattern = textureSampleLevel(noise_tex,samp_repeat,
        q*vec2<f32>(2.6,0.72)+vec2<f32>(tag,tag*3.11), 1.65);
    let side=smoothstep(0.10,0.34,q.x)*(1.-smoothstep(0.74,0.99,q.x));
    let mantle=1.-smoothstep(0.45,0.75,q.y);
    let mottling=(pattern.g-0.50)*(0.34+0.31*age);
    let specks=smoothstep(0.68,0.86,pattern.b+0.19*(pattern.r-0.5));
    let hue = vec3<f32>(0.14,-0.02,-0.16)*(tag-0.5);
    let luminance=dot(color,vec3<f32>(0.21,0.72,0.07));
    let strength=select(1.,0.44,S.anatomy.x==11.0 || S.anatomy.x==5.0);
    let patina=mix(color,vec3<f32>(luminance),0.11*age);
    let dapple=patina*(1.+hue)*(1.+mottling-specks*(0.11+0.22*age));
    // Short healed rake marks. Their position and angle stay attached
    // to this individual's skin through camera or reef changes.
    let x=q.x-.29-.36*tag;
    let arc=q.y-.36-.19*tag+(.68+tag)*x+1.3*x*x+.003*pattern.g;
    let cuts=exp(-arc*arc*59600.)+.74*exp(-(arc-.019)*(arc-.019)*64000.);
    let scars=cuts*exp(-x*x*1400.)*smoothstep(.42,.88,age);
    return mix(color,dapple,side*mantle*strength)+scars*vec3<f32>(.15,.185,.17);
}

// Fish materials. Build the frame on the deformed surface. Using the atlas
// derivative rather than a camera axis keeps glints attached on both flanks.
fn fish_frame(n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, uvx: vec2<f32>, uvy: vec2<f32>) -> mat2x3<f32> {
    let px = cross(dy, n);
    let py = cross(n, dx);
    let s = select(-1.0, 1.0, dot(px, dx) >= 0.0);
    let tu = (px * uvx.x + py * uvy.x) * s;
    let tv = (px * uvx.y + py * uvy.y) * s;
    let other = select(vec3<f32>(0., 1., 0.), vec3<f32>(0., 0., 1.), abs(n.y) > 0.9);
    let t = normalize(select(cross(other, n), tu, dot(tu, tu) > 1e-22));
    let b = cross(n, t);
    return mat2x3<f32>(t, select(-b, b, dot(b, tv) >= 0.0));
}

fn film_fresnel(c: f32, f0: f32) -> f32 {
    let a = 1.0 - saturate(c);
    return f0 + (1.0 - f0) * a * a * a * a * a;
}

// Anisotropic GGX distribution with height-correlated Smith visibility.
// Return radiance per unit incident light, including the cosine term.
fn fish_specular(n: vec3<f32>, t: vec3<f32>, v: vec3<f32>, l: vec3<f32>,
                 alpha: f32, stretch: f32, f0: f32) -> f32 {
    let b = cross(n, t);
    let h = normalize(l + v);
    let nl = saturate(dot(n, l));
    let nv = max(dot(n, v), 0.001);
    let a = vec2<f32>(alpha * stretch, alpha / stretch);
    let he = vec2<f32>(dot(t, h), dot(b, h)) / a;
    let nh = saturate(dot(n, h));
    let q = max(0.001, dot(he, he) + nh * nh);
    let d = 1.0 / (PI * a.x * a.y * q * q);
    let ve = vec2<f32>(dot(t, v), dot(b, v)) * a;
    let le = vec2<f32>(dot(t, l), dot(b, l)) * a;
    let gv = nl * sqrt(dot(ve, ve) + nv * nv);
    let gl = nv * sqrt(dot(le, le) + nl * nl);
    let vis = 0.5 / max(gv + gl, 0.0001);
    let spec = d * vis * nl * film_fresnel(dot(v, h), f0);
    // A finite sun disc softened by surface ripples. Avoid subpixel fireflies.
    return spec / (1.0 + spec * 1.3);
}

fn fish_eye(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, frame: mat2x3<f32>, uv: vec2<f32>,
            footprint: f32, sky: vec3<f32>, sun: vec3<f32>, amb: vec3<f32>) -> vec3<f32> {
    // Trace a short water-to-cornea ray to the iris. The inset narrows
    // towards the limbus, keeping the pupil behind the corneal dome.
    let ray = refract(-v, n, 1.333 / 1.405);
    let shift = vec2<f32>(dot(ray, frame[0]), dot(ray, frame[1]));
    let p = uv + shift * max(0.0, 1.0 - dot(uv, uv)) * 0.19;
    let r = length(p);
    let aa = clamp(footprint * 0.45, 0.02, 0.22);
    let pupil = smoothstep(S.eye.w - aa, S.eye.w + aa, r);
    let iris = pupil * (1.0 - smoothstep(0.82 - aa, 0.93 + aa, r));
    let angle = atan2(p.y, p.x + 0.000001);
    let striae = sin(angle * 37.0 + 1.7 * sin(angle * 9.0) + r * 6.0);
    let resolve=1.-smoothstep(.03,.16,footprint);
    let edge_ring=exp(-pow(abs(r-S.eye.w-.062)/.056,2.));
    let bands=1.+resolve*(.45*striae+.23*cos(angle*61.+8.*r))+.68*edge_ring;
    let lid = 1.0 - 0.68 * smoothstep(-0.5, 0.72, p.y);
    let pigment = vec3<f32>(0.003, 0.005, 0.008) + S.eye.rgb * iris * bands * lid;
    let surface = reflect(-v, n);
    let light = normalize(vec3<f32>(-0.42, 0.77, 0.49));
    let glint = saturate(dot(surface, light));
    let aperture = 1.0 + 16.0 * footprint * footprint;
    let lamp = exp(-72.0 * (1.0 - glint) / aperture) / aperture;
    let opposite = saturate(dot(surface, normalize(vec3<f32>(0.44, 0.50, 0.746))));
    let sparkle = exp(-119.0 * (1.0 - opposite) / aperture) / aperture;
    let crescent = smoothstep(0.45, 0.92, surface.y);
    let wet = sky * (0.084 + 0.27 * crescent) + vec3<f32>(0.85, 0.9, 1.0) * (lamp + 0.91 * sparkle);
    let daylight = 0.36 + 0.49 * amb + 0.41 * sun * saturate(dot(n, l));
    return pigment * daylight + wet * (1.0 - smoothstep(0.76, 1.22, length(uv)));
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    let tex = textureSample(albedo_tex, samp_fish, in.uv);
    let det = textureSample(detail_tex, samp_fish, in.uv);
    let micro = textureSample(noise_tex, samp_repeat, in.uv * 11.0);
    let is_eye = in.part > 6.5 && in.part < 7.5;
    let is_fin = in.part > 0.5 && in.part < 6.5;
    // The enamel triangles flex with the body but use a separate fin-atlas tile.
    let is_skin = in.part < 0.5 && in.uv.y < 0.5;
    let id = S.anatomy.x;
    let shark = id == 8.0 || id == 12.0;
    let cetacean = id == 9.0 || id == 11.0;
    let manta = id == 10.0;
    let coord = select(in.uv, in.aux.xy, is_eye);
    let dx = dpdx(in.wpos);
    let dy = dpdy(in.wpos);
    let uvx = dpdx(coord);
    let uvy = dpdy(coord);
    let footprint = max(length(uvx), length(uvy));
    let curvature = fwidth(in.nrm);
    let relief = fwidth(det.rg);
    let v = normalize(G.cam_pos.xyz - in.wpos);
    let l = -G.sun_dir.xyz;
    var n = normalize(in.nrm);
    if (is_fin && dot(n, v) < 0.0) { n = -n; }

    if (in.part > 7.5) {
        let depth = in.aux.x;
        let lower = smoothstep(0.4, 0.9, in.aux.y);
        let rim = mix(vec3<f32>(0.095, 0.024, 0.026), vec3<f32>(0.28, 0.079, 0.059), lower);
        var tissue = mix(rim, vec3<f32>(0.009, 0.002, 0.005), smoothstep(0.0, 0.79, depth));
        if (in.part > 8.5) {
            let center = abs(in.uv.y - 0.5);
            let groove = exp(-460.0 * center * center) * smoothstep(0.16, 0.61, in.uv.x);
            let face = smoothstep(0.08, 0.97, in.uv.x) * smoothstep(0.63, 0.99, in.aux.y);
            let pad = select(vec3<f32>(0.33, 0.094, 0.077), vec3<f32>(0.113, 0.037, 0.036), shark || manta);
            tissue = mix(vec3<f32>(0.052, 0.011, 0.015), pad, face) * (1.0 - 0.22 * groove);
        }
        tissue *= (0.9 + 0.15 * micro.g) * (ambient_light(n, in.wpos) + 0.29 + 0.11 * G.absorb.w);
        let slick = select(1.0, 0.35, in.part > 8.5);
        let wet = slick * pow(max(0.0, dot(n, normalize(v + l))), 35.0) * (1.0 - smoothstep(0.0, 0.25, depth));
        return vec4<f32>(apply_fog(tissue + vec3<f32>(0.22, 0.19, 0.15) * wet, in.wpos), in.lens);
    }

    let frame = fish_frame(n, dx, dy, uvx, uvy);
    let sun = sun_light(in.wpos);
    let glow = G.absorb.w;
    if (is_eye) {
        let eye = fish_eye(n, v, l, frame, coord, footprint,
                           water_radiance(reflect(-v, n)), sun, ambient_light(n, in.wpos));
        return fish_finish(in, eye, v, saturate(dot(n, v)), true, false, 1.0, 0.0);
    }
    let daylight = 1.0 - G.misc.x;
    let scale_fade = 1.0 - smoothstep(0.15, 0.53, footprint * S.anatomy.z);
    let platelets = select(0.0, scale_fade, is_skin && S.anatomy.z > 0.0);
    var albedo = tex.rgb * in.tint.rgb * (0.94 + 0.12 * micro.r);
    // The manta stores its plain ventral surface in the right half of the atlas.
    if (is_skin && (!manta || in.uv.x < 0.5)) { albedo = natural_pigment(in, albedo); }
    // The cleaner wrasse shares the sardine rig. A narrow stripe runs
    // through the eye and flares towards the caudal peduncle.
    let cleaner = in.tint.w < -1.5;
    if (cleaner && is_skin) {
        let u = in.aux.x;
        let y = in.aux.y;
        let center = 0.44 + 0.057 * smoothstep(0.05, 0.88, u);
        let half_span = 0.082 + 0.073 * smoothstep(0.33, 0.95, u);
        let blur = clamp(footprint * 1.4, 0.009, 0.072);
        let stripe = 1.0 - smoothstep(half_span - blur, half_span + blur, abs(y - center));
        let pale = mix(vec3<f32>(0.29, 0.71, 0.97), vec3<f32>(0.97, 0.86, 0.60), smoothstep(0.35, 0.69, y));
        let pattern = mix(pale, vec3<f32>(0.002, 0.009, 0.052), stripe);
        albedo = pattern * (0.86 + 0.26 * tex.g);
    }
    if (cleaner && is_fin) {
        let root = 1.0 - smoothstep(0.09, 0.27, abs(in.aux.x - 0.5));
        let caudal = select(0.0, root, in.part < 1.5);
        albedo = mix(vec3<f32>(0.15, 0.52, 0.83), vec3<f32>(0.003, 0.019, 0.081), caudal) * (0.60 + 0.62 * tex.g);
    }
    if (cleaner) { albedo *= in.tint.rgb; }
    var slope = (det.rg * 2.0 - 1.0) * (1.0 + 0.09 * platelets);
    // Shark denticles have lengthwise riblets. The highlights follow their
    // grain only while the grooves resolve. At distance retain a satin lobe.
    if (shark && is_skin) {
        let phase = coord.y * 270.0 + (micro.g - 0.5) * 1.36 + coord.x * 9.0;
        let fade = 1.0 - smoothstep(0.13, 0.43, footprint * 270.0);
        let rib = sin(phase * TAU) * fade * smoothstep(0.07, 0.22, coord.x);
        slope.y += rib * 0.027;
        albedo *= 1.0 + rib * 0.028;
    }
    let base_n = n;
    n = normalize(n * sqrt(max(1.0 - dot(slope, slope), 0.04)) + frame * slope);
    let tangent = normalize(frame[0] - n * dot(n, frame[0]));
    let nv = saturate(dot(n, v));
    let ndv = saturate(dot(base_n, v));
    let nl = dot(n, l);
    let amb = ambient_light(n, in.wpos);
    let silver = saturate(det.b * S.mat.x) * select(1.0, 0.18, cleaner);
    let grain = 0.5 * dot(relief, relief) + 0.12 * dot(curvature, curvature);
    let rough = mix(det.a, S.mat.y, 0.18) * (0.92 + 0.16 * micro.g);
    let alpha = clamp(sqrt(rough * rough * rough * rough + min(grain, 0.13) + 0.007), 0.09, 0.68);
    let stretch = select(1.0 + silver * 0.63 + 0.22 * platelets, 0.70, shark);
    let f0 = mix(select(0.018, 0.026, cetacean), 0.42, silver);
    let spec = fish_specular(n, tangent, v, l, alpha, stretch, f0);
    let wrap = saturate((nl + 0.34) / 1.34);
    let key = saturate(dot(n, normalize(vec3<f32>(-0.38, 0.78, 0.52))));
    let fill = vec3<f32>(0.39, 0.24, 0.19) * (0.19 + 0.81 * daylight) * (0.43 + 0.57 * nv);
    var diffuse = albedo * (sun * wrap + amb + fill + glow * 0.098);
    var cover = 1.0;
    var see = 0.0;
    if (is_fin) {
        cover = smoothstep(0.08, 0.3, tex.a);
        let membrane = saturate(1.0 - tex.a);
        let thickness = (0.24 + tex.a * tex.a) / max(0.43, nv);
        let pigment = sqrt(max(albedo, vec3<f32>(0.0)));
        let through = exp(-thickness * max(vec3<f32>(0.2), 1.6 - 1.2 * pigment));
        let scatter = saturate(-nl * 0.79 + 0.21) * (0.85 + 0.48 * saturate(dot(-v, l)));
        diffuse += (sun * scatter + amb * 0.23) * through * pigment * S.fin.w;
        see = membrane * select(0.37, 0.87, in.part < 3.5);
    }
    if (manta && is_skin) {
        // The ray's pectorals are part of the body mesh, with span and chord
        // in aux.xy. Light passes through the thin trailing edge and wing tips.
        let thin = smoothstep(0.66, 1.0, max(in.aux.x, in.aux.y));
        diffuse += albedo * thin * (0.13 * sun * saturate(-nl) + 0.055 * amb);
    }
    // Small variations in guanine orientation shift the reflected colour
    // with viewing angle. The influence is filtered with the scale footprint.
    let phase = nv * 6.1 + in.uv.x * 4.7 - 1.72 + platelets * (micro.b + 3.4 * slope.y);
    let hue = 0.5 + 0.5 * cos(vec3<f32>(0.0, 2.1, 4.2) + phase);
    let irid = mix(vec3<f32>(1.0), 0.63 + 0.74 * hue, S.mat.z * silver);
    let reflected = reflect(-v, n);
    let light_patch = shaft(in.wpos);
    let sky = water_radiance(reflected) * (0.8 + 0.4 * light_patch);
    let fr = mix(f0, film_fresnel(nv, f0), 0.50 - 0.20 * alpha);
    let reflection = irid * (sky * fr + sun * spec);
    // Broad surface reflection and narrower wave crest. Both move with
    // the reflected view, the normal map and the refracted sky above.
    let axis_y = reflected.y + 0.19 * reflected.x;
    let crest = axis_y - 0.81 + 0.086 * (0.5 - light_patch);
    let span = 0.052 + alpha * 0.35;
    let ripple = exp(-(crest * crest) / (span * span)) * smoothstep(0.0, 0.39, reflected.z);
    let surface = pow(saturate(axis_y), 3.0);
    let film = select(select(0.089, 0.114, manta || shark), 0.095, cetacean);
    let band_lum = (0.5 * surface + 0.56 * ripple) * (0.53 + 0.59 * light_patch + 0.34 * micro.g);
    let skylight = vec3<f32>(0.52, 0.82, 1.0) * mix(0.65, 1.15, daylight);
    let wave = skylight * band_lum * (film + 0.255 * silver) * irid;
    let lamp = normalize(vec3<f32>(-0.42, 0.77, 0.49));
    let band = saturate(dot(reflected, lamp));
    let sheen = select(vec3<f32>(0.44, 0.81, 0.98), vec3<f32>(0.34, 0.85, 0.94), G.cam_right.w > 1.5);
    let coat = select(select(0.068, 0.056, manta || shark), 0.128, cetacean);
    let gloss = pow(band, 12.0 - 7.0 * alpha) * (coat + 0.30 * silver) * (0.75 + 0.5 * micro.r);
    let edge = pow(1.0 - ndv, 3.1);
    // Inside each shark gill the folded rim receives less light from the surface.
    // The respiratory displacement mask tracks that fold through each breath.
    let fold = select(0.0, smoothstep(0.0, 0.0014, -in.aux.z), shark && is_skin);
    let exposure = 1.0 - 0.89 * fold;
    var col = diffuse * (1.0 - 0.52 * silver) + exposure * (reflection + wave);
    col += exposure * sheen * (edge * (0.03 + 0.082 * saturate(n.y) + 0.31 * glow) + gloss * irid);
    if is_skin && !shark && !manta && !cetacean {
        // Three distinct angles of reflected color across the silver species.
        let u=in.aux.x;
        let axis=in.aux.y-.49+.039*sin(u*5.7);
        let silver_color=select(select(vec3<f32>(.50,.78,1.),vec3<f32>(1.,.78,.42),id==1.),vec3<f32>(.42,.98,.81),id==6.);
        let stripe=exp(-axis*axis*214.)*smoothstep(.16,.41,u)*(1.-smoothstep(.72,.93,u));
        col+=silver_color*stripe*silver*(.072+.23*key+.32*band*band);
        col+=platelets*sheen*gloss*.41;
        if id==0. {
            let roll=reflected.y+.24*sin(u*6.1)-.23;
            col+=stripe*silver*exp(-32.*roll*roll)*skylight*.64;
        } else if id==6. {
            let h=axis+.135;
            let fineness=pow(.5+.5*sin(102.*u+11.*h+1.36*sin(17.*u)),2.);
            col*=1.-stripe*exp(-53.*h*h)*fineness*(.23+.27*ndv);
        }
    }
    if is_fin && in.part<1.5 && !shark && !cetacean {
        let a=in.aux.x;
        let t=in.aux.y;
        let sample_uv=vec2<f32>(.966,.008+.484*acos(clamp(1.-2.*a,-.91,.91))/PI);
        let pigment=textureSampleLevel(albedo_tex,samp_fish,sample_uv,clamp(log2(max(1.,footprint*1730.)),.8,4.)).rgb*in.tint.rgb;
        let base=pigment*(sun*wrap+amb+fill+.098*glow)*(.63+.43*key)+reflection+.82*wave;
        let dist=t+.38*(a-.50)*(a-.50);
        col=mix(col,base,.88*(1.-smoothstep(.118,.496,dist)));
    }
    if is_fin {
        let thin=smoothstep(.22,.9,in.aux.y);
        col+=albedo*thin*(.068+.17*saturate(-nl))+.035*sheen*edge;
    }
    if (is_skin && in.tint.w >= 0.0) {
        col *= 0.66 + 0.43 * key;
        col += albedo * vec3<f32>(0.25, 0.17, 0.13) * key;
        col += exposure * glow * sheen * (0.15 * silver * mix(vec3<f32>(0.7, 0.92, 0.88), hue, 0.39));
    }
    if is_skin && !manta {
        // Local plane breaks in the cheek, breast and tail flank.
        let down=1.-smoothstep(-.76,.16,base_n.y);
        let shoulder=exp(-69.*(in.aux.x-.30)*(in.aux.x-.30));
        let contact=exp(-36.*(in.aux.y-.663)*(in.aux.y-.663))*shoulder;
        col*=1.-.26*down-.28*contact;
        let ridge=smoothstep(.045,.49,base_n.y)*(1.-smoothstep(.56,.96,base_n.y));
        col+=skylight*ridge*(.019+.049*light_patch)*smoothstep(.11,.34,in.aux.x);
    }
    if shark && is_fin {
        col*=.58+.31*key+.09*micro.r;
        if in.part<1.5 {
            // Continue the exact flank map across both caudal lobes. A
            // vertical cut of unrelated fin color used to bisect the wrist.
            let h = in.aux.y*select(25.,37.,id==8.);
            let wrist = (1.-smoothstep(.967,1.06,in.aux.x))*(1.-smoothstep(.25,1.84,abs(h)));
            let u=clamp(in.aux.x,.856,.969);
            let sample_uv=vec2<f32>(.004+.992*(u+.44*u*(1.-u)*(1.-2.*u)),.008+.484*acos(clamp(h,-.94,.94))/PI);
            let pigment=textureSampleLevel(albedo_tex,samp_fish,sample_uv,clamp(log2(max(.001,footprint*2048.)),.4,5.)).rgb;
            let wrist_color=pigment*(sun*wrap+amb+fill+.098*glow)*(.63+.43*key)+reflection+.77*wave;
            col=mix(col,wrist_color,wrist);
        }
    }
    if (shark && is_skin && in.aux.x < 0.12) {
        // The two sharks have flush eyes built into the brow. Reconstruct the
        // same elliptical socket as texgen/giants.rs instead of adding a globe.
        let radii = select(vec2<f32>(0.0072, 0.098), vec2<f32>(0.0106, 0.179), id == 8.0);
        let ex = (in.aux.x - 0.099) / radii.x;
        let ey = (0.102 + 0.018 * ex - cos(PI * in.aux.y)) / radii.y;
        let p = vec2<f32>(ex, ey);
        if (dot(p, p) < 1.0) {
            let dome = normalize(base_n + frame * (p * 0.50));
            let eye = fish_eye(dome, v, l, frame, p, footprint / radii.x,
                               water_radiance(reflect(-v, dome)), sun, amb);
            let rim = 1.0 - smoothstep(0.45, 1.0, dot(p, p));
            col = mix(col, eye, rim * select(0.62, 0.82, id == 8.0));
        }
    }
    return fish_finish(in, col, v, ndv, false, is_fin, cover, see);
}

fn fish_finish(in: VOut, lit: vec3<f32>, v: vec3<f32>, ndv: f32,
               is_eye: bool, is_fin: bool, cover: f32, see: f32) -> vec4<f32> {
    var col = lit;

    // Fareyle üzerine gelinen balığın çevresi ışıldar.
    col = col + (vec3<f32>(0.45, 0.85, 1.0) * pow(1.0 - ndv, 3.0) * 0.75 + vec3<f32>(0.018, 0.045, 0.06)) * max(in.tint.w, 0.0);
    // Negative highlight marks the decorative lanternfish. A row of
    // photophores, tail lights and a luminous eye remain attached to the deforming mesh.
    if (in.tint.w > -1.5 && in.tint.w < -0.5) {
        col = col * 0.24 + vec3<f32>(0.008,0.025,0.068)*(0.52+ndv);
        let u = in.aux.x;
        let side = in.aux.y;
        let lane = 0.61+0.035*sin(u*8.0);
        let light = vec3<f32>(0.06,1.0,0.77) * G.absorb.w;
        if (!is_fin && !is_eye) {
            let x = fract(u*9.0)-0.5;
            let y = (side-lane)*4.5;
            let mask = smoothstep(0.17,0.27,u)*(1.0-smoothstep(0.93,1.0,u));
            col += light*mask*(3.2*exp(-19.0*(x*x+y*y))+0.22*exp(-6.0*y*y));
            col += light*1.7*exp(-130.0*pow(abs(side-0.43),2.0))*smoothstep(0.89,0.96,u);
        }
        if (is_eye) { col += light*1.85; }
    }

    col = apply_fog(col, in.wpos);
    col = mix(col, water_radiance(-v), see);
    return vec4<f32>(col, cover*in.lens);
}
