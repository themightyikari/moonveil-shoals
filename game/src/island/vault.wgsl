// Shoulder, spine and tail movements are evaluated before turning into
// the local flight tangent. Each pivot is placed in clear space on the CPU.
fn cave_motion(v:Model,world:vec3<f32>)->Surface {
 let mat=v.data.x;
 var p=world;
 var n=v.normal;
 let o=v.motion.xyz;
 let t=g.eye.w;
 if mat<93.5 {
    let moth=mat==90.;
    let bat=mat==91.;
    let shoal=mat==92.;
    let phase=v.motion.w;
    let speed=select(select(.61,1.34,shoal),select(2.13,1.54,bat),moth||bat);
    let size=select(select(.78,.71,shoal),select(.33,1.02,bat),moth||bat);
    let near=1.-smoothstep(.5,3.7,distance(g.eye.xyz,o));
    let swim=t*speed+phase;
    let moment=swim+select(.26,.16,shoal)*sin(2.*swim)+near*.83;
    let burst=pow(.5+.5*cos(swim*2.),3.);
    let dy=sin(moment*2.+phase);
    let u=cos(moment);
    let h=sin(moment);
    let direction=normalize(vec2<f32>(u,.69*cos(2.*moment)));
    let x=vec3<f32>(direction.y,0.,-direction.x);
    let z=vec3<f32>(direction.x,0.,direction.y);
    var local=world-o;
    if shoal{
       local.x+=sin(swim*13.+local.z*24.+phase)*max(0.,.016-local.z)*(.18+.24*burst);
    }else{
       let pace=select(select(3.6,17.,bat),36.,moth);
       let range=select(select(.53,.96,bat),1.19,moth);
       let theta=(.12+sin(t*pace+phase-local.z*3.-abs(local.x)*1.7)*range)*select(1.,.91+.32*near,bat);
       let lift=smoothstep(.04,.42,abs(local.x)/select(select(.46,.24,bat),.081,moth));
       let bend=theta*lift*sign(local.x)-.29*dy;
       let xy=spin(local.xy,bend);
       local=vec3<f32>(xy,local.z);
       n=vec3<f32>(spin(n.xy,bend),n.z);
       if mat==93. { local.x+=max(-local.z-.22,0.)*.33*sin(t*4.+phase+local.z*4.); }
    }
    let rise=select(.23,.39,bat);
    let at=o+size*vec3<f32>(h,rise*dy+.14*near,.345*sin(2.*moment));
    p=at+x*local.x+vec3<f32>(0.,1.,0.)*local.y+z*local.z;
    n=x*n.x+vec3<f32>(0.,1.,0.)*n.y+z*n.z;
 }else if mat==96. && v.motion.w== -5. {
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,-5.,v.motion.xyz);
 }else if mat==98. && v.motion.w< -1. {
    // Unfold the cap in a disk. xy follows each radial pleat and z
    // runs up the underside, around the rim and into the central pit.
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,v.motion.w,v.motion.xyz);
 }else if mat==94. || (mat==98. && v.motion.w>0.) {
    let f=v.motion.w;
    let sway=sin(t*1.18+o.x*.59+o.z*.33-f*.7);
    p+=f*f*select(.028,.084,o.y<0.)*vec3<f32>(sway,.21*sway,cos(t*.8+o.z+f*.44));
 }
 // Broad blades carry a signed lateral coordinate and a stem-to-tip
 // coordinate. Project the veins in that frame as the leaf flexes.
 if mat==94. && v.data.y>1.1 {
    let uv=vec3<f32>((v.data.y-1.6)*2.5,v.motion.w,0.);
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,vec2<f32>(mat,.51+.48*uv.y),-4.,uv);
 }
 return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,0.,world);
}
fn vaultLight(p:vec3<f32>,n:vec3<f32>,v:vec3<f32>,ink:vec3<f32>,lit:vec3<f32>,mat:f32,grain:f32)->vec3<f32>{
 var color=lit;
 let rim=pow(1.-clamp(abs(dot(n,v)),0.,1.),2.);
 let t=g.eye.w;
 if mat>=90. && mat<=98. {
    let pigment=ink*ink;
    if mat==90. {color+=pigment*(.81+.65*rim);}
    if mat==91. {color+=ink*(.12+.23*rim);}
    if mat==92. {color+=pigment*(.52+.64*rim)+vec3<f32>(.015,.093,.124);}
    if mat==93. {color+=pigment*(.57+.67*rim)+vec3<f32>(.04,.22,.36)*rim;}
    if mat==94. {color+=pigment*(.09+.09*rim);}
    if mat==95. {
       let shift=cos(5.4*rim+grain+vec3<f32>(0.,1.9,4.2));
       let sheen=vec3<f32>(.84,.85,.99)+.23*shift;
       let core=pow(clamp(1.-rim,0.,1.),2.);
       color+=pigment*sheen*(.68+core*(1.63+.53*sin(t*1.6+p.x+p.z)));
       color+=vec3<f32>(.44,.72,.84)*rim*rim*.58;
    }
    if mat==96. {color*=.78+.48*grain;}
    if mat==98. {color+=pigment*(.19+.19*grain+.21*rim);}
 }
 let loc=g.limestone[0];
 if g.limestone[1].z==0.||p.y>11.8||p.y< -13.{return color;}
 let a=p.xz-loc.xy;
 let u=dot(a,loc.zw);
 let b=dot(a,vec2<f32>(-loc.w,loc.z));
 let phase=g.limestone[1].w;
 // Integrate a soft sun shaft along the visible part of the sightline.
 // Both centres follow the cut-outs in the generated ceiling. The end of
 // the ray is the opaque fragment, so rocks occlude the column naturally.
 if g.eye.y>0.1 && g.eye.y<12.5 && g.lighting.y>.035 {
   let eye=g.eye.xyz;
   let island=eye.xz-loc.xy;
   let obs=vec3<f32>(dot(island,loc.zw),eye.y,dot(island,vec2<f32>(-loc.w,loc.z)));
   let segment=vec3<f32>(u,p.y,b)-obs;
   let outer=obs.x>7.;
   let handed=g.limestone[1].z;
   let portal=vec2<f32>(select(-17.7,select(g.limestone[1].x,g.limestone[1].y,handed>0.)-1.4,outer),-20.7*handed);
   let tilt=vec2<f32>(.24*handed,.094);
   let ray0=obs.xz-portal+tilt*(obs.y-10.);
   let dir=segment.xz+tilt*segment.y;
   let closest=clamp(-dot(ray0,dir)/max(.001,dot(dir,dir)),0.,1.);
   let beamOffset=ray0+dir*closest;
   let focus=obs+segment*closest;
   let altitude=smoothstep(.2,3.5,focus.y)*(1.-smoothstep(9.8,12.5,focus.y));
   let field=exp(-.25*dot(beamOffset,beamOffset))*altitude;
   let falloff=.86+.1*sin(5.*beamOffset.x+beamOffset.y)+.04*cos(14.*beamOffset.x);
   let fog=field*falloff*g.lighting.y*clamp(g.sun.w,0.,1.)*smoothstep(.1,6.,length(segment));
   color+=vec3<f32>(.155,.171,.138)*fog;
 }
 let bank=abs(b);
 let west=1.-smoothstep(3.5,9.6,abs(u+17.+cos(b*.24+phase)));
 let east=1.-smoothstep(4.,10.1,abs(u-32.));
 let vault=max(west,east)*smoothstep(6.,13.,bank)*(1.-smoothstep(28.,37.,bank))*smoothstep(-.9,1.4,p.y)*(1.-smoothstep(7.,11.8,p.y));
 let longitudinal=(abs(u)-10.)/49.;
 let river=(3.35*sin(longitudinal*5.3+phase)+1.18*sin(longitudinal*10.2+phase*2.))*smoothstep(0.,.23,longitudinal);
 let deep=smoothstep(17.,23.,abs(u))*(1.-smoothstep(46.,55.,abs(u)))*(1.-smoothstep(3.4,6.7,abs(b-river)))*(1.-smoothstep(-3.,-.59,p.y))*smoothstep(-13.,-9.,p.y);
 if vault+deep<.001{return color;}
 let litPillar=pow(.5+.5*cos(b*.61+phase+u*.38),4.);
 let mineral=select(vec3<f32>(1.,.37,.076),vec3<f32>(.13,.74,.53),b>0.);
 let light=select(mineral,vec3<f32>(.36,.74,.39),u<10.);
 let amber=vec3<f32>(1.,.61,.22);
 let spot=exp(-.22*pow(abs(abs(u+17.)-2.53),2.)-.14*pow(abs(bank-15.),2.));
 let warm=light*(.034+.27*litPillar)+amber*spot*.42;
 let diffuse=.45+.55*max(n.y,0.);
 color+=vault*warm*(ink+.071)*diffuse;
 let sea=select(vec3<f32>(.14,.49,.62),vec3<f32>(.25,.134,.69),u<0.);
 let reef=select(vec3<f32>(.84,.32,.25),vec3<f32>(.04,.74,.87),u<0.);
 let shaft=pow(.5+.5*sin(u*.55+phase+.27*b+.24*sin(t*.37)),3.);
 // Ambient water reflects copper gorgonians or pearl colonies.
 let distanceToVent=abs(u)-34.;
 let sector=smoothstep(-7.,7.,distanceToVent);
 let spill=select(mix(vec3<f32>(.42,.68,1.12),vec3<f32>(1.15,.63,.29),sector),
                  mix(vec3<f32>(.26,.32,.71),vec3<f32>(.23,.83,.64),sector),u<0.);
 let abyss=select(.93,.31,u<0.);
 color=mix(color,color*spill*abyss,deep*.91);
 color+=deep*(ink+.052)*(.15*sea+shaft*.52*reef)*(.57+.43*abs(n.y));
 if mat==98. && u<0. {color+=ink*ink*deep*.44;}
 return color;
}

