// Ortam: arka plan suyu, kum taban, kayalar, bitkiler, su yüzeyi, kar taneleri.

struct FullOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) i: u32) -> FullOut {
    var o: FullOut;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    o.pos = vec4<f32>(p * 2.0 - vec2<f32>(1.0, 1.0), 1.0, 1.0);
    o.uv = vec2<f32>(p.x, 1.0 - p.y);
    return o;
}

fn view_dir(uv: vec2<f32>) -> vec3<f32> {
    let ndc = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 1.0, 1.0);
    let wp = G.inv_view_proj * ndc;
    return normalize(wp.xyz / wp.w - G.cam_pos.xyz);
}

// Match the far fade of the seabed to the exact water behind it. Even
// the last row of triangles disappears while looking out past a headland.
fn horizon_water(dir:vec3<f32>) -> vec3<f32> {
    var c = water_radiance(dir);
    // Uzaktaki bulanık su kütlesine hafif bir doku.
    let n = textureSampleLevel(noise_tex,samp_repeat,dir.xz*1.37+dir.yy*vec2<f32>(.11,.81)+vec2<f32>(G.cam_pos.w*.004,0.),1.).r;
    c = c * (0.93 + 0.14 * n);
    c += cove_scatter(dir,75.);
    return c;
}
@fragment
fn fs_background(in: FullOut) -> @location(0) vec4<f32> {
    return vec4<f32>(horizon_water(view_dir(in.uv)), 1.0);
}

// --- Sabit sahne öğeleri -----------------------------------------------------

struct SIn {
    @location(0) pos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) col: vec4<f32>,    // rgb = renk, a = malzeme (0 kum, 1 kaya, 2 bitki, 3 mercan)
    @location(3) sway: vec4<f32>,   // x = salınım ağırlığı, y = faz, z = hız
};

struct SOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) wpos: vec3<f32>,
    @location(1) nrm: vec3<f32>,
    @location(2) col: vec4<f32>,
    @location(3) local: vec3<f32>,
    @location(4) edge: f32,
};

// Locality is encoded by a negative fourth motion component. The shared
// geometry stays resident across theme changes. Clip the inactive sets in
// every pass, including shadow and motion.
fn active_scenery(i: SIn) -> bool {
    if (i.sway.w <= -10.0) { return G.cam_right.w == -10.0 - i.sway.w; }
    if (i.col.a == 8.0) { return G.ocean.x != 3.0; }
    if (i.col.a == 11.0) { return G.deep.x > 0.5 && i.sway.w > 0.; }
    return true;
}

// Ground contact and gait share the same inputs in color, shadow and velocity.
fn tuft_path(t:f32)->vec3<f32>{
    let phase=fract(t/21.4+.31);
    let hop=smoothstep(.06,.46,phase)-smoothstep(.72,.96,phase);
    return vec3<f32>(3.17+1.93*hop,-5.14,-388.03+.79*hop+.17*sin(TAU*hop));
}
fn cinder_path(t:f32)->vec3<f32>{
    let phase=fract(t/19.2+.18);
    let step=smoothstep(.06,.46,phase)-smoothstep(.72,.96,phase);
    return vec3<f32>(5.12-1.88*step,-5.04,-307.97+.59*step+.14*sin(TAU*step));
}
fn crab_path(t:f32) -> vec3<f32> {
    let phase=fract(t/16.8+.13);
    let step=smoothstep(.06,.46,phase)-smoothstep(.72,.96,phase);
    return vec3<f32>(3.12+1.94*step,-3.889,-232.14+.29*sin(3.14159*step));
}
fn walk(i:SIn,t:f32)->vec3<f32>{
    let prev=t!=G.cam_pos.w;
    var anchor=select(G.shore,G.prior_shore,prev);
    let regent=i.col.a>=40.;
    let tuft=i.col.a>=90.;
    let cinder=i.col.a>=80.;
    let poppy=i.col.a>=70.;
    let skipper=i.col.a>=60.;
    let moss=i.col.a>=50. && !skipper;
    let r=select(select(select(select(select(select(G.cam_right.w,6.,regent),5.,moss),4.,skipper),0.,poppy),1.,cinder),3.,tuft);
    var stride=select(G.gait.x,G.gait.y,prev);
    // A level, inset terrace for the second lobster. Wait by the step,
    // walk out along the diagonal and reverse into shelter on the same path.
    let phase=fract(select(select(select(select(select(t/18.,t/21.+.17,moss),t/22.+.22,skipper),t/16.8+.13,poppy),t/19.2+.18,cinder),t/21.4+.31,tuft));
    let trip=smoothstep(.06,.46,phase)-smoothstep(.72,.96,phase);
    if tuft {
        anchor=vec4<f32>(tuft_path(t),0.);
        stride=trip*33.;
    } else if cinder {
        anchor=vec4<f32>(cinder_path(t),0.);
        stride=-trip*31.;
    } else if poppy {
        anchor=vec4<f32>(crab_path(t),0.);
        stride=trip*32.;
    } else if skipper {
        anchor=vec4<f32>(3.13+1.55*trip,-4.899,-163.02+1.84*trip,0.);
        stride=trip*38.;
    } else if moss {
        anchor=vec4<f32>(2.28+trip*1.53,-4.931,-106.65+trip*.84,0.);
        stride=trip*29.6;
    } else if regent {
        anchor=vec4<f32>(3.54+trip*1.05,-4.884,-54.45+trip*2.22,0.);
        stride=trip*41.6;
    }
    var p=i.pos;
    let side=select(i.sway.y,1.,i.sway.x==9.);
    let k=i.sway.w;
    let joint=i.sway.x;
    let pulse=t*(1.47+.18*r);
    let feed=select(select(G.gait.z,G.prior_gait.x,prev),smoothstep(.48,.54,phase)*(1.-smoothstep(.61,.7,phase)),regent);
    let alarm=select(G.gait.w,G.prior_gait.y,prev);
    let tend=.5-.5*cos(t*1.45);
    let fold=smoothstep(.16,.83,tend);
    let leaf=vec3<f32>(.29*fold,.29*fold+.15*sin(fold*3.14),-.76*fold);
    let shift=.014*sin(pulse)+.013*cos(stride*2.);
    p.y+=shift*smoothstep(.04,.28,p.y);
    if joint==1.{
        // Joint offsets are applied after the whole-body turn below.
        p.y+=k*.004;
    }else if joint==2. || joint==9.{
        let reach=.5+.5*sin(pulse+side*1.64);
        let show=select(.18,.41,r==6.&&side<0.);
        // The same wrist transform drives palm, pincers and teeth.
        let hand=smoothstep(.16,.56,p.z);
        let spread=.034*sin(3.56*t+side)+.018*feed*sin(12.*t);
        let feeding=fract(t*.89);
        let pinch=feed*smoothstep(.02,.19,feeding)*(1.-smoothstep(.33,.57,feeding));
        if joint==2.{p.y+=i.sway.z*k*mix(spread,-.023,pinch*select(0.,1.,side>0.));}
        p.y+=hand*(show*reach+feed*.061*cos(9.*t)+.12*alarm);
        p.x-=hand*side*(.079*reach+.17*feed);
        p.z+=hand*(.065*cos(pulse+side)-.19*feed);
        if r==2.{
            let pearl=.5+.5*cos(2.4*t+2.8);
            p.z+=hand*(.19-.35*pearl);
            p.x+=hand*side*.14*pearl;
        }
        if r==5. && side<0. {p+=hand*leaf;}
        if r==3.{p.x+=hand*.165*sin(pulse+side);p.y+=hand*.095*cos(pulse+side);}
        if joint==9.{
            let mouth=vec3<f32>(.02,select(.23,.34,r==5.),select(.36,.49,r==2.||r==4.||r==6.));
            let bite=smoothstep(.28,.79,feeding);
            let delta=i.pos-i.sway.yzw;
            let size=feed*smoothstep(.02,.14,feeding)*(1.-smoothstep(.67,.83,feeding));
            p=mix(p-delta,mouth,bite)+delta*size;
            p.y+=.048*sin(3.14159*bite);
        }
    }else if joint==3.{
        p.x+=k*.034*sin(1.24*t+side*.4);
        p.y+=k*.02*cos(2.1*t+side);
    }else if joint==4.{
        p.x+=side*k*(.16+.08*side)*sin(2.4*t+side+.79*p.z);
        p.y+=k*.129*cos(3.2*t+side);
        if r==4.{p.x-=k*(.21+.31*cos(t*1.36));}
    }else if joint==5.{
        p.y+=k*k*(.055*sin(pulse)+alarm*.38*(.5+.5*sin(t*14.)));
        p.x+=k*k*.147*sin(2.*t-3.*k);
    }else if joint==6.{
        p.x+=side*k*.017*sin((8.+feed*11.)*t);
    }else if joint==7.{
        p.x+=k*.065*sin(t*1.65+i.sway.z*.18);
    }else if joint==8.{
        p+=leaf;
        p.y+=.09*sin(pulse-1.64);
    }
    if r==1. {p.y-=alarm*.071*smoothstep(.03,.31,p.y);}
    let yaw=select(.19,.74,r==2.||r==4.||r==6.)+.105*sin(.68*t+r);
    let a=vec3<f32>(cos(yaw)*p.x+sin(yaw)*p.z,p.y,cos(yaw)*p.z-sin(yaw)*p.x);
    let slope=select(vec2<f32>(anchor.w,select(G.stance.x,G.prior_gait.z,prev)),vec2<f32>(0.),regent);
    var result=anchor.xyz+1.18*vec3<f32>(a.x,a.y+dot(a.xz,slope),a.z);
    if regent && joint==1. {
        let stepping=smoothstep(.02,.18,abs(sin(trip*3.14159)));
        let cycle=stride+i.sway.z+side*1.57;
        result.y+=k*.068*max(0.,sin(cycle))*stepping;
        result+=select(vec3<f32>(.04,0.,.083),vec3<f32>(.082,0.,.045),moss||poppy)*cos(cycle)*k*stepping;
    }
    if joint==1. && !regent {
        let leg=round(i.sway.z/2.4);
        let slot=u32(leg)+select(0u,4u,side>0.);
        let toe_pos=select(G.feet[slot],G.prior_feet[slot],prev);
        if abs(toe_pos.y)>.001{
            let w=select(select(.431,.34,r==5.),.274,r==2.||r==4.||r==6.);
            let fx=side*(w+.397)*select(1.,1.22,r==5.);
            let fz=.52-1.09*leg/3.;
            let d=vec2<f32>(cos(yaw)*fx+sin(yaw)*fz,cos(yaw)*fz-sin(yaw)*fx);
            let tip=anchor.xyz+1.18*vec3<f32>(d.x,-.008+dot(d,slope),d.y);
            result+=(toe_pos.xyz-tip)*smoothstep(.0,1.,k);
            if r==0. && leg>2.5 {result.y+=k*toe_pos.w*.58;}
        }
    }
    return result;
}
// Carry an entire fish in the moving frame of its curved swimming lane.
// Rig data is identical for the body, dorsal and both forks of the tail.
struct ShoalPose {
    point: vec3<f32>,
    normal: vec3<f32>,
}
fn shoal_pose(i:SIn,t:f32)->ShoalPose {
    // See shoals.rs. Each origin and its clearance-tested ellipse are
    // fixed in the reef. Neighbouring fish share a pace, not a body phase.
    let c = i.sway.xyz;
    let bits = u32(i.sway.w);
    let span = vec2<f32>(f32((bits>>9u)&31u),f32((bits>>14u)&31u))*.25;
    let size = .22 + .02*f32((bits>>19u)&15u);
    let phase = TAU*hash21(c.xy);
    let offset = f32(bits&511u)*(TAU/512.);
    let sign_of_turn = select(1.,-1.,bits>=8388608u);
    let pace = .64+.34*hash21(c.xz);
    let omega = sign_of_turn*round(pace*2./(span.x+span.y)*(32768./TAU))*(TAU/32768.);
    // Travel more slowly through the long, flat arc in angle space so that
    // spacing and tail speed stay closer to constant through a hairpin.
    let clock = offset + (t-7.)*omega;
    let k = .39*(span.x-span.y)/(span.x+span.y);
    let u = clock - k*sin(2.*clock);
    let rate = omega*(1.-2.*k*cos(2.*clock));
    let path = vec2<f32>(sin(u),cos(u))*span;
    let tangent = vec2<f32>(cos(u),-sin(u))*span*rate;
    let a = 2.*u + c.x*.57;
    let drift = phase + t*1.27;
    var center = c + vec3<f32>(path.x+.04*sin(drift),.13*sin(a)+.046*cos(drift),path.y+.04*cos(drift));
    let velocity=vec3<f32>(tangent.x+.051*cos(drift),.26*rate*cos(a)-.058*sin(drift),tangent.y-.051*sin(drift));
    // Peel sideways within the swept clearance envelope of the curve.
    // Evaluate the prior camera as well so Swim leaves no false motion trail.
    var eye=G.cam_pos.xyz;
    if t != G.cam_pos.w { eye=previous_eye(); }
    let away=center-eye;
    let approach=1.-smoothstep(.35,2.2,length(away));
    let side=normalize(vec3<f32>(-tangent.y,0.,tangent.x));
    let lateral_gap=dot(away,side)+.06*cos(phase);
    let escape=side*(lateral_gap*inverseSqrt(.0009+lateral_gap*lateral_gap));
    center+=.57*min(1.,min(span.x,span.y))*approach*escape;
    let forward=normalize(velocity+escape*approach*.41);
    let lateral = normalize(cross(forward,vec3<f32>(0.,1.,0.)));
    let lift = cross(lateral,forward);
    let bank = .29*sin(a) + .15*cos(drift);
    let frame = mat3x3<f32>(forward, lift*cos(bank)+lateral*sin(bank),
                          lateral*cos(bank)-lift*sin(bank));
    var local = i.pos;
    let wing=smoothstep(.083,.18,abs(local.z));
    let paddle=sin(9.85*t+phase-.12*local.x);
    local.y+=wing*.067*paddle;
    local.z+=wing*sign(local.z)*.031*cos(9.85*t+phase);
    let wave = phase + (13.8 + 2.3*cos(phase))*t + 6.2*local.x;
    let amplitude = .141 * pow(smoothstep(-.19,.69,-local.x),2.);
    local.z += amplitude * sin(wave);
    local.x += amplitude * .18 * sin(wave)*sin(wave);
    let normal = normalize(i.nrm - vec3<f32>(5.*amplitude*cos(wave)*i.nrm.z,0.,0.));
    return ShoalPose(center + frame*local*size,frame*normal);
}
// All hands share the tilted dial spindle. Use the same transform in the
// shadow, motion and colour passes. Rates are in radians per simulation second.
fn clock_turn(v:vec3<f32>,a:f32)->vec3<f32>{
    let axis=vec3<f32>(.3873143,.10381262,.9160844);
    return v*cos(a)+cross(axis,v)*sin(a)+axis*dot(axis,v)*(1.-cos(a));
}
fn is_hand(i:SIn)->bool{
    return i.pos.z< -385. && i.sway.y<= -11. && i.sway.y>= -13. && i.sway.z<0.;
}
fn scenery_position(i: SIn, t: f32) -> vec3<f32> {
    if i.col.a>=30. {return walk(i,t);}
    let p = i.pos;
    let reef = G.cam_right.w;
    let mat = i.col.a;
    if (mat == 0.0) {
        // Raster depth must agree with the static seabed in the ray structure.
        // Pressure waves disturb the water and loose silt in shading only.
        return p;
    }
    if (mat == 8.0) {
        let weight=i.sway.x*i.sway.x;
        let gust=sin(t*.71+i.sway.z*5.9)+.38*sin(t*1.45-14.*i.sway.z);
        let sail=p+weight*vec3<f32>(.042*gust,.095*gust,.28*gust);
        return sail+G.berth.xyz;
    }
    if (mat == 11.0) {
        return shoal_pose(i,t).point;
    }
    if is_hand(i) {
        let hub=vec3<f32>(-4.651024,-2.395507,-388.702423);
        return hub+clock_turn(p-hub,t*i.sway.z);
    }
    if (i.sway.x == 0.0) { return p; }
    let w = i.sway.x;
    let a = sin(t * i.sway.z + i.sway.y + p.x * 0.35 - p.y * 0.5)
          + 0.5 * sin(t * i.sway.z * 1.9 + i.sway.y * 2.3 + p.z * 0.6);
    let b = cos(t * i.sway.z * 0.8 + i.sway.y * 1.7 + p.z * 0.4 - p.y * 0.4);
    return p + vec3<f32>((a * 0.45 + G.misc.y * 1.4) * w, -abs(a) * 0.1 * w, b * 0.3 * w);
}

