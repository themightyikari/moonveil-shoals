// Moon jellies. One parametric mesh per instance, transparent back to front.
// 24 trailing filaments, four pleated oral arms, four horseshoe gonads,
// and independently curved inner and outer bells with radial canals.
struct JellyOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) @interpolate(perspective, centroid) data: vec4<f32>,
    @location(1) tint: vec3<f32>,
    @location(2) wp: vec3<f32>,
};
@vertex
fn vs_jelly(@builtin(vertex_index) vi: u32, @builtin(instance_index) id: u32) -> JellyOut {
    return jelly_at(vi,id,G.cam_pos.w);
}

// The same deformation drives both the color pass and the previous pose.
struct JellyMotion {
    @builtin(position) clip: vec4<f32>,
    @location(0) old:vec4<f32>,
    @location(1) weight:f32,
};
@vertex
fn vs_jelly_motion(@builtin(vertex_index) vi:u32,@builtin(instance_index) id:u32)->JellyMotion {
    let now=jelly_at(vi,id,G.cam_pos.w);
    let then=jelly_at(vi,id,G.jitter.w);
    let w=select(0.62,0.28,now.data.x>2.5);
    return JellyMotion(now.clip,G.previous*vec4<f32>(then.wp,1.0),w);
}
@fragment
fn fs_jelly_motion(i:JellyMotion)->@location(0) vec4<f32>{
    return vec4<f32>(screen_flow(i.old, i.clip.xy),0.0,i.weight);
}
fn jelly_at(vi:u32,id:u32,t:f32)->JellyOut {
    // Open pockets of water above the fan line. The settling tentacles
    // hang well above each nearby crest even during a full bell pulse.
    var info = array<vec4<f32>,12>(
        vec4<f32>(-4.3,2.6,-6.4,.56), vec4<f32>(5.2,1.57,-2.4,.73),
        vec4<f32>(-6.3,.94,.6,.46), vec4<f32>(-4.4,1.28,3.1,1.04),
        vec4<f32>(-10.7,2.37,-16.8,.69), vec4<f32>(10.8,2.52,-11.7,.73),
        vec4<f32>(8.8,3.12,-29.7,.76), vec4<f32>(-5.18,2.02,-31.2,.63),
        vec4<f32>(-10.4,2.41,13.5,.94), vec4<f32>(12.31,2.61,12.4,.8),
        vec4<f32>(-3.9,2.78,20.48,.56), vec4<f32>(4.5,2.36,20.12,.64));
    let k = f32(id);
    let h = info[id];
    let phase = t*(1.55+0.14*(k%4.))+2.5*k;
    let pulse = pow(0.5+0.5*cos(phase),2.0);
    let sway = sin(t*0.21+3.1*k);
    let centre = h.xyz + vec3<f32>(1.05*sin(t*0.12+k*2.7),0.66*sway+0.14*sin(phase-0.7),0.41*sin(t*0.15+k));
    var corners = array<vec2<f32>,6>(vec2<f32>(0,0),vec2<f32>(1,0),vec2<f32>(1,1),
        vec2<f32>(0,0),vec2<f32>(1,1),vec2<f32>(0,1));
    let corner = corners[vi%6u];
    let cell = vi/6u;
    var p = vec3<f32>(0.0);
    var data = vec4<f32>(0.0);
    let radius = sin(1.76);
    let lift = 0.71+0.17*pulse;
    if (cell < 24u*40u+4u*48u*6u) {
        let arm = cell >= 24u*40u;
        let index = select(cell,cell-24u*40u,arm);
        let cols = select(1u,6u,arm);
        let rows = select(40u,48u,arm);
        let strand = f32(index/(rows*cols));
        let s = (f32(index/cols%rows)+corner.y)/f32(rows);
        let w = 2.0*(f32(index%cols)+corner.x)/f32(cols)-1.0;
        let seed = hash11(strand+7.0+k);
        let a = strand*TAU/select(24.0,4.0,arm)+0.38;
        let l = select(1.62+1.72*seed,1.25+seed*0.76,arm);
        let trail = s*l;
        let bend = a+trail*0.82-0.18*t;
        let root = select(radius*(1.0-0.21*pulse+0.025*cos(16.0*a)),0.21,arm);
        let r = root*(1.0-0.62*s)+s*0.17*sin(bend*1.7+seed*3.0);
        let wave = t*1.23-5.0*trail+strand;
        p = vec3<f32>(r*cos(a),select((cos(1.76)+0.16)*lift+0.044*sin(16.0*a),0.30+0.085*pulse,arm)-trail,r*sin(a));
        p.x += s*(0.30*sin(t*0.8-trail*1.6+k)+0.16*sin(wave)+0.61*sway);
        p.z += s*0.16*cos(wave*0.81);
        p.y += 0.08*s*sin(phase-trail*2.2);
        if (arm) {
            let curl = wave*1.45+1.8*w;
            let flounce=sin(wave*3.6+1.86*w+seed*9.);
            let width = .187*(1.-.78*s)*(.92+.26*cos(wave*2.8)+.16*w*w*flounce);
            p.y+=.033*flounce*w*w;
            p += width*w*vec3<f32>(cos(curl)+0.56,0.56*sin(curl*2.2),sin(curl));
            data = vec4<f32>(1.0,w,s,seed);
        } else {
            // Add the apparent filament width in the lens tangent frame
            // below. A fixed horizontal strip disappears from the sides.
            data = vec4<f32>(0.0,w,s,seed);
        }
    } else if (cell < 24u*40u+4u*48u*6u+4u*44u) {
        let local = cell-(24u*40u+4u*48u*6u);
        let a = f32(local/44u)*PI*0.5+0.4+0.07*t;
        let b = ((f32(local%44u)+corner.y)/44.0-0.5)*5.2;
        let w = 2.0*corner.x-1.0;
        let r = 0.144+0.041*w;
        let d = 0.265+r*cos(b);
        p = vec3<f32>(d*cos(a)-r*sin(b)*sin(a),lift*0.67-0.35*d*d,d*sin(a)+r*sin(b)*cos(a));
        data = vec4<f32>(2.0,w,b,0.0);
    } else {
        let local = cell-(24u*40u+4u*48u*6u+4u*44u);
        // Transparent tissue under the outer bell, closing into the
        // same rim. Draw this first in the premultiplied alpha pass.
        let inner=local<112u*22u;
        let shell=local%(112u*22u);
        let a = TAU*(f32(shell%112u)+corner.x)/112.0;
        let s = (f32(shell/112u)+corner.y)/22.0;
        let theta = s*1.76;
        let pleat=cos(16.*a+.74*sin(phase-s*4.)*(1.-s));
        let rib=sin(32.*a+.37*sin(phase)+s*3.);
        let seal=1.-smoothstep(.76,1.,s);
        let depth=select(0.,seal,inner);
        let r=sin(theta)*(1.-.21*pulse*s*s+.025*pleat*s*s*s-depth*(.136+.018*rib));
        let y=lift*(cos(theta)+.16)+.044*sin(16.*a)*pow(s,5.)
            -depth*(.329+.065*pulse-.108*s*s+.031*pleat*s);
        p=vec3<f32>(r*cos(a),y,r*sin(a));
        data=vec4<f32>(select(3.,4.,inner),a,s,select(0.,pulse,inner));
    }
    let tilt = 0.20*cos(t*0.33+k)+0.09;
    let pitch = 0.20+0.16*sin(t*0.29+k);
    p = vec3<f32>(p.x*cos(tilt)-p.y*sin(tilt),p.x*sin(tilt)+p.y*cos(tilt),p.z);
    p = vec3<f32>(p.x,p.y*cos(pitch)-p.z*sin(pitch),p.y*sin(pitch)+p.z*cos(pitch));
    var o:JellyOut;
    o.wp = centre+p*h.w*G.deep.y;
    if data.x==0. {
        var right=G.cam_right.xyz;
        if t!=G.cam_pos.w { right=normalize(transpose(G.previous)[0].xyz); }
        o.wp += right*data.y*(.006+.005*data.w)*(1.-.64*data.z)*h.w*G.deep.y;
    } else if data.x==3. {
        let a=data.y;
        let theta=data.z*1.76;
        let unit=vec3<f32>(cos(a)*sin(theta)*lift,cos(theta),sin(a)*sin(theta)*lift);
        let rolled=vec3<f32>(unit.x*cos(tilt)-unit.y*sin(tilt),unit.x*sin(tilt)+unit.y*cos(tilt),unit.z);
        let normal=vec3<f32>(rolled.x,rolled.y*cos(pitch)-rolled.z*sin(pitch),rolled.y*sin(pitch)+rolled.z*cos(pitch));
        data.w=dot(normalize(G.cam_pos.xyz-o.wp),normalize(normal));
    }
    o.clip = G.view_proj*vec4<f32>(o.wp,1.0);
    o.tint = mix(vec3<f32>(0.14,0.75,1.0),vec3<f32>(0.88,0.24,0.76),select(0.09,0.82,id==1u||id==2u));
    if id==4u || id==9u || id==10u { o.tint=vec3<f32>(.92,.23,.64); }
    if id==6u || id==8u { o.tint=vec3<f32>(.08,.91,.79); }
    if id==7u || id==11u { o.tint=vec3<f32>(.58,.31,1.); }
    o.data = data;
    return o;
}

