struct Frame {
 vp:mat4x4<f32>, inv:mat4x4<f32>, eye:vec4<f32>, sun:vec4<f32>, weather:vec4<f32>, viewport:vec4<f32>,
 light:mat4x4<f32>, gaze:vec4<f32>, habitat:vec4<f32>,
 water:vec4<f32>, physical:vec4<f32>, biomes:vec4<f32>, depths:vec4<f32>,climate:vec4<f32>,ocean:vec4<f32>,
 wind:vec4<f32>,forecast:vec4<f32>,solar:vec4<f32>,squall:vec4<f32>,
 neighbors:array<vec4<f32>,20>,
 habits:array<vec4<f32>,20>,
 jets:array<vec4<f32>,16>,
 visibility:vec4<f32>,
 lighting:vec4<f32>,
 limestone:array<vec4<f32>,2>,
 hearth:array<vec4<f32>,8>,
 wash:vec4<f32>,
 focus:vec4<f32>,
 shelter:vec4<f32>,
};
@group(0) @binding(0) var<uniform> g:Frame;
// Project onto the moving weather front. These two large fields mirror
// the CPU forecast used by wind, sound and the local weather readout.
fn sky_chart(p:vec2<f32>)->vec2<f32>{
 return vec2<f32>(dot(p,g.wind.xy)-g.wind.w,dot(p,vec2<f32>(-g.wind.y,g.wind.x)));
}
fn sky_streak(q:vec2<f32>)->f32{
 let x=q.x+18.*sin(q.y*.023)+6.*sin(q.y*.063);
 let across=x-480.*floor((x+240.)/480.);
 return g.forecast.x*(1.-g.squall.w*smoothstep(36.,112.,abs(across)));
}
fn sea_rain(p:vec2<f32>)->f32 {
 if g.solar.w>.5{return sky_streak(sky_chart(p));}
 let x=p.x+.18*p.y+7.*sin(.041*p.y)-g.weather.y;
 return g.weather.x*(1.-smoothstep(20.,78.,abs(x)));
}
fn sky_hash(p:vec2<f32>)->f32{
 var v=fract(p.xyx*vec3<f32>(.1023,.1031,.1183));
 v+=dot(v,v.yxz+33.53);
 return fract((v.x+v.y)*v.z);
}
fn sky_noise(p:vec2<f32>)->f32{
 let cell=floor(p);let a=fract(p);let k=a*a*(3.-2.*a);
 return mix(mix(sky_hash(cell),sky_hash(cell+vec2<f32>(1.,0.)),k.x),
            mix(sky_hash(cell+vec2<f32>(0.,1.)),sky_hash(cell+1.),k.x),k.y);
}
fn sky_coverage(q:vec2<f32>)->f32{
 let rolls=.74+.26*cos(q.x*.034+sin(q.y*.025));
 return clamp(g.forecast.y*rolls+.26*sky_streak(q),0.,1.);
}
// Cloud masses and the projected shadows are two views of the same
// world-space field. Higher-frequency wisps are exclusive to the sky.
fn sky_deck(q:vec2<f32>)->f32{
 let p=q*vec2<f32>(.0121,.0086)+g.climate.yx*38.2;
 let cloud=.65*sky_noise(p)+.35*sky_noise(vec2<f32>(p.x*1.82+p.y*1.33,p.y*1.82-p.x*1.33));
 let cover=sky_coverage(q);
 return (cloud-.5)*.74 + .41*cover+.143*sky_streak(q)+.135*g.forecast.w;
}
// Direct illumination vanishes at handoff. The CPU follows the moon's
// direction below the horizon, so neither the lights nor their shadow
// projections should flip in a single frame at sunrise.
fn sky_direct()->f32{
 return mix(1.,smoothstep(.001,.098,abs(g.solar.y)),g.solar.w);
}
fn sky_shadow(p:vec3<f32>)->f32{
 if g.solar.w<.5 {return g.weather.x;}
 // Refract the light into the water below the surface. The cloud base
 // is low over squalls and higher in clear weather.
 let ray=g.sun.xz;
 let air=(86.-max(0.,p.y))/max(.23,g.sun.y);
 let wet=max(0.,-p.y)*.75*inverseSqrt(max(.1,1.-.5625*dot(ray,ray)));
 let chart=sky_chart(p.xz+ray*(air+wet)*sky_direct());
 let mass=sky_deck(chart);
 let cloud=smoothstep(.118,.32,mass);
 return clamp(cloud*.75+g.forecast.y*.18+.11*g.forecast.w,.0,1.);
}
fn sky_flash()->f32{
 return g.solar.z*g.solar.w;
}
fn sky_haze()->vec3<f32>{
 let dusk=1.-smoothstep(.025,.34,abs(g.solar.y));
 let shade=mix(vec3<f32>(.028,.066,.149),vec3<f32>(.49,.702,.84),g.sun.w);
 let light=mix(shade,vec3<f32>(.94,.40,.242)*(.43+.62*g.sun.w),dusk*.81);
 let bank=vec3<f32>(.152,.24,.349)*(.19+.81*g.sun.w);
 let density=clamp(.66*g.forecast.w+.119*g.squall.y+.33*g.squall.x,0.,1.);
 return mix(light,bank,density)+vec3<f32>(.24,.35,.54)*sky_flash();
}
fn sea_exposure(p:vec2<f32>)->f32 {
 return .23+.77*smoothstep(31.,79.,length(p*vec2<f32>(.85,1.))-max(0.,p.y)*.28);
}
fn sea_wave(p:vec2<f32>)->f32 {
 let t=g.weather.z; let a=(.16+.43*g.weather.x)*sea_exposure(p);
 return a*(sin(dot(p,vec2<f32>(.255,.169))-1.73*t)+.47*sin(dot(p,vec2<f32>(-.34,.408))-2.28*t)+.22*sin(dot(p,vec2<f32>(.835,.233))-2.92*t)+.09*sin(dot(p,vec2<f32>(-.62,1.21))-3.65*t));
}
fn reef_tint()->vec3<f32>{
 if g.habitat.y>.5{return g.water.rgb;}
 switch i32(g.habitat.x){
   case 0:{return vec3<f32>(.48,.22,.68);}
   case 1:{return vec3<f32>(.79,.81,.89);}
   case 2:{return vec3<f32>(.9,.69,.51);}
   case 3:{return vec3<f32>(.94,.36,.46);}
   case 4:{return vec3<f32>(.61,.59,1.04);}
   default:{return vec3<f32>(.22,.21,.46);}
 }
}
// Diffuse blue radiance arriving from the upper water. Keep the hue and
// direction consistent across the distant bed, the open horizon and the
// underside of the water surface when you pass between the two.
fn pelagic_light(dir:vec3<f32>,depth:f32)->vec3<f32> {
    let belt=g.ocean.y*smoothstep(25.,62.,depth);
    let up=smoothstep(-.53,.65,dir.y);
    let lobe=pow(max(0.,dot(dir,normalize(vec3<f32>(-.59,.59,.49)))),3.);
    let source=vec3<f32>(.002,.040,.083)*up*up+vec3<f32>(.002,.042,.059)*lobe;
    let side=vec3<f32>(.016,.003,.037)*pow(max(0.,dot(dir,vec3<f32>(.8,.36,-.47))),3.);
    return belt*(source+side)*(.53+.47*g.sun.w);
}
fn sea_haze(v:vec3<f32>)->vec3<f32> {
    let depth=max(0.,-g.eye.y);
    let glow=exp(-.041*depth);
    let day=clamp(g.sun.w,0.,1.);
    let upper=vec3<f32>(.032,.42,.52)*(.68+.65*v.y);
    let lower=vec3<f32>(.004,.055,.13)*(.984+.61*v.y);
    let mid=mix(lower,upper,smoothstep(-.34,.42,v.y)*glow);
    let scatter=mix(mid,vec3<f32>(.0017,.013,.046),1.-exp(-.019*depth))+pelagic_light(v,depth);
    if g.solar.w>.5{
        let ambient=(.31+.69*day)*(1.-.42*g.squall.y*glow);
        return reef_tint()*scatter*ambient+vec3<f32>(.009,.075,.147)*sky_flash()*glow;
    }
    return reef_tint()*scatter*(.32+.68*day)*(1.-.37*g.weather.x);
}