const CULLED = vec4<f32>(2., 2., 2., 1.);
@vertex
fn vs_scenery(in: SIn) -> SOut {
    var o: SOut;
    if (!active_scenery(in)) { o.clip = CULLED; return o; }
    let wp = scenery_position(in, G.cam_pos.w);
    o.clip = G.view_proj * vec4<f32>(wp, 1.0);
    o.wpos = wp;
    o.nrm = in.nrm;
    if is_hand(in) {o.nrm=clock_turn(in.nrm,G.cam_pos.w*in.sway.z);}
    if in.col.a>=30.{
        let r=select(select(select(select(select(select(G.cam_right.w,6.,in.col.a>=40.),5.,in.col.a>=50.),4.,in.col.a>=60.),0.,in.col.a>=70.),1.,in.col.a>=80.),3.,in.col.a>=90.);
        let yaw=select(.19,.74,r==2.||r==4.||r==6.)+.105*sin(.68*G.cam_pos.w+r);
        let d=in.nrm;
        o.nrm=normalize(vec3<f32>(cos(yaw)*d.x+sin(yaw)*d.z-G.shore.w*d.y,
            d.y,cos(yaw)*d.z-sin(yaw)*d.x-G.stance.x*d.y));
    }
    o.col = in.col;
    if in.col.a>=40. {o.col.a-=10.*floor((in.col.a-30.)*.1);}
    o.local = in.pos;
    o.edge = max(0., in.sway.w);
    if in.col.a==10. && in.sway.z==7. {o.edge=7.;}
    if in.col.a==12. && in.sway.w==3. {o.edge=3.+in.sway.z;}
    if in.col.a==8. {
        o.edge=in.sway.y;
        // Inverse of wreck::listing. Freeze the weave in the rest pose.
        let p=in.pos-vec3<f32>(-1.25,-2.45,-28.);
        let q=vec3<f32>(.98200*p.x-.18886*p.z,p.y,.18886*p.x+.98200*p.z);
        let r=vec3<f32>(.99339*q.x-.11475*q.y,.11475*q.x+.99339*q.y,q.z);
        o.local=vec3<f32>(r.x,.96766*r.y+.25225*r.z,-.25225*r.y+.96766*r.z);
    }
    if in.col.a == 11. {
        o.nrm = shoal_pose(in,G.cam_pos.w).normal;
        o.local = in.pos;
    }
    return o;
}

@vertex
fn vs_scenery_shadow(in: SIn) -> @builtin(position) vec4<f32> {
    if (!active_scenery(in) || in.col.a == 11.0) { return CULLED; }
    return G.light_vp * vec4<f32>(scenery_position(in, G.cam_pos.w), 1.0);
}

struct SceneMotion {
    @builtin(position) clip: vec4<f32>,
    @location(0) prev: vec4<f32>,
};
@vertex
fn vs_motion(i: SIn) -> SceneMotion {
    var o: SceneMotion;
    if (!active_scenery(i)) { o.clip = CULLED; return o; }
    let wp = scenery_position(i, G.cam_pos.w);
    o.clip = G.view_proj * vec4<f32>(wp, 1.);
    o.prev = o.clip;
    if (G.jitter.z > 0.) {
        let old = scenery_position(i, G.ocean.w);
        o.prev = G.previous * vec4<f32>(old, 1.);
    }
    return o;
}
@fragment
fn fs_motion(i: SceneMotion) -> @location(0) vec2<f32> {
    return screen_flow(i.prev, i.clip.xy);
}
@group(0) @binding(6) var sediment: texture_2d<f32>;

// Light emitted by living tissue, before underwater absorption. Keep
// fluorescence visible in the shallows, even with the sun overhead.
struct ReefLight {
    body: vec3<f32>,
    tip: vec3<f32>,
    daylight: f32,
};

fn reef_light(reef: f32) -> ReefLight {
    if (reef == 0.) { return ReefLight(vec3<f32>(0.04,0.94,0.69), vec3<f32>(1.42,1.02,0.53), 0.57); }
    if (reef == 1.) { return ReefLight(vec3<f32>(1.65,0.075,0.012), vec3<f32>(2.04,0.74,0.087), 0.55); }
    if (reef == 2.) { return ReefLight(vec3<f32>(0.61,0.105,1.13), vec3<f32>(0.065,1.05,1.29), 0.91); }
    if (reef == 3.) { return ReefLight(vec3<f32>(0.018,0.15,1.05), vec3<f32>(0.035,1.16,1.10), 0.93); }
    if (reef == 4.) { return ReefLight(vec3<f32>(1.61,0.16,0.33), vec3<f32>(1.64,1.02,0.69), 0.47); }
    if (reef == 5.) { return ReefLight(vec3<f32>(0.43,0.88,0.088), vec3<f32>(1.60,0.83,0.14), 0.63); }
    return ReefLight(vec3<f32>(0.025,0.76,0.56), vec3<f32>(1.71,0.82,0.17), 0.61);
}

fn glow_level(daylight: f32) -> f32 {
    return G.coral.x * mix(daylight, 1., G.misc.x);
}

// Use the rest pose so markings follow the exact same vertices as the
// animation and velocity passes. Only the wave mode travels across colonies.
fn glow_rhythm(p: vec3<f32>, t: f32, signature: f32) -> f32 {
    if (G.coral.y == 1.) { return 0.84; }
    if (G.coral.y == 2.) { return 0.73 + 0.43 * sin(t * 1.10); }
    if (G.coral.y == 3.) {
        let front = dot(p, vec3<f32>(1.18, -1.55, 0.54)) - t * 1.85;
        return 0.32 + 1.05 * smoothstep(-0.46, 0.94, cos(front));
    }
    return signature;
}

// Materials 4/5 = plates/branches, 12 = vent growths, 14/15/16 =
// tentacles, tube lips and ridged mounds. edge follows mesh growth,
// not the screen-space silhouette. The tissue texture is mip-aa_widthed.
// Stable mineral inclusions in world coordinates. The radial falloff
// describes each grain's profile and the half-buried rim around it.
fn granules(p: vec2<f32>, width:f32)->vec4<f32>{
    let site=floor(p);
    let uv=fract(p);
    var result=vec4<f32>(0.);
    // A scattered mineral field. Neighbouring sites can cross cell
    // boundaries, so grains never have to line up at their centres.
    for(var j=-1;j<=1;j++){
        for(var i=-1;i<=1;i++){
            let d0=vec2<f32>(f32(i),f32(j));
            let cell=vec2<i32>(site+d0);
            var u=bitcast<u32>(cell.x)*0x9e3779b9u+bitcast<u32>(cell.y)*0x85ebca6bu;
            u=(u^(u>>16u))*0x7feb352du;
            u=(u^(u>>15u))*0x846ca68bu;
            u=u^(u>>16u);
            let random=vec3<f32>(f32(u&1023u),f32((u>>10u)&1023u),f32((u>>20u)&1023u))/1024.;
            let dir=uv-d0-random.xy;
            let d=vec2<f32>(dir.x+dir.y*(random.z-.5),dir.y*(.84+.65*random.x));
            let r=length(d);
            let size=.024+.235*random.z*random.z;
            let aa_width=min(.164,width*.32);
            let grain=1.-smoothstep(size-.05-aa_width,size+.05+aa_width,r);
            let lip=1.-smoothstep(.005,.049+aa_width,abs(r-size));
            let dome=grain*max(0.,1.-r/(size+.03));
            result+=vec4<f32>(d*grain*3.5,dome+.53*grain*(random.y-.52)-lip*.16,grain*random.x);
        }
    }
    return result;
}
fn stratum(p:vec3<f32>,w:vec3<f32>,level:f32)->vec4<f32>{
    let a=textureSampleLevel(noise_tex,samp_repeat,p.zy,level);
    let b=textureSampleLevel(noise_tex,samp_repeat,p.xz,level);
    let c=textureSampleLevel(noise_tex,samp_repeat,p.xy,level);
    return a*w.x+b*w.y+c*w.z;
}
fn tissue_glow(p: vec3<f32>, edge: f32, mat: f32, dye: vec3<f32>, fine: vec3<f32>, reef: f32) -> vec3<f32> {
    if (G.coral.x <= 0.) { return vec3<f32>(0.); }
    let light = reef_light(reef);
    let t = G.cam_pos.w * G.coral.z;
    let phase = p.x * 0.81 + p.z * 1.42;
    let crown = smoothstep(0.22, 0.93, edge);
    let rim = smoothstep(0.67, 0.99, edge);
    let dots = smoothstep(0.55, 0.76, fine.b);
    let grain = 0.62 + 0.69 * fine.r;
    var hot = light.tip;
    var root = 0.;
    var tip = 0.;
    var beat = 0.;

    if (reef == 0.) {
        // Pearl tide. Cream polyp clusters in the mint mantle of each plate.
        root = 0.055 + 0.27 * crown + 0.22 * dots;
        tip = (0.22 + 0.82 * dots) * rim + 0.14 * crown;
        beat = 0.78 + 0.29 * cos(phase + t * 0.9 + 0.84 * sin(p.y * 2.4 - t));
    } else if (reef == 1.) {
        // Cinder rise. A red current rises up the fans to the hot cup rims.
        let plume = sin(phase + p.y * 3.43 - t * 1.72 + fine.g * 1.7);
        root = 0.14 + 0.38 * crown + 0.11 * grain;
        tip = select(crown * 0.53, rim * 0.84, mat == 15.) + 0.33 * dots * crown;
        beat = 0.53 + 0.81 * smoothstep(-0.16, 1., plume);
    } else if (reef == 2.) {
        // Opal veil. Violet folds open to cyan, rose-pigmented flowers to blush.
        let rose = smoothstep(-0.02, 0.37, dye.r - dye.b * 0.68);
        hot = mix(hot, vec3<f32>(1.48,0.46,1.17), rose);
        root = 0.12 + 0.38 * crown + 0.12 * dots;
        tip = select(0.64 * rim + 0.23 * crown, 0.86 * crown, mat == 14.);
        let fold = 2.8 * edge + sin(phase - 0.42 * t) + 0.57 * p.y;
        beat = 0.83 + 0.27 * sin(t * 0.92 - fold) + 0.29*cos(2.4*t+2.8-length(p.xz-vec2<f32>(-2.54,.28))*.44);
    } else if (reef == 3.) {
        // Twin pulse. Paired flashes run up the luminous ends of sea pens.
        let wave = fract(0.155 * t - p.y * 0.24 + phase * 0.17);
        let pair = min(abs(wave - 0.32), abs(wave - 0.54));
        root = 0.058 + 0.34 * crown;
        tip = 0.77 * rim + 0.21 * crown * dots;
        beat = 0.44 + 0.94 * (1. - smoothstep(0., 0.11, pair));
    } else if (reef == 4.) {
        // Sun lace. Sheer pink tables with scalloped, ivory growing margins.
        let lace = 1. - smoothstep(0.018, 0.13, abs(fine.g - 0.52));
        root = 0.072 + 0.31 * crown + 0.21 * lace;
        tip = select(0.53 * crown, rim * (0.32 + 0.58 * lace), mat == 4.);
        let swell = cos(t * 1.19 + phase - p.y);
        beat = 0.60 + 0.59 * smoothstep(0.12, 0.94, swell * sin(t * 0.78 + p.z * 3.));
    } else if (reef == 5.) {
        // Fireflies. Dispersed points of honey gold among green feather tips.
        root = 0.043 + 0.26 * crown;
        tip = 0.22 * crown + (0.29 + 1.12 * rim) * dots;
        beat = 0.39 + 1.01 * smoothstep(0.42, 1., sin(phase + 7.1 * fine.g + 1.45 * t));
    } else {
        // Gilded echo. Broken gold seams in jade cups and filigree fans.
        let seam = smoothstep(0.41, 0.68, fine.g);
        root = 0.08 + 0.32 * crown + 0.12 * (1. - seam);
        tip = rim * (0.23 + 0.57 * seam) + 0.21 * dots;
        beat = 0.54 + 0.64 * smoothstep(-0.4, 0.96, cos(phase * 1.24 + edge * 3.8 - t * 0.72));
    }
    let tissue = light.body * root * grain + hot * tip;
    return tissue * (glow_level(light.daylight) * glow_rhythm(p, t, beat));
}

