// Animated bind poses for the land residents. Terrain supplies the contact
// grade. Each individual has a separate stride, head target and reaction.
@group(1) @binding(0) var sunmap:texture_depth_2d;
@group(1) @binding(1) var compareSun:sampler_comparison;

struct AnimalVertex {
 @location(0) pos:vec3<f32>, @location(1) normal:vec3<f32>, @location(2) color:vec3<f32>,
 @location(3) joint:vec2<f32>, @location(4) bind:vec4<f32>,
 @location(5) site:vec4<f32>, @location(6) heading:vec4<f32>, @location(7) gait:vec4<f32>, @location(8) motion:vec4<f32>,
 @location(9) terrain:vec4<f32>,
};
struct Coat {
 @builtin(position) clip:vec4<f32>, @location(0) p:vec3<f32>, @location(1) n:vec3<f32>,
 @location(2) pigment:vec3<f32>, @location(3) skin:vec3<f32>, @location(4) detail:vec4<f32>,
 @location(5) plate:vec4<f32>,
};
fn swing(v:vec2<f32>,a:f32)->vec2<f32>{
 let s=sin(a); let c=cos(a);
 return vec2<f32>(v.x*c-v.y*s,v.x*s+v.y*c);
}
fn pitch_animal(v:vec3<f32>,a:f32)->vec3<f32>{return vec3<f32>(swing(v.xy,a),v.z);}
fn turn_animal(v:vec3<f32>,a:f32)->vec3<f32>{
 let flat_dir=swing(v.xz,a);
 return vec3<f32>(flat_dir.x,v.y,flat_dir.y);
}
// A positive cross-slope raises +Z. Both the hoof plane and its contact
// shadow follow the same support plane under the animal.
fn world_vector(v:vec3<f32>,heading:vec4<f32>,roll:f32)->vec3<f32>{
 let leveled=vec3<f32>(v.x,swing(v.yz,-roll));
 let t=pitch_animal(leveled,heading.z);
 return vec3<f32>(heading.x*t.x-heading.y*t.z,t.y,heading.y*t.x+heading.x*t.z);
}
fn along_bone(point:vec2<f32>,old:vec2<f32>,next:vec2<f32>)->vec2<f32>{
 let t=dot(point,old);
 let s=old.x*point.y-old.y*point.x;
 return (next*t+vec2<f32>(-next.y,next.x)*s)/max(.0000001,dot(old,old));
}

