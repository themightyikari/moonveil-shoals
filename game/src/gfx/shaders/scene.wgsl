// Sahne geçişindeki ortak dokular ve su altı ışıklandırması.

@group(0) @binding(1) var caustic_tex: texture_2d<f32>;
@group(0) @binding(2) var samp_repeat: sampler;
@group(0) @binding(3) var shadow_tex: texture_depth_2d;
@group(0) @binding(4) var samp_shadow: sampler_comparison;
@group(0) @binding(5) var noise_tex: texture_2d<f32>;

// Noktadan güneşe doğru gidip su yüzeyine çarpılan yer: kostik ve hüzme desenleri
// yüzeyde tanımlıdır, böylece her derinlikte aynı ışın aynı deseni taşır.
fn surface_hit(wp: vec3<f32>) -> vec2<f32> {
    let t = (G.amb_up.w - wp.y) / max(-G.sun_dir.y, 0.2);
    return wp.xz - G.sun_dir.xz * t;
}

fn caustics(wp: vec3<f32>) -> f32 {
    let q = surface_hit(wp);
    let depth = max(G.amb_up.w - wp.y, 0.0);
    let primary=textureSampleLevel(caustic_tex,samp_repeat,q*0.128,0.).r;
    let secondary=textureSampleLevel(caustic_tex,samp_repeat,(q.yx*vec2<f32>(-1.,1.)+.37*q)*.21,0.).r;
    let c=.67*primary+.27*secondary+.05;
    let focus = smoothstep(0.0, 2.5, depth);
    return mix(1.0, c, focus * G.sun_col.w * (1.0 - smoothstep(19.,44.,distance(G.cam_pos.xyz,wp))));
}

// Geniş, yumuşak ışık hüzmeleri (0..1).
fn shaft(wp: vec3<f32>) -> f32 {
    let q = surface_hit(wp);
    return textureSampleLevel(caustic_tex, samp_repeat, q * 0.027, 0.0).g;
}

fn sun_shadow(wp: vec3<f32>) -> f32 {
    let lp = G.light_vp * vec4<f32>(wp, 1.0);
    let uv = lp.xy * vec2<f32>(0.5, -0.5) + vec2<f32>(0.5, 0.5);
    let d = lp.z - 0.0018;
    let texel = 1.9 / 2048.0;
    var s = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            s = s + textureSampleCompareLevel(shadow_tex, samp_shadow, uv + vec2<f32>(f32(x), f32(y)) * texel, d);
        }
    }
    s = s / 9.0;
    // The fixed shadow map ends just beyond the old cove. Fade its final
    // metres into diffuse light so a rectangular border cannot fall across
    // the channel. Preserve the contact shadows inside both habitats.
    let border = min(uv,vec2<f32>(1.)-uv);
    let edge = min(border.x,border.y);
    let margin = min(edge,min(d,1.-d));
    let inside = mix(step(0.,edge),smoothstep(.002,.076,margin),smoothstep(18.,26.,-wp.z));
    // Su ışığı saçtığı için gölgeler hiçbir zaman tam karanlık olmaz.
    return mix(1.0, mix(0.32, 1.0, s), inside);
}

fn sun_light(wp: vec3<f32>) -> vec3<f32> {
    let depth = max(G.amb_up.w - wp.y, 0.0);
    let atten = exp(-depth * G.absorb.rgb * 0.55);
    var light = G.sun_col.rgb;
    var ca = caustics(wp);
    if G.cam_right.w == 2. {
        light = mix(light, vec3<f32>(.51, .92, 1.07), G.misc.x);
        ca = mix(ca, .41 + .72 * min(ca,2.9), G.misc.x);
    }
    let ocean=smoothstep(129.,153.,-wp.z);
    let canopy=smoothstep(76.,98.,-wp.z)*(1.-ocean);
    if ocean>0. {
        // The outer shelf sees open sky. Thin wavelets focus most of
        // their energy into the crests, with cool blue light below.
        let q=surface_hit(wp);
        let f=sin(.68*q.x+.97*q.y+.26*G.cam_pos.w+sin(.97*q.x-q.y*.39));
        ca=mix(ca,.19+3.82*ca/(3.54+ca)*(.92+.18*f),ocean);
        light=mix(light,vec3<f32>(.23,.76,1.38),ocean*G.misc.x);
    }
    if canopy>0. {
        // Foliage breaks the moving net of caustics into small pools.
        let q=surface_hit(wp);
        let season=.36*G.cam_pos.w;
        let shade=sin(q.x*.94+.78*sin(q.y*1.74+season))+cos(.77*q.y+.38*sin(1.57*q.x+season));
        let pool=smoothstep(-.81,1.22,shade);
        let rays=.32+.64*pool;
        ca=mix(ca,mix(.13,.31,pool)+rays*3.4*ca/(ca+3.3),canopy);
    }
    return light * G.sun_dir.w * atten * ca * mix(0.6, 1.3, shaft(wp)) * sun_shadow(wp);
}