@fragment
fn fs_scenery(in: SOut) -> @location(0) vec4<f32> {
    let n1 = textureSample(noise_tex, samp_repeat, in.local.xz * 0.045);
    let n2 = textureSample(noise_tex, samp_repeat, in.local.xz * 0.37 + vec2<f32>(0.3, 0.7));
    var n = normalize(in.nrm);
    let mat = round(in.col.a);
    var albedo = in.col.rgb;
    let wp = in.wpos;
    let lp = in.local;
    // Yapraklar ince şeritlerdir: bakılan yüz aydınlanır.
    if (mat > 1.5 && mat < 2.5 && dot(n, G.cam_pos.xyz - wp) < 0.0) {
        n = -n;
    }
    if (mat > 3.5 && dot(n, G.cam_pos.xyz - wp) < 0.0) { n = -n; }
    var sparkle = 0.0;
    var trans = 0.0;
    // Sediment and pigment stay attached to the world when swimming back
    // and forth. Ease the boundary around small shoals with the same noise
    // used by both banks. Only the surrounding water follows the eye.
    let crossing = smoothstep(28.,46.,-wp.z);
    let court = saturate(crossing + crossing * (1.-crossing) * (n1.a-.5)*.94);
    let tide=smoothstep(76.,98.,-wp.z);
    let outer=smoothstep(129.,153.,-wp.z);
    let rise=smoothstep(192.,222.,-wp.z);
    let shallow=saturate(rise+rise*(1.-rise)*(n1.a-.5)*.71);
    let lava=smoothstep(266.,296.,-wp.z);
    let twilight=smoothstep(339.,373.,-wp.z);
    let trench=saturate(twilight+twilight*(1.-twilight)*(n1.a-.5)*.68);
    let hotzone=saturate(lava+lava*(1.-lava)*(n1.a-.5)*.61);
    let basin=hotzone*(1.-trench);
    let pool_mix=shallow*(1.-hotzone);
    let offshore=saturate(outer+outer*(1.-outer)*(n1.a-.5)*.86);
    let blue=offshore*(1.-shallow);
    let grove=saturate(tide+tide*(1.-tide)*(.84*n1.a-.42));
    let forest=grove*(1.-offshore);
    let tissue_id=select(select(select(select(5.,4.,offshore>.32),0.,shallow>.42),1.,hotzone>.42),3.,trench>.46);
    let reef=select(select(G.cam_right.w,6.,court>=1.),tissue_id,grove>.3 && mat>=12. && mat<=16.);
    let jade=select(court,1.,reef==6.)*(1.-grove);
    let moonlit = reef == 2.;
    let opalescence = select(0.,1.-court,moonlit);
    let abyss = reef == 3.;
    let coolness = select(opalescence,1.,abyss);
    let basalt = mat == 9.;
    let temple = mat == 10.;
    let shingle = mat == 17.;
    let rock = mat == 1. || basalt || temple || shingle;
    let frond = mat == 13.;
    let coral = mat == 4. || mat == 5. || mat == 12. || (mat >= 14. && mat <= 16.);
    let tissue_uv = lp.xy * 1.3 + lp.zx * 0.9;
    var tissue = vec3<f32>(0.);
    var emission = 0.;
    let st = (lp.xz + vec2<f32>(16.,24.)) / 32.;
    // All UV projections below are affine. Share their position derivatives
    // across materials to avoid additional derivative operations per pixel.
    let dx = dpdx(lp);
    let dy = dpdy(lp);
    let footprint = abs(dx) + abs(dy);
    let dg = dx.xz / 32.;
    let dh = dy.xz / 32.;
    if (mat == 11.) {
        // Narrow reflective stripes travel with the shoal as it banks.
        let eye = normalize(G.cam_pos.xyz - wp);
        let gleam = pow(saturate(dot(n,normalize(eye+vec3<f32>(.14,.47,.21)))),22.);
        let range = distance(G.cam_pos.xyz,wp);
        let gold = smoothstep(.0,.28,albedo.r-albedo.b);
        let lens = length(lp.xy-vec2<f32>(.321,.034));
        let pupil = 1.-smoothstep(.026,.044,lens);
        let stripe = (1.-smoothstep(.003,.032,abs(lp.y-.032-.038*lp.x))) *
                     (1.-smoothstep(.29,.41,abs(lp.x)));
        let flank = mix(vec3<f32>(.36,.84,1.),vec3<f32>(1.,.76,.34),gold);
        let light_dir=normalize(vec3<f32>(.21,.84,.34));
        let radiance=.17+.19*shaft(wp)+.21*saturate(dot(n,light_dir));
        let scale_gloss=(1.-smoothstep(2.2,9.6,range))*(1.-smoothstep(.008,.065,length(footprint)));
        let polish=1.-smoothstep(3.,10.,range);
        let flank_mask=smoothstep(-.45,-.27,lp.x)*(1.-smoothstep(.16,.26,lp.x));
        let flash=pow(.5+.5*sin(lp.x*138.+.82*sin(lp.y*114.)),4.);
        let bar=exp(-220.*pow(abs(lp.y+.004-.066*lp.x),2.));
        var reflected = albedo * radiance;
        reflected *= 1.-polish*(.57*bar*flank_mask+.19*(1.-smoothstep(.034,.098,abs(lp.z))));
        reflected += flank * (.21*gleam+.096*stripe+.044*flash*flank_mask*scale_gloss);
        reflected += vec3<f32>(.43,.32,.19) * polish * (1.-smoothstep(.004,.012,abs(lens-.042)));
        reflected *= 1.-.978*pupil;
        let glint=length(lp.xy-vec2<f32>(.332,.046));
        let gill=abs(lp.x-.22-1.7*lp.y*lp.y);
        reflected*=1.-.22*scale_gloss*(1.-smoothstep(.001,.016,gill))*(1.-smoothstep(.06,.12,abs(lp.y)));
        reflected+=vec3<f32>(.68,.85,.89)*polish*(1.-smoothstep(.002,.011,glint));
        let silver = apply_fog(reflected,wp);
        let distant = (.54-.21*n.y)*water_radiance(-eye) + .08*reflected;
        let fade=smoothstep(26.,39.,range);
        let haze=smoothstep(38.,46.,range);
        return vec4<f32>(mix(mix(silver,distant,fade),water_radiance(-eye)+cove_scatter(-eye,75.),haze),1.);
    }
    var shade = 1.;
    var wash = vec3<f32>(0.);
    if (mat < 0.5) {
        // Contact shadow UVs stay registered to shared objects. Mineral veins
        // and currents use different, oblique projections in every habitat.
        let edge = min(st,vec2<f32>(1.)-st);
        let inside = smoothstep(0.008,0.10,min(edge.x,edge.y));
        let bed = textureSampleGrad(sediment,samp_repeat,st,dg,dh);
        let footprint_m = length(footprint.xz);
        let near = 1. - smoothstep(0.035,0.29,footprint_m);
        let grains = 1. - smoothstep(0.018,0.124,footprint_m);
        let clear = 1. - smoothstep(17.,45.,distance(G.cam_pos.xyz,wp));
        // Do not rotate UVs as a function of distance: the two currents
        // point in almost opposite directions. At mid-channel the shared,
        // world-aligned silt carries all detail while the projections swap.
        let bank_id = select(reef,6.,crossing>=.5);
        let bank_weight = smoothstep(0.,.47,abs(crossing-.5));
        let tilt = 0.4+0.82*bank_id;
        let along = vec2<f32>(cos(tilt),sin(tilt));
        let across = vec2<f32>(-along.y,along.x);
        let uv = vec2<f32>(dot(along,lp.xz),dot(across,lp.xz));
        let broad = mix(n1,textureSampleLevel(noise_tex,samp_repeat,uv*0.054+n1.ba*0.079,clamp(log2(max(0.001,footprint_m)*12.),0.,6.)),bank_weight);
        let pore = mix(n2,textureSampleLevel(noise_tex,samp_repeat,uv*vec2<f32>(0.65,1.18)+n2.ba*0.049,clamp(log2(max(0.001,footprint_m)*140.),0.,7.)),bank_weight);
        let fleck = smoothstep(0.60,0.84,pore.b)*grains;
        let lane = broad.r*0.57+n1.a*0.43;
        let drift = smoothstep(0.29,0.68,lane+0.17*(n2.r-0.5)*near);
        let s = lp.x;
        let z = lp.z;
        let flow=vec2<f32>(s+2.21,z-.13);
        let wake=wp.xz-vec2<f32>(-1.25,-28.)-G.berth.xz;
        let reefwake=select(4.12*wake.x*wake.y/(9.+dot(wake,wake)),0.,G.ocean.x==3.);
        let curl=flow.x*flow.y/(.42+dot(flow,flow))+reefwake*exp(-dot(wake,wake)*.017);
        let rill=z*(6.28+.94*cos(bank_id*.64))+s*(sin(bank_id*.64)*2.38+.79)
            +1.46*sin(.91*s+.34*z)+4.1*broad.a+3.9*curl;
        let ripple = mix(2.*n2.g-1.,sin(rill)+0.22*sin(2.*rill-0.6),bank_weight);
        let bank = mix(2.*n2.b-1.,cos(rill)+0.44*cos(2.*rill-0.6),bank_weight);
        let ripple_mask = near*(0.2+0.8*drift);
        let chips = (pore.r-0.5)*grains;
        let gravel = (n2.b-0.5)*near;
        let stirred = wake_strength(wp);
        let ca = (bed.b-0.48)*inside;
        var relief = (bed.rg-vec2<f32>(0.5))*inside;
        let bed_relief = relief;
        var diffuse = 1.;
        var bounce = vec3<f32>(0.);
        var mineral_glow = vec3<f32>(0.);
        var glint = 1.;
        if reef==0. {
            // Warm shell sand with feathered tidal ripples.
            diffuse = 1.05 + 0.25*ripple*ripple_mask + 0.24*chips + 0.16*fleck;
            relief = relief*1.26 + vec2<f32>(0.07,0.37)*bank*ripple_mask;
            albedo *= mix(vec3<f32>(0.41,0.77,0.78),vec3<f32>(1.28,1.05,0.76),drift);
            bounce=vec3<f32>(0.10,0.088,0.06);
        } else if reef==1. {
            // Iron-rich cinders with a few hairline, oxidized lava seams.
            let ridge = abs(broad.g-0.52+0.23*(n1.r-0.5)+0.09*gravel);
            let fissure = (1.-smoothstep(0.005,0.028+0.095*footprint_m,ridge))*near;
            let hot = fissure*smoothstep(0.43,0.68,lane+0.11*gravel);
            albedo *= mix(vec3<f32>(0.40,0.66,0.78),vec3<f32>(1.52,0.86,0.58),drift);
            diffuse = 0.92+0.78*gravel+0.67*chips+fleck*0.48-0.51*fissure;
            relief=relief*1.34+(pore.rb-0.5)*grains*0.62;
            bounce=vec3<f32>(0.56,0.16,0.074);
            mineral_glow=vec3<f32>(0.83,0.087,0.005)*hot*0.78;
            glint=0.24;
        } else if moonlit {
            // Fine opalescent silt swept into branching blue-violet streams.
            let stream=abs(broad.r+0.30*(n1.b-0.5)+0.055*gravel-0.53);
            let lip=(1.-smoothstep(0.008,0.048,stream))*near;
            let opal=lip*(0.25+0.75*drift)+0.24*fleck;
            albedo*=mix(vec3<f32>(0.82,0.46,1.0),vec3<f32>(0.38,1.14,1.34),drift);
            diffuse=0.83+0.38*chips+0.32*lip+0.14*ripple*near;
            relief=relief*0.91+mix(vec2<f32>(-.8,-.6),across,bank_weight)*(broad.g-0.5)*0.6;
            bounce=mix(vec3<f32>(0.23,0.063,0.28),vec3<f32>(0.032,0.21,0.38),drift);
            mineral_glow=vec3<f32>(0.035,0.107,0.26)*opal*(0.28+0.94*pore.r);
        } else if abyss {
            // Cobalt mineral crust on charcoal silt, interrupted by vent deposits.
            let sulphide=smoothstep(0.57,0.72,broad.b+0.11*gravel);
            let salt=smoothstep(0.63,0.81,pore.a+0.14*n2.b)*grains;
            albedo=mix(albedo,vec3<f32>(0.044,0.142,0.22),sulphide*0.63);
            relief=relief*0.76+(pore.gb-0.5)*0.65*grains;
            diffuse=0.79+0.53*gravel+0.43*chips;
            bounce=vec3<f32>(0.20,0.58,1.27);
            mineral_glow=vec3<f32>(0.002,0.143,0.43)*salt*(0.06+sulphide);
            glint=0.17;
        } else if reef==4. {
            // Wide, gently scalloped banks of crushed rose coral.
            let fan = sin(z*3.6-s*1.3+broad.g*6.+1.8*sin(0.7*s+0.4*z));
            let fragments = smoothstep(0.45,0.71,n2.r+0.45*chips)*near;
            albedo*=mix(vec3<f32>(1.23,0.49,0.47),vec3<f32>(1.03,0.97,0.91),drift);
            albedo=mix(albedo,vec3<f32>(0.91,0.30,0.21),fragments*(1.-drift)*0.81);
            diffuse=0.92+0.17*fan*near+0.31*chips+0.27*fleck;
            relief=relief*1.10+vec2<f32>(0.13,-0.19)*fan*near;
            bounce=vec3<f32>(0.11,0.09,0.075);
        } else if reef==5. {
            // Olive mats separated by channels of ochre and dark shingle.
            let matting=smoothstep(0.35,0.65,broad.a+0.32*gravel+chips*0.27);
            let detritus=smoothstep(0.54,0.74,pore.g+0.16*gravel)*grains;
            albedo=mix(albedo,vec3<f32>(0.056,0.131,0.037),matting);
            albedo=mix(albedo,vec3<f32>(0.49,0.31,0.067),detritus*0.59);
            diffuse=0.93+0.86*gravel+0.46*chips;
            relief=relief*1.27+(pore.rg-0.5)*grains*0.54;
            bounce=vec3<f32>(0.29,0.25,0.064);
            glint=0.22;
        }
        if jade>0. {
            // Chalky stone dust collecting between worn, verdigris-stained slabs.
            let patina=smoothstep(0.41,0.67,broad.g+0.27*gravel);
            let split=(1.-smoothstep(0.012,0.057,abs(n1.g-0.48+0.13*gravel)))*near;
            let chalk=mix(in.col.rgb,vec3<f32>(0.084,0.203,0.142),patina*0.84);
            albedo=mix(albedo,chalk,jade);
            diffuse=mix(diffuse,1.06+0.48*chips+0.33*gravel-0.35*split,jade);
            relief=mix(relief,bed_relief*0.86+(n2.rg-0.5)*0.21*near,jade);
            bounce=mix(bounce,vec3<f32>(0.23,0.20,0.12),jade);
            glint=mix(glint,0.59,jade);
            mineral_glow*=1.-jade;
        }
        // Cross-ripples break into patches of grit at the edge of the current.
        let scour=rill*1.73+2.1*sin(z*1.53+bank_id)+cos(s*3.8+z);
        let ridgelet=mix(2.*n2.a-1.,sin(scour)+.38*sin(scour*2.),bank_weight)*near;
        let grain_field=textureSampleGrad(noise_tex,samp_repeat,lp.xz*.72,dx.xz*.72,dy.xz*.72);
        let ruffle=(.54+.46*drift)*ridgelet;
        diffuse*=1.+.13*ruffle+.43*grains*(grain_field.a-.5);
        relief+=vec2<f32>(.07,.164)*ruffle+grains*.33*(grain_field.gb-.5);
        // Cross-bedded sand. Separate scales of shell fragments and grit
        // disappear continuously as projected footprints shrink.
        let crossuv=lp.xz+vec2<f32>(.146*lane,.012*bank);
        let coquina=granules(vec2<f32>(crossuv.x*.813+crossuv.y*.582,crossuv.y*.813-crossuv.x*.582)*8.65,8.65*footprint_m)*(1.-smoothstep(.022,.14,footprint_m));
        let grit=granules((crossuv+vec2<f32>(.22,.67))*24.,24.*footprint_m)*(1.-smoothstep(.009,.074,footprint_m));
        let sorted=smoothstep(-.56,.81,-ripple+.44*bank+.23*ruffle);
        let heavies=smoothstep(.38,.68,grain_field.r+.09*sorted);
        let baseSlope=dot(n,normalize(vec3<f32>(.17,.53,-.89)));
        let curved=smoothstep(-.39,.38,baseSlope-.39);
        let seashell=(.18+.82*sorted)*coquina.a;
        let speck=mix(.81,1.13,grain_field.b);
        diffuse*=mix(1.,speck,grains)*(.56+.56*curved)
            *clamp(1.+.78*coquina.b+.88*grit.b-.23*heavies*sorted*near,.46,1.61);
        relief+=coquina.xy*.34+grit.xy*.42;
        let quartz=mix(vec3<f32>(.79,.63,.44),vec3<f32>(.16,.41,.76),coolness);
        albedo=mix(albedo,quartz,seashell*select(.36,.065,reef==1.||abyss));
        if reef==4.||reef==0. {
            let trough=vec3<f32>(.47,.57,.65);
            let carbonate=vec3<f32>(1.,.86,.67);
            albedo=mix(albedo,mix(trough,carbonate,curved),.39);
            albedo*=1.-.42*near;
            diffuse*=mix(.67,1.02,curved);
            albedo*=mix(vec3<f32>(.73,.88,.96),vec3<f32>(1.12,.93,.76),smoothstep(.2,.75,drift));
        }
        if forest>0. {
            let litter=smoothstep(.35,.79,broad.a+gravel*.27);
            let amber=mix(vec3<f32>(.45,.362,.231),vec3<f32>(.078,.124,.086),litter);
            albedo=mix(albedo,amber*(.63+.71*broad.b),.69*forest);
            bounce=mix(bounce,vec3<f32>(.25,.22,.087),forest);
            diffuse+=forest*(.16*gravel+.32*chips);
            relief+=(pore.rg-.5)*grains*.39*forest;
        }
        if blue>0. {
            // Independent ripple train and pitted shell hash on the shelf.
            let wind=.77*lp.x+.63*lp.z;
            let dune=sin(6.18*wind+1.19*sin(.62*lp.z)+3.91*broad.a);
            let broken=smoothstep(.31,.74,pore.g+chips*.44+gravel*.38);
            let silt=smoothstep(.29,.78,broad.r+.16*drift+.1*dune);
            let sandbar=mix(vec3<f32>(.148,.24,.246),vec3<f32>(.72,.59,.402),silt);
            let nacre=mix(sandbar,vec3<f32>(.87,.785,.60),.3*broken);
            albedo=mix(albedo,nacre*(.73+.37*pore.b+.055*dune),.75*blue);
            bounce=mix(bounce,vec3<f32>(.083,.24,.316),blue);
            diffuse=mix(diffuse,.81+.72*gravel+.57*chips+.23*fleck,blue);
            relief+=blue*(vec2<f32>(.16,.135)*dune*near+.34*(pore.rb-.5)*grains);
        }
        if pool_mix>0. {
            let driftline=5.71*lp.z+lp.x*1.32+2.6*sin(.71*lp.x+.41*lp.z)+3.78*broad.a;
            let sink=sin(driftline)+.29*sin(driftline*2.1+1.);
            let spine=smoothstep(.32,.9,sink);
            let milk=mix(vec3<f32>(.34,.386,.26),vec3<f32>(.87,.72,.49),smoothstep(.24,.72,broad.g+.083*sink));
            albedo=mix(albedo,milk*(.84+.29*pore.b+.045*sink+.072*spine),.84*pool_mix);
            bounce=mix(bounce,vec3<f32>(.115,.276,.235),pool_mix);
            diffuse=mix(diffuse,.78+.73*gravel+.54*chips+.31*fleck,pool_mix);
            relief+=pool_mix*(vec2<f32>(.063,.159)*cos(driftline)*near+.38*(pore.br-.5)*grains);
        }
        if basin>0. {
            let rip=4.42*lp.z+1.59*lp.x+2.74*sin(.93*lp.x-.59*lp.z)+4.82*broad.g;
            let ripple=sin(rip)+.37*sin(rip*2.11);
            let oxide=smoothstep(.29,.79,broad.b+.091*ripple);
            let mineral=mix(vec3<f32>(.029,.033,.061),vec3<f32>(.248,.113,.084),oxide);
            let ash=mix(mineral,vec3<f32>(.34,.209,.163),.38*smoothstep(.65,.84,pore.b));
            albedo=mix(albedo,ash*(.77+.39*pore.g+.098*ripple),basin);
            bounce=mix(bounce,vec3<f32>(.174,.046,.072),basin);
            diffuse=mix(diffuse,.89+.64*gravel+.58*chips+.48*fleck,basin);
            relief+=basin*(vec2<f32>(.147,.194)*cos(rip)*near+.47*(pore.rg-.5)*grains);
        }
        let eddy = (n2.rg-0.5)*stirred*0.30;
        n=normalize(n+vec3<f32>(relief.x+eddy.x,0.,relief.y+eddy.y)*mix(0.16,1.,clear));
        let lee = dot(n,normalize(vec3<f32>(0.52,0.51,-0.74)));
        shade=(1.-0.86*bed.a*inside)*(1.-0.81*in.edge*G.cam_up.w);
        albedo*=clamp((0.69+0.55*lee+ca*1.28)*diffuse,0.12,1.73);
        wash=bounce*(0.40+0.60*clear);
        sparkle=glint*fleck*(1.6+0.9*stirred);
        wash+=mineral_glow*clear*min(G.coral.x,1.4)/max(albedo,vec3<f32>(0.056));
        let delta=wp.xz-G.shore.xz;
        let body=delta/vec2<f32>(.71,.51);
        let legs=(abs(delta.x)-.8)*5.6;
        shade*=1.-.81*exp(-dot(body,body))-.25*exp(-legs*legs-6.*delta.y*delta.y);
        for(var toe=0u;toe<8u;toe++){
            let tip=G.feet[toe];
            let offset=wp.xz-tip.xz;
            let print=G.imprints[toe];
            let lane=wp.xz-print.xy;
            let axis=vec2<f32>(lane.x*print.z,lane.y);
            let groove=1.-smoothstep(.005,.022, length(vec2<f32>(axis.x-clamp(axis.x,-.12,0.),axis.y)));
            let lip=1.-smoothstep(.018,.044,length(vec2<f32>(axis.x-clamp(axis.x,-.12,0.),axis.y)));
            shade*=1.+(.087*lip-.36*groove)*print.w;
            wash+=vec3<f32>(.158,.136,.09)*exp(-dot(axis,axis)*38.)*print.w*print.w;
            let weight=(1.-smoothstep(.004,.094,tip.w))*select(0.,1.,abs(tip.y)>.001);
            shade*=1.-.67*exp(-dot(offset,offset)*156.)*weight;
            let puff=exp(-dot(offset,offset)*36.)*tip.w*min(abs(G.stance.y)*7.,1.);
            wash+=vec3<f32>(.74,.62,.45)*puff*1.85;
            shade*=1.-weight*.13*exp(-dot(offset+vec2<f32>(.061,0.),offset+vec2<f32>(.061,0.))*38.);
        }
        let groundglow=min(G.coral.x,1.25)*exp(-dot(body,body)*.29);
        if reef==0.{wash+=vec3<f32>(.01,.16,.13)*groundglow*.53;}
        if reef==1.{wash+=vec3<f32>(.35,.045,.017)*groundglow*(.61+.31*sin(G.cam_pos.w*2.9));}
        if reef==4.{wash+=vec3<f32>(.26,.045,.083)*groundglow*.54;}
        wash+=vec3<f32>(.04,.226,.164)*groundglow*near*jade;
        if abyss{wash+=vec3<f32>(.02,.21,.46)*groundglow*.73;}
        if moonlit{
            let fall=wp.xz-vec2<f32>(-2.54,.28);
            wash+=vec3<f32>(.4,.31,.68)*exp(-dot(fall,fall)*.47)*min(G.coral.x,1.32)*(.69+.23*sin(G.cam_pos.w*2.4));
        }
    } else if (shingle) {
        // Mineral speckling and polished upper faces, fading to silt at depth.
        let exposed = saturate(n.y);
        let fine = textureSampleGrad(noise_tex,samp_repeat,lp.xz*1.41,dx.xz*1.41,dy.xz*1.41);
        let pits = (fine.r - 0.5) * (1. - smoothstep(0.01,0.14,length(footprint)));
        albedo *= (0.61+0.56*n2.r+0.74*pits);
        n = normalize(n+(n2.rgb-0.5)*0.18);
        wash = mix(vec3<f32>(0.08,0.059,0.036),vec3<f32>(0.032,0.098,0.16),coolness)*(0.32+0.68*exposed);
        sparkle = smoothstep(0.64,0.87,fine.g)*exposed*0.28;
    } else if (rock) {
        // Strata and small mineral inclusions in object space. The texture
        // footprint grows with distance to keep the fine seams from crawling.
        let wt=pow(abs(n),vec3<f32>(4.));
        let w=wt/max(.0001,wt.x+wt.y+wt.z);
        let lod = max(0.,log2(max(0.01,length(footprint))*36.));
        let stone = stratum(lp*.14,w,lod);
        let chips = stratum(lp*.64+lp.yzx*.17,w,lod+1.85);
        let pit = abs(stone.r - 0.5+0.25*(chips.g-0.5));
        let seam = 1.-smoothstep(0.004,0.075,pit);
        let plane = lp.y*8.3+lp.x*1.17+lp.z*0.47+stone.a*3.4+chips.r;
        let band = sin(plane)*0.5+0.5;
        let shelf = smoothstep(0.26,0.82,n.y + (stone.g-0.5)*1.75);
        let relief = vec3<f32>(chips.g-0.5,stone.b-0.5, chips.b-0.5);
        n = normalize(n + 1.33*relief+vec3<f32>(0.,0.17*cos(plane),0.));
        let quarry = stratum(lp*2.24 + lp.zxy*.13,w,lod+3.);
        let cut = (0.26+stone.b*0.57+chips.r*0.63+0.22*band+0.74*quarry.b)*(1.-seam*0.48);
        n = normalize(n + (quarry.rgb-vec3<f32>(0.5))*0.75);
        let lichen = smoothstep(0.33,0.70,stone.g*0.71+chips.b*0.29);
        albedo *= cut * mix(vec3<f32>(0.81,0.95,1.23),vec3<f32>(1.1,1.47,1.22),shelf);
        albedo = mix(albedo,albedo * vec3<f32>(0.68,1.36,1.02),lichen*shelf);
        // Trace the bedding through the folds of a cliff, with narrow
        // mineral ribbons above a recessed fracture and eroded lip.
        let dip=mix(sin(reef),sin(6.),crossing);
        let layer=lp.y*13.6+lp.x*(1.63+dip)+lp.z*.61+stone.a*5.4+chips.r*1.4;
        let fissure=abs(fract(layer*.159)-.5);
        let exposed=1.-smoothstep(.04,.16,length(footprint));
        let shelfBreak=(1.-smoothstep(.024,.093,fissure))*(.48+.52*exposed);
        let vein=(1.-smoothstep(.009,.042,abs(fissure-.133)))*exposed;
        let pitmask=smoothstep(.35,.68,quarry.g+stone.b*.17);
        albedo*=.92+.28*sin(layer)*pitmask-.51*shelfBreak+.48*vein;
        n=normalize(n+vec3<f32>(.13,1.,-.14)*(.38*shelfBreak-.23*cos(layer))*pitmask);
        let face = saturate(dot(n,normalize(vec3<f32>(0.6,0.73,0.32))));
        let rock_blue = mix(vec3<f32>(0.19,0.15,0.35),vec3<f32>(0.24,0.32,0.52),shelf);
        wash = rock_blue * (0.11+0.63*face) * (0.55+0.89*lichen) * mix(0.27,1.,opalescence);
        let streaks=stratum(lp*vec3<f32>(.091,.46,.094)+stone.r*.031,w,lod+.68);
        let oxidized=smoothstep(.46,.68,streaks.g+chips.r*.21-.07*n.y);
        let grainRock=clamp(.81+.49*chips.g-.29*oxidized+.24*shelf-.23*seam,.21,1.39);
        albedo*=grainRock;
        if moonlit {
            // Cool the overexposed green lichen on the tops of the outer
            // shelf. Retain stratification and a small amount of verdigris.
            let green=smoothstep(.015,.16,albedo.g-albedo.b*.76);
            let slate=dot(albedo,vec3<f32>(.33,.44,.23))*vec3<f32>(.46,.57,.82);
            albedo=mix(albedo,slate,green*.86*opalescence);
        }
        // Keep the two close-up triplanar lookups on the cove bank only.
        // Their weight reaches zero before either projection changes.
        if moonlit && crossing<.5 {
            let nearstone=(1.-smoothstep(.016,.074,length(footprint))) * (1.-smoothstep(.01,.5,crossing));
            let chip_lod=max(0.,log2(max(.0005,length(footprint))*155.));
            let crystal=stratum(lp*1.63+lp.zxy*.19,w,chip_lod);
            let scalecrack=stratum(lp*.48+lp.yxz*.132,w,max(0.,chip_lod-1.3));
            let crack=abs(.81*scalecrack.r+.19*crystal.b-.492);
            let fiss=1.-smoothstep(.006,.035,crack);
            let salt=smoothstep(.61,.77,crystal.r+.11*scalecrack.g);
            let marl=clamp(.83+1.02*(crystal.g-.36)+.64*salt-.37*fiss,.34,1.9);
            albedo*=mix(1.,marl,nearstone);
            n=normalize(n+.5*nearstone*(crystal.rgb-.5));
            wash+=vec3<f32>(.092,.155,.181)*nearstone*salt;
        }
        if forest>0. {
            let slate=mix(vec3<f32>(.064,.077,.106),vec3<f32>(.25,.26,.22),smoothstep(.23,.68,stone.b));
            let crust=mix(vec3<f32>(.12,.13,.052),vec3<f32>(.39,.25,.11),chips.g);
            albedo=mix(albedo,mix(slate,crust,saturate(lichen*shelf*.84))*cut*grainRock,.66*forest);
            wash*=1.-.33*forest;
        }
        if blue>0. {
            let cavity=smoothstep(.04,.37,quarry.r+chips.b*.15);
            let lime=vec3<f32>(.66,.581,.47)*cavity;
            albedo=mix(albedo,in.col.rgb*(.47+.82*cut)*grainRock,.61*blue);
            albedo=mix(albedo,lime,.16*blue*shelf);
            // White coralline layers, rust-red sponge freckles and narrow
            // runoff fissures on the upper face of a volcanic shelf.
            let banding=sin(21.3*lp.y+2.7*stone.r+5.*quarry.r+.31*lp.x-.43*lp.z);
            let streak=smoothstep(.59,.83,.37*chips.g+.51*quarry.r+.22*stone.b);
            let crack=1.-smoothstep(.008,.046,abs(streaks.r+.11*chips.g-.526));
            let grain=smoothstep(.41,.79,chips.b+.18*seam);
            let pores=smoothstep(.67,.82,quarry.b+chips.r*.19);
            let pock=(.6-.38*pores+.51*grain+.12*banding*banding)*(1.-.41*crack);
            albedo*=mix(1.,pock,blue);
            albedo=mix(albedo,vec3<f32>(.48,.091,.054),streak*blue*(.66-.45*shelf));
            n=normalize(n+blue*.41*(quarry.rgb-.5));
            wash+=blue*vec3<f32>(.027,.091,.113)*shelf*lichen;
        }
        if reef==4. || reef==0. {
            let holes=1.-smoothstep(.19,.35,quarry.r+chips.b*.18);
            let chalk=mix(vec3<f32>(.15,.16,.143),vec3<f32>(.40,.28,.194),streaks.g);
            albedo=mix(albedo,chalk*cut*grainRock*(1.-.65*holes),.64);
            albedo*=select(.80,.64,reef==4.);
            wash*=.49;
        }
        if (temple) {
            // Calcareous incrustations, sand-worn edges and copper patina.
            let weather = smoothstep(0.30,0.72,stone.r * 0.71 + chips.g * 0.29 + 0.062 * n.y);
            albedo = in.col.rgb * (0.64 + 0.56*chips.b + 0.29*quarry.r) * (1.-0.23*seam);
            albedo *= mix(vec3<f32>(0.94,0.85,0.79), vec3<f32>(0.18,0.70,0.66), weather * mix(1., .39, court));
            wash = vec3<f32>(0.18,0.19,0.14) * (0.68 + 0.42*face);
        }
        if (reef == 1.) {
            albedo *= vec3<f32>(0.74,0.39,0.31);
            wash += vec3<f32>(0.78,0.099,0.018) * seam * smoothstep(0.43,0.7,stone.g);
        }
        if (abyss) {
            albedo *= vec3<f32>(0.25, 0.31, 0.45);
            wash = vec3<f32>(0.024,0.36,0.93) * (0.14+0.37*shelf)*lichen;
        }
    } else if (mat < 2.5 || frond) {
        trans = 0.7;
        albedo = albedo * (0.8 + 0.4 * n2.r);
    } else if (coral) {
        let du = dx.xy * 1.3 + dx.zx * 0.9;
        let dv = dy.xy * 1.3 + dy.zx * 0.9;
        tissue = textureSampleGrad(noise_tex, samp_repeat, tissue_uv, du, dv).rgb;
        trans = select(0.27, 0.46, mat == 5. || mat == 14.);
        albedo *= 0.73 + 0.42 * tissue.r + 0.12 * in.edge;
    } else {
        trans = 0.3;
        let fine = textureSampleLevel(noise_tex, samp_repeat, tissue_uv, 0.0);
        albedo = albedo * (0.75 + 0.5 * fine.r);
    }
    let sun = sun_light(wp);
    let amb = ambient_light(n, wp);
    let ndl = dot(n, -G.sun_dir.xyz);
    var col = albedo * (sun * saturate(ndl) + amb);
    col = col + albedo * sun * saturate(-ndl) * trans;
    col = col + sun * sparkle * saturate(ndl) * 0.12;
    if (mat >= 18.) {
        let eye=normalize(G.cam_pos.xyz-wp);
        let lightdir=normalize(vec3<f32>(-.45,.78,.53));
        let sky=saturate(dot(n,lightdir)*.58+.58);
        let rim=pow(1.-saturate(dot(n,eye)),3.);
        let fine=textureSampleLevel(noise_tex,samp_repeat,lp.xy*1.68+lp.zz*vec2<f32>(.81,.49),1.).rgb;
        let coarse=textureSampleLevel(noise_tex,samp_repeat,lp.xy*.43+lp.zy*.31,1.).rgb;
        let lamp=normalize(lightdir+eye);
        let shine=pow(saturate(dot(n,lamp)),42.);
        let cool=mix(vec3<f32>(1.09,1.01,.85),vec3<f32>(.78,.87,1.32),coolness);
        let sparkleMask=1.-smoothstep(.016,.099,length(footprint));
        let shell_grit=textureSampleLevel(noise_tex,samp_repeat,(lp.xy+lp.zx*.75)*.32,0.).rgb;
        let wear=select(select(1.14,.38,mat==22.),.94,mat>=30.);
        var pigment=in.col.rgb*(1.+wear*(coarse.r+fine.b-1.));
        if mat==20. || mat==27.{
            let rust=smoothstep(.49,.74,.66*coarse.b+.34*fine.g-.19*n.y);
            pigment=mix(pigment,vec3<f32>(.035,.168,.132),rust*.8);
        }
        if mat==26.||mat==25.{pigment*=.94+.06*sin(126.*lp.y)*sin(141.*lp.x);}
        let glint=select(.036,select(.36,.16,mat>=30.),mat==20.||mat==27.||mat>=30.);
        let grime=smoothstep(.46,.72,coarse.g+.32*(fine.b-.5)-.17*n.y);
        if mat<30.&&mat!=24.{pigment=mix(pigment,pigment*vec3<f32>(.26,.53,.32),grime*select(.76,.17,mat==22.));}
        let cavity=select(.64+.36*smoothstep(-5.9,-4.52,wp.y),.48+.52*smoothstep(.03,.37,lp.y),mat>=30.);
        let facet=.073+.85*sky*sky;
        col=(col*.34+cool*(pigment*facet+vec3<f32>(shine*glint+rim*.045)))*cavity;
        if mat==18. {
            // Enamel over salt-weathered aluminium. Fine streaks follow
            // the rolled sheet and ease out under minification.
            let speck=.51*fine.r+.49*coarse.g;
            let salt=smoothstep(.461,.71,speck-.09*n.y+.081*(1.-smoothstep(-5.,-3.,lp.y)));
            let scratch=.5+.5*sin(lp.y*222.+6.*coarse.r);
            let alloy=mix(in.col.rgb,vec3<f32>(.111,.227,.235),salt*.57);
            let pits=smoothstep(.51,.81,.72*fine.r+.28*coarse.g);
            let enamel=mix(alloy,vec3<f32>(.214,.075,.039),pits*salt*.61)
                      *(.69+.37*fine.g+sparkleMask*.085*scratch);
            let bright=vec3<f32>(.72,.89,1.)*(.29*shine+.084*rim);
            let coat=enamel*(.18+.69*sky)*(1.-.28*pits)+bright*(1.-.7*salt);
            col=mix(col,coat*mix(vec3<f32>(1.),vec3<f32>(.56,.79,1.01),G.misc.x),.8);
        }
        if mat==19. {
            let refl=reflect(-eye,n);
            let glass=water_radiance(refl);
            let h=.059+.14*sky+.47*rim;
            col=in.col.rgb*.58+glass*h+vec3<f32>(.68,.98,1.)*(.89*shine+.12*rim);
        }
        if mat==22.{
            let key=normalize(vec3<f32>(.8,.46,.24));
            let plane=saturate(dot(n,key)*.71+.29);
            let worn=mix(vec3<f32>(.22,.31,.38),vec3<f32>(1.13,1.01,.79),plane);
            col=(.17*col+.81*pigment*worn)*cavity+rim*.058*cool;
        }
        if mat==30. {
            let spots=smoothstep(.58,.74,shell_grit.g);
            let crest=pow(1.-saturate(dot(eye,n)),2.);
            let flecks=textureSampleLevel(noise_tex,samp_repeat,(lp.xy+lp.zz*.71)*2.23,0.).rgb;
            let freckles=smoothstep(.58,.72,flecks.b+.23*(coarse.g-.5));
            let stipple=smoothstep(.52,.78,flecks.r+.19*(fine.g-.5));
            col*=clamp(.54+.52*shell_grit.r+.43*(fine.b-.5)+.54*(flecks.g-.5)-.33*freckles,.21,1.2);
            col+=.077*stipple*cool*sky;
            col+=sparkleMask*(.058*spots+.016*crest)*cool;
            col+=.044*rim*cool;
        }
        if mat==20. || mat==21. || mat==25. || mat==26.{
            let age=smoothstep(.41,.72,coarse.g*.6+shell_grit.r*.4-.081*n.y);
            col*=1.-.36*age;
            col+=.061*age*vec3<f32>(.21,.64,.48);
        }
        if mat==23.{
            let edge=pow(1.-saturate(dot(n,eye)),1.6);
            col=pigment*(.32+1.22*edge+.91*max(0.,-n.y)) + vec3<f32>(.84,1.,.94)*(shine*1.83+rim*.58);
        }
        if mat==24.||mat==33.{
            let wave=.68+.32*cos(G.cam_pos.w*2.4+mix(wp.y*2.,2.8,opalescence));
            col+=pigment*(min(G.coral.x,1.6)*wave*select(2.6,1.18,mat==33.));
            if moonlit && mat==24. {
                let facing=saturate(dot(eye,n));
                let fire=pow(facing,3.);
                let opal=mix(vec3<f32>(.16,.7,1.23),vec3<f32>(1.58,.91,.34),facing);
                col=mix(col,opal*(.37+fire+shine*1.6)*(.84+.37*wave),opalescence);
                emission=G.coral.x*(.26+fire*1.87)*wave*opalescence;
            }
        }
        if mat==28. {
            let oxidation=smoothstep(.48,.74,.39*fine.g+.61*coarse.r-.082*n.y);
            let pit=smoothstep(.51,.72,fine.r)*(.21+.71*coarse.b);
            let metal=mix(pigment,vec3<f32>(.31,.092,.027),oxidation*.67);
            col=mix(col,metal*(.34+.83*sky)*(1.-.66*pit),.59)
                +vec3<f32>(.63,.92,.82)*(.26*shine+.052*rim)*(1.-oxidation);
        }
        if mat==29. {
            let flicker=.83+.13*sin(G.cam_pos.w*1.47)+.04*sin(3.76*G.cam_pos.w);
            let lens=pow(saturate(dot(n,eye)),2.);
            let light=flicker*(.24+.55*G.coral.x)*(.09+.94*lens);
            col=vec3<f32>(1.95,.94,.126)*light*(.67+.58*coarse.r)+vec3<f32>(1.3,1.5,1.28)*(shine+rim*.2);
            emission+=2.5*light;
        }
        if mat==31.{col=vec3<f32>(.002,.004,.012)+vec3<f32>(shine+.13*rim);}
        if mat==32.{col=vec3<f32>(1.45,1.66,1.74);}
    } else if (mat < 0.5 || rock) {
        // Balance the mineral tones in diffuse shade as the sun drops.
        let lagoon = reef == 0. || reef == 4. || reef == 5.;
        let sandTint = select(vec3<f32>(1.19,0.91,0.74),vec3<f32>(0.88,1.07,1.06),lagoon);
        let stoneTint = select(vec3<f32>(1.48,0.91,0.81),vec3<f32>(0.76,1.15,1.08),lagoon);
        let mineral = select(sandTint,stoneTint,mat>0.5);
        col *= mix(mineral,vec3<f32>(1.),select(coolness,1.,temple));
        wash += mineral*0.039*G.misc.x*(1.-opalescence);
        col = (col + albedo*wash) * shade;
        // The deep shelf vanishes into suspended silt, not a bright tiled horizon.
        let shelf = smoothstep(19.,41.,distance(G.cam_pos.xyz,wp));
        col *= 1.0 - select(0.51,0.24,basalt || temple)*shelf;
        if (basalt) {
            let high = smoothstep(-5.4,5.1,wp.y);
            col += (0.045 + high*0.12) * G.water_top.rgb * (0.4 + n.y * 0.29);
            if (abyss) {
                // Cold shaft light catches the vent shoulders below the tips.
                let shaft = (0.34 + 0.66 * high) * (0.24 + 0.58 * saturate(0.52 + n.y) + 0.34 * n2.g);
                col += vec3<f32>(0.004, 0.027, 0.073) * shaft;
            }
        }
        if (abyss) { col *= 0.57; }
        if (reef == 4. && !rock) {col += albedo * vec3<f32>(0.066,0.023,0.018);}
        if (moonlit) {
            col += vec3<f32>(0.003,0.009,0.037)*shelf*opalescence;
            // Keep the dark pools violet; sand catches palest aqua on
            // exposed ripples. Reduce cobalt glare on distant rock.
            let silver = vec3<f32>(.08,.145,.25) * col.b;
            col = mix(col, col*vec3<f32>(1.16,1.12,.53)+silver, G.misc.x*opalescence);
        }
    } else if (coral) {
        // Vent tubes reserve sway.w for locality, but the mesh pigment
        // already encodes a quadratic growth gradient from root to tip.
        var edge = in.edge;
        if (mat == 12.) { edge = sqrt(saturate(max(in.col.r, in.col.g))); }
        if (mat == 16.) { edge *= 1.65; }
        // Preserve the underlying pigment, soft tissue and ridge relief
        // independently of light emission, including with Glow turned off.
        let fill = mix(0.154, 0.055, G.misc.x) * select(1., 0.62, abyss);
        let cells=textureSampleLevel(noise_tex,samp_repeat,lp.xy*1.17+lp.zx*.79,1.).rgb;
        let dimples=1.-smoothstep(.025,.16,abs(cells.r-.47));
        col *= (.76+.19*saturate(n.y))*(1.+.65*(cells.b-.5)-.19*dimples);
        col+=albedo*(.082+.17*edge)*pow(1.-abs(dot(n,normalize(G.cam_pos.xyz-wp))),2.);
        col += albedo * fill * (0.81 + 0.48 * edge);
        let falloff = select(1., 0.45, mat == 12. && abyss);
        // Study only. Use the otherwise opaque HDR alpha above 1 for
        // emission, preserving coverage through the MSAA resolve.
        let uvLiving=lp.xy*.39+lp.zz*vec2<f32>(.19,.26);
        let polyps=textureSampleLevel(noise_tex,samp_repeat,uvLiving,0.).rgb;
        let current=G.cam_pos.w*G.coral.z;
        let flow=0.5+0.5*sin(3.7*lp.y+lp.x*1.85+lp.z*1.65+5.8*polyps.r-current*.79);
        let pools=smoothstep(.48,.82,flow*.51+polyps.g*.49);
        let bud=smoothstep(.52,.73,tissue.r+.3*(cells.b-.5)) * pools;
        var e=tissue_glow(lp,edge,mat,in.col.rgb,tissue,reef)*falloff;
        var core=reef_light(reef);
        if court>0. && court<1. {
            // Reuse the same tissue and polyp samples. Only the timing
            // and emission colours differ across the two banks.
            let gold=reef_light(6.);
            core=ReefLight(mix(core.body,gold.body,court),mix(core.tip,gold.tip,court),
                           mix(core.daylight,gold.daylight,court));
            e=mix(e,tissue_glow(lp,edge,mat,in.col.rgb,tissue,6.),court);
        }
        let tone=mix(core.body,core.tip,pools*.79);
        let cluster=glow_level(core.daylight)*falloff*(.12*pools+1.88*bud)*(.18+.82*edge);
        let lip=mat==12. && in.edge>=3.;
        let colored=(e*(.15+.61*pools)+tone*cluster*.77)*select(1.,1.-jade,lip);
        col+=colored;
        emission=smoothstep(.084,.96,max(max(colored.r,colored.g),colored.b))*2.55;
    } else if (frond) {
        // Backlight the thin lamina. Keep veins and spores fixed to the
        // local blade while both sides turn in the current.
        let height=smoothstep(-4.9,5.8,lp.y);
        let rim=pow(1.-saturate(dot(n,normalize(G.cam_pos.xyz-wp))),2.25);
        let seed=textureSampleLevel(noise_tex,samp_repeat,lp.xy*.81+lp.zz*.43,0.).rgb;
        let vein=abs(in.edge-.5)*2.;
        let rib=1.-smoothstep(.02,.116,vein);
        let margin=smoothstep(.76,1.,vein);
        let cell=mix(.71,1.21,seed.r)*(.72+.53*n2.g);
        let time=G.cam_pos.w*G.coral.z;
        let pulse=.5+.5*cos(lp.y*2.16+lp.x*.87+lp.z*.44-time*1.65+1.2*n2.b);
        let buds=smoothstep(.58,.77,seed.b)*smoothstep(.38,.62,n2.g);
        let spore=G.coral.x*(.19+.81*pulse*pulse)*(.26+.74*G.misc.x);
        if in.edge<1.2 {
            let veinlets=.5+.5*sin(67.*vein+8.6*seed.g+3.*lp.y);
            let paper=cell*(.86+.16*veinlets+.23*rib+.3*margin);
            let transmitted=pow(saturate(dot(normalize(wp-G.cam_pos.xyz),normalize(vec3<f32>(.32,.93,-.21)))),3.);
            col=(col*.61+in.col.rgb*(.23+.57*height+.41*rim+1.2*transmitted)*mix(1.,.44,G.misc.x))*paper;
            let pin=spore*(.073*rib+.19*margin+buds*1.21);
            col+=vec3<f32>(.19,1.52,.76)*pin;
            emission+=pin*2.35;
        } else if in.edge<2. {
            let lamp=spore*(.88+.74*seed.g);
            col=col*.83+in.col.rgb*.32+vec3<f32>(1.61,.83,.057)*lamp;
            emission+=2.31*lamp;
        } else {
            col=col*cell*.93+in.col.rgb*(.19+.26*height+.21*rim);
        }
    } else if (mat == 8.) {
        // Board, cloth, alloy, rope, reef, cold phosphor and amber glass.
        // Read grain in the ship frame. The ship's heel no longer slices
        // horizontal bands through sails, metal and pillars.
        let kind=round(in.edge);
        let eye=normalize(G.cam_pos.xyz-wp);
        let key=normalize(vec3<f32>(-.44,.76,.47));
        let halfv=normalize(eye+key);
        let rim=pow(1.-saturate(dot(eye,n)),3.);
        let sky=saturate(dot(n,key)*.62+.48);
        let cold=vec3<f32>(.71,.87,1.14);
        let d=distance(wp,G.cam_pos.xyz);
        let near=1.-smoothstep(4.,15.,d);
        let knots=textureSampleLevel(noise_tex,samp_repeat,lp.xy*.176+lp.zx*.124,.6).rgb;
        let pore=textureSampleLevel(noise_tex,samp_repeat,lp.xy*1.65+lp.zx*1.07,2.-1.8*near).rgb;
        let oxide=smoothstep(.37,.69,knots.b*.47+n2.r*.29+.27*pore.g+.17*n.y);
        let pitted=textureSampleLevel(noise_tex,samp_repeat,lp.xy*.74+lp.zx*.65,.46).rgb;
        let blacken=smoothstep(.46,.72,.47*knots.g+.28*pitted.r+.25*pore.g-.09*n.y);
        let keylight=.145+.53*sky*sky+.13*shaft(wp);
        let detail=.76+.25*pore.x+.22*(knots.g-.46);
        let fresnel=cold*(.064*rim+.22*pow(saturate(dot(halfv,n)),26.));
        let grain_y=select(lp.y+.044*lp.z,lp.z-.041*lp.y,abs(n.y)>.69);
        let fibers=textureSampleLevel(noise_tex,samp_repeat,
            vec2<f32>(lp.x*.123+lp.z*.055,(grain_y+.023*knots.x+.01*n2.g)*1.93),1.9-1.85*near).rgb;
        let lit=albedo*cold*keylight;
        let golden_spill=exp(-1.55*pow(abs(lp.y-1.72),2.)-1.06*pow(max(0.,lp.x+2.45),2.)-2.6*pow(max(0.,abs(lp.z)-1.15),2.));
        let hold=exp(-1.32*pow(abs(lp.x-.71),2.)-1.64*pow(abs(lp.y+.4),2.));
        if kind==0.{
            let furrow=1.-smoothstep(.009,.071,abs(fibers.r-.32));
            let torn=1.-smoothstep(.025,.108,abs(fibers.g-.36));
            let grain=max(.12,.51+.94*fibers.g+.3*knots.b-.33*near*furrow-.31*torn*near);
            let stained=mix(albedo,albedo*vec3<f32>(.15,.54,.41)+vec3<f32>(.008,.029,.028),oxide*.89);
            col=(.33*col+stained*cold*keylight*.88)*grain*detail+fresnel*.12;
        }else if kind==1.{
            let warp=sin(lp.y*342.)*sin(lp.x*296.);
            let weave=.72+.25*pore.b+.35*(knots.r-.39)+.14*warp*near;
            let fabric=albedo*(.26+.34*sky+.27*saturate(dot(n,-G.sun_dir.xyz)));
            col=(.37*col+fabric*.82)*weave*cold*mix(vec3<f32>(.96,1.,1.),vec3<f32>(.31,.55,.49),blacken*.71)+fresnel*.14;
        }else if kind==2.{
            let tarnish=smoothstep(.26,.78,oxide*.61+.26*pitted.g+.19*knots.r);
            let base=mix(albedo,vec3<f32>(.041,.202,.167),.95*tarnish);
            let glint=pow(saturate(dot(n,halfv)),47.);
            col=base*(.25+.93*sky*sky)*detail+col*.33+fresnel*(1.-.7*tarnish)
                +vec3<f32>(1.,.89,.58)*glint*(.92-.76*tarnish);
        }else if kind==3.{
            col=(.35*col+lit*.86)*(.87+.13*sin(192.*(lp.x+lp.y+lp.z))*near);
        }else if kind==4.{
            col=(col*.55+lit*1.16)*detail+fresnel*.29;
        }else if kind==5.{
            let shimmer=.84+.16*sin(1.6*G.cam_pos.w+lp.x*3.+lp.y*2.2);
            col=lit+albedo*G.coral.x*shimmer*1.46;
            emission=1.34*G.coral.x*shimmer;
        }else{
            let tint=albedo*vec3<f32>(1.,.85,.66);
            let stained=(.62+.53*knots.g+.29*pore.b)*(.83+.17*sin(3.*lp.x+lp.z));
            col=lit*.09+tint*stained*(.12+.71*G.coral.x)*(.26+1.04*pitted.g)*(1.-blacken*.76);
            emission=.83*G.coral.x*stained*(1.-blacken*.64);
        }
        if kind<5.{
            if kind==0. ||kind==2. || kind==3. {
                let worn=smoothstep(.58,.83,.51*pitted.b+.25*pore.r+.24*knots.g+.11*n.y);
                col=col*(1.-blacken*.63)*(.69+.56*pore.g)+vec3<f32>(.014,.048,.036)*worn;
            }
            col+=golden_spill*(.24+.76*G.coral.x)*vec3<f32>(.028,.014,.006)*(.37+.68*pore.b);
            col+=hold*vec3<f32>(.003,.032,.041)*G.coral.x*(.24+.6*pore.x);
        }
        col*=.42+.58*smoothstep(-5.56,-4.18,wp.y);
    } else if (mat > 5.5) {
        let glaze = smoothstep(0.22,0.8,n2.b)*0.6+0.5;
        col += albedo * select(vec3<f32>(0.14,0.16,0.23),vec3<f32>(0.34,0.28,0.28),mat<6.5) * glaze * (0.68+0.32*n.y);
    } else if (mat == 3.) {
        // Anemone bases and starfish share this material with each other.
        col += albedo * mix(0.16, 0.035, G.misc.x);
    }
    if jade>0. {
        let patina=vec3<f32>(.034,.72,.44);
        if mat==12. {
            // Red cup sponges only fluoresce along the thin living rim.
            let surge=pow(max(0.,cos(wp.x*1.84+wp.z*.96+wp.y*2.9-G.cam_pos.w*1.86)),6.);
            let lip=select(1.,smoothstep(3.2,3.92,in.edge)*.55,in.edge>=3.);
            let pulse=G.coral.x*(.61+2.21*surge)*lip*mix(.48,1.,G.misc.x)*jade;
            col+=patina*pulse;
            emission+=pulse*.84;
        }
        let crescent=wp.xz-vec2<f32>(-3.17,-55.);
        if (temple || mat<.5 || rock) && wp.y < -3.6 && dot(crescent,crescent)<49. {
            // Living tissue in the eroded fretwork, with an oblique reflection
            // in the surrounding silt. Stagger the colonies around the circle.
            let ring=length(crescent);
            let channel=abs(ring-2.83);
            let a=atan2(crescent.y,crescent.x);
            let wave=pow(.5+.5*cos(a*5.-G.cam_pos.w*1.42+1.2*sin(a*8.)),3.);
            let gleam=(.16+.84*wave)*G.coral.x*(.26+.74*G.misc.x);
            let mosaic=select(0.,1.,temple && in.edge==5.);
            col+=vec3<f32>(.022,.92,.7)*gleam*(mosaic*1.86+.31*exp(-channel*channel*2.2));
            emission+=gleam*mosaic*1.75;
        }
        if temple && in.edge>6.5 {
            // Diffuse subsurface bounce in the polished cast, preserving
            // the baked ambient occlusion in the ears, curls and eyelids.
            let carve=normalize(in.nrm);
            let key=max(0.,dot(carve,normalize(vec3<f32>(.69,.82,.48))));
            let sky=clamp(.59+.41*carve.y,0.,1.);
            let glaze=textureSampleLevel(noise_tex,samp_repeat,wp.xy*1.17+wp.zx*.63,.5).rgb;
            let alabaster=in.col.rgb*(.92+.16*glaze.r)*
                (vec3<f32>(.149,.215,.192)*sky+vec3<f32>(.65,.56,.39)*key+vec3<f32>(.038,.065,.061));
            col=mix(col,alabaster*mix(1.,.65,G.misc.x),.89)+sun*key*in.col.rgb*.12;
        }
        if mat<.5 {
            let r=wp.xz-vec2<f32>(4.,-53.);
            let body=vec2<f32>(-.46,-1.45)+vec2<f32>(1.05,2.22)*(smoothstep(.06,.46,fract(G.cam_pos.w/18.))-smoothstep(.72,.96,fract(G.cam_pos.w/18.)));
            let ds=r-body;
            col*=1.-.56*exp(-dot(ds,ds)*2.);
            let shadezone=wp.xz-vec2<f32>(-3.,-55.);
            col*=1.-.67*exp(-dot(shadezone,shadezone)*.125);
        }
    }
    // Explicit demo diagnostics, inactive in the interactive aquarium.
    if G.stance.w==1.{return vec4<f32>(in.col.rgb,1.);}
    if G.stance.w==2.{return vec4<f32>(n*.5+.5,1.);}
    if G.stance.w==3.{return vec4<f32>(vec3<f32>(length(wp-G.cam_pos.xyz)/60.),1.);}
    if G.stance.w==4.{return vec4<f32>(vec3<f32>(sun_shadow(wp)*shade),1.);}
    if G.stance.w==5.{return vec4<f32>(vec3<f32>(1.-saturate(sparkle)),1.);}
    if G.stance.w==6.{return vec4<f32>(vec3<f32>(.24+.65*saturate(dot(n,normalize(vec3<f32>(1.,1.,.36)))))*shade,1.);}
    if G.stance.w==7.{return vec4<f32>(vec3<f32>(dot(col,vec3<f32>(.21,.72,.07))),1.);}
    if moonlit && (mat<.5 || mat==20. || mat>=30.) {
        let rel=wp-vec3<f32>(-2.40,-4.49,.28);
        let radial=dot(rel,rel);
        let pulse=.68+.32*cos(G.cam_pos.w*2.4+2.8);
        let fade=exp(-.55*radial)*(.20+.80*saturate(dot(-normalize(rel),n)));
        col+=vec3<f32>(.34,.16,.06)*G.coral.x*fade*pulse*opalescence;
    }
    if moonlit && (mat==0. || rock) {
        // Low-frequency contact under the listed keel. Local shafts and
        // the fine shadows are still evaluated independently above.
        let delta=wp.xz-vec2<f32>(-1.25,-28.)-G.berth.xz;
        let axis=abs(dot(delta,vec2<f32>(.982,-.189)));
        let across=dot(delta,vec2<f32>(.189,.982));
        let gap=abs(across+.46*smoothstep(-2.,2.,delta.x));
        let contact=(1.-smoothstep(.89,2.9,gap))*(1.-smoothstep(5.01,6.52,axis));
        col*=1.-.69*contact*(1.-smoothstep(-4.2,-3.15,wp.y))*opalescence;
    }
    if jade>0. {col/=1.+.21*jade*max(vec3<f32>(0.),col-.38)*(1.-G.misc.x);}
    if forest>0. {
        let pool=wp-vec3<f32>(-4.28,-3.66,-107.35);
        col+=vec3<f32>(.28,.122,.022)*exp(-dot(pool,pool)*.75)*forest*(.27+G.coral.x);
        if mat==0. || rock {
            let phase=fract(G.cam_pos.w/21.+.17);
            let trip=smoothstep(.06,.46,phase)-smoothstep(.72,.96,phase);
            let feet=wp.xz-vec2<f32>(2.28+trip*1.53,-106.65+.84*trip);
            let shade=exp(-dot(feet,feet)*2.19);
            let foot=wp.xz-vec2<f32>(-4.,-108.);
            col*=1.-.67*shade-.58*exp(-dot(foot,foot)*.38);
            let stripe=sin(.81*wp.x+wp.z*.72+.24*G.cam_pos.w+2.3*n1.b);
            col*=1.-.26*forest*smoothstep(-.68,.89,stripe);
            let night=G.misc.x;
            let sand=vec3<f32>(.67,.73,1.23)*mix(vec3<f32>(1.),vec3<f32>(.44,.72,1.4),night);
            let rock_tint=vec3<f32>(.81,.94,1.07);
            col*=mix(vec3<f32>(1.),select(sand,rock_tint,rock),forest);
            if mat==0. {
                let dots=textureSampleLevel(noise_tex,samp_repeat,lp.xz*.86,.5).rgb;
                let washout=vec3<f32>(.081,.14,.146)*smoothstep(.26,.73,n1.b);
                col+=forest*washout*(.24+.38*dots.r)*(1.-night*.7);
                let stars=smoothstep(.766,.86,dots.b)*smoothstep(.5,.65,n2.r);
                let glimmer=stars*G.coral.x*night*forest*(.57+.43*cos(G.cam_pos.w*1.3+lp.z+lp.x));
                col+=vec3<f32>(.08,.94,.68)*glimmer;
                emission+=glimmer;
            }
        }
    }
    if blue>0. {
        let night=G.misc.x;
        let pigment=in.col.rgb;
        let time=G.cam_pos.w*G.coral.z;
        let cycle=sin(2.43*lp.x+1.33*lp.y+lp.z*1.09-1.48*time);
        let wave=.54+.46*cycle;
        let pulse=G.coral.x*(.12+night*.87)*blue;
        if mat==0. || rock {
            let shore=vec2<f32>(-4.5,-161.8);
            let tide=fract(G.cam_pos.w/22.+.22);
            let route=smoothstep(.06,.46,tide)-smoothstep(.72,.96,tide);
            let feet=wp.xz-vec2<f32>(3.13+1.55*route,-163.02+route*1.84);
            let contact=.64*exp(-dot(feet,feet)*2.03)+.51*exp(-dot(wp.xz-shore,wp.xz-shore)*.75);
            let lip=wp.y;
            let hull=wp.xz-vec2<f32>(1.,-179.);
            let keel=vec2<f32>(hull.x*.139,(hull.y-.39*hull.x)*.45);
            let dim=.61*exp(-dot(keel,keel))*(1.-smoothstep(-5.57,-4.14,lip));
            let shade=1.-blue*(dim+contact);
            let cool=mix(vec3<f32>(.74,.93,1.07),vec3<f32>(.29,.74,1.49),night);
            let bright=max(col.r,max(col.g,col.b));
            let protect=1./(1.+.52*max(0.,bright-.21));
            col*=mix(vec3<f32>(1.),cool*protect,blue)*shade;
            if mat==0. {
                let caustic=pow(saturate(dot(n,normalize(vec3<f32>(.18,.73,.67)))),5.);
                let bluegrain=smoothstep(.702,.86,n2.g)*smoothstep(.41,.68,n1.a);
                let points=bluegrain*pulse*wave*wave*caustic;
                col+=vec3<f32>(.07,1.15,1.56)*points;
                emission+=points*.84;
                let sparkle=textureSampleLevel(noise_tex,samp_repeat,lp.xz*1.82,1.).rgb;
                let rill=sin(lp.z*5.3+1.6*sin(lp.x*.94+lp.z*.83)+5.7*n1.a+1.8*lp.x);
                let marbling=.83+.26*(sparkle.g-.5)+.19*(n2.b-.5)+.096*rill;
                col*=mix(1.,marbling,blue);
                col+=blue*vec3<f32>(.023,.062,.079)*caustic*shade;
            }
        }
        if mat==3. {
            let pits=smoothstep(.41,.77,n2.r+in.edge*.13);
            let band=cos(39.*lp.y+4.83*n1.b+2.81*lp.x+1.48*lp.z);
            let fine=textureSampleLevel(noise_tex,samp_repeat,lp.xy*1.7+lp.zx*.93,1.).rgb;
            let grit=clamp(.61+.54*fine.g+.22*band-.29*pits,.18,1.32);
            col*=mix(1.,grit,blue);
        }
        if mat==12. {
            // Tridacna mantles shimmer along each fluted lip. The dark
            // channels stay dark even when the glow slider is high.
            let facing=saturate(dot(normalize(G.cam_pos.xyz-wp),n));
            let edge=smoothstep(.73,1.,in.edge);
            let pool=smoothstep(.09,.68,pigment.g);
            let ripple=.5+.5*cos(28.*in.edge+2.8*tissue.g+4.*facing);
            let azure=mix(vec3<f32>(.035,.18,.97),vec3<f32>(.09,1.15,1.36),facing);
            let sparks=smoothstep(.53,.81,tissue.r)*(.44+.56*edge);
            let lip=pulse*(.44*pool+.18*edge+.72*sparks)*(.22+.78*wave);
            col=mix(col,pigment*(.27+.46*facing)*(.71+.39*ripple)+azure*(.15*ripple*pool+lip),blue);
            emission=mix(emission,1.19*lip,blue);
        } else if mat>=14. && mat<=16. {
            let bud=smoothstep(.52,.98,in.edge);
            let sparkle=smoothstep(.57,.74,tissue.b);
            let light=bud*(.29+.71*wave)*(.52+sparkle)*pulse;
            let crown=mix(pigment*1.61,vec3<f32>(.62,1.,1.35),.28);
            let key=.21+.36*saturate(n.y+.3)+.32*bud;
            col=mix(col,.25*col+pigment*key*mix(.91,.5,night)+crown*light,blue);
            emission=mix(emission,light*1.74,blue);
        }
    }
    if pool_mix>0. {
        // Shallow-water refracted sunlight fades into two wandering bands
        // of green plankton at dusk. Anchor highlights to the sea floor.
        let night=G.misc.x;
        let t=G.cam_pos.w;
        let tide=vec2<f32>(wp.x+.32*wp.y,wp.z-.21*wp.y);
        let ripple=textureSampleLevel(noise_tex,samp_repeat,tide*.086+vec2<f32>(.011,-.017)*t,1.).rg;
        let knots=textureSampleLevel(noise_tex,samp_repeat,tide.yx*.129+vec2<f32>(.016,.005)*t+ripple*.143,1.).rg;
        let lace=1.-smoothstep(.012,.065,abs(ripple.x+knots.y-1.02));
        let facing=saturate(.28+.72*n.y);
        let caustic=lace*facing*(.32+.68*knots.r);
        if mat==0. || rock {
            let toe=(wp-crab_path(t)).xz*vec2<f32>(1.18,1.74);
            let chair=(wp.xz-vec2<f32>(-4.3,-232.8))*vec2<f32>(.82,.76);
            let hull=(wp.xz-vec2<f32>(0.,-250.))*vec2<f32>(.16,.36);
            let contact=.66*exp(-dot(toe,toe)*1.7)+.49*exp(-dot(chair,chair))+.43*exp(-dot(hull,hull));
            let dim=1.-contact*(1.-smoothstep(-3.85,-2.75,wp.y));
            let warm=mix(vec3<f32>(.95,.96,1.11),vec3<f32>(.16,.63,1.16),night);
            let brightest=max(col.g,max(col.r,col.b));
            let diffuse=col*warm/(1.+.61*max(0.,brightest-.23));
            let mica=textureSampleLevel(noise_tex,samp_repeat,lp.xz*1.31,1.).rgb;
            let grainMask=1.-smoothstep(.024,.097,length(footprint));
            let dust=textureSampleLevel(noise_tex,samp_repeat,lp.xz*2.93,0.).rgb;
            let grains=.91+.37*(mica.g-.5)+.19*(n1.r-.5)+grainMask*(.44*(dust.g-.5)+.15*(dust.b-.5));
            let flash=(.54+.46*sin(2.*t+.74*wp.x+wp.z+1.94*n1.a));
            let streak=smoothstep(.705,.86,mica.b)*pow(flash,4.)*G.coral.x*night;
            col=mix(col,(diffuse*grains+vec3<f32>(.182,.217,.159)*caustic*(1.-night))*dim+vec3<f32>(.047,1.12,.84)*streak,pool_mix);
            emission+=streak*pool_mix;
            if mat==0. {
                let sand=vec2<f32>(wp.x-.24*wp.z,wp.z+.19*wp.x);
                let wave=sin(7.31*sand.y+1.86*sin(sand.x*.94+2.78*n1.a)+1.83*n2.g);
                let foam=smoothstep(.75,1.,wave)*(.22+.78*mica.b);
                let flint=smoothstep(.72,.84,dust.r)*smoothstep(.48,.72,n2.a);
                let whitecap=vec3<f32>(.075,.094,.12)*foam*(.24+.76*knots.y);
                col+=pool_mix*(whitecap+flint*grainMask*.29)*(.96-.88*night);
                col*=1.-.22*pool_mix*grainMask*smoothstep(.74,.88,dust.b);
            }
        } else if mat==17. {
            let fleck=textureSampleLevel(noise_tex,samp_repeat,lp.xy*3.4+lp.z*2.83,0.).rgb;
            let sheen=pow(1.-saturate(abs(dot(n,normalize(G.cam_pos.xyz-wp)))),2.);
            let nacre=mix(vec3<f32>(.12,.51,.57),vec3<f32>(.62,.27,.21),fleck.r);
            col+=pool_mix*(.28*sheen+.19*caustic)*nacre;
        } else if mat==26. || mat==25. {
            let angle=dot(normalize(G.cam_pos.xyz-wp),n);
            let cloth=vec2<f32>(lp.x+lp.z*.7,lp.y-lp.z*.51);
            let twill=sin(163.*cloth.x)*cos(142.*cloth.y)*exp(-21.*length(footprint));
            let weave=(.93+.095*twill+.28*(n1.b-.5));
            let backlight=.16*abs(ndl)+.09*pow(1.-abs(angle),2.);
            let sail=in.col.rgb*(.44+.26*facing+backlight+.17*caustic)*weave;
            col=mix(col,sail*mix(vec3<f32>(1.1,1.,.94),vec3<f32>(.55,.82,1.),night),pool_mix*.74);
        } else if mat==12. || (mat>=14. && mat<=16.) {
            let rim=1.-abs(dot(normalize(G.cam_pos.xyz-wp),n));
            let fringe=smoothstep(.45,.98,in.edge);
            let line=.5+.5*sin(1.65*lp.z+.94*lp.x+lp.y*2.53-t*1.38*G.coral.z+1.4*tissue.r);
            let gold=vec3<f32>(1.5,.59,.125);
            let sea=vec3<f32>(.054,1.3,.985);
            let rose=vec3<f32>(1.21,.22,.71);
            let tip=select(mix(rose,gold,line),sea,mat==12.);
            let biolight=G.coral.x*(.097+.94*night)*(.19+.81*line*line)*(.18+.82*fringe)*(.55+.5*tissue.r);
            let living=col*.38+in.col.rgb*(.22+.39*facing+.23*rim+.17*caustic)+tip*biolight;
            col=mix(col,living*mix(vec3<f32>(1.),vec3<f32>(.78,.88,1.13),night),pool_mix);
            emission=mix(emission,biolight*1.91,pool_mix);
        }
    }
    if basin>0. {
        let night=G.misc.x;
        let t=G.cam_pos.w;
        let clock=t*G.coral.z;
        let pulse=.86+.088*sin(t*2.13)+.057*sin(t*3.77+1.11);
        let heat=vec3<f32>(1.23,.238,.038);
        let ember=vec3<f32>(1.37,.424,.086);
        let source=vec3<f32>(-4.65,-2.55,-308.7)-wp;
        let vent=wp-vec3<f32>(9.6,.39,-317.);
        let edge=saturate(in.edge);
        let toLight=normalize(source+vec3<f32>(0.,.002,0.));
        let lantern=exp(-.124*dot(source,source))*pulse;
        let chimney=exp(-.23*dot(vent,vent))*(.8+.2*sin(3.*t+wp.z));
        let detail=textureSampleLevel(noise_tex,samp_repeat,lp.xz*1.71+lp.yy*.96,1.).rgb;
        let rim=1.-saturate(abs(dot(n,normalize(G.cam_pos.xyz-wp))));
        let facing=saturate(.38+.57*n.y-.25*n.x+.175*n.z);
        let scan=.5+.5*sin(.82*lp.z-1.64*lp.y+2.1*lp.x+2.84*n1.g-1.6*clock);
        let fire=min(G.coral.x,1.65)*(.32+.68*night);
        var outcol=col;
        if mat==0. || rock {
            let seam=smoothstep(.684,.864,detail.r)*smoothstep(.41,.78,n1.g);
            let pebble=.86+.3*(detail.b-.46)+.24*(n2.r-.5);
            let ash=vec3<f32>(.71,.69,.96)*mix(vec3<f32>(1.),vec3<f32>(.49,.49,.89),night);
            let base=max(in.col.rgb,vec3<f32>(.015));
            if mat==0. {
                let mag=sin(5.13*lp.z+1.74*lp.x+3.*n1.g+1.56*sin(.86*lp.x));
                outcol=(col*.76+base*.19)*ash*pebble*(.97+.12*mag);
                // Scatter mica in twisted cooling bands. A constant UV pitch
                // makes the high contrast grains line up in the dark.
                let drift=textureSampleLevel(noise_tex,samp_repeat,lp.zx*.071,2.).rg;
                let mineral=lp.xz+drift*.29+vec2<f32>(sin(lp.z*2.4+lp.x),cos(lp.x*1.6+lp.z))*.079;
                let stoneDust=textureSampleLevel(noise_tex,samp_repeat,mineral*2.43,0.).rgb;
                let grit=textureSampleLevel(noise_tex,samp_repeat,mineral.yx*1.69+lp.xz*.731,1.).rgb;
                let chip=pow(saturate(stoneDust.g*.75+grit.b*.33+.1*n1.a),8.)*(1.-smoothstep(.014,.093,length(footprint)));
                outcol+=vec3<f32>(.35,.204,.156)*chip*(1.-.66*night);
                let claw=(wp-cinder_path(t)).xz*vec2<f32>(1.21,1.82);
                let keel=(wp.xz-vec2<f32>(0.,-329.))*vec2<f32>(.159,.351);
                let basepad=(wp.xz-vec2<f32>(-4.65,-308.7))*.74;
                outcol*=1.-.62*exp(-dot(claw,claw))-.71*exp(-dot(basepad,basepad))-.62*exp(-dot(keel,keel));
                let sparks=seam*scan*scan*fire*smoothstep(.41,.78,n2.b);
                outcol+=ember*sparks;
                emission+=sparks*basin;
            }else{
                let glaze=pow(rim,3.)*.071+seam*.084;
                let oxide=vec3<f32>(.087,.021,.006)*smoothstep(.46,.77,detail.r+.29*n1.g)*facing;
                outcol=(col*.51+base*(.11+.67*facing))*ash*pebble+vec3<f32>(.17,.26,.54)*glaze+oxide;
                if mat==17. {outcol=mix(outcol,col,.54)+vec3<f32>(.04,.072,.11)*rim;}
            }
        } else if mat==24. {
            let core=(.66+.34*edge)*pulse;
            let firebox=mix(vec3<f32>(1.2,.205,.025),vec3<f32>(1.76,.928,.28),edge);
            outcol=in.col.rgb*.53+firebox*core*G.coral.x*1.38;
            emission=basin*core*G.coral.x*2.16;
        } else if mat==27. {
            let flow=(.79+.16*scan+.27*(detail.r-.5))*edge;
            let ore=mix(vec3<f32>(.94,.053,.008),vec3<f32>(1.56,.57,.052),flow*flow);
            let shear=saturate(.63*detail.g+.28*n2.b+.39*n1.a);
            let crust=mix(vec3<f32>(.041,.024,.043),vec3<f32>(.21,.089,.093),shear*shear);
            let mineral=(crust+in.col.rgb*.67)*(.39+.58*facing+.2*rim)*(.92-.34*night);
            outcol=mineral+ore*flow*(.22+G.coral.x*1.48);
            emission=flow*G.coral.x*1.91*basin;
        } else if mat==12. || (mat>=14. && mat<=16.) {
            let tip=smoothstep(.42,.96,edge);
            let spots=smoothstep(.54,.78,.55*detail.g+.45*tissue.r);
            let glow=fire*(.38+.62*scan*scan)*(.052+.89*tip)*(.58+.81*spots);
            let skin=in.col.rgb*(.24+.48*facing+.18*rim)*(1.-.35*night)*(.64+.51*detail.r);
            let rose=mix(vec3<f32>(1.28,.087,.31),vec3<f32>(1.41,.72,.159),saturate(in.col.g+.26*scan));
            let end=select(rose,vec3<f32>(.14,.97,1.03),mat==12.);
            outcol=col*.32+skin+end*glow;
            emission=mix(emission,glow*2.,basin);
        } else if mat==3. {
            outcol=mix(col,in.col.rgb*(.14+.53*facing)*(.61+.74*detail.g),.63);
        } else if mat==30. {
            outcol*=vec3<f32>(1.36,1.07,.88);
            outcol+=heat*.16*rim*facing;
        }
        if mat!=24. && mat!=27. {
            let lit=.12+.88*saturate(dot(n,toLight));
            outcol+=(ember*lantern*lit+heat*chimney*.54)*(.19+fire*.63);
        }
        col=mix(col,outcol,basin);
    }
    // Pressure garden. Bind colour to the seafloor, including through the
    // gate, so reversing the camera never resets a travelling light pulse.
    if trench>0. {
        let t=G.cam_pos.w;
        let phase=t*G.coral.z;
        let v=normalize(G.cam_pos.xyz-wp);
        let rim=1.-saturate(abs(dot(n,v)));
        let lit=saturate(.48+.46*n.y+.19*n.z-.22*n.x);
        let tip=saturate(in.edge);
        let cold=mix(vec3<f32>(.031,.84,1.41),vec3<f32>(.087,.67,1.47),G.misc.x);
        let orchid=vec3<f32>(1.03,.126,1.26);
        let aqua=vec3<f32>(.052,1.29,1.);
        let moon=vec3<f32>(.57,.73,1.39);
        let night=G.misc.x;
        let charge=min(G.coral.x,1.7)*(.64+.29*night);
        let offset=wp-vec3<f32>(-4.65,-2.38,-388.7);
        let dial=exp(-.113*dot(offset,offset));
        let spire=wp-vec3<f32>(9.4,-1.17,-396.);
        let cauldron=exp(-.149*dot(spire,spire));
        let stream=sin(.84*wp.z+2.13*wp.x+1.87*n1.a+phase*1.59);
        let warp=textureSampleLevel(noise_tex,samp_repeat,wp.zx*.092+wp.yy*.13,2.).rg;
        let grain=textureSampleLevel(noise_tex,samp_repeat,lp.zx*1.77+lp.yy*.91+warp*.17,1.).rgb;
        let base=max(in.col.rgb,vec3<f32>(.009));
        let glaze=(.57+.77*lit+.41*rim*rim)*(.73+.48*grain.b);
        var deep=col;
        if mat==0. || rock {
            let edgeLight=pow(rim,3.);
            if mat==0. {
                let frost=lp.xz+warp*.34+vec2<f32>(sin(lp.z*1.63),cos(lp.x*1.7))*.11;
                let chalk=textureSampleLevel(noise_tex,samp_repeat,frost*2.83,0.).rgb;
                let fine=1.-smoothstep(.009,.10,length(footprint));
                let glint=pow(saturate(.7*chalk.g+.47*grain.b),9.)*fine;
                let vein=sin(13.5*frost.y+3.2*frost.x+1.76*n2.g);
                let silk=.79+.104*vein+.11*n2.b+.54*(grain.g-.5)+.14*(chalk.b-.5)*fine;
                let tuft=(wp-tuft_path(t)).xz*vec2<f32>(1.15,1.71);
                let whale=wp.xz-vec2<f32>(0.,-410.);
                let rib=vec2<f32>(dot(whale,vec2<f32>(.967,.255)),dot(whale,vec2<f32>(-.255,.967)));
                let skull=(rib-vec2<f32>(5.7,-.12))*vec2<f32>(.364,.83);
                let rays=smoothstep(.1,.95,cos(12.11*rib.x+.56*rib.y));
                let scatter=exp(-.047*rib.x*rib.x-.28*rib.y*rib.y)*(.5+.32*rays);
                let shadeBone=max(scatter,max(.89*exp(-dot(skull,skull)),.64*exp(-rib.y*rib.y*2.1-.014*rib.x*rib.x)));
                let mooring=offset.xz*.64;
                let shadow=1.-.88*exp(-dot(tuft,tuft))-shadeBone-.81*exp(-dot(mooring,mooring));
                let spoke=sin(19.*atan2(offset.z,offset.x)+.095*t);
                let halo=pow(saturate(.5+.5*cos(3.96*length(offset.xz)+.36*spoke-.64*t)),6.)*dial;
                deep=(col*vec3<f32>(.135,.25,.36)+base*vec3<f32>(.25,.52,.71)*silk)*shadow;
                deep+=glint*vec3<f32>(.125,.304,.491)+cold*halo*.11*charge;
                let spores=glint*smoothstep(.2,.92,stream)*charge;
                deep+=aqua*spores*.31;
                emission+=spores*trench;
            } else {
                let plane=lp.y*9.1+3.26*n1.g+lp.x*1.12-2.4*lp.z;
                let layers=pow(.5+.5*sin(plane),5.);
                let salt=.5+.5*sin(2.14*plane+grain.r*2.4);
                let inlay=smoothstep(.47,.87,grain.r)*layers;
                deep=(col*.36+base*vec3<f32>(.33,.52,.87)*glaze)*(.71+.34*salt+.36*layers);
                deep+=moon*(.094*edgeLight+.087*inlay)+vec3<f32>(.014,.042,.067)*lit;
                deep+=cold*.053*inlay*charge*smoothstep(.24,.98,stream);
            }
            deep*=mix(vec3<f32>(1.),vec3<f32>(.48,.45,.68),night);
        } else if mat==24. {
            let core=(.57+.51*tip)*(.87+.13*cos(1.16*t+4.11*offset.y));
            deep=base*.16+mix(cold,vec3<f32>(.62,1.14,1.36),tip)*core*charge*.82;
            emission=trench*charge*core*1.65;
        } else if mat==28. {
            let wash=vec3<f32>(.52,.75,.87)*(.68+.53*lit);
            let pits=.92+.35*(grain.b-.5)-.36*smoothstep(.76,.97,grain.g);
            let pale=base*wash*glaze*pits+vec3<f32>(.17,.48,.61)*pow(rim,3.)*.44;
            let patina=.58+.23*n1.g+.13*grain.g-.33*smoothstep(.71,.91,n2.b);
            let edge=vec3<f32>(.22,.34,.39)*pow(rim,3.)*.24;
            deep=(col*.18+pale*patina)*mix(1.,.61,night)+edge;
        } else if mat==29. {
            let flash=.5+.5*cos(phase*1.68+wp.x*1.91+wp.y*2.38+.5*wp.z);
            let shard=.5+.5*dot(n,normalize(vec3<f32>(.72,.38,-.5)));
            let emit=(.027+.32*pow(tip,3.1)+.24*pow(rim,4.))*(.43+.57*flash)*charge;
            let gem=mix(cold,orchid,saturate(.14+.86*(base.r-base.g)+.44*n2.g));
            // The mineral seam reflects the passing surface. Only a few facets
            // return light to the eye at once, even with bloom turned up.
            let facet=reflect(-v,n);
            let track=normalize(vec3<f32>(-.48+.35*sin(.71*t),.86,.43));
            let iceFlash=pow(saturate(dot(track,facet)),35.);
            let edgeFire=pow(.5+.5*sin(wp.y*4.73+wp.x*1.96+.29*wp.z+phase*1.61),3.);
            let colour=mix(vec3<f32>(.062,.72,1.28),vec3<f32>(.73,.133,1.22),smoothstep(.1,.61,base.r+.28*edgeFire));
            let sparkle=charge*(.33*tip+.57*tip*edgeFire+.87*iceFlash);
            deep=base*(.078+.32*shard*shard)*(.76+.47*rim)+gem*emit+moon*.14*pow(shard,6.)+sparkle*colour;
            emission=(emit+.87*sparkle)*trench*1.43;
        } else if mat==12. || (mat>=14. && mat<=16.) {
            let skin=base*(.088+.26*glaze+.16*rim)*(.75+.25*lit);
            let ripple=.5+.5*cos(3.2*phase+wp.x+1.22*wp.z+6.1*tip);
            let vein=.75+.39*grain.r+.13*n1.g;
            let wave=pow(.5+.5*cos(29.2*tip-3.87*phase+wp.x*.64),5.);
            var tint=mix(aqua,moon,.37+.33*ripple);
            var power=(.095+.58*pow(tip,3.)+.17*rim*rim)*(.68+.36*ripple);
            if mat==14. {
                tint=mix(orchid,vec3<f32>(.35,.64,1.48),ripple*.71);
                power=(.06+.69*pow(tip,2.34))*(.59+.47*ripple);
            } else if mat==15. {
                tint=mix(moon,aqua,saturate(.22+.73*base.g));
                power=.09+tip*tip*(.21+.56*ripple)+.19*rim*rim;
            } else if mat==16. {
                tint=mix(cold,orchid,.5+.5*sin(5.*tip+wp.z*.32+1.1*phase));
                power=(.09+.24*ripple+.95*wave)*(.19+.81*smoothstep(.07,.46,max(base.g,base.b)));
            }
            let emit=power*charge*vein*select(.77,1.13,mat==16. || mat==14.);
            deep=skin+tint*emit+base*rim*.08;
            emission=emit*trench*1.62;
        } else if mat==20. || mat==3. {
            deep=col*.33+base*glaze*(.29+.23*lit)+vec3<f32>(.21,.34,.32)*pow(rim,3.)*.29;
        } else if mat==11. {
            deep=col*.87+base*(.3+.68*lit)+cold*rim*rim*.21*charge;
        } else if mat>=30. {
            let teardrop=.46+.25*lit-.18*smoothstep(.18,.87,grain.r);
            deep=col*.36+base*glaze*teardrop*.56+moon*rim*rim*.079;
            deep*=vec3<f32>(.72,.87,1.)*(.82+.18*smoothstep(-5.12,-4.63,wp.y));
        }
        deep+=(cold*dial*.136+aqua*cauldron*.086)*(.36+.64*lit)*(.31+charge*.69);
        col=mix(col,deep,trench);
    }
    let surface_lit=col;
    col = apply_fog(col, wp);
    if mat==8.{
        let veil=mix(vec3<f32>(.25,.33,.37),vec3<f32>(.09,.18,.39),coolness);
        let clarity=select(.32,.20,reef==4.||reef==5.);
        col=mix(col,surface_lit*veil,mix(clarity,.146,opalescence));
    }
    if (mat < 0.5 || rock) {
        let haze = smoothstep(30.,43.,distance(G.cam_pos.xyz,wp));
        if reef==5. {
            col=mix(col,col*vec3<f32>(.71,.94,1.19)+vec3<f32>(.018,.039,.076),smoothstep(5.,31.,-wp.z));
        }
        if reef==4. && mat<.5 {
            let soft=col/(1.+.62*col);
            col=mix(soft,col,.18);
        }
        let ray = normalize(wp-G.cam_pos.xyz);
        if haze>0. {col=mix(col,horizon_water(ray),haze);}
    }
    let beyond=smoothstep(43.,59.,distance(wp,G.cam_pos.xyz));
    if beyond>0. { col=mix(col,horizon_water(normalize(wp-G.cam_pos.xyz)),beyond); }
    return vec4<f32>(col, 1.0+emission*(1.-beyond));
}