// Each pair encodes the left and right terrain correction in millimetres.
fn contact_pair(packed:f32)->vec2<f32> {
 let right=floor(packed/1024.);
 let left=packed-right*1024.;
 return (vec2<f32>(left,right)-512.)*.00025;
}
fn step_length(species:f32,pace:f32)->f32 {
 let lengths=array<vec2<f32>,8>(vec2<f32>(.87,2.14),vec2<f32>(.78,1.92),
   vec2<f32>(.52,1.49),vec2<f32>(.36,1.24),vec2<f32>(.36,1.26),
   vec2<f32>(.64,1.68),vec2<f32>(.155,.295),vec2<f32>(.21,.66));
 let limits=lengths[u32(species)];
 return mix(limits.x,limits.y,pace);
}
fn orbital_height(species:f32)->f32 {
 let heights=array<f32,8>(1.51,1.359,.8934,.5,.31,1.10985,.23,.423);
 return heights[u32(species)];
}
@vertex fn vs_animal(v:AnimalVertex)->Coat{
 let species=v.heading.w;
 let part=v.joint.x;
 let phase=v.gait.x;
 let pace=clamp(v.gait.y,0.,1.);
 let crouch=max(0.,-v.terrain.y);
 let social=max(0.,v.terrain.y);
 let alarm=clamp(v.gait.w,0.,1.);
 let forage=clamp(v.gait.z,0.,1.)*(1.-.87*alarm)*(1.-max(crouch,social));
 let seed=v.motion.x;
 let t=g.eye.w;
 let clock=t+seed*2.7;
 let deer=species<2.5 || species==5.;
 let fox=species==3.;
 let hare=species==4.;
 let tortoise=species==6.;
 let pheasant=species==7.;
 let scaleY=select(select(.16,.34,fox),select(.91,.56,species==2.),deer);
 let inhale=sin(clock*(2.17+seed*.14));
 let running=smoothstep(.28,.82,pace);
 let moving=smoothstep(.004,.17,pace);
 let lift_body=sin(phase*2.-1.1)*.017+cos(phase)*.052*running;
 let bob=scaleY*(.005*inhale+moving*lift_body-crouch*.245);
 let aft=contact_pair(v.terrain.z);
 let fore=contact_pair(v.terrain.w);
 var p=v.pos;
 var n=v.normal;
 if part>=10.{
    let front=part>=13.;
    let hip=v.bind.xy;
    let knee=v.bind.zw;
    let foot=vec2<f32>(hip.x,hip.y*.105);
    let upper=knee-hip;
    let lower=foot-knee;
    let leg=part-select(10.,13.,front);
    // Time the stance portion from distance travelled. During swing the hip
    // catches up, then the toe reaches forward for the next footfall.
    let stagger=select(0.,mix(.50,.12,running),p.z>0.);
    let offset=select(0.,mix(.31,.48,running),front);
    let pair=select(stagger+offset,select(.82,.36,front)+.053*stagger,hare);
    let cycle=fract(phase*.159154943+pair+.19);
    let planted=mix(.63,.283,pace);
    let tleg=clamp((cycle-planted)/(1.-planted),0.,1.);
    let lift=sin(tleg*3.14159265);
    let dx=step_length(species,pace)*(.5*planted-cycle+smoothstep(0.,1.,tleg));
    let pads=select(aft,fore,front);
    let settle=select(.004,.011+.019*abs(v.heading.z),deer);
    let pad=select(pads.x,pads.y,p.z>0.)-settle;
    let recoil=hip.y*(.129+.186*pace)*lift*lift;
    let tuck=smoothstep(.04,.32,v.motion.y)*select(0.,1.,pheasant);
    let shift=vec2<f32>(moving*dx-hip.y*.51*tuck,moving*recoil+pad+hip.y*.41*tuck);
    let ankle=foot+shift;
    let shoulder=hip+vec2<f32>(hip.y*.047*sin(6.283185*cycle)*moving,bob);
    let delta=ankle-shoulder;
    let dist=max(length(delta),.001);
    let shaft=delta/dist;
    let inner=(dot(upper,upper)-dot(lower,lower)+dist*dist)*.5/dist;
    let lateral=sign(upper.x)*sqrt(max(.000002,dot(upper,upper)-inner*inner));
    let joint=shoulder+shaft*inner+vec2<f32>(-shaft.y,shaft.x)*lateral;
    if leg<.5 {
        let a=along_bone(v.pos.xy-hip,upper,joint-shoulder);
        n=normalize(vec3<f32>(along_bone(n.xy,upper,joint-shoulder),n.z));
        p=vec3<f32>(shoulder+a,p.z);
    }else if leg<1.5 {
        let a=along_bone(v.pos.xy-knee,lower,ankle-joint);
        n=normalize(vec3<f32>(along_bone(n.xy,lower,ankle-joint),n.z));
        p=vec3<f32>(joint+a,p.z);
    }else{
        let toe=-.57*lift*moving*cos(tleg*3.14159);
        p=vec3<f32>(ankle+swing(p.xy-foot,toe),p.z);
        n=pitch_animal(n,toe);
    }
 }else if part<8.5{
    if part==1. || part==2. || part==3. || part==6. || part==7. {
        if part==7. {
            let period=3.82+seed*.27;
            let blink=1.-smoothstep(.014,.11,abs(fract(clock/period)-.5)*period);
            p.y=mix(p.y,orbital_height(species),blink*.94);
        }
        let shoulder=vec3<f32>(v.bind.xy,0.);
        let atlas=vec3<f32>(v.bind.zw,0.);
        let q=atlas-shoulder;
        let h=dot(p-shoulder,q)/max(.0001,dot(q,q));
        let attached=select(1.,smoothstep(-.23,.32,h),part==1.);
        let nibble=sin(9.2*clock)*forage;
        let tilt=select(select(select(-.94,-.68,tortoise),-1.33,pheasant),-1.54,deer);
        let greet=select(-.30+.09*sin(clock*5.),.16,species==2.)*social;
        let peck=select(0.,.41*forage*pow(max(0.,cos(clock*10.)),3.),pheasant);
        let nod=tilt*forage+.086*alarm+.024*sin(clock*3.24)+.036*nibble+.052*sin(phase*2.)*pace
            +greet+peck-.39*crouch-.12*running;
        let look=clamp(v.motion.z+.063*sin(clock*1.71)-.055*cos(.65*clock),-.87,.87);
        let gaze=smoothstep(.38,.99,h);
        let swivel=select(1.,gaze,part==1.);
        if part==3. {
            let flick=pow(max(0.,cos(2.3*clock+sign(p.z)*1.95)),15.);
            let hinge=atlas+vec3<f32>(0.,select(.055,.115,deer),0.);
            let amount=.28*flick+select(.09,.42,hare)*pace+.38*crouch;
            p=hinge+turn_animal(p-hinge,sign(p.z)*(.19*flick+.07*alarm));
            p=hinge+pitch_animal(p-hinge,amount);
            n=pitch_animal(n,amount);
        }
        if part==6. {p.y-=.006*forage*(1.+nibble);}
        let pivot=.66*swivel*look;
        let accent=swivel*(.027*sin(clock*2.5)+.034*nibble-.074*forage);
        p=atlas+turn_animal(pitch_animal(p-atlas,accent),pivot);
        n=turn_animal(pitch_animal(n,accent),pivot);
        p=shoulder+turn_animal(pitch_animal(p-shoulder,nod*attached),.34*look*attached);
        n=turn_animal(pitch_animal(n,nod*attached),.34*look*attached);
        if tortoise{p.x-=alarm*.093*attached;}
    }else if part==4. {
        let root=vec3<f32>(v.bind.xy,0.);
        let u=clamp(length(p-root)/max(.01,v.bind.z),0.,1.);
        let twitch=pow(max(cos(2.21*clock),0.),4.);
        let flag=select(-.17*alarm,-1.48*alarm,deer);
        let tilt=u*(flag-.18*twitch+.095*sin(phase-u)*pace);
        let curl=u*((.085+pace*.18)*sin(phase-u*1.7)+.17*sin(4.*clock+u*2.));
        p=root+turn_animal(pitch_animal(p-root,tilt),curl);
        n=turn_animal(pitch_animal(n,tilt),curl);
    }else if part==5.{
        let open=smoothstep(.012,.28,v.motion.y);
        let base=vec3<f32>(.096,.249,sign(p.z)*.066);
        let angle=-sign(p.z)*open*1.56;
        let beat=open*.91*cos(clock*41.+.6);
        let wing=turn_animal(p-base,angle);
        p=base+vec3<f32>(wing.x,swing(wing.yz,-beat*sign(p.z)));
        let nw=turn_animal(n,angle);
        n=vec3<f32>(nw.x,swing(nw.yz,-beat*sign(p.z)));
    }
    if part==0. {
        let section=clamp(p.x/scaleY,-1.,1.);
        let flex=running*.044*(.72-section*section)*sin(phase+.7);
        p.y+=scaleY*flex;
        p.z*=1.+.026*inhale+.016*sin(phase)*moving;
    }
    p.y+=bob;
 }
 if part==9. {
    // One receiver grid per animal. Taking the union of soft silhouettes
    // avoids stacking the opacity of hair, body and limbs on a slope.
    let up=world_vector(vec3<f32>(0.,1.,0.),v.heading,v.terrain.x);
    let side=world_vector(vec3<f32>(0.,0.,1.),v.heading,v.terrain.x);
    let forward=world_vector(vec3<f32>(1.,0.,0.),v.heading,v.terrain.x);
    let light=max(0.,dot(g.sun.xyz,up));
    let ray=vec2<f32>(dot(g.sun.xyz,forward),dot(g.sun.xyz,side))/max(.72,light);
    let local=p.xz;
    let pair=mix(aft,fore,clamp(.5+local.x/scaleY,.0,1.));
    let correction=mix(pair.x,pair.y,clamp(.5+2.5*local.y/scaleY,.0,1.));
    let position=v.site.xyz+(forward*local.x+side*local.y+up*correction)*v.site.w+up*.026;
    let controls=vec3<f32>(forage,v.motion.z,v.motion.y);
    return Coat(g.vp*vec4<f32>(position,1.),position-g.eye.xyz,up,controls,vec3<f32>(local,light),vec4<f32>(8.,species,ray),vec4<f32>(0.));
 }
 // Weight tracks above the feet on inclines. Keep the hoof positions
 // fixed while shifting the shoulder girdle back toward the hill.
 let weight=smoothstep(.02,.83,p.y/scaleY);
 let level=clamp(v.heading.z,-.56,.56);
 p.x+=weight*scaleY*level*.54;
 p.y-=weight*level*(p.x-scaleY*.03)*.285;
 p.z+=weight*scaleY*v.terrain.x*.54;
 let position=v.site.xyz+world_vector(p,v.heading,v.terrain.x)*v.site.w+vec3<f32>(0.,v.motion.y,0.);
 let norm=world_vector(n,v.heading,v.terrain.x);
 return Coat(g.vp*vec4<f32>(position,1.),position-g.eye.xyz,norm,v.color,v.pos,vec4<f32>(v.joint.y,species,v.motion.w,seed),v.bind);
}

