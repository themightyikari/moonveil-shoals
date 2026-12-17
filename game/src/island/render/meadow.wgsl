// Short ground cover has its own forward pass. Each root stays on its
// triangle as the wind moves over the island. The local leaf coordinates
// carry veins and pigment through every gust and every level of detail.
struct MeadowBlade {
    @location(0) pos:vec3<f32>, @location(1) normal:vec3<f32>,
    @location(2) paint:vec4<f32>,
    @location(3) root:vec4<f32>, @location(4) frame:vec4<f32>,
    @location(5) pigment:vec4<f32>,
};
struct MeadowPoint {
    @builtin(position) clip:vec4<f32>, @location(0) local:vec3<f32>,
    @location(1) n:vec3<f32>, @location(2) ink:vec3<f32>,
    @location(3) paint:vec4<f32>,
};
fn meadow_spin(v:vec2<f32>,d:vec2<f32>)->vec2<f32>{
    return vec2<f32>(v.x*d.x-v.y*d.y,v.x*d.y+v.y*d.x);
}
@vertex fn vs_meadow(v:MeadowBlade)->MeadowPoint {
    let anchor=v.root.xyz;
    let dist=distance(g.eye.xyz,anchor);
    let seed=fract(v.pigment.w);
    let onBank=v.pigment.w>=2.;
    let woody=v.pigment.w>=1. && !onBank;
    let blade=v.paint.w<.5 && !onBank && !woody;
    let end=78.+24.*seed;
    let cover=1.-smoothstep(end*.72,end,dist);
    let height=v.root.w*cover;
    let incline=v.frame.xy;
    let direction=v.frame.zw;
    let up=sqrt(max(.05,1.-dot(incline,incline)));
    let grow=clamp(v.pos.y,0.,1.4);
    // Broader tufts in the distance close gaps left by decimation, using
    // the existing root buffers and blade counts at every level.
    let spread=select(1.18+.21*smoothstep(9.,32.,dist),1.,onBank||woody);
    let offset=meadow_spin(v.pos.xz,direction)*spread;
    let lean=incline*select(.22,.08,woody)*grow;
    let flow=mix(vec2<f32>(.85,.52),g.wind.xy,g.solar.w);
    let side=vec2<f32>(-flow.y,flow.x);
    let along=dot(anchor.xz,flow);
    let across=dot(anchor.xz,side);
    let t=g.eye.w;
    let wave=sin(along*.49-t*1.82+1.1*sin(across*.34-.4*t));
    let crest=sin(.88*along+across*.39-t*2.62+wave);
    let strength=mix(.24+g.weather.x*.49,g.wind.z,g.solar.w);
    // A gust reaches the entire patch before it ripples individual tips.
    // Keep the phase tied to each blade so it survives changes of mesh.
    let gust=(.092+.41*strength)*(.49+.44*wave+.23*crest);
    let quiver=sin(4.13*t+along*3.76-seed*13.+offset.x*4.48+v.pos.z*2.2);
    let swing=flow*(.074+gust+.025*quiver)+side*(.05*crest+.022*quiver);
    // Spring away from boots as the camera walks through tall plants.
    let fromEye=anchor.xz-g.eye.xz;
    let h=g.eye.y-anchor.y;
    let contact=(1.-smoothstep(.21,.94,length(fromEye)))
              *(1.-smoothstep(1.9,2.45,h))*smoothstep(-.42,.26,h);
    let treading=fromEye*inverseSqrt(.002+dot(fromEye,fromEye))*contact*.48;
    // Keep all leaves and canes of a woody crown together under a gust.
    // The much softer grasses fold aside when the walker passes through.
    let give=select(1.,.88+.26*seed+.23*wave,blade);
    let bend=select(give*swing+treading, .28*swing+.14*treading, woody)*grow*grow;
    let planar=(offset+lean+bend)*height;
    let extent=select(.14,.29,blade);
    let grade=clamp(-dot(incline,offset)/up,-extent,extent);
    let droop=.42*dot(bend,bend)+select(1.,.19,woody)*(.34*contact*grow+.11*grow*abs(gust));
    let y=(v.pos.y+grade*(1.-smoothstep(.01,.46,grow))-droop)*height;
    var p=anchor+vec3<f32>(planar.x,y,planar.y);
    let tilt=meadow_spin(v.normal.xz,direction)+incline*.33+bend*.36;
    var n=normalize(vec3<f32>(tilt.x,v.normal.y*.71+.54,tilt.y)+vec3<f32>(.001));
    if onBank {
        // Rotate the root plane onto the face. Side shoots follow the
        // contour, stems arch towards the sky, then bend in the wind.
        let face=normalize(vec3<f32>(incline.x,sqrt(max(.0001,1.-dot(incline,incline))),incline.y));
        let tangent=normalize(cross(vec3<f32>(0.,1.,0.),face));
        let downhill=cross(tangent,face);
        let lift=grow*grow*(1.-face.y);
        let flex=dot(bend,tangent.xz)*.62;
        p=anchor+height*(tangent*(offset.x+flex)+downhill*(offset.y-.39*lift)
                         +face*(v.pos.y-.19*droop));
        let sides=meadow_spin(v.normal.xz,direction);
        n=normalize(tangent*sides.x+downhill*sides.y+face*(v.normal.y+.34)+vec3<f32>(0.,.28,0.));
    }
    let tissue=v.paint.w;
    var ink=v.pigment.xyz;
    let isGrain=tissue>1.5 && tissue<2.5;
    let petals=tissue>2.5 && tissue<7.5;
    if blade {
        // StayAtHomeDev's grass.gdshader (MIT). The instance pigment
        // already includes the world-space noise, sampled once per root.
        // Use longitudinal UV for the other tint, even on single triangles.
        let sheath=vec3<f32>(.73,.87,.79);
        let shoot=vec3<f32>(1.17,1.16,.94);
        ink*=mix(sheath,shoot,v.paint.y);
    } else if tissue>9.5 {
        ink=mix(vec3<f32>(.28,.21,.131),vec3<f32>(.50,.39,.261),seed);
    } else if isGrain {
        ink=mix(ink,vec3<f32>(.86,.71,.39),.25+.35*seed);
    } else if petals {
        switch i32(round(tissue)) {
          case 3:{ink=mix(vec3<f32>(1.,.48,.057),vec3<f32>(1.,.9,.18),seed);}
          case 4:{ink=mix(vec3<f32>(1.,.87,.72),vec3<f32>(.98,.96,1.),seed);}
          case 5:{ink=mix(vec3<f32>(.45,.45,.94),vec3<f32>(.87,.47,.94),seed);}
          case 6:{ink=vec3<f32>(.99,.61,.065);}
          default:{ink=mix(vec3<f32>(.87,.19,.35),vec3<f32>(1.,.59,.81),seed);}
        }
    }
    let age=smoothstep(.39,.98,v.paint.y);
    let pale=vec3<f32>(.85,.81,.38);
    ink=mix(ink,pale,select(age*.146*seed,0.,petals||isGrain||tissue>7.5));
    let rime=smoothstep(13.3,19.4,anchor.y+seed*1.3)*smoothstep(.17,.89,grow);
    ink=mix(ink,vec3<f32>(.81,.9,.96),.92*rime);
    let base=mix(select(.26,.49,blade),1.04,smoothstep(.02,.79,grow));
    let shade=select(select(base,.74+.29*grow,onBank),.98,petals)*v.paint.z;
    return MeadowPoint(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,ink*ink*shade,
        vec4<f32>(v.paint.xy,grow,tissue));
}
@fragment fn fs_meadow(i:MeadowPoint)->@location(0) vec4<f32>{
    let p=i.local+g.eye.xyz;
    let s=g.sun.xyz;
    let v=normalize(-i.local);
    let leafNormal=normalize(i.n);
    // Both sides of a narrow blade catch skylight. Face the visible
    // side toward the eye for highlights on the rolling strip.
    let n=select(leafNormal,-leafNormal,i.paint.w<.5 && dot(leafNormal,v)<0.);
    let lum=g.sun.w;
    let scale=length(fwidth(i.paint.xy));
    let detail=1.-smoothstep(.061,.83,scale);
    let vein=(1.-smoothstep(.02,.16,abs(i.paint.x)))*detail;
    let edge=smoothstep(.67,.99,abs(i.paint.x))*detail;
    let petals=i.paint.w>2.5 && i.paint.w<7.5;
    let cord=select(29.,12.,petals);
    let striae=cos(cord*i.paint.x+3.1*i.paint.y);
    let spots=cos(46.*i.paint.y-i.paint.x*13.7);
    let wax=.064*striae*detail+.119*edge+.19*vein;
    let patina=select(.041,.11,petals)*spots*detail;
    let root=select(mix(.42,1.,smoothstep(.0,.74,i.paint.z)),.95,i.paint.w>8.5);
    var ink=i.ink*(1.+wax+patina)*root;
    let gradX=dpdx(i.paint.xy);
    let gradY=dpdy(i.paint.xy);
    if detail>.03 && dot(i.local,i.local)<225. {
       if i.paint.w<.5 {
          // Pick one blade of the Poly Haven grass_medium_01 scan.
          // Use its green channel for narrow longitudinal fibres,
          // retaining the plant's own rolled silhouette and pigment.
          let rate=vec2<f32>(.0084,-.352);
          let uv=vec2<f32>(.761,.549)+rate*i.paint.xy;
          let fiber=textureSampleGrad(strataMaps,strataWrap,uv,43,rate*gradX,rate*gradY);
          ink*=1.+clamp(1.12*(fiber.g-.48),-.23,.29)*fiber.a*detail;
       } else if i.paint.w>9.5 {
          let ring=sky_hash(floor(vec2<f32>(8.,2.)*i.paint.xy));
          ink*=1.+detail*.49*(ring-.5);
       } else if i.paint.w>8.5 {
          // Mottled sporophyte cushions. The coordinates are fixed to
          // the plant so the grain does not move as the camera passes.
          let uv=i.paint.xy;
          let grain=sky_hash(floor(91.*uv));
          let mottling=sky_hash(floor(23.*uv+vec2<f32>(.82*grain)));
          ink=i.ink*(.94+detail*(.54*grain+.44*mottling-.49));
       } else if i.paint.w>7.5 {
          let rate=vec2<f32>(.091,-.272);
          let uv=vec2<f32>(.166,.311)+rate*i.paint.xy;
          let blade=textureSampleGrad(strataMaps,strataWrap,uv,46,rate*gradX,rate*gradY);
          ink*=1.+clamp(1.63*(blade.g-.51),-.29,.33)*blade.a*detail;
       } else if petals {
          let throat=1.-smoothstep(.06,.64,i.paint.y);
          let guides=.5+.5*cos(i.paint.x*18.+1.8*sin(i.paint.y*5.));
          let speck=sky_hash(floor(vec2<f32>(18.,48.)*i.paint.xy));
          ink*=1.+.23*guides*throat*detail;
          ink=mix(ink,vec3<f32>(.33,.042,.011),smoothstep(.81,.95,speck)*throat*detail*.77);
       }
    }
    let shade=shadow(p,n);
    let haze=sky_shadow(p);
    let rain=sea_rain(p.xz);
    let sunny=mix(1.-.62*rain,(1.-.73*haze)*sky_direct(),g.solar.w);
    let sun=mix(vec3<f32>(.32,.48,.86),
                mix(vec3<f32>(1.,.51,.23),vec3<f32>(1.,.98,.86),smoothstep(.14,.61,s.y)),
                smoothstep(.03,.22,lum));
    let diffuse=.39+.61*abs(dot(n,s));
    let back=pow(max(.0,dot(v,-s)),3.);
    let rim=pow(1.-clamp(abs(dot(n,v)),0.,1.),2.);
    let fill=mix(vec3<f32>(.23,.29,.37),vec3<f32>(.35,.46,.56),max(leafNormal.y,0.));
    let amb=fill*mix(vec3<f32>(.19,.32,.61),vec3<f32>(1.),smoothstep(.03,.28,lum));
    let direct=(.07+.93*shade)*sunny*(.12+.88*lum);
    let transmission=(.11+.59*back+.12*rim)*smoothstep(.06,.89,i.paint.z);
    var lit=ink*(amb+sun*direct*(diffuse+transmission));
    lit+=ink*vec3<f32>(.26,.31,.17)*(.08+.62*transmission)*lum;
    let gloss=pow(max(0.,dot(n,normalize(s+v+vec3<f32>(.0001)))),32.);
    lit+=sun*(.024+.091*rain)*gloss*direct;
    lit+=ink*sky_flash();
    lit+=hearth_bounce(p,n,v,ink,true);
    return vec4<f32>(water_fog(lit,p),1.);
}