// Local growth lines use cap coordinates instead of screen or world
// position. Derivative fades merge the small gills under oblique views.
fn cave_cap(i:Surface,px:f32)->vec4<f32>{
 let uv=i.rest.xy;
 let t=i.rest.z;
 let r=length(uv);
 let inner=smoothstep(.04,.15,r);
 let sea=i.lum< -2.5;
 let phi=atan2(uv.y,uv.x+.000001);
 let stain=noise(uv*4.61+vec2<f32>(8.7,3.6));
 let cells=noise(uv*16.2+stain*1.3);
 let fine=1.-smoothstep(.006,.043,px);
 let furrow=.051*sin(phi*9.+r*11.)+.052*stain;
 let detail=1.-smoothstep(.003,.041,px/max(r,.08));
 let gills=pow(.5+.5*cos(phi*36.+furrow*10.),3.)*detail;
 let forks=pow(.5+.5*cos(phi*72.+furrow*20.),6.)*smoothstep(.27,.87,r)*detail;
 let channel=smoothstep(.77,.98,r);
 let edge=smoothstep(.87,.99,r);
 let granular=noise(uv*71.+cells);
 let crest=smoothstep(.51,.68,t);
 let ribs=inner*(.69*gills+.31*forks);
 let fleck=smoothstep(.69,.84,granular*.62+cells*.38)*fine;
 let outside=.76+.38*stain+.15*ribs+.43*fleck+.25*(cells-.5)*fine;
 let inside=.53+.78*ribs+.25*cells;
 let paint=i.color*i.color;
 var body=paint*mix(inside,outside,crest);
 var height=.0016*ribs*(1.-crest*.66)+(.0009*granular+.00065*fleck)*fine;
 body=mix(body,vec3<f32>(1.,.83,.59)*(.9+.2*granular),.51*edge+.39*fleck*crest);
 if sea {
   // Mantle folds, breathing aperture and a narrow band of symbionts.
   let pulse=.5+.5*cos(8.*phi+g.eye.w*.97+2.*stain);
   let radial=cos(phi*14.+3.*t+1.1*stain);
   let rim=channel*(.23+.41*pulse+.31*ribs);
   let hole=smoothstep(.62,.93,t);
   let light=mix(vec3<f32>(.17,.94,.89),vec3<f32>(1.,.52,.27),stain);
   body=(paint*(.87+.157*radial+.19*stain+.39*fleck+.23*ribs)+light*rim*.62)*(1.-.73*hole);
   height+=.0017*radial*inner;
 }
 return vec4<f32>(max(body,vec3<f32>(.0003)),height);
}