fn soft_segment(p:vec2<f32>,a:vec2<f32>,b:vec2<f32>,width:f32,blur:f32)->f32 {
  let along=b-a;
  let t=clamp(dot(p-a,along)/max(.000001,dot(along,along)),0.,1.);
  return 1.-smoothstep(width-blur,width+blur,length(p-a-t*along));
}

fn wildlife_shade(i:Coat,kind:u32)->f32 {
  // Axial length, body radius, centre height and neck reach.
  let bodies=array<vec4<f32>,8>(
    vec4<f32>(.404,.211,.85,.81),vec4<f32>(.366,.196,.765,.73),
    vec4<f32>(.229,.119,.50,.452),vec4<f32>(.226,.106,.31,.44),
    vec4<f32>(.125,.091,.17,.18),vec4<f32>(.319,.174,.625,.61),
    vec4<f32>(.134,.237,.16,.406),vec4<f32>(.143,.083,.216,.181));
  let head=array<f32,8>(1.46,1.31,.89,.46,.292,1.064,.209,.402);
  let data=bodies[kind];
  let ray=i.detail.zw;
  let local=i.skin.xy;
  let lift=i.pigment.z;
  let centre=data.z+lift;
  let a=vec2<f32>(-data.x,0.);
  let b=vec2<f32>(data.x,0.);
  let reach=mix(data.w,data.w*1.15,i.pigment.x);
  let muzzle=b+swing(vec2<f32>(reach-data.x,0.),i.pigment.y)-ray*(mix(head[kind],data.y,i.pigment.x)+lift);
  let shade=soft_segment(local,a-centre*ray,b-centre*ray,data.y,data.y*.95);
  let neck=soft_segment(local,b-centre*ray,muzzle,data.y*.63,data.y*.83);
  let brush=select(.26,1.,kind==3u||kind==7u);
  let tail=soft_segment(local,a-centre*ray,a-vec2<f32>(brush*data.x*2.17,0.)-.77*centre*ray,data.y*.65,data.y*.66);
  let spread=clamp(1.-length(local)/(data.x*3.6+data.z),0.,1.);
  let contact=soft_segment(local,a,b,data.y*.80,data.y*1.15);
  let direct=smoothstep(.09,.69,i.skin.z)*sky_direct()*g.sun.w;
  let shade_near=contact*exp(-4.1*lift)*.51;
  let shadow=max(shade,max(neck,tail))*.44*direct*smoothstep(.03,.54,spread);
  return shade_near+shadow*(1.-shade_near);
}