// --- Su yüzeyi (alttan bakış) ---------------------------------------------------

struct WOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) wpos: vec3<f32>,
};

@vertex
fn vs_surface(@location(0) pos: vec3<f32>) -> WOut {
    var o: WOut;
    o.clip = G.view_proj * vec4<f32>(pos, 1.0);
    o.wpos = pos;
    return o;
}

@fragment
fn fs_surface(in: WOut) -> @location(0) vec4<f32> {
    let wp = in.wpos;
    let t = G.cam_pos.w;
    // Opposing swell trains, then finer capillary waves. The texture
    // footprint grows correctly as the lens approaches the waterline.
    let q = mat2x2<f32>(vec2<f32>(.8,.6),vec2<f32>(-.6,.8))*wp.xz;
    let a = textureSample(noise_tex,samp_repeat,wp.xz*.031+vec2<f32>(t*.012,t*.007)).rg;
    let b = textureSample(noise_tex,samp_repeat,q*.083-vec2<f32>(t*.019,-t*.012)).gb;
    let chop = textureSampleBias(noise_tex,samp_repeat,wp.xz*vec2<f32>(.046,.16)
                            + vec2<f32>(t*.013,-t*.024),.46).ba;
    let steep = vec2<f32>(cos(q.x*3.76+.62*sin(q.y*1.74-t*.57)-t*1.48),
                          sin(q.y*5.04+.43*cos(q.x*2.05+t*.81)+t*1.61));
    let detail = 1.-smoothstep(8.,28.,distance(wp,G.cam_pos.xyz));
    let slope = (a-.5)*1.14+(b-.5)*.67+(chop-.5)*vec2<f32>(.19,.56)+.067*steep*detail;
    let n = normalize(vec3<f32>(slope.x, -1.0, slope.y));
    let v = normalize(wp - G.cam_pos.xyz);
    let cosi = saturate(dot(-v, n));
    // Kritik açının ötesinde yüzey ayna gibidir (tam iç yansıma); içinde gökyüzü görünür.
    let refracted = refract(v, n, 1.333);
    let horizon = smoothstep(-0.4, 0.65, refracted.y);
    let tir = 1.0 - smoothstep(0.59, 0.73, cosi);
    let below = water_radiance(reflect(v, n)) * 1.15;
    let day = 1.0 - G.misc.x;
    let sun_up = pow(saturate(dot(refracted, -G.sun_dir.xyz)), 54.0);
    let sky = (mix(vec3<f32>(0.3, 0.6, 0.85), vec3<f32>(0.8, 0.93, 1.0), horizon) * (0.15 + 2.2 * day) + G.sun_col.rgb * sun_up * 6.0) * G.sun_dir.w * 0.5;
    let crest = smoothstep(0.36,0.83,cosi)*smoothstep(0.32,0.85,chop.x);
    var col = mix(sky, below, tir) + G.water_top.rgb * crest * 0.72;
    // Dalga tepelerinde ışık sızıntısı.
    col = col + G.sun_col.rgb * G.sun_dir.w * pow(saturate(1.0 - abs(cosi - 0.66) * 9.0), 3.0) * 0.2;
    if G.cam_right.w == 2. {
        let delta = (wp.xz - vec2<f32>(5.,-8.)) * vec2<f32>(.174,.088);
        let back = (wp.xz-vec2<f32>(-4.3,22.1))*vec2<f32>(.15,.09);
        let arch = (wp.xz-vec2<f32>(12.4,-26.))*vec2<f32>(.11,.16);
        let western = (wp.xz-vec2<f32>(-16.3,6.))*vec2<f32>(.12,.15);
        let opening = exp(-dot(delta,delta)) + .7*exp(-dot(back,back))
                    + .56*exp(-dot(arch,arch)) + .42*exp(-dot(western,western));
        let shimmer = opening * (.42 + .62*crest + .29*a.r);
        let glancing = smoothstep(.33,.76,cosi);
        let glints = pow(glancing,3.) * (1. + 1.5*chop.y);
        let window = pow(saturate(dot(refracted,-G.sun_dir.xyz)),165.);
        let caustic_rim = pow(saturate(1.-abs(cosi-.665)*17.),2.);
        let moon = vec3<f32>(.50,.91,1.0)*window
                  + vec3<f32>(.015,.068,.089)*caustic_rim*(.86+.73*a.r)
                  + vec3<f32>(.025,.058,.087)*(1.-tir)*(.33+.7*b.x);
        col += G.misc.x * (vec3<f32>(.093,.31,.46) * shimmer * (.39 + glints)+moon);
    }
    col = apply_fog(col, wp);
    let far_edge=smoothstep(34.,53.,distance(G.cam_pos.xyz,wp));
    if far_edge>0. {col=mix(col,horizon_water(v),far_edge);}
    if (G.cam_right.w == 3.) { col = water_radiance(v) * (0.89 + 0.23*a.g); }
    return vec4<f32>(col, 1.0);
}