// Twinned mineral faces with growth zoning. Light catches a handful of
// internal fractures, avoiding the old horizontal white bands on every tip.
fn quartz_skin(p:vec3<f32>,n:vec3<f32>,v:vec3<f32>,base:vec3<f32>,pixel:f32)->vec4<f32>{
 let face=fract(dot(floor(abs(n)*5.),vec3<f32>(.31,.23,.43)));
 let tint=mix(vec3<f32>(.79,.64,1.19),vec3<f32>(.47,1.13,1.26),face);
 let ray=refract(-v,n,.671);
 let q=p+ray*.084;
 let grain=stone_noise(q*vec3<f32>(3.,8.,5.));
 let slip=stone_noise(q*vec3<f32>(15.,2.,15.)+.49*grain);
 let veil=stone_noise(p*43.+grain);
 let seam=abs(slip+.062*veil-.48);
 let crack=(1.-smoothstep(.009,.068,seam))*(1.-smoothstep(.004,.048,pixel));
 let mirror=pow(max(0.,dot(reflect(-v,n),vec3<f32>(.07,.98,.14))),12.);
 let glow=vec3<f32>(.52,.89,1.)*(mirror*.14+crack*(.06+.23*grain));
 let result=base*tint*(.66+.52*slip+.47*grain)+glow;
 return vec4<f32>(result,.0005*veil-.0012*crack);
}