fn body_shadow(p:vec3<f32>,n:vec3<f32>)->f32{
 let clip=g.light*vec4<f32>(p+n*.022,1.);
 let uv=clip.xy*vec2<f32>(.5,-.5)+.5;
 let edge=max(max(abs(clip.x),abs(clip.y)),abs(2.*clip.z-1.));
 let bias=.000081+.00023*(1.-abs(dot(n,g.sun.xyz)));
 let a=textureSampleCompareLevel(sunmap,compareSun,uv,clip.z-bias);
 let b=textureSampleCompareLevel(sunmap,compareSun,uv+vec2<f32>(.00017,.00012),clip.z-bias);
 let c=textureSampleCompareLevel(sunmap,compareSun,uv+vec2<f32>(-.00018,.00017),clip.z-bias);
 return mix((a+b+c)/3.,1.,smoothstep(.90,.995,edge));
}
@fragment fn fs_shade(i:Coat)->@location(0) vec4<f32>{
 let opacity=wildlife_shade(i,u32(round(i.detail.y)));
 return vec4<f32>(.005,.009,.013,opacity);
}
@fragment fn fs_animal(i:Coat)->@location(0) vec4<f32>{
 let surface=round(i.detail.x);
 let species=round(i.detail.y);
 let seed=i.detail.w;
 let sun=g.sun.xyz;
 let p=i.p+g.eye.xyz;
 let v=normalize(-i.p);
 let n=normalize(i.n);
 let local=i.skin;
 let px=max(length(dpdx(local)),length(dpdy(local)));

 let day=clamp(g.sun.w,0.,1.);
 let shadow=body_shadow(p,n);
 let dry=1.-sea_rain(p.xz);
 let weather=(1.-.59*sky_shadow(p))*(.73+.27*dry);

 let rim=pow(max(0.,1.-abs(dot(n,v))),2.);
 let glossDir=normalize(v+sun);
 let glint=sky_direct()*shadow*weather;
 // Keep signed depth. Mirroring it into a single XY projection created a
 // conspicuous V down the face and nested contours across the shins.
 let plane=vec2<f32>(local.x+.41*local.z,local.y-.56*local.z);
 let crossPlane=vec2<f32>(local.z-.32*local.x,local.y+.67*local.x);
 let grain=.53*sky_noise(plane*18.+seed)+.47*sky_noise(crossPlane*21.-seed);
 let fine=1.-smoothstep(.0019,.009,px);
 let middle=1.-smoothstep(.016,.083,px);
 var ink=pow(max(i.pigment,vec3<f32>(0.)),vec3<f32>(2.13));
 var gloss=.045;
 var sharp=23.;
 var fuzz=.052*rim;
 var sparkle=vec3<f32>(0.);
 var relief=0.;
 let filament=1.-smoothstep(.00072,.0035,px);
 let edge_width=fwidth(i.plate.z);
 let variety=i.detail.z-.5;
 if surface==0. || surface==1. || surface==10.{
    // Follow growth down the neck and haunch, then sweep toward the
    // tail. Working in bind space avoids crawling when the coat bends.
    let side=abs(local.z);
    let h=array<f32,8>(1.,.9,.59,.345,.18,.735,.23,.34)[u32(species)];
    let scale=local/h;
    let neck=smoothstep(.27,.63,scale.x)*smoothstep(.85,1.32,scale.y);
    let leg=1.-smoothstep(.34,.80,scale.y);
    // Blend two fields, never rotate the coordinates by a changing angle.
    // Rotating an entire point stretched fibers across the face and legs.
    let flankFlow=vec2<f32>(local.x+.19*local.y,local.y-.23*local.x+.39*local.z);
    let upright=vec2<f32>(local.y-.21*local.x,local.z+.63*local.x);
    let upright2=vec2<f32>(local.y+.24*local.z,.45*local.z-local.x);
    let shortCoat=max(leg,neck);
    let flow=select(flankFlow,upright,shortCoat>.5);
    let roan=.53*sky_noise(plane*vec2<f32>(12.,18.)+seed+.46*grain)
            +.47*sky_noise(crossPlane*vec2<f32>(18.,12.)-seed+.51*grain);
    let dryWarp=grain*1.8+roan;
    let pile=.57*sky_noise(upright*vec2<f32>(48.,157.)+dryWarp)
             +.43*sky_noise(upright2*vec2<f32>(83.,136.)-dryWarp);
    let tufts=mix(sky_noise(flankFlow*vec2<f32>(39.,155.)+dryWarp),pile,shortCoat);
    let hair=mix(sky_noise(flankFlow*vec2<f32>(107.,501.)+tufts*1.37),
                 sky_noise(upright*vec2<f32>(143.,411.)+tufts*1.08),shortCoat);
    let streak=mix(sky_noise(flankFlow*vec2<f32>(67.,283.)+tufts*.72),
                   sky_noise(upright2*vec2<f32>(95.,312.)+tufts*.71),shortCoat);
    let fleck=sky_hash(floor(flow*vec2<f32>(178.,765.)+hair*2.2));
    let dorsal=smoothstep(.84,1.14,scale.y)*(1.-neck);
    let texture_weight=select(1.,.52,surface==1.);
    let bands=(roan-.5)*.31+(grain-.5)*.22;
    let strands=((tufts-.5)*.51+filament*((hair-.5)*.46+(streak-.5)*.34+(fleck-.5)*.14))*select(1.,.57,species==4.);
    let rosettes=smoothstep(.35,.75,tufts*.6+roan*.4);
    relief=(1.-.42*shortCoat)*(.0013*fine*(tufts-.5)+.00053*filament*(hair+streak-1.));
    // The outer coat catches the sky along individual locks under grazing light.
    let hairs=smoothstep(.56,.85,hair*.43+streak*.57)*filament;
    fuzz+=rim*(.13*hairs+.096*rosettes*fine)*texture_weight;
    ink*=1.+.18*(rosettes-.5)*fine;
    ink*=max(.42,1.+texture_weight*(middle*bands+fine*strands));
    ink*=vec3<f32>(1.+.29*variety,1.+.32*variety,1.+.43*variety);
    let hoof=1.-smoothstep(.15,.42,scale.y);
    let dapple=smoothstep(.57,.87,hair*.52+streak*.48)*filament;
    if species<2.5||species==5. {
       let ridge=smoothstep(.07,.16,side/h);
       let strap=dorsal*(1.-ridge)*(.61+.26*roan);
       let dark=vec3<f32>(.43,.38,.37);
       ink*=mix(vec3<f32>(1.),dark,strap);
       let bib=smoothstep(.13,.37,scale.x)*(1.-smoothstep(.43,.65,scale.x));
       ink*=1.-.38*bib*(1.-leg)*select(1.,.37,species==1.||species==2.);
       let face=smoothstep(.70,.92,scale.x)*(1.-smoothstep(.94,1.03,scale.x));
       ink*=1.-.44*face*(1.-smoothstep(.031,.083,side/h))*(1.-smoothstep(1.46,1.6,scale.y));
       let flank=1.-smoothstep(.15,.55,abs(scale.x+.14));
       ink*=1.-.26*leg*(1.-flank)-.35*hoof;
       let winter=select(.034,.072,species==5.);
       ink+=vec3<f32>(1.,.86,.69)*winter*dapple*(.48+dorsal);
       if species==5. {
          let stockings=1.-smoothstep(.28,.57,scale.y+grain*.12);
          let mask=smoothstep(.71,.93,scale.x)*(1.-smoothstep(1.59,1.72,scale.y));
          ink*=1.-.38*max(stockings,mask)*texture_weight;
          ink+=vec3<f32>(.046,.043,.035)*roan*middle*flank;
       }
    }
    if surface==10.{
        let uv=local.xy*vec2<f32>(19.,26.)+seed*1.33+grain*.21;
        let cell=floor(uv);
        let tooth=sky_hash(cell+seed);
        let mark=length(fract(uv)-.5-.43*vec2<f32>(tooth-.5,sky_hash(cell+.92)-.5));
        let spot=(1.-smoothstep(.134,.26,mark))*smoothstep(.415,.54,local.y)*middle*smoothstep(.26,.49,tooth);
        ink=mix(ink,vec3<f32>(.93,.76,.51),spot);
    }
    if species==3.{
        let mantle=smoothstep(.72,1.18,scale.y)*smoothstep(-1.63,-.7,scale.x)*(1.-smoothstep(.68,1.02,scale.x));
        ink*=1.-mantle*(.49-.28*roan);
        ink+=vec3<f32>(.14,.112,.08)*mantle*dapple;
        let socks=1.-smoothstep(.37,.78,scale.y+roan*.18);
        ink*=1.-.51*socks;
        ink+=vec3<f32>(.013,.009,.006)*leg*(1.-hoof);
    }
    if species==4.{
        let brindle=sky_noise(flow*vec2<f32>(69.,97.)+grain*2.8);
        ink*=1.+middle*(brindle-.55)*.58;
        ink=mix(ink,vec3<f32>(.056,.039,.021),smoothstep(.63,.93,brindle)*middle*texture_weight*.53);
        ink+=dapple*vec3<f32>(.068,.053,.04);
    }
    fuzz=texture_weight*rim*(.063+.068*dorsal);
    gloss=.015+.02*(1.-dry);
    sharp=12.;
 }else if surface==2. || surface==9. {
    let stria=sky_noise(plane*vec2<f32>(107.,18.)+grain*1.7);
    ink*=1.+fine*.41*(stria-.5);
    relief=(stria-.5)*.0013*fine;
    sharp=42.; gloss=.067;
 }else if surface==3.{
    gloss=.65; sharp=147.; fuzz=0.;
    sparkle+=vec3<f32>(.16,.19,.23)*rim*.47;
 }else if surface==4.{
    sparkle=ink*1.47;
 }else if surface==5.{
    let uv=(local.xz+local.y*vec2<f32>(.72,.38))*64.;
    let warp=sky_noise(uv*.84);
    let scute=sky_noise(uv*.48+grain*.6);
    let seams=smoothstep(.54,.84,scute);
    let etch=sin(42.*scute+warp*6.);
    let stress=1.-smoothstep(.0,.117,abs(warp-.49));
    ink*=1.+middle*.64*(grain-.5)+fine*((seams-.28)*.43+.14*etch-.29*stress);
    if i.plate.w>.95 && species==6. {
       let r=i.plate.z;
       let fade=(1.-smoothstep(.022,.088,edge_width))*smoothstep(.07,.24,r);
       let rayAngle=atan2(i.plate.y,i.plate.x+.0001);
       let rays=pow(.5+.5*cos(rayAngle*9.+grain*2.1+seed),5.);
       let line=cos(r*66.+2.*warp+.46*sin(rayAngle*3.));
       let groove=smoothstep(.42,.95,line)*fade;
       ink=mix(ink,vec3<f32>(.72,.42,.13),rays*fade*.31*(1.-r));
       ink*=1.-.42*groove;
       relief=.0006*fade*(warp-.5)-.00062*groove;
    }
    sharp=38.; gloss=.11;
 }else if surface==6. || surface==7.{
    let barbs=vec2<f32>(local.x*.53+abs(local.z),local.y);
    let barb=sin((barbs.y*368.+barbs.x*116.)+grain*2.);
    let arcs=cos(barbs.x*124.);
    let scallop=barbs.y*146.+arcs*1.9+.67*grain;
    let edge=smoothstep(.38,.91,cos(scallop));
    let trim=smoothstep(.68,.95,cos(scallop+1.19));
    ink*=1.+fine*barb*.19-edge*.62*middle;
    ink+=vec3<f32>(.127,.084,.04)*trim*middle;
    relief=(.00044*barb-.00095*edge)*fine;
    let band=smoothstep(.44,.85,cos(local.x*131.+local.z*17.));
    ink*=1.-.42*band*middle*(1.-smoothstep(-.28,-.15,local.x));
    if surface==7. {
       ink+=vec3<f32>(.004,.064,.102)*(.45+.45*cos(dot(v,n)*9.+.6));
       gloss=.16;
    }
 }
 // Recover tangent-space slopes from the animated surface in metres.
 // Suppress edge-on gradients, where the projected basis is ill-conditioned.
 let dx=dpdx(i.p);
 let dy=dpdy(i.p);
 let r1=cross(dy,n);
 let r2=cross(n,dx);
 let det=dot(r1,dx);
 let area=cross(dx,dy);
 let inv=det/max(det*det+.07*dot(area,area),1.e-15);
 let slope=inv*(r1*dpdx(relief)+r2*dpdy(relief));
 let bumped=normalize(n-slope*inverseSqrt(1.+dot(slope,slope)*4.));
 let diffuse=max(0.,.14+.86*dot(bumped,sun));
 let facing=clamp(dot(glossDir,bumped),0.,1.);
 let skylight=mix(vec3<f32>(.113,.134,.241),vec3<f32>(.64,.71,.78),day);
 let bounce=mix(vec3<f32>(.077,.081,.107),vec3<f32>(.292,.247,.214),day);
 let ambient=mix(bounce,skylight,smoothstep(-.86,1.,n.y))*(.79+.21*weather);
 let sunColor=mix(vec3<f32>(.27,.36,.76),vec3<f32>(1.33,1.15,.929),day);
 let key=sunColor*glint;
 let diffuseTerm=ambient+key*diffuse;
 let specular=pow(facing,sharp)*gloss*key;
 let rimLight=fuzz*(.23+max(0.,dot(-v,sun))*.77)*(.17+.83*day);
 let sunward=mix(vec3<f32>(.61,.84,1.),vec3<f32>(1.,.88,.54),day);
 let heights=array<f32,8>(1.,.9,.59,.345,.18,.735,.23,.34);
 let foot_ao=mix(.52,1.,smoothstep(.0,.39,local.y/heights[u32(species)]));
 let wrap=1.-.16*max(-n.y,0.);
 let result=ink*(diffuseTerm+.92*sky_flash())*foot_ao*wrap+sparkle+specular+sunward*rimLight;
 return vec4<f32>(water_fog(result,p),1.);
}