// --- Deniz karı: suda asılı ince parçacıklar ---------------------------------------

struct POut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) wpos: vec3<f32>,
    @location(2) bright: f32,
};

@vertex
fn vs_snow(@builtin(vertex_index) vi: u32, @location(0) seed: vec4<f32>) -> POut {
    let t = G.cam_pos.w;
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0));
    let c = corners[vi];
    let box = vec3<f32>(76.0, G.amb_up.w - G.amb_dn.w + 1.0, 100.0);
    let origin = vec3<f32>(-38.0, G.amb_dn.w, -60.0);
    var p = seed.xyz;
    // Akıntıyla sürüklenme işlemci tarafında toplanır (water_deep.w): akıntı değişince
    // parçacıklar sıçramaz, yalnızca hızlanır ya da yavaşlar.
    p.x = fract(p.x + .49 * G.water_deep.w * (0.5 + seed.w));
    p.y = fract(p.y - t * 0.003 * (0.4 + seed.w));
    p.z = fract(p.z + 0.004 * sin(t * 0.2 + seed.y * 30.0));
    let wob = vec3<f32>(sin(t * 0.5 + seed.z * 50.0), cos(t * 0.4 + seed.x * 50.0), sin(t * 0.3 + seed.y * 50.0)) * 0.18;
    var wp = origin + p * box + wob;
    // Repeat the water column, wrapping only beyond the particle fade.
    wp.z+=100.*round((G.cam_pos.z-wp.z)*.01);
    let spark=seed.w>.942 && G.cam_pos.z< -277.;
    if spark {
        let age=fract(seed.x+t*(.107+.062*seed.y));
        let angle=seed.z*TAU+.73*t+2.79*age;
        let ring=(.13+age*1.69)*(.3+.67*seed.y);
        var mouth=vec3<f32>(9.6,.39,-317.);
        if seed.y<.32 {mouth=vec3<f32>(11.83,-1.58,-315.42);}
        else if seed.y<.61 {mouth=vec3<f32>(8.68,-2.56,-318.62);}
        wp=mouth+vec3<f32>(ring*cos(angle)+.79*age,age*7.2,ring*sin(angle));
    }
    var strength = 0.;
    if (abs(G.wake.w) > 0.01 && seed.w < 0.16) {
        let age = fract(seed.x + t * 0.27);
        let trail = (age * 1.32 + 0.12) * G.wake.w;
        let sample = vec3<f32>(G.wake.x - trail,
                          G.amb_dn.w + 0.12 + 2.2 * seed.y * sin(age * PI),
                          G.wake.z + (seed.z - 0.5) * (0.37 + 0.28*age) * abs(G.wake.w));
        let lift = 1. - smoothstep(0.19, 1.13, (G.wake.y - G.amb_dn.w) / abs(G.wake.w));
        if (lift > 0.10) {
            wp = sample + 0.9*wob;
            strength = lift * sin(PI * age);
        }
    }
    let size = select(mix(0.012, 0.05 + 0.033 * glow_level(reef_light(G.cam_right.w).daylight), seed.w * seed.w),.019+.029*seed.y,spark);
    let pos = wp + (G.cam_right.xyz * c.x + G.cam_up.xyz * c.y) * size;
    var o: POut;
    o.clip = G.view_proj * vec4<f32>(pos, 1.0);
    o.uv = c;
    o.wpos = wp;
    o.bright = 0.35 + 0.65 * fract(seed.w * 7.31);
    if spark {o.bright=2.+seed.y;}
    if (strength > 0.) { o.bright = -strength; }
    return o;
}