@fragment
fn fs_jelly(in:JellyOut) -> @location(0) vec4<f32> {
    let kind=in.data.x;
    let a=select(clamp(in.data.y,-1.0,1.0),clamp(in.data.y,0.0,TAU),kind>2.5);
    let s=select(saturate(in.data.z),in.data.z,kind>1.5 && kind<2.5);
    let t=G.cam_pos.w;
    let light=G.absorb.w;
    let ivory=vec3<f32>(0.84,0.97,1.0);
    var col=in.tint;
    var opacity=0.0;
    var emission=0.0;
    if (kind<0.5) {
        opacity=(0.35+0.47*in.data.w)*(1.0-s*s)*(1.0-0.54*abs(a));
        emission=0.52+0.48*pow(0.5+0.5*cos(s*50.0-2.0*t+in.data.w*7.0),6.0);
    } else if (kind<1.5) {
        let fold=0.5+0.5*cos(s*49.0+3.7*a-t*1.42);
        col=mix(in.tint,ivory,0.55*fold);
        opacity=(0.11+0.19*fold+0.23*pow(abs(a),3.0))*(1.0-s*s);
        let frill = smoothstep(.57,.96,abs(a))*(.61+.39*cos(4.*a+s*73.+t*1.65));
        emission=.48+.93*frill;
        opacity+=.17*frill*(1.-s);
    } else if (kind<2.5) {
        col=mix(in.tint,vec3<f32>(1.0,0.48,0.99),0.54);
        opacity=0.74*(1.0-a*a);
        emission=1.5;
    } else if (kind>3.5) {
        let wave=.5+.5*cos(19.*s-2.5*t+sin(4.*a)*.42);
        let rib=pow(.5+.5*sin(32.*a+1.1*sin(6.*s+3.*a)),6.);
        let pouch=pow(.5+.5*sin(8.*a+.65),3.)*exp(-24.*(s-.516)*(s-.516));
        let fade=smoothstep(.06,.31,s)*(1.-smoothstep(.81,1.,s));
        col=mix(in.tint,ivory,.21+.42*wave+.19*in.data.w);
        opacity=(.06+.11*rib+.16*pouch+.069*wave)*fade;
        emission=.39+.23*rib+.44*wave*wave+.65*in.data.w;
    } else {
        let front=abs(in.data.w);
        let rim=pow(1.0-saturate(front),3.1);
        let scallop=pow(s,10.0);
        let axis=a+0.026*sin(s*10.0+3.0*a);
        let branch=0.16*smoothstep(0.41,0.94,s);
        let canal=pow(max(0.0,cos(16.0*(axis+branch))),46.0)+pow(max(0.0,cos(16.0*(axis-branch))),36.0);
        let vein=canal*smoothstep(0.13,0.48,s)*(1.0-0.7*scallop);
        let lip=smoothstep(0.92,1.0,s);
        let beads=pow(0.5+0.5*cos(64.0*a),5.0)*lip*(.82+.28*sin(t*3.1-8.*a));
        let crown=pow(1.0-s,3.0);
        col=mix(in.tint,ivory,0.22+0.41*rim+0.32*lip);
        opacity=0.074+0.36*rim+0.21*vein+0.33*lip+0.13*crown;
        emission=0.21+0.42*rim+0.36*vein+0.62*lip+1.9*beads;
    }
    let alpha=saturate(opacity)*saturate(fog_transmittance(in.wp))
             *smoothstep(.38,1.32,distance(G.cam_pos.xyz,in.wp));
    return vec4<f32>(col*alpha*(0.27+light*clamp(emission,0.0,3.0)),alpha);
}