fn ambient_light(n: vec3<f32>, wp: vec3<f32>) -> vec3<f32> {
    let k = n.y * 0.5 + 0.5;
    let depth = max(G.amb_up.w - wp.y, 0.0);
    var hemi = mix(G.amb_dn.rgb, G.amb_up.rgb, k * k);
    if G.cam_right.w == 2. {
        let reflected = mix(vec3<f32>(.041,.019,.072),vec3<f32>(.078,.142,.202), k*k);
        hemi = mix(hemi,reflected,G.misc.x*.85);
    }
    return hemi * exp(-depth * 0.03);
}

// Approximate the integral through a narrow opening in the canopy. Sample
// in light space so fish and camera pass in front of each light curtain.
fn cove_curtain(rd:vec3<f32>, dist:f32, window:vec2<f32>, radius:f32) -> f32 {
    let origin = surface_hit(G.cam_pos.xyz);
    let slope = surface_hit(G.cam_pos.xyz + rd) - origin;
    // Closest point of the camera ray to a shaft in the plane of the
    // surface. A fixed Z slice produced streaks when facing east or west.
    let speed2 = dot(slope,slope);
    let closest = dot(window-origin,slope) / max(.005,speed2);
    let along = clamp(closest,0.,dist);
    let visibility = smoothstep(.1,5.,dist)*smoothstep(.04,.85,along/radius)
                   * smoothstep(.0,1.,(dist-along)/radius+.3);
    let height = G.cam_pos.y + rd.y * along;
    let water = smoothstep(-7.9,7.,height) * (1. - smoothstep(7.,10.,height));
    let time = G.cam_pos.w;
    let drop = max(0.,G.amb_up.w-height);
    let tilt = .105*sin(window.y*.68);
    let axis = vec2<f32>(-slope.y,slope.x)*inverseSqrt(speed2+.0001);
    let offset = (origin + slope*along - window + vec2<f32>(tilt,.026)*drop) / (1. + .052*drop);
    let d2 = dot(offset,offset)/(radius*radius);
    if d2 > 6.5 || visibility < .001 || water<.001 {return 0.;}
    let p = dot(offset,axis);
    let u = p + .37*sin(p*.97 + time*.22 + window.y);
    let envelope = exp(-d2);
    let ripples = textureSampleLevel(noise_tex,samp_repeat,vec2<f32>(.081*u+window.y*.013,.006*time+window.x*.06),1.7).rgb;
    let ridge = smoothstep(.26,.81,ripples.r + .12*cos(u*1.83 - time*.085));
    let veins = smoothstep(.40,.85,ripples.b)*(.5+.5*sin(u*6.61+3.43*ripples.g+.17*time));
    let silk = pow(.5+.5*cos(u*10.4+1.96*sin(2.74*u+.18*time)),3.);
    let bands = .16 + ridge * ridge * (.83+.14*silk) + .65*veins + .11*silk;
    return visibility * envelope * bands * water * (.22+.78*water);
}