@fragment
fn fs_snow(in: POut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let d = distance(G.cam_pos.xyz,in.wpos);
    let a = (1.0 - smoothstep(0.0, 1.0, r))*smoothstep(1.1,4.,d)
          * (1.-smoothstep(16.,23.,d)) * smoothstep(-6.4,-5.2,in.wpos.y);
    if (in.bright < 0.) {
        let dust = G.amb_up.rgb * 0.38 + vec3<f32>(0.17,0.12,0.095);
        return vec4<f32>(dust * a * -in.bright * fog_transmittance(in.wpos), 0.);
    }
    if in.bright>=2. {
        let lift=1.-smoothstep(3.25,5.42,in.wpos.y);
        return vec4<f32>(vec3<f32>(1.35,.389,.048)*a*a*lift*(.25+G.coral.x)*(.23+.68*(in.bright-2.)),0.);
    }
    let lit = sun_light(in.wpos) * 0.6 + ambient_light(vec3<f32>(0.0, 1.0, 0.0), in.wpos) * 0.5;
    // Plankton share local pigments and lighting controls. A passing
    // giant's suspended sediment (above) never emits its own light.
    let reef = select(select(G.cam_right.w,1.,in.wpos.z< -281.),3.,in.wpos.z< -356.);
    let light = reef_light(reef);
    let t = G.cam_pos.w * G.coral.z;
    let blink = 0.46 + 0.42 * sin(t * (0.93 + reef * 0.074) + in.bright * 40.);
    let tint = mix(light.body, light.tip, smoothstep(0.41, 0.95, in.bright));
    let glow = tint * glow_level(light.daylight) * glow_rhythm(in.wpos, t, blink);
    let col = (lit * vec3<f32>(0.85, 0.95, 1.0) * 0.55 + glow) * a * a * in.bright * fog_transmittance(in.wpos);
    return vec4<f32>(col, 0.0);
}