fn water_fog(color:vec3<f32>,world:vec3<f32>)->vec3<f32> {
 let d=world-g.eye.xyz;
 let a=g.eye.y-g.weather.w;
 let b=world.y-select(0.,sea_wave(world.xz),g.ocean.y>.5);
 let beneath=clamp((-min(a,0.)-min(b,0.))/max(abs(a)+abs(b),.0001),0.,1.);
 let path=length(d)*beneath;
 let dir=d/max(length(d),.001);
 // For long underwater rays most in-scatter comes from the first
 // few attenuation lengths. A distant triangle cannot tint all the water
 // in front of it with its endpoint depth.
 // Fade to the same open water hue by the streaming perimeter. Slightly
 // delay the start of the blend in clear deep water to separate ridges.
 let bank=g.depths.x*g.ocean.y;
 let clarity=g.ocean.y*max(.68*bank,smoothstep(27.,58.,-g.eye.y));
 let farScatter=g.ocean.y*smoothstep(21.+clarity*10.,60.,path)*smoothstep(.12,.98,beneath);
 let reach=mix(.48*path,16.5*(1.-exp(-path*.0291)),g.ocean.y);
 let sampled=max(0.,-min(0.,g.eye.y)-dir.y*reach);
 let depth=mix(max(0.,-.52*min(0.,g.eye.y)-.48*min(0.,world.y)),sampled,g.ocean.y);
 let sky=exp(-depth*.045);
 let light=vec3<f32>(.005,.041,.115)*(.11+.89*exp(-depth*.031)) + vec3<f32>(.026,.375,.452)*sky*clamp(1.13+dir.y*.78,.24,1.8);
 let sun_path=pow(max(0.,dot(dir,g.sun.xyz)),8.)*sky_direct();
 let strength=(.18+.82*g.sun.w)*(1.-.52*sea_rain(g.eye.xz));
 let twilight=smoothstep(12.,63.,depth)*g.habitat.y;
 let haze=vec3<f32>(.002,.022,.058)*g.depths.y+vec3<f32>(.037,.009,.014)*g.biomes.w+vec3<f32>(.001,.011,.029)*g.depths.x;
 // In the lee of a sandbar more of the short red light path survives.
 // Keep the longer open-water rays and surface transitions continuous.
 let shallows=g.ocean.y*g.biomes.y*(1.-smoothstep(3.,19.,depth))*(1.-.53*sea_rain(g.eye.xz));
 // The blue water beyond a bank is clearer than the sheltered lagoons.
 // Keep the far plane on the same haze curve as the surface.
 let blue=vec3<f32>(.004,.052,.121)*bank*exp(-depth*.027)*strength*smoothstep(-.63,.52,dir.y);
 let water=blue+light*reef_tint()*strength*(1.+sun_path*.92)*mix(vec3<f32>(1.),vec3<f32>(1.19,1.185,1.01),shallows)+twilight*haze+pelagic_light(dir,depth)*.84;
 let extinction=exp(-path*(1.+(.77-.34*clarity)*g.ocean.y*smoothstep(26.,74.,path))*mix(vec3<f32>(.061,.038,.032),vec3<f32>(.046,.033,.029),g.ocean.x)*(1.+g.habitat.y*(.18*g.physical.x+.22*g.biomes.z-.39*g.depths.x-.13*g.depths.y))*(vec3<f32>(1.)-shallows*vec3<f32>(.31,.22,.16)));
 let mist=mix(.0018,.00078+.00061*g.climate.w,g.habitat.y);
 let air=exp(-length(d)*(1.-beneath)*(mist+.008*g.weather.x));
 if g.solar.w>.5 {
    // A clear foreground allows silhouettes to layer in depth. Reserve
    // truly opaque air for the mist preset, including at dawn.
    let distance=length(d)*(1.-beneath);
    let column=distance*(.36+.64*smoothstep(14.,125.,distance));
    let airDensity=select(distance,distance*(.35+.65*smoothstep(34.,231.,distance)),g.lighting.w>2.5);
    let fog=1.-exp(-airDensity*mist-column*(.0047*g.squall.x+.015*g.forecast.z+.0017*g.forecast.w));
    let stormAttenuation=(1.-.29*g.squall.y*exp(-depth*.055));
    let flash=sky_flash()*exp(-depth*.087);
    let deep=water*.85*stormAttenuation+vec3<f32>(.021,.086,.151)*flash;
    let sea=mix(deep,color,extinction);
    return mix(mix(sea,sea_haze(dir),farScatter),sky_haze(),fog);
 }
 return mix(vec3<f32>(.58,.75,.83)*strength,mix(mix(water*(1.-.15*g.ocean.x),color,extinction),sea_haze(dir),farScatter),air);
}

// Evaluate the identical wet/dry boundary for both color and depth resolves.
fn waterline_lens(uv:vec2<f32>)->vec2<f32>{
    let xy=(uv-.5)*vec2<f32>(2.,-2.);
    let projected=g.inv*vec4<f32>(xy,.998,1.);
    let dir=normalize(projected.xyz/projected.w-g.eye.xyz);
    let lens=g.eye.xyz+.139*dir;
    let elevation=g.eye.y-g.weather.w;
    let crest=lens.y-sea_wave(lens.xz);
    let pixel=vec2<f32>(uv.x*g.viewport.x*g.viewport.w,uv.y);
    let s=dot(lens.xz,vec2<f32>(4.93,-3.32));
    let t=g.weather.z;
    let shiver=.00248*sin(s+pixel.x*7.4-3.81*t)+.00068*sin(s*2.81+pixel.x*33.-6.95*t);
    let fade=1.-smoothstep(.139,.202,abs(elevation));
    let d=mix(elevation,crest+shiver*(1.+.61*g.weather.x),fade);
    return vec2<f32>(d,fade);
}