fn cove_scatter(rd:vec3<f32>, dist:f32) -> vec3<f32> {
    if G.cam_right.w != 2. {return vec3<f32>(0.);}
    // Keep both banks of light visible through the crossing. Match the
    // water column in scene::connected_look, including in reverse swim.
    let court = smoothstep(24.,46.,-G.cam_pos.z);
    var jade=vec3<f32>(0.);
    if court>0. {
        let veil=cove_curtain(rd,dist,vec2<f32>(-2.5,-53.),2.24);
        let sail=cove_curtain(rd,dist,vec2<f32>(7.,-70.),3.1);
        let arch=cove_curtain(rd,dist,vec2<f32>(-10.,-61.),2.72);
        let gate=cove_curtain(rd,dist,vec2<f32>(6.,-43.),1.73);
        jade=(vec3<f32>(.091,.182,.124)*(veil+.54*gate)+vec3<f32>(.057,.177,.148)*(sail+.68*arch))*mix(1.,.73,G.misc.x);
        let forest=smoothstep(76.,98.,-G.cam_pos.z);
        if forest>0. {
            let gap=cove_curtain(rd,dist,vec2<f32>(-10.2,-91.),2.1);
            let bell=cove_curtain(rd,dist,vec2<f32>(-3.,-106.),2.68);
            let sun=cove_curtain(rd,dist,vec2<f32>(5.2,-100.9),2.04);
            let window=cove_curtain(rd,dist,vec2<f32>(.9,-115.8),2.73);
            let tug=cove_curtain(rd,dist,vec2<f32>(-4.,-126.),3.19);
            let sheet=(gap+.67*sun+window)*vec3<f32>(.086,.196,.125)+(bell+.85*tug)*vec3<f32>(.249,.204,.078);
            jade=mix(jade,sheet*mix(vec3<f32>(1.),vec3<f32>(.17,.55,1.08),G.misc.x),forest);
        }
        let pacific=smoothstep(129.,153.,-G.cam_pos.z);
        if pacific>0. {
            // Distinct patches of broken sunlight along the caldera lip.
            let trade=cove_curtain(rd,dist,vec2<f32>(-10.2,-143.5),3.14);
            let beacon=cove_curtain(rd,dist,vec2<f32>(-4.,-161.6),1.96);
            let shoal=cove_curtain(rd,dist,vec2<f32>(6.3,-156.8),2.24);
            let flight=cove_curtain(rd,dist,vec2<f32>(2.1,-177.),3.52);
            let edge=cove_curtain(rd,dist,vec2<f32>(-7.4,-187.),2.77);
            let daylight=(trade+.71*shoal+edge)*vec3<f32>(.035,.153,.24)
                +(beacon+.85*flight)*vec3<f32>(.119,.182,.177);
            jade=mix(jade,daylight*mix(vec3<f32>(1.),vec3<f32>(.09,.49,1.12),G.misc.x),pacific);
        }
        let shallows=smoothstep(192.,222.,-G.cam_pos.z);
        if shallows>0. {
            let inlet_pass = cove_curtain(rd,dist,vec2<f32>(1.5,-205.),3.68);
            let garden = cove_curtain(rd,dist,vec2<f32>(-5.7,-226.8),1.82);
            let shade = cove_curtain(rd,dist,vec2<f32>(-2.22,-233.8),1.76);
            let beach = cove_curtain(rd,dist,vec2<f32>(4.8,-230.6),2.92);
            let gate = cove_curtain(rd,dist,vec2<f32>(10.,-245.),2.04);
            let spar = cove_curtain(rd,dist,vec2<f32>(-3.,-250.),2.56);
            let spill = (inlet_pass+.85*garden+gate)*vec3<f32>(.056,.22,.17)
                         +(.81*shade+.75*beach+spar)*vec3<f32>(.197,.211,.139);
            jade=mix(jade,spill*mix(vec3<f32>(1.),vec3<f32>(.12,.54,1.24),G.misc.x),shallows);
        }
        let ember=smoothstep(266.,296.,-G.cam_pos.z);
        if ember>0. {
            let slot=cove_curtain(rd,dist,vec2<f32>(2.,-283.),2.4);
            let garden=cove_curtain(rd,dist,vec2<f32>(-8.,-304.),1.72);
            let lantern=cove_curtain(rd,dist,vec2<f32>(-3.7,-308.4),2.1);
            let ash=cove_curtain(rd,dist,vec2<f32>(6.,-308.),2.4);
            let hull=cove_curtain(rd,dist,vec2<f32>(2.4,-327.),3.25);
            let glow=(slot+.84*lantern+ash)*vec3<f32>(.265,.112,.056)
                       +(.71*garden+hull)*vec3<f32>(.116,.096,.172);
            jade=mix(jade,glow*mix(vec3<f32>(1.),vec3<f32>(.3,.21,.67),G.misc.x),ember);
        }
        let deep=smoothstep(339.,373.,-G.cam_pos.z);
        if deep>0. {
            let arch=cove_curtain(rd,dist,vec2<f32>(-12.,-361.),2.1);
            let dial=cove_curtain(rd,dist,vec2<f32>(-4.4,-388.),1.67);
            let choir=cove_curtain(rd,dist,vec2<f32>(-7.1,-384.3),1.81);
            let ice=cove_curtain(rd,dist,vec2<f32>(9.3,-396.),1.72);
            let ribs=cove_curtain(rd,dist,vec2<f32>(2.4,-409.),3.01);
            let veil=(arch+dial+ice+.83*ribs)*vec3<f32>(.031,.161,.246)+choir*vec3<f32>(.093,.037,.137);
            let midnight=mix(veil,veil*vec3<f32>(1.45,.39,.83),G.misc.x);
            jade=mix(jade,midnight,deep);
        }
        if court>=1. {return jade;}
    }
    let main_beam = cove_curtain(rd,dist,vec2<f32>(4.5,-7.),3.2);
    let near_beam = cove_curtain(rd,dist,vec2<f32>(-3.3,1.),1.67);
    let far_beam = cove_curtain(rd,dist,vec2<f32>(-9.8,-13.),2.9);
    let lagoon = cove_curtain(rd,dist,vec2<f32>(-3.1,24.),3.4);
    let eastern = cove_curtain(rd,dist,vec2<f32>(19.,-4.1),2.62);
    let western = cove_curtain(rd,dist,vec2<f32>(-15.,5.3),2.4);
    let gateway = cove_curtain(rd,dist,vec2<f32>(12.4,-26.),3.55);
    let shelf = cove_curtain(rd,dist,vec2<f32>(-16.5,-38.),2.75);
    let corner = cove_curtain(rd,dist,vec2<f32>(18.7,23.8),2.24);
    return jade*court+(1.-court)*G.misc.x * (vec3<f32>(.036,.098,.137) * (main_beam + near_beam*.37 + gateway*.78)
                   + vec3<f32>(.061,.054,.164) * (far_beam*.57 + western*.8 + shelf*.93 + corner*.84)
                   + vec3<f32>(.019,.134,.128) * (lagoon*.77 + eastern*.58));
}