// Generator 11 residents steer in 3D. Position, heading, bank, wing phase
// and swimming effort all come from the same interpolated CPU poses.
@vertex fn vs_cave_animal(v:Model, @location(5) at:vec4<f32>,
                          @location(6) face:vec4<f32>, @location(7) act:vec4<f32>)->Surface{
 let mat=v.data.x;
 var q=v.pos;
 var n=v.normal;
 let pulse=face.w;
 let effort=clamp(act.y,.41,2.4);
 if mat==92. {
    let flex=max(0.,.21-q.z);
    q.x+=sin(pulse+q.z*2.65)*flex*(.101+effort*.089);
    n=vec3<f32>(spin(n.xz,.13*flex*cos(pulse+q.z*2.65)),n.y).xzy;
 } else {
    let ray=mat==93.;
    let bat=mat==91.;
    let spread=abs(q.x);
    let lift=smoothstep(select(.07,.24,ray),select(.66,.93,ray),spread);
    let delay=select(.47,1.38,ray);
    let amp=select(select(1.21,.85,bat),.56,ray)*(.86+.13*effort);
    let stroke=pulse+q.z*delay-spread*select(.79,1.74,ray);
    let bend=(.09+sin(stroke)*amp)*lift*sign(q.x);
    // A delayed twist rolls down the wing. Evaluate it at each position
    // (including the bat's finger bones) so the membrane remains attached.
    let torsion=lift*cos(stroke-.58)*select(select(.19,.14,bat),.105,ray);
    q=vec3<f32>(q.x,spin(q.yz,torsion));
    n=vec3<f32>(n.x,spin(n.yz,torsion));
    q=vec3<f32>(spin(q.xy,bend),q.z);
    n=vec3<f32>(spin(n.xy,bend),n.z);
    if ray{
      q.x+=max(-q.z-.36,0.)*.16*sin(pulse+q.z*1.8);
      q.y+=.042*sin(pulse-.93*q.z);
    }else{
      q.y+=.045*cos(stroke);
    }
 }
 let bank=-act.x*.78;
 q=vec3<f32>(spin(q.xy,bank),q.z);
 n=vec3<f32>(spin(n.xy,bank),n.z);
 let heading=normalize(face.xyz);
 let right=normalize(cross(select(vec3<f32>(0.,1.,0.),vec3<f32>(1.,0.,0.),abs(heading.y)>.997),heading));
 let basis=mat3x3<f32>(right,cross(heading,right),heading);
 let p=at.xyz+basis*(q*at.w);
 // Alarm is 0..1 in the ordinary colony poses. Values outside that
 // interval carry lamp proximity and the defender's call envelope.
 let lamp=clamp(-act.z,0.,1.);
 let warning=clamp(act.z-1.,0.,1.);
 let edge=smoothstep(.17,.92,abs(v.pos.x));
 let color_light=select(vec3<f32>(1.,.54,.20),vec3<f32>(.18,.72,1.),mat>=92.);
 let lit=v.color*(.94+.061*sin(act.w)+.16*clamp(act.z,0.,1.));
 let dye=lit+color_light*(lamp*(.09+.28*edge)+warning*(.025+.27*edge));
 let uv=v.motion.xy;
 return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,basis*n,dye,vec2<f32>(mat,uv.y),select(-1.,uv.x,v.motion.w>.5),v.pos);
}
@fragment fn fs_cave_animal(i:Surface)->@location(0) vec4<f32>{
 let p=i.p+g.eye.xyz;
 let mat=round(i.info.x);
 let v=normalize(-i.p);
 var n=normalize(i.n);
 if dot(n,v)<0.{n=-n;}
 let sun=shadow(p,n)*clamp(g.sun.w,0.,1.);
 let rim=pow(1.-clamp(dot(n,v),0.,1.),2.);
 let q=i.rest;
 let hue=i.color*i.color;
 let span=max(length(dpdx(q)),length(dpdy(q)));
 let resolved=1.-smoothstep(.006,.024,span);
 var lit=hue*(.34+.23*max(0.,n.y)+sun*.42+rim*.24);
 if mat==92.{
   let flank=1.-smoothstep(.01,.059,abs(q.y+.014*sin(q.z*9.)));
   lit+=hue.y*vec3<f32>(.061,.38,.49)*flank;
   // Glass scales overlap in staggered rows along the lateral line.
   let side=vec2<f32>(q.z,q.y-.41*abs(q.x))*vec2<f32>(31.,43.);
   let tile=fract(side+vec2<f32>(floor(side.y)*.5,0.))-.5;
   let seam=tile.x+.82*tile.y*tile.y;
   let body=(1.-smoothstep(.21,.32,abs(q.z+.05)))*resolved;
   let crescent=1.-smoothstep(.017,.166,abs(seam-.33));
   let glimmer=.5+.5*cos(14.*rim+7.*noise(floor(side)));
   lit*=1.-.37*crescent*body;
   lit+=vec3<f32>(.16,.46,.59)*glimmer*body*(1.-smoothstep(.02,.23,abs(seam-.13)));
   let gill=q.z-.186+2.7*q.y*q.y;
   lit+=vec3<f32>(.38,.16,.09)*resolved*exp(-2800.*gill*gill)*smoothstep(.017,.064,abs(q.x));
 }else if mat==93.{
   let spot=noise(q.xz*24.+q.y);
   let freckle=smoothstep(.78,.89,spot);
   lit+=vec3<f32>(.06,.24,.33)*freckle;
 }else {
   let folds=sin(q.x*36.+q.z*5.)*.5+.5;
   lit+=hue*(.11+.15*folds)*smoothstep(.21,.66,abs(q.x));
 }
 var color=vaultLight(p,n,v,i.color,lit,mat,.5);
 // The face and chest travel with the wing rig. Keep short fur running
 // away from the nose even when the animal turns straight into the lens.
 if mat==91. {
    let r=q.xy-vec2<f32>(0.,.017);
    let guard=1.-smoothstep(.027,.04,length(vec2<f32>(abs(q.x)-.067,q.y-.054)));
    let muzzle=smoothstep(.408,.433,q.z);
    let flow=vec2<f32>(r.x*(1.-r.y*1.2),r.y-.36*abs(r.x));
    let tuft=noise(flow*vec2<f32>(286.,78.)+q.z*16.);
    let mask=(1.-smoothstep(.11,.17,abs(q.x)))*(1.-guard)*(1.-muzzle);
    let streak=noise(q.zy*vec2<f32>(91.,267.)+q.x*31.);
    color*=1.+mask*resolved*((tuft-.5)*.77+(streak-.5)*.42);
    color+=vec3<f32>(.081,.043,.019)*mask*rim*tuft;
    color*=1.-.36*guard*(1.-smoothstep(.13,.33,i.color.x));
 } else if mat==93. {
    let coord=vec2<f32>(abs(q.x),q.z);
    let cloud=noise(coord*7.6);
    let freckles=noise(coord*33.4+.92*cloud);
    let constellation=smoothstep(.74,.93,freckles)*smoothstep(.01,.085,q.y);
    let eye_mask=1.-smoothstep(.035,.061,length(coord-vec2<f32>(.13,.32)));
    let torso=1.-smoothstep(.19,.5,abs(q.x));
    color*=mix(.51,.95,cloud)*(.94+.09*freckles);
    color+=vec3<f32>(.13,.42,.61)*constellation*(1.-eye_mask)*resolved;
    color*=1.-.57*eye_mask*(1.-smoothstep(.25,.49,i.color.x));
    color+=vec3<f32>(.09,.14,.17)*torso*(1.-smoothstep(-.085,-.031,q.y));
 }
 // The pattern follows the bending membrane and fades below pixel resolution.
 let uv=vec2<f32>(i.lum,i.info.y);
 let closeup=1.-smoothstep(.025,.13,length(fwidth(uv)));
 let lace=1.-smoothstep(.007,.039,length(fwidth(uv)));
 if i.lum>=0. {
    let t=uv.x;
    let w=uv.y;
    if mat==90. {
      let vein=abs(sin(25.13*w+sin(6.*t+w*3.)*.6));
      let edge=abs(sin(14.*t+2.*w));
      let ring=length((uv-vec2<f32>(.76,.27))*vec2<f32>(1.15,1.));
      color*=.75;
      color*=1.-closeup*(.53*(1.-smoothstep(.02,.29,vein))+.18*(1.-smoothstep(.0,.17,edge)));
      color=mix(color,vec3<f32>(.1,.026,.069),closeup*(1.-smoothstep(.062,.086,ring)));
      color+=vec3<f32>(1.,.64,.16)*closeup*(1.-smoothstep(.006,.025,abs(ring-.11)));
      let speck=noise(uv*vec2<f32>(56.,87.));
      let border=t+.023*sin(w*50.3)+.014*(speck-.5);
      let gilt=1.-smoothstep(.006,.032,abs(border-.904));
      let ruby=1.-smoothstep(.013,.045,abs(ring-.144));
      let ocellus=length((uv-vec2<f32>(.71,.68))*vec2<f32>(.94,1.41));
      let pearl=1.-smoothstep(.014,.057,ocellus);
      let halo=1.-smoothstep(.003,.021,abs(ocellus-.071));
      color+=closeup*(vec3<f32>(.49,.07,.1)*ruby+vec3<f32>(.33,.75,.88)*pearl
                +vec3<f32>(.6,.31,.095)*(halo+.8*gilt));
      color*=1.+lace*(.45*(speck-.5)-.33*smoothstep(.924,.96,border));
    } else if mat==91. {
      let rib=sin(w*12.56+.37*sin(t*5.));
      color*=1.+closeup*(.18*rib-.38*pow(abs(rib),12.));
      let vein=abs(sin(37.7*w+1.5*t+noise(uv*12.)*.87));
      let branch=abs(sin(75.4*w-6.3*t+sin(w*16.)*.66));
      let capillary=(1.-smoothstep(.026,.23,vein))+.43*(1.-smoothstep(.023,.18,branch))*t;
      let membrane=closeup*(1.-pow(abs(rib),5.))*smoothstep(.19,.81,t);
      color+=vec3<f32>(.19,.057,.023)*membrane*(.33+.67*rim);
      color*=1.-.36*membrane*lace*capillary;
    } else if mat==93. {
      let grain=noise(q.xz*48.);
      color+=vec3<f32>(.14,.43,.64)*smoothstep(.8,.93,grain)*closeup;
      let patchwork=noise(vec2<f32>(abs(q.x),q.z)*9.+grain*.15);
      let cells=1.-smoothstep(.009,.097,abs(patchwork-.59));
      let margin=1.-smoothstep(.008,.047,abs(t-.92+.011*sin(w*23.)));
      color*=1.-.32*cells*closeup;
      color+=vec3<f32>(.086,.5,.59)*(.42*margin+.63*smoothstep(.74,.9,patchwork))*closeup;
    }
 } else if mat==90. || mat==91. {
    let nap=noise(vec2<f32>(q.z,q.y+.59*abs(q.x))*vec2<f32>(18.,71.));
    color*=1.+.51*resolved*(nap-.5);
    color+=hue*resolved*rim*.22*nap;
 }
 return vec4<f32>(water_fog(color,p),1.);
}