// Uzaklaştıkça renkler suyun rengine karışır; kırmızı en önce kaybolur.
// The plume is evaluated on the view ray up to the visible surface, so a
// passing fish and nearby stone occlude it. Its centre bends with height.
fn vent_density(origin:vec3<f32>,rd:vec3<f32>,limit:f32,seed:f32)->f32 {
    let delta=origin-G.cam_pos.xyz;
    let t=G.cam_pos.w;
    let r=rd.xz;
    let projection=max(.004,dot(r,r));
    let along=clamp(dot(delta.xz,r)/projection,0.,limit);
    let h=clamp(rd.y*along-delta.y,0.,7.8);
    let bent=h*vec2<f32>(.14+.07*sin(1.53*h-.75*t+seed),.059*sin(1.77*h-1.34*t));
    let d=clamp(dot(delta.xz+bent,r)/projection,0.,limit);
    let v=rd*d-delta;
    let spread=.196+.237*h;
    let q=(v.xz-bent)/spread;
    let fade=smoothstep(-.09,.54,v.y)*(1.-smoothstep(4.3,8.,v.y))*smoothstep(.1,1.9,d);
    if dot(q,q)>5. || fade<.001 {return 0.;}
    let curl=textureSampleLevel(noise_tex,samp_repeat,vec2<f32>(.31*q.x+.29*q.y+seed,.18*v.y-.19*t)+.049*sin(q.yx+t),1.).rgb;
    let detail=smoothstep(.18,.81,curl.r+.31*curl.b-.12);
    return fade*exp(-dot(q,q)*1.33)*(.31+.67*detail);
}
fn apply_fog(col: vec3<f32>, wp: vec3<f32>) -> vec3<f32> {
    let v = wp - G.cam_pos.xyz;
    let dist = length(v);
    let d = max(dist - G.water_mid.w, 0.0);
    var trans = exp(-d * G.absorb.rgb);
    if G.cam_right.w == 2. {
        // Keep the front plane legible. Diffuse suspended silt behind the
        // arch gradually dissolves high-contrast outlines in the distance.
        let far = smoothstep(14.,39.,dist);
        let optical = d * vec3<f32>(.060,.046,.040) + far * .94 + smoothstep(35.,60.,dist)*2.7;
        trans = mix(trans,exp(-optical),G.misc.x);
        let forest=smoothstep(76.,98.,-G.cam_pos.z);
        let canopy_depth=d*vec3<f32>(.092,.052,.048) + smoothstep(13.,39.,dist)*.76;
        trans=mix(trans,exp(-canopy_depth),forest);
        let blue=smoothstep(129.,153.,-G.cam_pos.z);
        let reef_depth=d*mix(vec3<f32>(.051,.026,.022),vec3<f32>(.081,.046,.032),G.misc.x)+smoothstep(18.,46.,dist)*1.27;
        trans=mix(trans,exp(-reef_depth),blue);
        let basin=smoothstep(266.,296.,-G.cam_pos.z);
        let ash=d*mix(vec3<f32>(.039,.055,.044),vec3<f32>(.054,.061,.041),G.misc.x)+smoothstep(17.,49.,dist)*1.39;
        trans=mix(trans,exp(-ash),basin);
        let deep=smoothstep(339.,373.,-G.cam_pos.z);
        let marine=d*vec3<f32>(.064,.033,.028)+smoothstep(20.,54.,dist)*1.41;
        trans=mix(trans,exp(-marine),deep);
    }
    let dir = v / max(.0001,dist);
    var lit=col*trans+water_radiance(dir)*(vec3<f32>(1.)-trans)+cove_scatter(dir,dist);
    if G.cam_pos.z < -339. {
        let dial=vec3<f32>(-4.65,-2.38,-388.7)-G.cam_pos.xyz;
        let ray=dir*clamp(dot(dir,dial),0.,dist);
        let glint=length(dial-ray);
        let crystal=vec3<f32>(9.4,-1.4,-396.)-G.cam_pos.xyz;
        let ray2=dir*clamp(dot(dir,crystal),0.,dist);
        let focus=length(crystal-ray2);
        let bias=smoothstep(339.,373.,-G.cam_pos.z)*min(1.64,G.coral.x);
        let beam=(.075*exp(-.172*glint*glint)+.092*exp(-1.41*glint*glint))*(.84+.16*sin(G.cam_pos.w*1.69));
        lit+=vec3<f32>(.035,.62,.87)*beam*exp(-.057*length(dial))*bias;
        lit+=vec3<f32>(.061,.072,.19)*exp(-.27*focus*focus-.079*length(crystal))*bias;
    }
    if G.cam_pos.z < -267. && G.cam_pos.z > -358. {
        let source=vec3<f32>(-4.65,-2.55,-308.7)-G.cam_pos.xyz;
        let point=dir*clamp(dot(dir,source),0.,dist);
        let dl=length(source-point);
        let shimmer=.93+.05*sin(G.cam_pos.w*2.7)+.02*sin(G.cam_pos.w*4.9);
        let beam=(.12*exp(-.197*dl*dl)+.21*exp(-1.43*dl*dl))*min(1.6,G.coral.x)*shimmer;
        lit+=vec3<f32>(1.32,.38,.064)*beam*exp(-.066*length(source));
        let cloudBase=vec3<f32>(9.6,.39,-317.);
        let toward=cloudBase-G.cam_pos.xyz;
        let closest=toward-dir*clamp(dot(dir,toward),0.,dist);
        if dot(closest,closest)<144. {
            let a=vent_density(cloudBase,dir,dist,0.);
            let b=vent_density(vec3<f32>(11.83,-1.58,-315.42),dir,dist,.31);
            let c=vent_density(vec3<f32>(8.68,-2.56,-318.62),dir,dist,.6);
            let f=vent_density(vec3<f32>(10.82,-.83,-319.37),dir,dist,.93);
            let smoke=(1.41*a+1.12*b+.93*c+.84*f)*exp(-.031*length(toward));
            lit=mix(lit,vec3<f32>(.027,.019,.049),min(.81,smoke));
            lit+=vec3<f32>(.068,.025,.019)*smoke*smoke*G.coral.x;
        }
    }
    return lit;
}

fn fog_transmittance(wp: vec3<f32>) -> f32 {
    let d = max(length(wp - G.cam_pos.xyz) - G.water_mid.w, 0.0);
    return exp(-d * G.absorb.g)*(1.-smoothstep(15.,41.,d));
}

// A signed giant length tracks the travel direction. The widening eddies
// are strongest within the first half body-length above the bed.
fn wake_strength(p: vec3<f32>) -> f32 {
    let len = abs(G.wake.w);
    if (len < 0.01) { return 0.; }
    let q = (p - G.wake.xyz) / max(len, 0.25);
    let trail = -q.x * sign(G.wake.w);
    let band = q.z / (0.16 + 0.15 * max(trail, 0.0));
    let heave = 1.0 - smoothstep(0.18, 0.95, -q.y);
    return smoothstep(-0.10, 0.4, trail) * (1. - smoothstep(0.53, 1.62, trail)) * exp(-band*band) * heave;
}
