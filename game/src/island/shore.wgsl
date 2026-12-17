@group(1) @binding(0) var sunmap:texture_depth_2d;
@group(1) @binding(4) var actorsDepth:texture_depth_2d;
@group(1) @binding(1) var compareSun:sampler_comparison;
struct Model{
 @location(0) pos:vec3<f32>, @location(1) normal:vec3<f32>, @location(2) color:vec3<f32>,
 @location(3) data:vec2<f32>, @location(4) motion:vec4<f32>,
};
struct Surface{
 @builtin(position) clip:vec4<f32>, @location(0) p:vec3<f32>, @location(1) n:vec3<f32>,
 @location(2) color:vec3<f32>, @location(3) info:vec2<f32>, @location(4) lum:f32, @location(5) rest:vec3<f32>,
};
fn origin(id:u32)->vec3<f32>{
 if id==0u {return vec3<f32>(0.);}
 let k=id-1u;
 return vec3<f32>((f32(k%32u)-16.)*64.,0.,(f32(k/32u)-16.)*64.);
}
// The recovered lunar clock can face any compass bearing or rest on
// sloping ground. Decode its axis in both the visible and shadow passes.
fn dial_turn(v:Model,q:vec3<f32>)->vec3<f32>{
 let code=v.data.y/4096.;
 let az=fract(code)*6.2831853;
 let el=(floor(code)/4095.-.5)*3.14159265;
 let axis=vec3<f32>(sin(az)*cos(el),sin(el),cos(az)*cos(el));
 let angle=-g.eye.w*abs(v.motion.w);
 return q*cos(angle)+cross(axis,q)*sin(angle)+axis*dot(axis,q)*(1.-cos(angle));
}
// A passing swimmer depresses a shelf toward its common point of
// attachment. Decode the two spare phase channels in water::plate_hinge
// relative to the current vertex, including across a 64 m tile seam.
// The response is shared by both surfaces and all rings of the lip.
fn plate_contact(p:vec3<f32>,motion:vec4<f32>)->vec3<f32>{
 let xz=u32(motion.y);
 let yr=u32(-motion.z);
 let encoded=vec3<f32>(f32(xz&4095u),f32(yr&16383u),f32(xz>>12u))/64.;
 let cycle=vec3<f32>(64.,256.,64.);
 let root=encoded+round((p-encoded)/cycle)*cycle;
 let radius=f32(yr>>14u)/64.;
 let q=g.eye.xyz-root;
 let side=length(q.xz);
 let edge=max(0.,side-.89*radius);
 let lift=max(0.,abs(q.y-.14*radius)-.18*radius);
 let pressure=1.-smoothstep(.095,.77,length(vec2<f32>(edge,lift)));
 // Compress only on the side of the plate that is actually in contact.
 // A smooth directional projection preserves its attachment at the root.
 let arm=p-root;
 let toward=q.xz*inverseSqrt(.025+dot(q.xz,q.xz));
 let reach=max(.0,dot(arm.xz,toward));
 let fold=toward*reach*.77;
 return p-pressure*vec3<f32>(fold.x,.26*arm.y+.34*reach,fold.y);
}
// A stitched sail follows one continuous water displacement field. The
// attachment mask zeros the motion along spars, stays and mast fastenings.
fn canvas_shift(rest:vec3<f32>,weight:f32)->vec3<f32>{
 let drift=reef_current(rest);
 let phase=dot(rest,vec3<f32>(1.47,-2.24,.94))-1.68*g.eye.w;
 let curl=sin(phase+.84*drift.z);
 let weave=sin(phase*2.14+1.16*g.eye.w+.38*rest.y);
 let hem=vec3<f32>(.23*curl+.074*weave,.10*weave,.18*curl+.11*weave);
 return limited_bend(.274*drift+hem*.69,.385)*weight;
}
// Currents carry whole clumps, including the joints between kelp floats,
// stipes and blades. The same displacement reaches the scene and its shadow.
// v.motion.xy carries the local blade coordinate and zw a phase and heading.
fn driftbed_point(v:Model,p:vec3<f32>)->vec3<f32>{
 let t=g.eye.w;
 let sense=v.motion.w;
 let down=vec3<f32>(cos(sense),0.,sin(sense));
 let across=vec3<f32>(-down.z,0.,down.x);
 let phase=v.motion.z*6.283185;
 let wave=dot(p,down)*.68+.48*dot(p,across)-1.56*t;
 if v.data.x<80.5 {
    let ebb=.83*sin(t*.41+phase)+.21*cos(wave);
    let sway=.38*cos(t*.5+phase*.87)+.25*sin(.45*wave);
    let chop=.16*sin(wave)+.056*cos(wave*1.31);
    let current=.14*reef_current(p);
    let flex=sin(3.6*p.y+wave*1.8)*v.data.y;
    let movement=down*(ebb+.061*flex)+across*(sway+.074*flex)+vec3<f32>(0.,chop,0.)+current;
    return p+movement;
 }
 if v.data.x<81.5 {
    let u=sin(.41*t+phase);
    let purl=sin(wave*1.67+phase+v.motion.y*3.1);
    return p+down*(1.55*u)+across*(.31*cos(.75*t+phase)+.048*v.data.y*purl)
       +vec3<f32>(0.,.12*cos(phase+wave)+.051*purl,0.);
 }
 let fold=cos(1.12*t+phase+p.y*1.67);
 let along=.83*sin(phase+.42*t)+.35*fold;
 return p+down*along+across*(.4*sin(wave)+.39*fold)+vec3<f32>(0.,.24*sin(wave+phase),0.);
}
// Snap the crop to texel centres so a static character does not shimmer
// as the camera moves. The world depth and the crop use the same sun.
fn actor_light(point:vec3<f32>)->vec4<f32>{
 let uv=g.light*vec4<f32>(point,1.);
 let anchor=(g.light*vec4<f32>(g.eye.xyz,1.)).xy;
 // Row length gives the inverse half width for every sun angle.
 let crop=1./(16.*length(vec3<f32>(g.light[0].x,g.light[1].x,g.light[2].x)));
 return vec4<f32>(uv.xy*crop-round(anchor*crop*768.)/768.,uv.zw);
}
@vertex fn vs_near_shadow(v:Model)->@builtin(position) vec4<f32>{
 if v.motion.w== -45. {return vec4<f32>(0.,0.,-1.,1.);}
 return actor_light(v.pos);
}
@vertex fn vs_shadow(v:Model,@builtin(instance_index) id:u32)->@builtin(position) vec4<f32>{
 var p=v.pos+origin(id);
 // The fine grass filaments do not fill their envelopes. Leave the
 // ground shadow to solid blades, leaves and stems in the same bed.
 if v.data.x==5. && v.motion.w== -7. && v.motion.z>=7. && v.motion.z<9. {
    return vec4<f32>(0.,0.,2.,1.);
 }
 if v.data.x>=25. && v.data.x<29.5{p=algae_sway(v,p);}
 if v.data.x>=80. && v.data.x<80.5 {p=driftbed_point(v,p);}
 if v.data.x>=81. && v.data.x<=82. {return vec4<f32>(0.,0.,2.,1.);}
 // Masked leaves cannot write a rectangular shadow to the depth-only pass.
 if v.data.x==100. {return vec4<f32>(0.,0.,2.,1.);}
 if v.data.x>=90. && v.data.x<94. {return vec4<f32>(0.,0.,2.,1.);}
 if v.data.x==83. || v.data.x==22. || v.data.x==23. || v.data.x==24.{return vec4<f32>(0.,0.,2.,1.);}
 if v.data.x==13.{p+=benthos(v,p);}
 if v.data.x==4.25 && v.motion.y<0.{p+=canvas_shift(p,-v.motion.y);}
 if v.data.x>=70. && v.data.x<80.{p=tide_point(v,p);}
 // Like kelp, plate contact is lens-local. Keep the cached world
 // shadow in the rest pose across camera movement.
 if v.data.x==4.375{p+=dial_turn(v,v.motion.xyz)-v.motion.xyz;}
 return g.light*vec4<f32>(p,1.);
}
fn spin(x:vec2<f32>,a:f32)->vec2<f32>{return vec2<f32>(x.x*cos(a)-x.y*sin(a),x.y*cos(a)+x.x*sin(a));}
// Displacement of a free tip, in world space. The two short periods
// follow sea_wave, with orbital motion fading out below the surface.
// Broader currents roll through the forest even on a windless day.
fn reef_current(p:vec3<f32>)->vec3<f32>{
 let t=g.eye.w;
 let surge=dot(p.xz,vec2<f32>(.148,.083))+.174*p.y-1.07*t;
 let return_flow=dot(p.xz,vec2<f32>(-.117,.19))-.093*p.y-.759*t;
 let eddy=sin(return_flow);
 let drift=sin(surge+.47*eddy);
 let deep=vec3<f32>(.75*drift-.33*eddy,.12*eddy,.43*drift+.59*eddy);
 let crest=dot(p.xz,vec2<f32>(.255,.169))-1.73*g.weather.z;
 let cross_sea=dot(p.xz,vec2<f32>(-.34,.408))-2.28*g.weather.z;
 let a=sin(crest);
 let b=sin(cross_sea);
 let orbital=vec3<f32>(.79*a-.27*b,-.32*cos(crest),.52*a+.35*b);
 let surface=exp(.094*min(p.y,0.));
 return deep*(.92-.25*surface)+orbital*surface*(.47+.31*clamp(g.wind.z,0.,1.));
}
fn limited_bend(d:vec3<f32>,reach:f32)->vec3<f32>{
 // Ease into the clearance limit without stopping a tip abruptly as
 // two wave crests coincide. The slope is one at 80% and zero at 120%.
 let len=sqrt(max(1e-8,dot(d,d)));
 let u=clamp((len-.8*reach)/max(1e-8,.4*reach),0.,1.);
 return d*min(1.,reach*(.8+.2*u*(2.-u))/len);
}
// The same joint drives the bladder, midrib and both sides of a blade.
// Decode water::kelp_hinge in world coordinates, including at tile seams.
fn kelp_joint(rest:vec3<f32>,motion:vec4<f32>)->vec3<f32>{
 if motion.w>=0. {return rest;}
 let code=u32(-motion.w-1.);
 let offset=(vec2<f32>(f32(code & 255u),f32((code >> 8u) & 255u))-vec2<f32>(128.))/32.;
 let dy=f32(code >> 16u)/32.-rest.y;
 let stem=motion.xy+offset;
 return vec3<f32>(stem.x,rest.y+dy-8.*round(dy*.125),stem.y);
}
@vertex fn vs_land(v:Model,@builtin(instance_index) id:u32)->Surface{
 var p=v.pos+origin(id);
 var n=v.normal;
 let t=g.eye.w;
 let mat=v.data.x;
 if v.motion.w== -45. {
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,vec2<f32>(mat,v.data.y-128.),0.,v.motion.xyz);
 }
 // The rigid substrate has no skeletal articulation. Preserve the four
 // contact channels in exactly the layout used by the material pass.
 if mat<3.5 {
    let terrainTag=select(0.,v.motion.y+16.,v.motion.y<= -19.);
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,terrainTag,v.motion.xwz);
 }
 if mat>=105. && mat<=113.{
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,0.,v.motion.xyz);
 }
 if mat==100. || mat==101. {
    if mat==100. {
        let phase=v.motion.z+.52*p.x+.17*p.z;
        p+=v.motion.w*vec3<f32>(.027*sin(phase+t*1.4),.009*sin(t*1.62+phase),.015*cos(phase+t));
    }
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,0.,vec3<f32>(v.motion.xy,0.));
 }
 if mat>=90. && mat<=98.{return cave_motion(v,p);}
 if mat>=25. && mat<29.5{return algae_surface(v,p);}
 let a=v.data.y;
 if mat>=70. && mat<80.{return tide_surface(v,p);}
 // Sulfide chimneys are solid. Fine mineral smoke and drifting cinders
 // carry a single source point and travel in the same local current.
 if mat==83. {
    let phase=v.motion.z;
    let moment=t*(.76+.23*cos(phase))+phase;
    let wing=p.xz-v.motion.xy;
    let cruise=smoothstep(-.65,.65,sin(moment*.89));
    let slide=cos(moment*1.27+.43*sin(moment));
    let rise=sin(moment*1.61);
    let stroke=.58+(.22+.48*cruise)*sin(moment*26.+1.5*slide);
    let yaw=moment+sin(1.6*moment);
    let plane=spin(vec2<f32>(wing.x*cos(stroke),wing.y),yaw);
    let offset=vec2<f32>(slide+.4*sin(2.7*moment),rise+.36*cos(3.1*moment))*(.12+1.07*cruise);
    let xz=v.motion.xy+offset+plane;
    p=vec3<f32>(xz.x,p.y+cruise*(.67+.32*rise)+.077*sin(6.*moment)+abs(wing.x)*sin(stroke),xz.y);
    let horiz=spin(vec2<f32>(-v.motion.w*sin(stroke),0.),yaw);
    n=vec3<f32>(horiz.x,cos(stroke),horiz.y);
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,0.,vec3<f32>(abs(wing.x),wing.y,0.));
 }
 if mat==24. {
    let seed=v.motion.z;
    let speed=v.motion.w;
    let sense=sign(speed);
    let theta=t*speed+seed;
    let arm=vec2<f32>(cos(theta),sin(theta));
    let centre=v.motion.xy;
    let delta=p.xz-centre;
    let span=abs(delta.x);
    let flit=t*(21.5+1.6*sin(seed))+seed*3.14;
    let glide=smoothstep(-.34,.43,sin(t*1.72+seed*4.)+.19*cos(t*.81));
    let sweep=.11+glide*(.53*sin(flit-.94*span)+.12*sin(flit*2.-.43));
    let hinge=smoothstep(.041,.14,span);
    let wrist=glide*.24*sin(flit-1.64)*smoothstep(.22,.53,span);
    let flap=sweep*hinge+wrist;
    let bank=-.38+.13*sin(2.*theta+seed);
    let eta=delta.x*cos(flap);
    let elev=span*sin(flap);
    let radius=5.31/abs(speed)+eta*cos(bank)-elev*sin(bank);
    let fore=sense*vec2<f32>(-arm.y,arm.x);
    let r=centre+radius*arm+delta.y*fore;
    let y=p.y+.51*sin(theta*2.+seed)+.28*sin(t*1.26+seed)+eta*sin(bank)+elev*cos(bank);
    p=vec3<f32>(r.x,y,r.y);
    let nn=spin(n.xy,bank+sign(delta.x)*flap);
    let h=nn.x*arm+n.z*fore;
    n=vec3<f32>(h.x,nn.y,h.y);
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,tide_paint(v.color),v.data,0.,.1*tide_rest(v.color));
 }
 if mat==21. {
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,0.,v.motion.xyz);
 }
 if mat==22. || mat==23. {
    let source=p;
    let lengthM=v.motion.z;
    let flow=v.motion.xy;
    let salt=dot(source.xz,vec2<f32>(.714,.453));
    let spark=mat==23.;
    let cycle=fract(v.motion.w+t*(.69+.24*sin(v.motion.w*32.+salt))/max(.55,lengthM));
    let u=select(v.motion.w,cycle,spark);
    let life=smoothstep(.0,.1,u)*(1.-smoothstep(.66,1.,u));
    let spinPhase=12.3*u-1.83*t+salt;
    let twist=vec2<f32>(sin(spinPhase+.46*sin(t+salt)),cos(1.26*spinPhase));
    let reach=lengthM*u;
    let path=reach*(flow*(.35+.89*u)+twist*(.047+.048*u));
    p+=vec3<f32>(path.x,reach,path.y);
    if spark {
        p+=select(select(.62,0.,g.visibility.x>.5),1.,g.visibility.x>1.5)*a*life*n*vec3<f32>(.92,1.48,.92);
    }else{
        // Roll the edge in on itself as the column rises. Low frequency
        // eddies move the whole column, fine ones deform its cross-section.
        let wave=20.*u-3.56*t+salt;
        let side=n.xz;
        let fold=sin(wave+3.8*side.y-2.27*side.x)
                +.53*cos(wave*1.84+5.1*side.x+2.25*side.y);
        let spread=(a+reach*.125)*(1.+.206*fold+.11*cos(wave*.63));
        let r=spread*(1.-smoothstep(.71,1.,u));
        p+=r*vec3<f32>(side.x,.213*fold,side.y);
        n=normalize(n+vec3<f32>(.24*twist.x,.44*fold,.27*twist.y));
    }
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,vec2<f32>(mat,u),0.,p-source);
 }
 if mat>=80. && mat<=82. {
    let rest=p;
    p=driftbed_point(v,rest);
    let late=mat>81.5;
    let q=p-g.eye.xyz;
    let offset=q-g.gaze.xyz*dot(q,g.gaze.xyz);
    // A swimmer can part the raft or pass through a chain of salps.
    let press=1.-smoothstep(.19,1.18,length(q));
    p+=press*normalize(offset+vec3<f32>(.013,.112,.021))*select(.65,.31,late);
    n=normalize(n+.143*(p-rest));
    let fringe=pow(1.-abs(dot(n,normalize(q+vec3<f32>(.0001)))),2.);
    let iridescence=.5+.5*sin(2.*t+dot(rest,vec3<f32>(3.1,2.4,-4.8)));
    let driftAlong=dot(rest.xz,vec2<f32>(cos(v.motion.w),sin(v.motion.w)));
    let ripple=.5+.5*cos(t*2.1-4.1*driftAlong+v.motion.z*6.28318);
    let amber=smoothstep(.04,.44,v.color.r-v.color.b);
    let vitreous=select(0.,(.15+.62*fringe)*(1.-.77*amber),late);
    let rim=mix(vec3<f32>(.19,.99,1.),vec3<f32>(1.,.56,.85),iridescence);
    let pigment=mix(v.color,rim,vitreous);
    let shine=select(0.,.12+.35*fringe+.15*ripple+.13*amber,late);
    let channel=select(select(25.,29.,mat==81.),27.,late || mat==80.25);
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,pigment,vec2<f32>(channel,.85),shine,v.motion.xyz);
 }
 if mat==4.375{
    p+=dial_turn(v,v.motion.xyz)-v.motion.xyz;
    n=dial_turn(v,n);
    let star=v.motion.w>0.;
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,vec2<f32>(select(50.,54.,star),.96),select(0.,.85,star),v.pos+origin(id));
 }
 // A solid bank against the keel, shaded with the adjoining bed.
 if mat==4.625{
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,vec2<f32>(v.motion.x,a),0.,vec3<f32>(0.));
 }
 if mat==4.25{
    if v.motion.y<0. {
       let wave=canvas_shift(p,-v.motion.y);
       let du=normalize(cross(n,select(vec3<f32>(0.,1.,0.),vec3<f32>(0.,0.,1.),abs(n.y)>.89)));
       let dv=cross(n,du);
       let a1=du*.036+canvas_shift(p+du*.036,-v.motion.y)-wave;
       let a2=dv*.036+canvas_shift(p+dv*.036,-v.motion.y)-wave;
       n=normalize(cross(a1,a2));
       p+=wave;
    }
    // Original Cove material family carried through the solid geometry pass.
    let stock=v.motion.y>32. && (v.motion.x==21. || v.motion.x==25. || (v.motion.x>=34. && v.motion.x<36.));
    let grainSpace=select(v.pos+origin(id),v.motion.yzw-vec3<f32>(64.,0.,0.),stock);
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,vec2<f32>(30.+v.motion.x,a),select(v.motion.w,0.,stock),grainSpace);
 }
 if mat==5. || (mat==7. && g.ocean.y<=.5){
    let wave=sin(dot(p,vec3<f32>(.48,.5,.36))-t*1.28)+.52*cos(.77*p.z+1.83*t-.78*p.y);
    let drift=select(.095,.036+.072*g.weather.x,mat==5.);
    let old=drift*a*a*(wave*vec3<f32>(1.,.11,.52)+vec3<f32>(.42,.12,.19)*cos(1.87*t-p.x));
    if g.solar.w>.5 {
        // Wind includes the upwind terrain mask and the filtered workload.
        // The bound on tip travel is the same one used by clearance::sway.
        let exposure=select(exp(min(0.,p.y)*.077),1.,mat==5.);
        let flow=g.wind.z*exposure;
        let crosswind=vec2<f32>(-g.wind.y,g.wind.x);
        let sway=wave*.35+.32*cos(t*1.7+.44*p.z);
        let gust=.57+.33*sin(dot(p.xz,g.wind.xy)*.32-t*1.36)+.1*sway;
        let push=flow*(g.wind.xy*gust+.22*crosswind*sway);
        let tip=select(.21,.24,mat==5.)*a*a;
        let bent=old*(.54-.29*flow)+tip*vec3<f32>(push.x,-.091*dot(push,push),push.y);
        p+=bent*min(1.,tip/max(.0001,length(bent)));
        n=normalize(n+vec3<f32>(push.x,-.13*flow,push.y)*a*.16);
    }else{p+=old;}
    n=normalize(n+vec3<f32>(.14,-.06,.12)*wave*a);
 }
 if mat==7. && g.ocean.y>.5 {
       let rest=p;
       let h=v.motion.w;
       let joint=kelp_joint(rest,v.motion);
       let flow=reef_current(joint);
       let edge=rest-joint;
       var swing=vec3<f32>(0.);
       var curl=0.;
       if v.motion.z>.5 && h<=0. {
          // Lean builds gradually above the holdfast. Every blade also
          // trails behind its own joint.
          let height=max(0.,joint.y+v.motion.z-1.);
          let response=.69*(1.-exp(-.31*height));
          let lean=vec3<f32>(flow.x,.43*flow.y-.086*dot(flow.xz,flow.xz),flow.z);
          let span=length(edge);
          let free=min(1.,span)*smoothstep(.045,.32,span);
          let wave=dot(joint,vec3<f32>(.86,1.04,-.52))-2.36*t+3.42*span;
          let twist=sin(wave);
          let trail=free*vec3<f32>(.12*flow.x-.067*twist,.163*cos(wave)+.14*flow.y,.16*flow.z+.094*twist);
          let allowance=.23*max(0.,rest.y+v.motion.z-1.)+select(0.,.26,h<0.);
          swing=limited_bend(response*lean+trail,min(allowance,min(.72,4.*a)));
          curl=.23*free*twist;
       } else {
          // Low grasses and fresh recruits have their own shorter cycle.
          let phase=dot(rest,vec3<f32>(1.73,2.42,-1.1))-2.67*t+a*2.9;
          let lift=sin(phase);
          let flex=select(.33*a,.35*min(1.,h)*min(1.,1.62*a),v.motion.z>.5);
          swing=limited_bend(flow*.93+vec3<f32>(.29*lift,.23*cos(phase),-.18*lift),1.)*flex;
          curl=.32*a*lift;
       }
       // Don't lift a leaf above the surface at the trough of a wave.
       swing.y=min(swing.y,max(0.,-rest.y-1.05));
       p+=swing;
       let turn=spin(n.xz,curl);
       n=normalize(vec3<f32>(turn.x,n.y-dot(n.xz,swing.xz)*.44,turn.y));
       // A stipe and its ribbons share a holdfast. Part the whole stipe
       // to the same side, keeping the roots planted. A smooth turn lets
       // the leaves trail over the lens while crossing between sides.
       let q=p-g.eye.xyz;
       let right=normalize(cross(g.gaze.xyz,vec3<f32>(0.,1.,0.))+vec3<f32>(.00001,0.,0.));
       let up=cross(right,g.gaze.xyz);
       let root=select(q.xz,v.motion.xy-g.eye.xz,v.motion.z>.5);
       // Nursery shoots carry their mature height in motion.w. The
       // canopy response can stretch a 20 cm leaf across the lens.
       // Keep a shoot on its own side and fold it towards the bed.
       if h>0. && v.motion.z>.5 {
          let toRoot=vec3<f32>(root.x,0.,root.y);
          let outward=toRoot*inverseSqrt(dot(toRoot,toRoot)+.014);
          let contact=(1.-smoothstep(.22,.64+.58*h,length(q)))*a;
          p+=contact*h*(outward*.46-vec3<f32>(0.,.31,0.));
          n=normalize(n+contact*(outward*.35+vec3<f32>(0.,.23,0.)));
       } else if v.motion.z>.5 && dot(q,q)<49. {
          let hub=joint+swing-g.eye.xyz;
          let forward=dot(hub,g.gaze.xyz);
          let radial=hub-g.gaze.xyz*forward;
          let side=dot(right.xz,root);
          let angle=1.52*side*inverseSqrt(.036+side*side);
          let bend=right*sin(angle)+up*cos(angle);
          let region=length(vec2<f32>(length(radial),.76*(forward-.32)));
          // Keep stems at arm's length close to their harvestable centres.
          // Long blades still fold away as their free ends brush the lens.
          let contact=min(region,length(q)+.16);
          let strength=(1.-smoothstep(.47,1.52,contact))*smoothstep(.004,.21,a);
          let sweep=dot(radial,bend);
          let reach=clamp(1.34+.49*forward-.8*sweep,.0,2.05);
          // A free end pointing back into the passing swimmer folds
          // alongside the stipe. The fold vanishes at the hinge.
          let inward=max(.0,-dot(edge,bend));
          let fold=inward*(bend*.84-up*.54);
          p+=strength*(bend*reach+fold);
          n=normalize(n+strength*(bend*.28+fold*.21));
       } else if v.motion.z<=.5 {
          let forward=dot(q,g.gaze.xyz);
          let radial=q-g.gaze.xyz*forward;
          let side=dot(right.xz,root);
          let angle=1.52*side*inverseSqrt(.023+side*side);
          let bend=right*sin(angle)+up*cos(angle);
          let region=length(vec2<f32>(length(radial),.61*(forward-.48)));
          let strength=(1.-smoothstep(.28,1.54,region))*smoothstep(.004,.27,a);
          let reach=.82-.62*clamp(dot(radial,bend),-1.,.85);
          let below=1.-smoothstep(-.83,-.12,dot(up,q));
          let away=bend-up*((.68+cos(angle))*below);
          p+=strength*(away*reach+radial*.19);
          n=normalize(n+away*(.37*strength));
       }
 }
 // Decode lamina() after the stem has used both hinge and contact data.
 if mat==7. && v.color.z<0. {
    let code=u32(-v.color.z-1.);
    let across=(f32(code & 127u)-64.)/63.;
    let along=f32((code >> 7u) & 127u)/127.;
    let pigment=vec3<f32>(v.color.xy,f32(code >> 14u)/512.);
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,pigment,vec2<f32>(mat,across),-1.-along,v.pos+origin(id));
 }
 if mat>=6. && mat<6.01 {
    let sway=v.motion;
    if sway.z<=-16384. {
       if g.ocean.y>.5 {p=plate_contact(p,sway);}
    }else if g.ocean.y>.5 && sway.x>0. {
       // The gorgonian's spreading branches share the surrounding tide.
       // Their secondary undulation travels from trunk to growing edge.
       let q=p-g.eye.xyz;
       let phase=sway.y+t*(1.18+sway.z)-3.6*sway.x-.56*p.y;
       let wave=sin(phase);
       let ripple=vec3<f32>(.33*wave,.15*cos(phase),-.28*wave);
       let part=1.-smoothstep(.26,1.67,length(q));
       let away=q*inverseSqrt(.05+dot(q,q))-vec3<f32>(0.,.31,0.);
       let bend=limited_bend(.96*reef_current(p)+ripple+1.36*part*away,1.12)*sway.x;
       p+=bend;
       n=normalize(n+vec3<f32>(bend.x,-.55*dot(bend.xz,n.xz),bend.z)*.84);
    }else if g.ocean.y<=.5 {
       p+=sway.x*vec3<f32>(sin(t*sway.z+sway.y),0.,.51*cos(t*sway.z*.86+sway.y));
    }
    // A passing school makes the hanging colonies light up in sequence.
    if sway.y==776. {
       let neighbor=passing(p);
       let flash=max(neighbor.x,neighbor.y);
       let close=1.-smoothstep(2.,8.,distance(p,g.eye.xyz));
       let flare=.5+.5*sin(.91*p.y+1.6*p.x+.38*p.z-2.7*t);
       let glow=sway.w*(.64+.49*close+.82*flash+.24*flare);
       return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,glow,v.pos+origin(id));
    }
 }
 if mat==13. {
    let center=p;
    p+=benthos(v,p);
    let joint=floor(abs(a));
    let accent=select(.024,.094,joint==4.);
    let size=max(.1,fract(v.motion.w/1024.));
    let species=floor(v.motion.w/2097152.);
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,vec2<f32>(13.,joint+species/32.),accent,crab_coords(v,center,size));
 }
 if mat==12. {
    let k=v.motion;
    let phase=k.x+t*k.y;
    p.y+=k.z*sin(phase);
    p.x+=k.w*a*(sin(phase*2.25-a*4.2)*.82+.15*cos(phase*2.9));
    p.z+=k.w*a*.56*cos(phase*2.-a*4.);
    // Keep the jelly's pearl response distinct from solid coral when
    // swimming up for a close look.
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,tide_paint(v.color),vec2<f32>(6.03125,.96),.8+.2*cos(phase),tide_rest(v.color));
 }
 if mat>=9. && mat<9.031{
    var glow=v.motion.w;
    if v.motion.z>0. && g.ocean.y>.5{
      let reach=max(0.,v.motion.z-.0002);
      let soft=clamp((a-.42)/.58,0.,1.);
      let phase=dot(p,vec3<f32>(3.61,2.73,-2.3))-2.45*t+2.1*soft;
      let flutter=sin(phase);
      let edge=vec3<f32>(.24*flutter,.28*cos(phase),-.24*flutter);
      let sway=limited_bend(reef_current(p)+edge,1.)*reach;
      p+=sway;
      let q=p-g.eye.xyz;
      // The pinnae and ribs of a fan share a foot. Fold towards it
      // under pressure so adjacent tips cannot stretch apart as the
      // viewer passes through the centre of a fan.
      let foot=v.motion.xy-g.eye.xz;
      let back=foot-q.xz;
      let right=normalize(cross(g.gaze.xyz,vec3<f32>(0.,1.,0.))+vec3<f32>(.00001,0.,0.));
      let side=dot(right.xz,foot);
      let push=side*inverseSqrt(.057+side*side);
      // If a frond points directly at the swimmer there may be little
      // horizontal distance to retract. Its tip folds down first. Keep
      // the holdfast still by using the stored bend weight, not color.
      let hinge=smoothstep(.0,.32,soft);
      let fold=limited_bend(vec3<f32>(back.x*.83,-.56*a,back.y*.83)+right*(.43*push*a),3.4*reach);
      let parting=(1.-smoothstep(.55,1.94,length(q)))*hinge;
      p+=fold*parting;
      n=normalize(n+(sway+edge*soft)*.42+fold*(.37*parting));
      glow*=1.+soft*(.10*flutter+.39*parting);
    }
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,vec2<f32>(select(mat,9.0625,v.motion.y==.75 && v.motion.z==0.),a),glow,v.pos+origin(id));
 }
 if mat==11.{
    let k=v.motion;
    if (g.visibility.x>.5 && g.visibility.x<1.5) || (g.visibility.x<.5 && fract(k.x*37.21)<.74) {
        return Surface(vec4<f32>(0.,0.,-1.,1.),vec3<f32>(0.),n,v.color,vec2<f32>(8.,a),0.,v.pos+origin(id));
    }
    let u=fract(k.x+t*k.y);
    p+=vec3<f32>(u*k.w+.087*sin(t*1.8+k.x*31.),u*k.z,.146*sin(t*1.19+k.x*17.));
    if g.ocean.y>.5 {p+=limited_bend(reef_current(p),1.26)*(.12+.31*u);}
    let fade=smoothstep(0.,.12,u)*(1.-smoothstep(.61,1.,u));
    return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color*sqrt(fade),vec2<f32>(8.,a),0.,v.pos+origin(id));
 }
 if mat==10.{
    let k=v.motion;
    let len=abs(k.w);
    let phase=len*79.+k.z*124.;
    let arm=spin(p.xz-k.xy,t*k.z);
    let bend=len*(.006+.14*a*a)*sin(t*clamp(7./sqrt(len),2.,15.)+phase-a*6.4);
    p=vec3<f32>(k.x+arm.x,p.y+sin(t*.71+phase)*min(.18,len*.36),k.y+arm.y);
    p+=bend*select(normalize(vec3<f32>(arm.x,.001,arm.y)),vec3<f32>(0.,1.,0.),k.w<0.);
    let nn=spin(n.xz,t*k.z);
    n=vec3<f32>(nn.x,n.y,nn.y);
 }
 // Terrain has no articulated rest pose. Reuse its interpolator to carry
 // the local canopy footprint across the actual triangles of the shelf.
 let leaf=mat==5. && v.motion.w== -7.;
 let trunk=mat==4. && v.motion.w== -8.;
 let tag=select(select(0.,v.motion.w,mat>=6. && mat<6.01),v.motion.w,leaf||trunk)-select(0.,v.motion.x,trunk);
 let rest=select(select(v.pos+origin(id),v.motion.xwz,mat<3.5),v.motion.xyz,leaf);
 return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,v.color,v.data,select(tag,-3.,v.motion.y== -19. && mat<3.5),rest);
}
fn grit(x:vec2<f32>)->f32{
 var m=fract(vec3<f32>(x.xyx)*vec3<f32>(.1031,.11369,.13787));
 m+=dot(m,m.yzx+19.19);
 return fract((m.x+m.y)*m.z);
}
// The two cells sharing a lattice point must produce the very same
// corner. Keeping the offset and hash integral avoids fused float
// multiply/add differences that showed up as cuts across near walls.
fn corner(q:vec2<i32>)->f32{
 let u=bitcast<vec2<u32>>(q);
 var h=(u.x*0xb5297a4du) ^ (u.y*0x68e31da4u) ^ 0x1b56c4e9u;
 h=(h^(h>>16u))*0x7feb352du;
 h=(h^(h>>15u))*0x846ca68bu;
 return f32((h^(h>>16u))>>8u)*(1./16777216.);
}
fn noise(p:vec2<f32>)->f32{
 let q=vec2<i32>(floor(p));let f=fract(p);let k=f*f*(3.-2.*f);
 let a=mix(corner(q),corner(q+vec2<i32>(1,0)),k.x);
 let b=mix(corner(q+vec2<i32>(0,1)),corner(q+vec2<i32>(1,1)),k.x);
 return mix(a,b,k.y);
}
fn stone_noise(p:vec3<f32>)->f32{
 let i=floor(p.z);
 let t=fract(p.z);
 // Bound each slice offset separately. The high-frequency octave used to
 // lose several bits of fractional precision at large world coordinates.
 let slice=vec2<f32>(i,i+1.);
 let x=slice-197.*floor(slice/197.);
 let y=slice-149.*floor(slice/149.);
 let a=noise(p.xy+vec2<f32>(43.*x.x,19.*y.x));
 let b=noise(p.xy+vec2<f32>(43.*x.y,19.*y.y));
 return mix(a,b,t*t*(3.-2.*t));
}
// Screen-footprint filtered, axis-blended material. Each plane is
// projected in metres. No UVs inherited from the terrain triangles.
fn planes(p:vec3<f32>,w:vec3<f32>)->f32{
 // Turn each grain field obliquely. Crossing a vertical cliff should
 // never reveal a grid of bright, axis-aligned mineral inclusions.
 let turn=mat2x2<f32>(vec2<f32>(.8,.6),vec2<f32>(-.6,.8));
 return dot(w,vec3<f32>(noise(turn*p.zy+19.7),noise(turn*p.xz),noise(turn*p.yx-31.5)));
}
// Avoid single precision loss in the domain of the fine octave.
fn pore_noise(p:vec3<f32>,n:vec3<f32>,foot:f32,rate:f32)->f32 {
 let f=1.-smoothstep(.24,1.1,rate*foot);
 if f<.001{return .5;}
 return mix(.5,planes(p*rate,n),f);
}
// The cups and broken shell fragments share a local relief profile. Each
// irregular outline (including the contact shadow) ends before the bounds
// of its own patch. A second, skewed projection breaks up spacing in beds.
// Channels carry skirt shadow, shell, fluted lip and crown height.
fn shell_marks(q:vec2<f32>,aa:f32)->vec4<f32>{
 let tile=floor(q);
 let a=grit(tile+vec2<f32>(26.,-53.));
 let b=grit(tile.yx+vec2<f32>(-37.,19.));
 let c=grit(tile+vec2<f32>(119.,-51.));
 let radius=.076+.175*b*b;
 let offset=(vec2<f32>(a,c)-.5)*(.92-3.35*radius);
 let local=spin(fract(q)-.5-offset,18.73*a+7.11*c)*vec2<f32>(1.,1.09+.83*c);
 let ray=local*inverseSqrt(.000001+dot(local,local));
 let pair=vec2<f32>(ray.x*ray.x-ray.y*ray.y,2.*ray.x*ray.y);
 let four=2.*pair.x*pair.x-1.;
 let ridge=(2.*four*four-1.)*(1.-smoothstep(.012,.074,aa));
 let r=length(local)/radius+.086*pair.y+.062*ridge;
 let width=.07+min(.26,aa/radius);
 let fade=smoothstep(.12,.26,fract(51.3*a+18.7*b))*(1.-smoothstep(.28,.79,aa/radius));
 let skirt=1.-smoothstep(.90,1.47,r);
 let cone=1.-smoothstep(.91-width,1.+width,r);
 let cavity=smoothstep(.19-width,.47+width,r);
 let lip=1.-smoothstep(.02,.14+width,abs(r-.54));
 return fade*vec4<f32>(skirt,cone*cavity*(.79+.18*ridge),lip,cone*(1.07-.55*r)*cavity);
}
fn shell_field(q:vec3<f32>,wt:vec3<f32>,aa:f32)->vec4<f32>{
 if aa>.20{return vec4<f32>(0.);}
 let turn=mat2x2<f32>(vec2<f32>(.893,.45),vec2<f32>(-.45,.893));
 let a=shell_marks(turn*q.zy+4.37,aa);
 let b=shell_marks(turn*q.xz-9.84,aa);
 let c=shell_marks(turn*q.yx+41.18,aa);
 return wt.x*a+wt.y*b+wt.z*c;
}
// The disk, skirt and radial files of polyps are a single relief field.
// Two colonies at different scales can interlock without a grid of identical
// dots. Never displace the contact surface or the animals swimming above it.
fn button_colony(uv:vec2<f32>,foot:f32)->vec4<f32>{
 let cell=floor(uv);
 let a=grit(cell+vec2<f32>(.41,19.));
 let b=grit(cell.yx+vec2<f32>(-12.3,2.8));
 let c=grit(cell+vec2<f32>(7.8,-114.));
 let size=.085+.226*c*c;
 let origin=(vec2<f32>(a,b)-.5)*(.82-2.*size);
 let st=spin((fract(uv)-.50-origin)/size,6.28*b)*vec2<f32>(1.,1.+a*.57);
 let width=clamp(foot/size,.008,.26);
 let r=length(st);
 let u=st*inverseSqrt(.00001+dot(st,st));
 let u2=vec2<f32>(u.x*u.x-u.y*u.y,2.*u.x*u.y);
 let u4=vec2<f32>(u2.x*u2.x-u2.y*u2.y,2.*u2.x*u2.y);
 let u8=vec2<f32>(u4.x*u4.x-u4.y*u4.y,2.*u4.x*u4.y);
 let rib=mix(2.*u8.x*u8.x-1.,dot(u8,vec2<f32>(u4.x,-u4.y)),smoothstep(.47,.53,a));
 let fringe=rib*(1.-smoothstep(.052,.17,width));
 let rim=r+.083*u4.y+.095*u2.x-.075*fringe+.092*u.y;
 let edge=1.-smoothstep(.72-width,1.+width,rim);
 let ring=(1.-smoothstep(.10,.25+width,abs(rim-.74)))*(.68+.32*fringe);
 let pupil=1.-smoothstep(.09,.24+width,r+.046*u.x);
 let flesh=edge*(.83-.56*pupil+.22*fringe*smoothstep(.18,.51,r));
 let skirt=1.-smoothstep(.67,1.23,rim);
 let fade=(1.-smoothstep(.058,.14,foot))*smoothstep(.38,.67,fract(27.4*c+13.5*b));
 return fade*vec4<f32>(skirt,flesh,ring+.55*pupil,edge*(.45+.49*ring-.36*pupil));
}
fn at_surface(p:vec3<f32>,w:vec3<f32>,aa:f32)->vec4<f32>{
 if aa>.14 {return vec4<f32>(0.);}
 var colony=vec4<f32>(0.);
 if w.x>.014 {colony+=w.x*button_colony(spin(p.zy,.34)+17.38,aa);}
 if w.y>.014 {colony+=w.y*button_colony(spin(p.xz,1.17)-6.47,aa);}
 if w.z>.014 {colony+=w.z*button_colony(spin(p.xy,-.62)-27.31,aa);}
 return colony;
}
// The bright folds of the wave lens are narrow. Let them break into
// partial arcs and pool at crossings. Neither octave subtracts irradiance.
fn focused(p:vec2<f32>)->f32 {
 let cell=vec2<i32>(floor(p));
 let local=fract(p);
 var nearest=4.;
 var second=4.;
 for(var j=-1;j<=1;j++){
   for(var k=-1;k<=1;k++){
     let off=vec2<i32>(j,k);
     let r=corner(cell+off);
     let phi=r*6.283185 + g.eye.w*(.37+.34*r);
     let v=vec2<f32>(off)+.5-local+.355*vec2<f32>(cos(phi),sin(phi*1.21+r*4.));
     let d=dot(v,v);
     second=min(second,max(d,nearest));
     nearest=min(nearest,d);
   }
 }
 let gap=sqrt(second)-sqrt(nearest);
 let core=1.-smoothstep(.004,.087,gap);
 let halo=1.-smoothstep(.022,.224,gap);
 return (.76*core+.31*halo)*(.34+.66*smoothstep(.13,.45,second));
}
fn shadow(p:vec3<f32>,n:vec3<f32>)->f32{
 let pos=g.light*vec4<f32>(p+n*.034,1.);
 let uv=pos.xy*vec2<f32>(.5,-.5)+.5;
 let edge=max(max(abs(pos.x),abs(pos.y)),abs(2.*pos.z-1.));
 let bias=.000081+.00023*(1.-abs(dot(n,g.sun.xyz)));
 let a=textureSampleCompareLevel(sunmap,compareSun,uv,pos.z-bias);
 let b=textureSampleCompareLevel(sunmap,compareSun,uv+vec2<f32>(.00022,.00012),pos.z-bias);
 let c=textureSampleCompareLevel(sunmap,compareSun,uv+vec2<f32>(-.00018,.00018),pos.z-bias);
 let e=textureSampleCompareLevel(sunmap,compareSun,uv+vec2<f32>(.00001,-.00022),pos.z-bias);
 return mix((a+b+c+e)*.25,1.,smoothstep(.90,.995,edge));
}
// The same lights reach ground, posts, buildings, foliage and meadow
// instances. Accumulate in scene-linear space so that actual albedo and
// relief respond to the flicker before the shared air and water haze.
fn hearth_bounce(p:vec3<f32>,n:vec3<f32>,v:vec3<f32>,albedo:vec3<f32>,leaf:bool)->vec3<f32>{
 var sum=vec3<f32>(0.);
 if g.hearth[0].w==0.{return sum;}
 for(var j=0u;j<8u;j++){
   let lamp=g.hearth[j];
   if lamp.w==0.{break;}
   let cool=lamp.w>2.;
   if p.y< -1.5 && !cool {continue;}
   let centre=lamp.xyz+vec3<f32>(0.,select(select(.48,.31,lamp.w<0.),0.,cool),0.);
   let d=centre-p;
   let d2=dot(d,d);
   if d2>56.{continue;}
   let l=d*inverseSqrt(max(.0001,d2));
   let fall=(1.-smoothstep(13.,56.,d2))/(.86+.39*d2);
   let h=normalize(l+v+vec3<f32>(.0001));
   let spec=pow(clamp(dot(n,h),0.,1.),19.);
   let wrap=select(max(0.,dot(n,l)),abs(dot(n,l)),leaf);
   let incidence=.14+.86*wrap;
   let amber=mix(vec3<f32>(1.,.315,.062),vec3<f32>(1.,.48,.157),smoothstep(.75,1.23,abs(lamp.w)));
   let tint=select(amber,vec3<f32>(.13,.91,1.09),cool);
   let power=select(abs(lamp.w),lamp.w-2.,cool)*fall*(3.84-1.47*g.sun.w);
   let heat=albedo*incidence+vec3<f32>(.049*spec+.007);
   sum+=power*heat*tint;
 }
 return sum;
}
@fragment fn fs_land(input:Surface)->@location(0) vec4<f32>{
 var i=input;
 let inHand=i.info.y< -120.;
 if inHand {i.info.y+=128.;}
 // Interpolate local metres to keep sub-millimetre derivatives stable even
 // on the far shore, while the strata stay fixed in world space.
 let p=i.p+g.eye.xyz;
 let v=normalize(-i.p);
 let range=length(i.p);
 let s=g.sun.xyz;
 // Perspective interpolation can perturb even constant IDs by a few
 // ulps. Quantize discrete animal materials, leaving mixed sediment,
 // flexible vegetation and fractional animation tags intact.
 let mat=select(i.info.x,round(i.info.x),i.info.x>69.5 || abs(i.info.x-13.)<.001 || abs(i.info.x-63.)<.001);
 // Imported stands repurpose info.y for the signed screen-door fade.
 // Restore their neutral ambient occlusion before shading the surface.
 let standCoverage=i.info.y;
 if mat==102. {i.info.y=1.;}
 let foliage=abs(mat-5.)<.4 || abs(mat-7.)<.4;
 let fish=mat>9.5 && mat<20.;
 let relic=mat>=29.5 && mat<70.;
 let style=round(mat-30.);
 let live=abs(mat-8.)<.4;
 let rock=mat>.65 && mat<3.5;
 let depth=max(-p.y,0.);
 let shore=sea_wave(p.xz);
 let sub=1.-smoothstep(shore-.055,shore+.045,p.y);
 let rain=sea_rain(p.xz);
 let lum=g.sun.w;
 let ao=select(clamp(i.info.y,.13,1.),1.,foliage||fish);
 var n=normalize(i.n);
 // The outward normal defines the substrate and the direction of shadow
 // offset. Flipping it at grazing angles draws a sharp dark line across
 // a continuous shelf when the swimmer looks along a crest.
 let bed6=g.ocean.y>.5 && mat<3.5;
 if dot(n,v)<0. && !bed6 {n=-n;}
 let facing=abs(n);
 let dx=dpdx(i.p);let dy=dpdy(i.p);
 let footprint=max(.0001,max(length(dx),length(dy)));
 // Thin rails and beams can expose several timber coordinates in a pixel.
 let stockPixel=length(fwidth(i.rest.xy))*.64;
 let bladePixel=fwidth(vec2<f32>(i.info.y,i.lum));
 let bodyPixel=max(length(dpdx(i.rest)),length(dpdy(i.rest)));
 let atlasDx=dpdx(i.rest.xy);let atlasDy=dpdy(i.rest.xy);
 let tri=facing*facing*facing*facing;
 let wt=tri/max(dot(tri,vec3<f32>(1.)),.0001);
 let up=clamp(n.y,0.,1.);
 var seamShade=1.;
 var glazes=vec3<f32>(0.);
 var phosphor=vec3<f32>(0.);
 // A blade can now travel much farther than the spacing of its veins.
 // Carry pigment, fibres and pores with the mesh while caustics pass over it.
 let tissue=foliage || abs(mat-6.)<.1 || abs(mat-9.)<.1;
 let skin=select(p,i.rest,tissue && g.ocean.y>.5);
 let uv=vec2<f32>(skin.x+skin.y*.54,skin.z+skin.y*.73);
 let grain=grit(floor(uv*310.))-.5;
 let gritFade=1.-smoothstep(.001,.008,length(fwidth(uv)));
 let stone=vec2<f32>(skin.x+skin.z*.63,skin.y+.12*skin.z);
 let rA=noise(stone*2.8+noise(skin.xz*1.8));
 let rB=noise(stone*12.+rA*1.3);
 let rC=noise(uv*48.+rB);
 let q=p.xz;
 let band=q.y*18.5+q.x*4.2+noise(q*.47)*7.+sin(q.x*2.6-q.y*.82)*.97+noise(q*1.9)*.83;
 let ripple=(sin(band)-.31*cos(band*2.))*(1.-smoothstep(.5,5.,fwidth(band)));
 var base=pow(max(vec3<f32>(0.),i.color),vec3<f32>(2.18));
 var gloss=.036;
 var rough=24.;
 var bump=0.;
 // Eroded edges carry both pore and sediment response. Material IDs
 // interpolate between vertices. A threshold here produces polygon decals.
 var mineral=select(select(0.,1.,mat>=.65),smoothstep(.04,.99,mat+.21*(rA-.5)+.17*(rB-.5)),g.ocean.y>.5 && mat<1.001);
 let pigment=base;
 let normal0=n;
 // Shore distance is baked into the shelf. A porous edge blends the
 // woodland and reef coats into the dune and intertidal sediment.
 let castaway=abs(mat-3.25)<.0005;
 let beachMix=select(0.,smoothstep(.02,.945,(-i.lum-3.)*.125+.094*(rA-.5)+.055*(rB-.5)),bed6 && i.lum< -3.001);
 let mainland=!castaway && beachMix<.999;
 if castaway {
    base*=.92+.19*rC+.08*(rB-.5);
    bump=.0016*rC+.0011*rB;
    gloss=.067+.32*(1.-smoothstep(.07,.62,p.y));
    rough=39.;
 }else if bed6 && mainland {
   // Graded transition from wave-sorted sands to the lithified shelf.
   // Orient the fractured bands along the regional dip of the bed.
   let seaSeed=vec3<f32>(g.climate.x,0.,g.climate.y)*71.;
   // Rotate the whole column so that the regional fracture field crosses
   // the terrain grid. The smaller fields turn independently in 3D.
   let xz3=spin((p+seaSeed).xz,.443);
   let q3=vec3<f32>(xz3.x,p.y,xz3.y);
   let tilt=mat3x3<f32>(vec3<f32>(-.48,.60,.64),vec3<f32>(-.8,0.,-.60),vec3<f32>(-.36,-.80,.48));
   let mass=stone_noise(q3*.265);
   let pool=stone_noise((tilt*q3)*.773+vec3<f32>(1.,.72,.27)*mass);
   let fault=stone_noise(q3*1.72+vec3<f32>(.66,.42,.83)*pool);
   let crag=stone_noise((tilt*q3)*4.7+vec3<f32>(.5,.97,.6)*fault);
   let wear=stone_noise((tilt*(q3.zxy))*10.3+crag*.86);
   let strat=vec3<f32>(q3.x*1.6,q3.y*6.6+dot(q3.xz,vec2<f32>(-.43,.66)),q3.z*1.5);
   let lamina=stone_noise(strat*.7+vec3<f32>(pool*.9,1.46*mass+.58*fault+.14*crag,fault));
   let close=1.-smoothstep(.05,.26,footprint);
   let ridged=abs(.52-lamina+.077*(wear-.5));
   let mainSplit=(1.-smoothstep(.006,.049,ridged))*smoothstep(.29,.84,fault+.19*crag);
   let fineSplit=(1.-smoothstep(.003,.042,abs(.46-fault+.114*(crag-.5)+.055*(wear-.5))))*smoothstep(.23,.74,lamina);
   let split=max(mainSplit,.71*fineSplit);
   let crevice=smoothstep(.41,.68,.45*(1.-crag)+.33*(1.-wear)+.4*(1.-fault));
   let warped=p+vec3<f32>(.026*wear,.031*crag,.021*fault);
   let chip=pore_noise(warped,wt,footprint,26.);
   let sandgrain=pore_noise(p.yzx+.007*vec3<f32>(chip,wear,crag),wt.yzx,footprint,93.);
   let micro=pore_noise(p.zxy+.002*vec3<f32>(sandgrain,chip,wear),wt.zxy,footprint,266.);
   let granule=chip*.34+sandgrain*.43+micro*.23;
   let shells=smoothstep(.65,.84,granule+.14*wear);
   // Offset bedding drapes around the hard inclusions. Its dark recess,
   // bright broken edge and shelf normal all follow the same contour.
   // The two dips are allowed to intersect in cross-bedded outcrops.
   let rake=dot(q3,vec3<f32>(-1.45,8.33,2.12))+8.1*mass+4.83*pool;
   let joints=stone_noise((tilt*q3)*vec3<f32>(1.07,1.89,1.04)+.53*pool);
   let fracture=smoothstep(.23,.72,.61*joints+.24*pool+.21*crag);
   let fold=rake+2.47*fault+1.11*crag+.32*wear+.14*chip+4.83*joints;
   let drill=dot(q3,vec3<f32>(2.33,21.7,-1.37))+6.31*pool+1.29*lamina+.76*wear;
   let sheet=mix(.41,.96,fracture)*sin(fold)+.29*sin(drill)+.81*(wear-.5)+.39*(crag-.5);
   let groove=smoothstep(.27,.81,.54*pool+.56*crag+.17*chip);
   let pocket=(1.-smoothstep(-.99,-.46,sheet))*groove;
   let lip=(1.-smoothstep(.018,.32,abs(sheet+.29)))*groove*max(.14,.6+wear-.5);
   let gritBed=stone_noise((tilt*q3)*vec3<f32>(6.,7.,5.)+vec3<f32>(.7*pool,crag,.39*wear));
   let pits=smoothstep(.54,.84,.58*gritBed+.31*chip+.26*wear);
   let rockDetail=close*(1.-smoothstep(.032,.17,footprint));
   let strata=.39*(lamina-.5)+.29*(fault-.5)+.49*(crag-.5)+.37*(pool-.5)+.23*(wear-.5);
   let sorted=smoothstep(.05,.80,.48*pool+.12*mass+.32*crag+.21*chip);
   let exposed=mat+(.92-up)*.75+.22*(crag-.5)+.23*(pool-.5)+.16*(wear-.5);
   let shoreface=smoothstep(.04,1.07,exposed);
   let steep=1.-smoothstep(.47,.86,up+.21*(pool-.5)+.14*(crag-.5));
   mineral=max(steep,mix(shoreface,1.,smoothstep(1.,1.8,mat)));
   // Fine carbonate sediment collects in the lee of the lagoon reef.
   // The incoming water follows the same sand bars as the tidal cuts.
   let cay=clamp(i.rest.x,0.,1.)*smoothstep(.57,.92,up);
   let cut=clamp(i.rest.z,0.,1.);
   mineral*=1.-cay*(1.-smoothstep(.34,1.38,mat))*.81;
   let dark=g.depths.y;
   let blaze=g.biomes.w;
   let oxide=smoothstep(.31,.74,.52*pool+.35*mass+.27*lamina);
   let localStone=mix(vec3<f32>(.067,.091,.116),vec3<f32>(.389,.261,.167),oxide);
   var rockBase=mix(pigment,localStone,sub*(.34+.29*steep+.21*steep*(1.-shoreface)));
   let tintStone=vec3<f32>(1.)+vec3<f32>(.14,-.16,-.28)*blaze+vec3<f32>(-.26,-.12,.21)*dark;
   let shingle=clamp(1.+strata+close*(.74*(granule-.5)-.068*split+.10*shells)+rockDetail*(.085*sheet+.094*lip-.13*pits),.49,1.95);
   let salt=1.-smoothstep(.04,.58,abs(p.y-.3));
   rockBase*=mix(vec3<f32>(1.),vec3<f32>(.48,.58,.5),salt)*shingle*tintStone;
   let mossAbove=smoothstep(.85,4.1,p.y)*(1.-smoothstep(22.,45.,p.y))*smoothstep(.4,.82,.34*up+.53*pool+.24*crag);
   rockBase=mix(rockBase,vec3<f32>(.048,.143,.032)*(.31+.97*wear+.44*mass),mossAbove*.85);
   // Sand ripples change heading and break into pockets around an outcrop.
   let flow=spin(q,1.12*g.climate.z+.18);
   // Cross-bedded ripple trains curve around depressions. Their phases
   // move with the sediment, independent of the triangulation.
   let roll=noise(flow*.42+vec2<f32>(.71*mass,.39*pool));
   let run=noise(flow*vec2<f32>(.47,1.18)+2.1*roll);
   let drift=flow+vec2<f32>(.19*run+.24*mass,.23*roll+.18*pool+.025*wear);
   let tide=drift.x*3.61+drift.y*15.6+6.9*mass+.91*sin(flow.x*1.92+mass)+.81*run;
   let backwash=drift.x*13.72-drift.y*8.7+3.64*mass+4.27*pool+.67*fault;
   let current=smoothstep(.33,.69,.49*mass+.23*pool+.32*roll);
   let flank=mix(sin(backwash)+.23*sin(2.*backwash-.56),sin(tide)+.21*sin(2.*tide-.56),current);
   let front=mix(cos(backwash),cos(tide),current)-.27*flank;
   let scour=close*(.40+.60*smoothstep(.31,.74,pool-.18*(crag-.5)))*(1.-smoothstep(.24,.93,mineral));
   let gritLine=smoothstep(.38,1.23,-flank+.51*(wear-.5)+.27*(chip-.5))*scour;
   let loose=mix(vec3<f32>(.43,.33,.20),vec3<f32>(1.,.947,.778),sorted);
   let damp=smoothstep(-.12,.26,p.y)*smoothstep(-1.41,-.41,-p.y);
   let sandy=mix(pigment,loose,.33*sub)*mix(vec3<f32>(1.),vec3<f32>(.56,.57,.51),damp);
   let sandFactor=.88+.34*(pool-.5)+.16*(wear-.5)+.86*(granule-.5)+.19*scour*front-.19*gritLine;
   let sandBed=sandy*max(.28,sandFactor)+.18*shells*vec3<f32>(1.,.87,.61);
   let beach=1.-smoothstep(.26,.83,mineral);
   let elbow=smoothstep(.51,.84,.39*run+.42*pool+.28*wear+.13*chip);
   let streak=smoothstep(.54,.83,.39*mass+.38*roll+.34*pool-.16*flank);
   let gravel=beach*close*sub*streak;
   let stripe=vec3<f32>(.37,.273,.16)*(.75+.51*granule);
   base=mix(mix(sandBed,stripe,gravel*(.13+.39*elbow)),rockBase,mineral);
   // Pore and lamina relief enters the same tangent-space lighting as the
   // larger contours. Tiny grain frequencies attenuate before aliasing.
   let pores=.0081*(chip-.5)+.0023*(sandgrain-.5)+.0006*(micro-.5);
   let stratum=.105*(fault-.5)+.037*(crag-.5)+.019*(wear-.5)+.028*(lamina-.5)-.002*split;
   let shelf=rockDetail*(.013*sheet-.009*pocket+.004*lip-.008*pits);
   bump=mix(.017*scour*flank+.007*(wear-.5)+.53*pores,stratum*close+shelf+pores,mineral);
   seamShade=1.-mineral*close*(.115*crevice+.016*split);
   seamShade*=1.-mineral*rockDetail*(.17*pocket+.14*pits);
   gloss=mix(.019,.047+.18*max(salt,rain*(1.-sub)),mineral);
   rough=mix(41.,23.,mineral);
   // Coralline film grows on sheltered rock. Broken edges follow the
   // fracture contours rather than repeated screen-facing stamps.
   let lee=smoothstep(.37,.76,.34*mass+.37*pool+.37*crag+.13*wear);
   let calc=lee*mineral*sub*close;
   let enamel=smoothstep(.57,.78,granule+.17*wear)*smoothstep(.37,.78,crag);
   base+=vec3<f32>(.26,.194,.127)*mineral*close*enamel;
   seamShade*=1.-.23*mineral*close*smoothstep(.53,.79,1.-granule+.11*crevice);
   let cool=mix(vec3<f32>(.029,.18,.099),vec3<f32>(.32,.061,.099),smoothstep(.31,.72,mass-.18*g.biomes.z+.17*blaze));
   let frill=smoothstep(.41,.68,.42*gritBed+.34*crag+.26*chip+.15*wear);
   base=mix(base,cool*shingle,calc*(.24+.44*frill));
   base+=vec3<f32>(.24,.156,.077)*mineral*rockDetail*lip*(.31+.74*chip);
   // Encrusting shell beds occupy eroded pockets on the face. Fragments
   // sort into the troughs in the sand. Blend by coverage, never by
   // moving their coordinates when crossing a material boundary.
   let beds=vec3<f32>(crag,wear,lamina)*.026+warped;
   let wide=shell_field(beds*5.8,wt,footprint*5.8);
   let small=shell_field((beds.yzx+.006*vec3<f32>(wear,chip,crag))*15.3,wt.yzx,footprint*15.3);
   let settle=smoothstep(.54,.77,.37*mass+.34*crag+.21*gritBed+.19*wear+.07*fracture);
   let lime=wide*(.12+.88*settle)*mineral+small*mix(.14+.86*gritLine,.18+.82*frill,mineral);
   let coverage=sub*(1.-.37*mineral)*min(lime,vec4<f32>(1.));
   let nacre=mix(vec3<f32>(.32,.173,.073),vec3<f32>(.86,.78,.57),smoothstep(.25,.78,pool*.64+wear*.49));
   base=mix(base,nacre*(.51+.63*granule),coverage.y*.89);
   base+=coverage.z*vec3<f32>(.29,.235,.16);
   seamShade*=1.-.72*max(0.,coverage.x-.86*coverage.y);
   bump+=sub*(.018*wide.w*(.12+.88*settle)*mineral+.006*small.w*mix(.14+.86*gritLine,.18+.82*frill,mineral));
   gloss+=.073*coverage.z;
   let prism=mix(vec3<f32>(.058,.47,.39),vec3<f32>(.32,.16,.61),mass);
   // Luminescent film traces the rim of a fissure. Its brightest
   // inclusions survive only in the fine calcite grains. A broad
   // threshold on a single pore octave produced square patches.
   let colony=smoothstep(.34,.84,.48*wear+.31*crag+.21*pool);
   let granularity=clamp(.48+1.69*(granule-.5)+.38*(wear-.5),.05,1.);
   let fleck=smoothstep(.616,.831,.44*sandgrain+.32*micro+.24*chip);
   let crack=abs(.41*lamina+.27*fault+.18*wear+.14*granule-.508);
   let rimLight=(1.-smoothstep(.004,.024,crack))*smoothstep(.29,.68,pool);
   // Pools of luminescent microfauna spread along the sheltered face.
   let seep=smoothstep(.29,.81,crag*.37+pool*.41+mass*.33)*fracture;
   let veins=(.021+.096*seep)*rimLight+.019*split;
   let vein=granularity*(veins+colony*(.017+.36*fleck*seep));
   let dimmer=.12+.59*g.biomes.x+.75*dark+.31*blaze;
   let crystal=mix(prism,vec3<f32>(.92,.164,.014),blaze);
   glazes=(calc*vein+mineral*coverage.z*.21*frill)*dimmer*crystal;
   // Colonies in the twilight band trace protected little caves in the
   // fractured crust. Each patches over only part of a ledge.
   let chimney=stone_noise((tilt*q3)*vec3<f32>(.51,.89,.51)+vec3<f32>(.69*pool,.31*crag,.5*lamina));
   let vent=smoothstep(.48,.79,chimney+.12*sheet+.17*pool);
   let twilightBed=sub*mineral*close*smoothstep(9.,43.,depth);
   let ledge=twilightBed*vent;
   let trace=ledge*smoothstep(.37,.79,.38*wear+.38*granule+.27*chip+.25*lip);
   let zoo=mix(vec3<f32>(.113,.489,.64),vec3<f32>(.37,.125,.81),smoothstep(.3,.67,mass*.74+pool*.37));
   let chroma=mix(zoo,vec3<f32>(1.14,.31,.054),blaze);
   glazes+=chroma*trace*(.018+.125*rimLight+.086*lip+.15*fleck);
   base=mix(base,base*(.81+.26*pool)+chroma*.085,ledge*(.24+.76*frill));
   seamShade*=1.-twilightBed*.088*pocket;
   // Broken lava flanks with a glassy margin, an iron oxide stain and a
   // warm line of filter feeders. Narrow seams die out into cooled rock.
   let hot=smoothstep(.22,.90,blaze)*sub*close;
   let wall=clamp(mineral+.56*(1.-up),0.,1.);
   let face=sub*close*wall;
   let scar=.75*mass+.58*pool+.31*fault+.19*crag+.046*wear-.91;
   let path=abs(scar+.053*sin(fold*.49));
   let fractureBed=1.-smoothstep(.005,.069+min(.1,footprint),path);
   let fissure=fractureBed*smoothstep(.28,.68,.5*lamina+.31*fault+.27*chip);
   let cold=smoothstep(-.22,.21,scar+.13*(wear-.5));
   let basalt=mix(vec3<f32>(.028,.029,.054),vec3<f32>(.268,.061,.023),.24*cold+.76*oxide);
   let glass=clamp(.55+.31*mineral+.11*steep,0.,1.)*hot;
   base=mix(base,basalt*shingle+vec3<f32>(.31,.103,.032)*lip,glass*.72);
   seamShade*=1.-.075*hot*fractureBed;
   gloss+=.047*glass*(1.-oxide);
   bump+=hot*(.024*cold-.008*fractureBed+.009*lip);
   let slag=vec3<f32>(1.24,.198,.019);
   glazes+=slag*hot*(.024*fractureBed+.31*fissure*fissure*(.17+1.27*granule));
   // Encrusting disks follow the wash of the same shear faults. The
   // highly variable scale of daughter groups breaks up the colony margin.
   let fall=smoothstep(.43,.68,.51*pool+.27*lamina+.24*gritBed+.19*wear);
   let district=smoothstep(.23,.73,.31*mass+.35*joints+.39*fault);
   let group=smoothstep(.30,.77,.76*gritBed+.31*fault+.12*wear);
   let richness=clamp((.32+district)*fall+.37*fissure,0.,1.)*group;
   // Rose-coloured coralline algae spread in sheets beside the cool
   // water seeps. Distinct outlines follow cuts in the host rock, so a
   // vertical slab has a readable relief even at arm's length.
   let scarp=sub*close*mineral*smoothstep(.14,.64,1.-up);
   let growth=.46*pool+.33*mass+.39*fault+.18*lamina+.058*crag+.019*chip;
   let contour=growth-.756+.031*sin(5.*lamina+3.5*wear);
   let skin=scarp*smoothstep(-.035,.018,contour);
   let rim=scarp*(1.-smoothstep(.002,.023+footprint*.29,abs(contour)));
   let tints=mix(vec3<f32>(.024,.35,.316),vec3<f32>(.59,.073,.23),smoothstep(.4,.69,.69*mass+.45*pool));
   let pigmentBed=mix(tints,vec3<f32>(.76,.153,.058),blaze);
   let rimColor=mix(mix(vec3<f32>(.24,1.05,.84),vec3<f32>(.98,.43,.82),smoothstep(.32,.7,pool+.18*dark)),vec3<f32>(1.,.51,.085),blaze);
   let mottling=.37+.59*granule+.46*wear;
   base=mix(base,pigmentBed*mottling,skin*(.28+.33*frill));
   base+=rimColor*rim*(.09+.26*lip+.14*chip);
   bump+=.026*skin+.008*rim;
   seamShade*=1.-scarp*(.066-.041*frill)*(1.-smoothstep(.002,.04,abs(contour+.035)));
   glazes+=rim*rimColor*(.004+.032*frill*frill+.015*dark);
   let nursery=min(1.,face*richness+skin*(.18+.64*gritBed)+.42*rim);

   if nursery>.008 && footprint<.032 {
     let colonyPos=p+vec3<f32>(.088*crag+.009*chip,.21*fault+.018*wear,.129*lamina+.023*gritBed);
     let adults=at_surface(colonyPos*4.21,wt,footprint*4.21);
     let buds=at_surface((colonyPos.zxy+vec3<f32>(.08,.13,.03))*10.5,wt.zxy,footprint*10.5);
     let crests=at_surface((warped.zxy+vec3<f32>(.7,.2,-.3))*1.39,wt.zxy,footprint*1.39)*scarp;
     let blooms=crests+(adults+.65*buds*(1.-adults.x))*(1.-crests.x);
     let temper=mix(vec3<f32>(.062,.47,.425),vec3<f32>(.43,.12,.46),smoothstep(.29,.70,.64*mass+.31*lamina+.25*dark));
     let body=mix(temper,vec3<f32>(.78,.115,.023),hot);
     let halo=mix(mix(vec3<f32>(.16,.92,.92),vec3<f32>(.56,.33,1.12),dark),vec3<f32>(1.42,.58,.055),hot);
     let lace=nursery*blooms*(1.-.86*hot);
     base=mix(base,body*(.67+.58*wear),min(1.,lace.y));
     bump+=.037*lace.w;
     seamShade*=1.-.64*max(0.,lace.x-.88*lace.y);
     glazes+=halo*lace.z*(.12+.46*district)*(.23+.51*max(max(g.biomes.x,hot),dark));
   }
   // Broken beds of coarse shell hash drift across the flatter banks.
   // Patches are swept off bright crests and settle in the hollows.
   let debris=beach*sub*close*smoothstep(.31,.79,.57*pool+.41*crag-.24*flank+.15*fault+.25*streak);
   let chips=at_surface((p+vec3<f32>(.09*pool,.05*wear,.06*roll))*2.51,wt,2.51*footprint)*gravel;
   base=mix(base,vec3<f32>(.96,.655,.41)*(.71+.41*wear),.94*chips.y);
   base+=chips.z*vec3<f32>(.33,.28,.23);
   bump+=.020*chips.w-.003*gravel*elbow;
   seamShade*=1.-.79*max(0.,chips.x-.73*chips.y);
   let shellBed=at_surface((p+vec3<f32>(.04*wear,.06*crag,.09*fault))*8.14,wt,8.14*footprint);
   let pearl=mix(vec3<f32>(.45,.21,.094),vec3<f32>(1.,.78,.50),wear);
   base=mix(base,pearl*(.43+.53*granule),min(1.,.96*debris*shellBed.y));
   base+=debris*shellBed.z*vec3<f32>(.34,.30,.24);
   seamShade*=1.-debris*(.43*shellBed.x+.24*gritLine);
   bump+=.016*shellBed.w*debris;
   base*=1.+scour*(.11*front-.099*gritLine);
   if cay>.001 {
     // A wet, reflective fringe with edges broken by the last swash.
     // Turquoise water marks scoured sand. The beach dries toward ivory.
     let wash=p.y-shore*.76+.053*(wear-.5)+.021*(chip-.5);
     let retreat=1.-smoothstep(.018,.18,wash);
     let dampEdge=1.-smoothstep(.03,.45,wash+.063*(pool-.5));
     let wet=max(rain*.64,mix(dampEdge,1.,sub));
     let pearlSand=mix(vec3<f32>(.91,.709,.43),vec3<f32>(1.02,.965,.823),.32+.68*sorted);
     let grains=pearlSand*(.88+.43*(granule-.5)+.23*(wear-.5)+.10*(mass-.5));
     let tideColor=mix(vec3<f32>(.65,.53,.43),vec3<f32>(.90,1.01,1.05),sub);
     let pure=grains*mix(vec3<f32>(1.),tideColor,wet);
     let sandWeight=cay*(1.-mineral);
     base=mix(base,pure*(1.+sub*scour*(.15*front-.12*gritLine)),sandWeight*(.68-.32*sub));
     base*=vec3<f32>(1.)+cut*sub*vec3<f32>(-.18,.036,.075);
     let seam=exp(-abs(wash-.016)*28.)*smoothstep(.20,.74,roll+.54*gritBed);
     base+=vec3<f32>(.61,.75,.72)*sandWeight*seam*(.37+.88*chip);
     let lace=sin(29.*(p.y+.082*pool)+2.8*roll+1.43*wear);
     let tideLine=sandWeight*(1.-sub)*smoothstep(.16,.59,dampEdge)*(1.-retreat);
     base*=1.-.13*tideLine*(.54+.46*lace);
     gloss+=.29*sandWeight*retreat*(1.-sub);
     rough=mix(rough,104.,wet*sandWeight*(1.-sub));
     // Long streamers of pale mica and travelling caustics in the cuts.
     let stream=spin(q,.49)+vec2<f32>(roll*.32,wear*.05);
     let filigree=noise(vec2<f32>(stream.x*2.8,stream.y*.94-g.eye.w*.38)+mass);
     let shine=pow(max(0.,1.-abs(filigree-.48)*6.3),3.);
     base+=vec3<f32>(.28,.62,.58)*shine*cut*close*(.3+.7*lum)*sub;
     bump+=sandWeight*(.0034*roll+.0023*lace*tideLine+.005*shellBed.w*close);
   }
   if abs(i.rest.y)>.003 {
     // Ribbon-shaped flecks of light move with the same swell as the
     // upper blades. Leave the bright sand clear of canopy shade.
     let drift=reef_current(p*.62).xz;
     let flecks=noise((p.xz+.68*drift)*vec2<f32>(.87,2.42)+vec2<f32>(.53*p.z,.84*p.x));
     let shafts=smoothstep(.38,.76,flecks);
     let daylight=(.35+.65*lum)*(1.-.52*rain)*sub;
     let shade=daylight*max(0.,-i.rest.y);
     let poolLight=daylight*max(0.,i.rest.y);
     seamShade*=1.-.105*shade;
     base+=vec3<f32>(.11,.13,.073)*shade*shafts;
     base*=vec3<f32>(1.)+shade*vec3<f32>(-.12,.055,.054)
         +poolLight*vec3<f32>(.31,.23,.094)*(.63+.51*shafts);
   }
   let relief=detritus(q3,base,footprint,mineral,wear,gritLine,pool,mass,blaze,sub);
   let deposits=seabed14(relief.rgb,q3,mineral,footprint,up,vec4<f32>(pool,mass,crag,fault),vec4<f32>(wear,granule,lamina,sorted));
   base=mix(relief.rgb,deposits.rgb,sub);
   bump=bump*mix(1.,.58,sub)+relief.w*.63+deposits.w*sub;
   let crustSkin=coastal_film(p,base,vec4<f32>(mass,pool,crag,wear),granule,up,footprint,mineral*(.67+.23*lee));
   // The same crack formerly darkened albedo, the relief normal and
   // ambient occlusion in several layers. Keep one shallow hint of relief.
   let crustTone=vec3<f32>(.085,.102,.122)*(.51+.36*crag+.32*granule);
   base=mix(base,crustSkin.rgb,.78)+crustTone*mineral*sub*.31;
   let litGrain=vec3<f32>(.14,.183,.174)*(.52+.57*granule);
   base=mix(base,base*(.86+.28*granule)+litGrain*.12,sub*mineral);
   seamShade=mix(seamShade,.50+.50*clamp(seamShade,0.,1.),sub);
   bump=(bump+crustSkin.w)*mix(1.,.73,sub);
 }else if mat<3.5 && mineral<1.{
   let bed=noise(uv*2.3);
   let shell=noise(uv*86.);
   let grains=(shell-.48)*.17+gritFade*grain*.36;
   let ridges=ripple*(.36+.64*bed);
   base*=1.+grains+.17*ridges+.22*(bed-.5)+.14*(rC-.5);
   base*=1.-.34*smoothstep(.74,.9,shell);
   base*=mix(vec3<f32>(1.),vec3<f32>(.59,.56,.48),smoothstep(-.1,.35,p.y)*smoothstep(-1.36,-.25,-p.y));
   n=normalize(n+vec3<f32>(.069,0.,.21)*cos(band)*(.27+bed)+vec3<f32>(rC-.5,0.,grain*gritFade)*.13);
   gloss=.023;
 }
 if mat<3.5{
   if !bed6 && mineral>0.{
   let silt=base;let ns=n;base=pigment;
   n=normalize(mix(ns,normal0,mineral));
   let cracks=smoothstep(.35,.5,abs(rA-.48+rB*.22));
   let fracture=1.-smoothstep(.012,.055,abs(rA-.54+(rB-.5)*.35));
   let strata=sin(p.y*8.+rA*5.3+p.x*.31+rB*.5);
   base*=.98+.53*(rA-.5)+.41*(rB-.5)+.31*(rC-.5)+.2*grain*gritFade-.21*cracks-.31*fracture+.094*strata;
   bump=rA*.062+rB*.016+rC*.0035;
   let salt=1.-smoothstep(.04,.58,abs(p.y-.3));
   base*=mix(vec3<f32>(1.),vec3<f32>(.48,.58,.5),salt);
   // Fine moss clings to wetter, north-facing ledges on offshore stacks.
   let wetrock=smoothstep(.72,4.7,p.y)*(1.-smoothstep(22.,45.,p.y));
   let lichen=g.habitat.y*wetrock*smoothstep(.24,.83,.44*n.y+.48*rA+.18*rB+.17*noise(q*.36));
   base=mix(base,vec3<f32>(.041,.114,.036)*(.6+rC+.57*rB),lichen*.84);
   gloss=.075+.31*max(salt,rain);
   base=mix(silt,base,mineral);
   gloss=mix(.023,gloss,mineral);rough=mix(24.,37.,mineral);bump*=mineral;
   }
 }else if mat<4.5{
   let ring=sin(p.y*32.+rA*3.);
   base*=.95+.19*ring+.52*(rB-.5);bump=rC*.006+ring*.004;
   if i.lum< -7.5 && g.lighting.w<=1.5 {
      let fibre=stone_noise(p*vec3<f32>(19.,1.85,19.)+rA*2.1);
      let flake=stone_noise(p*vec3<f32>(53.,19.,53.)+fibre);
      let dark=smoothstep(.6,.82,fibre+.18*(flake-.5));
      let moss=smoothstep(.49,.7,rA*.54+rB*.3+flake*.16);
      base*=.76+.6*flake+.33*fibre-.52*dark;
      base=mix(base,vec3<f32>(.073,.124,.033)*(.5+flake),moss*.86);
      bump=.022*fibre+.004*flake-.009*dark;
   } else if i.lum< -7.5 {
      let wood=bark_plates(p,pigment,n,footprint);
      base=wood.xyz;
      bump=wood.w;
      gloss=.052+rain*.12; rough=19.;
   }
 }else if i.lum< -6.5 && abs(mat-5.)<.1 && i.rest.z>6.5 {
   let spray=shoot_material(i.rest,base,bodyPixel,atlasDx,atlasDy);
   if spray.w<0. {discard;}
   base=spray.xyz;
   bump=spray.w;
   gloss=.068+rain*.21; rough=30.;
 }else if i.lum< -6.5 && abs(mat-5.)<.1 && g.lighting.w<=1.5 {
   let uvLeaf=i.rest.xy;
   let across=abs(uvLeaf.x);
   let petal=i.rest.z>2.5;
   let fern=i.rest.z>1.5 && !petal;
   let tLeaf=uvLeaf.y;
   let scaleL=select(11.,17.,fern);
   let grain=noise(uvLeaf*vec2<f32>(32.,66.));
   let rib=abs(fract((tLeaf-.15*across-.065*uvLeaf.x*uvLeaf.x)*scaleL+.06*grain)-.5);
   let detail=1.-smoothstep(.015,.125,bodyPixel);
   let ribs=detail*(1.-smoothstep(.012,.095,rib));
   let vein=(1.-smoothstep(.009,.054,across))*(1.-tLeaf);
   let edge=smoothstep(.74,1.,across);
   let cells=noise(uvLeaf*vec2<f32>(5.,9.)+grain*.19);
   let striae=cos(uvLeaf.x*39.-2.7*grain)*detail;
   base*=.73+.4*tLeaf+.34*(cells-.5)+.29*(grain-.5)*detail+select(.18*ribs+.46*vein,.13*striae,petal);
   base+=vec3<f32>(.088,.106,.014)*(vein+.29*ribs+.41*edge)*select(1.,.35,petal);
   bump=.0017*vein+.00039*ribs+.0006*cells;
   gloss=.087+rain*.13; rough=34.;
 }else if i.lum< -6.5 && abs(mat-5.)<.1 {
   // UVs are fixed to the frond, including split edges and folded petals.
   // Fade the secondary vein and seed detail before it falls below a pixel.
   let uvLeaf=i.rest.xy;
   let across=abs(uvLeaf.x);
   let tissueID=round(i.rest.z);
   let petal=tissueID==3.;
   let strands=tissueID==2. || tissueID==5. || tissueID==6.;
   let tLeaf=clamp(uvLeaf.y,0.,1.);
   let detail=1.-smoothstep(.014,.088,bodyPixel);
   let closeLeaf=1.-smoothstep(.003,.036,bodyPixel);
   let mottled=noise(uvLeaf*vec2<f32>(4.1,7.3)+tissueID);
   let pores=noise(uvLeaf*vec2<f32>(35.,64.)+mottled*1.17);
   let flex=across*(.17+.092*tLeaf)+.044*across*across;
   let angleL=tLeaf-flex+.015*mottled;
   let ribs=abs(fract(angleL*select(9.,15.,tissueID==4.))-.5);
   let rib=detail*(1.-smoothstep(.012,.094,ribs));
   let edge=smoothstep(.74,.99,across);
   let vein=(1.-smoothstep(.01,.076-.05*tLeaf,across))*detail;
   let fuzz=cos(uvLeaf.x*30.+.97*mottled+2.*pores)*detail;
   let curl=sin(tLeaf*4.+across*.9);
   let rimColor=vec3<f32>(.16,.164,.045);
   base*=.84+.31*tLeaf+.11*curl+.39*(mottled-.5)+.43*(pores-.5)*closeLeaf;
   if petal {
      let throat=1.-smoothstep(.05,.7,tLeaf);
      let freckle=smoothstep(.54,.81,pores)*throat*detail;
      base*=.95+.119*fuzz+.13*edge-.61*freckle;
      base=mix(base,vec3<f32>(.59,.17,.013),.34*throat*throat);
      base+=vec3<f32>(.063,.051,.051)*edge;
   } else if strands {
      let bristle=cos((tLeaf-.12*across)*89.+2.6*mottled)*detail;
      let awn=select(.034,.19,tissueID==6.);
      base*=1.+.13*fuzz+awn*bristle+.15*vein;
      base+=rimColor*(.19*vein+.12*edge);
   } else {
      let filled=tissueID==4.;
      let sideVein=.5+.5*cos(165.*angleL+9.*across+.92*pores);
      let fleck=smoothstep(.62,.79,mottled*.37+pores*.63)*closeLeaf;
      base*=1.+.18*rib+.35*vein+.19*sideVein*closeLeaf-.37*fleck;
      let veinNet=abs(fract(across*16.+.46*pores+1.8*angleL)-.5);
      let lace=(1.-smoothstep(.008,.079,veinNet))*(1.-rib)*closeLeaf;
      base+=rimColor*(.52*vein+.23*edge+select(.19,.36,filled)*rib+.13*lace);
   }
   bump=.0013*vein+.00041*rib+.0009*mottled+.00021*pores*closeLeaf;
   gloss=select(.076,.14,tissueID==4.)+rain*.13; rough=36.;
 }else if abs(mat-7.)<.1 && i.lum< -0.95 {
   let alga=kelp_skin(i,base,bladePixel);
   base=alga.rgb;bump=alga.w;gloss=.132;rough=42.;
 }else if foliage{
   let st=i.rest;
   let fold=stone_noise(st*vec3<f32>(14.,3.3,15.));
   let cell=stone_noise(st*vec3<f32>(38.,9.,33.)+fold*.76);
   let rib=sin(i.info.y*159.+fold*2.);
   let fineLeaf=1.-smoothstep(.008,.055,footprint);
   base*=1.+.49*(fold-.5)+fineLeaf*(.37*(cell-.5)+.12*rib);
   bump=.003*fold+.0015*cell*fineLeaf;
   if abs(mat-7.)<.4{
     let edge=pow(clamp(1.-abs(dot(n,v)),0.,1.),3.);
     base*=vec3<f32>(1.11,1.12,.89)*(1.+.22*edge);
   }
   base*=1.+.12*gritFade*rib+.24*(rB-.5)+.16*(rC-.5);
   gloss=.11;rough=38.;
 }else if mat==98. && i.lum< -1. {
    let folds=cave_cap(i,bodyPixel);
    base=folds.xyz;bump=folds.w;
    gloss=select(.066,.218,i.lum< -2.5);rough=select(24.,55.,i.lum< -2.5);
 }else if mat==96. && i.lum< -4.5 {
    let tStone=i.rest.z;
    let stoneAngle=atan2(i.rest.y,i.rest.x+.000001);
    let fluting=cos(stoneAngle*13.+2.8*tStone+.35*sin(7.*stoneAngle));
    let drip=stone_noise(p*vec3<f32>(19.,1.6,19.));
    let fineStone=1.-smoothstep(.031,.124,bodyPixel);
    let rippleStone=cos(117.*tStone+1.8*drip+.87*fluting);
    let ring=pow(.5+.5*rippleStone,3.)*fineStone;
    let calcite=1.-smoothstep(.049,.39,abs(drip-.59));
    let crust=vec3<f32>(.93,.76,.5)*(.41+.28*rC+.11*fluting*fineStone);
    base=mix(base,crust,.34*calcite+.24*ring);
    base*=.89+.21*drip+fineStone*(.18*fluting+.13*ring);
    bump=.0039*drip+.0023*ring+.0031*fluting*fineStone;
    gloss=.12+.11*calcite;rough=45.;
 }else if mat==95. {
    let pearl=stone_noise(p*35.);
    base*=.74+.49*pearl;
    bump=.00083*pearl;gloss=.46;rough=94.;
 }else if mat==97. {
    let fiber=stone_noise(p*vec3<f32>(30.,4.5,30.)+rA);
    let cork=stone_noise(p*vec3<f32>(56.,12.,56.)+fiber*1.9);
    let split=1.-smoothstep(.03,.13,abs(fiber+.15*cork-.39));
    let velour=smoothstep(.48,.71, .6*rA+.4*cork);
    let atten=1.-smoothstep(.008,.074,footprint);
    base*=.94+atten*(.64*(cork-.4)-.52*split);
    base=mix(base,vec3<f32>(.062,.146,.026)*(.61+cork),velour*.57);
    bump=.008*fiber+.0021*cork*atten;gloss=.061;rough=31.;
 }else if mat==94. && i.lum< -3. {
    let along=i.rest.y;
    let across=abs(i.rest.x);
    let vein=1.-smoothstep(.011,.059+bodyPixel,across);
    let lattice=along*17.5-.91*across-.46*across*across+.16*sin(along*19.);
    let pin=pow(max(0.,cos(6.28318*lattice)),6.)*(1.-smoothstep(.014,.05,bodyPixel));
    let stipple=noise(i.rest.xy*vec2<f32>(17.,45.));
    let margin=smoothstep(.83,1.,across);
    base*=.63+.35*stipple+.19*along+.18*pin;
    base+=i.color*vec3<f32>(.122,.151,.032)*(.72*vein+.41*margin+.17*pin);
    gloss=.071+.072*stipple;rough=43.;
    bump=.0017*vein+.00057*pin+.0004*stipple;
 }else if mat==113. || abs(mat-20.25)<.001 {
    // Skin and cloth have no world-space mineral pores. The fallback
    // surface would project streaks across a forearm as it moves.
    gloss=.019;
    rough=28.;
    bump=0.;
 }else if mat==112. {
    // The UV seams belong to the source mesh. Position-based mapping would
    // slide the eyes and clothing when the head nods or the shoulders bend.
    let layer=100+i32(clamp(round(i.rest.z),0.,5.));
    let dye=textureSampleGrad(strataMaps,strataWrap,i.rest.xy,layer,atlasDx,atlasDy).rgb;
    base=pow(max(dye,vec3<f32>(0.)),vec3<f32>(2.18))*i.color;
    gloss=.025;
    rough=29.;
 }else if mat==102.{
    let id=i32(round(i.rest.z));
    // Matching screen-door masks swap boughs without drawing translucent
    // halos or sorting large collections of cutout leaves every frame.
    let mask=fract(52.982*fract(dot(floor(i.clip.xy),vec2<f32>(.06711,.005837))));
    if select(mask>=standCoverage,mask< -standCoverage,standCoverage<0.){discard;}
    if id>=128{
       let skinData=reserve_skin(i,id,n,s,atlasDx,atlasDy,dx,dy,rain);
       base=skinData.pigment;n=skinData.up;rough=skinData.specularPower;gloss=skinData.gloss;
    }else if id==63{
       base=vec3<f32>(1.,.43,.19)*i.color;rough=18.;gloss=.055;
    }else{
      let texel=textureSampleGrad(strataMaps,strataWrap,i.rest.xy,id,atlasDx,atlasDy);
      let fade=smoothstep(.003,.025,bodyPixel);
      let pigment=texel.rgb*texel.rgb*i.color;
      if stand_cut(id) {
        if texel.a<mix(.32,.16,fade){discard;}
        let low=select(.79,1.,id>=48);
        let rim=pow(max(0.,dot(-s,n)),1.5);
        base=pigment*mix(vec3<f32>(1.08,1.25,1.17),vec3<f32>(1.42,1.68,1.39),low);
        base+=pigment*vec3<f32>(.97,.83,.29)*rim;
        base*=vec3<f32>(.63,.61,.66);
        n=normalize(n*.71+vec3<f32>(0.,.48,0.));
        gloss=.054+.038*rain;rough=26.;
      }else{
        let offsetN=textureSampleGrad(strataMaps,strataWrap,i.rest.xy,id+1,atlasDx,atlasDy).xy*2.-1.;
        let signUV=select(-1.,1.,atlasDx.x*atlasDy.y>atlasDx.y*atlasDy.x);
        let basisU=signUV*(dx*atlasDy.y-dy*atlasDx.y);
        let basisV=signUV*(dy*atlasDx.x-dx*atlasDy.x);
        n=normalize(n+(.85-.34*fade)*(offsetN.x*basisU*inverseSqrt(max(1.e-14,dot(basisU,basisU)))-offsetN.y*basisV*inverseSqrt(max(1.e-14,dot(basisV,basisV)))));
        base=pigment*select(1.47,1.24,id==50);
        rough=34.;gloss=.062+.084*rain;
      }
    }
 }else if mat==100. || mat==101. {
    let green=mat==100.;
    let surfaceID=select(14,12,green);
    let chart=textureSampleGrad(strataMaps,strataWrap,i.rest.xy,surfaceID,atlasDx,atlasDy);
    if green && chart.a<mix(.42,.17,smoothstep(.004,.02,bodyPixel)) {discard;}
    // The fern and the stone atlases have independent tangent frames.
    let reliefMap=textureSampleGrad(strataMaps,strataWrap,i.rest.xy,surfaceID+1,atlasDx,atlasDy).xy*2.-1.;
    let handed=select(-1.,1.,atlasDx.x*atlasDy.y>atlasDx.y*atlasDy.x);
    let tangent=handed*(dx*atlasDy.y-dy*atlasDx.y);
    let bitangent=handed*(dy*atlasDx.x-dx*atlasDy.x);
    let du=tangent*inverseSqrt(max(1.e-14,dot(tangent,tangent)));
    let dv=bitangent*inverseSqrt(max(1.e-14,dot(bitangent,bitangent)));
    n=normalize(n+(reliefMap.x*du-reliefMap.y*dv)*select(.91,.54,green));
    base=chart.rgb*chart.rgb*i.color*select(1.28,1.52,green);
    if green {base+=vec3<f32>(.028,.072,.006)*pow(max(dot(-s,n),0.),1.5);}
    gloss=select(.057,.084,green)+rain*.093;rough=select(32.,26.,green);
 }else if mat==99. {
    let growth=(i.info.y-.58)*2.44;
    let stria=sin(growth*85.+rB*2.83+.68*rC);
    let velvet=stone_noise(p*95.);
    let rippleRing=.26*stria*(1.-smoothstep(.004,.018,footprint));
    base*=.78+.32*velvet+.17*rB+rippleRing;
    base=mix(base,vec3<f32>(.52,.28,.109),.56*smoothstep(.945,.996,growth));
    bump=.0018*velvet+.0026*rippleRing;
    gloss=.027;rough=16.;
 }else if mat==84. {
    let pit=stone_noise(p*57.+rB);
    let calc=stone_noise(p*19.+pit*.57);
    base*=.62+.43*calc+.34*pit;
    base=mix(base,vec3<f32>(.107,.128,.049),smoothstep(.6,.82,calc+.12*(pit-.5))*.75);
    bump=.005*calc+.0016*pit; gloss=.038+rain*.071;
 }else if mat==63. {
    let quartzFinish=quartz_skin(p,n,v,base,footprint);
    base=quartzFinish.xyz;
    rough=92.;gloss=.51;bump=quartzFinish.w;
 }else if relic && style>=34. {
   let finish=building_finish(mat-30.,p,i.rest,n,base,wt,footprint,stockPixel,dx,dy,atlasDx,atlasDy,rain);
   base=max(finish.albedo,vec3<f32>(.0001));
   n=normalize(n+finish.detail);
   bump=finish.lift;
   gloss=finish.sheen;
   rough=finish.exponent;
 }else if relic{
   let finish=salvage_finish(style,p,i.rest,n,base,depth,footprint,stockPixel);
   base=max(finish.albedo,vec3<f32>(.0001));
   bump=finish.lift;
   gloss=finish.sheen;
   rough=finish.exponent;
   phosphor=finish.phosphor;
 }else if mat>24.5 && mat<29.5{
   base=algae_pigment(i,base,footprint);
   gloss=.23;rough=37.;
 }else if abs(mat-24.)<.001 {
   // Sweep the primary vanes with the wrist. The narrower tail
   // feathers diverge towards the tips of the fork.
   let st=i.rest;
   let span=abs(st.x);
   let fork=1.-smoothstep(-.22,-.154,st.z);
   let plume=smoothstep(.056,.094,span+fork);
   let slant=mix(.11,.77,smoothstep(.16,.45,span));
   let fan=mix((span+st.z*slant)*34.,(span+.36*st.z)*53.,fork);
   let vane=fract(fan)-.5;
   let close=1.-smoothstep(.003,.018,bodyPixel);
   let quill=exp(-670.*vane*vane);
   let edge=smoothstep(.32,.49,abs(vane));
   let barb=sin(1348.*st.z+29.*abs(vane))*(1.-smoothstep(.0005,.0025,bodyPixel));
   let nap=stone_noise(st*vec3<f32>(117.,131.,47.));
   base*=1.+close*(.19*(nap-.5)+plume*(.15*quill-.39*edge+.064*barb));
   let coverts=smoothstep(.064,.139,span)*(1.-smoothstep(.24,.42,span));
   let trailing=1.-smoothstep(-.102,.031,st.z);
   let scallop=pow(.5+.5*cos(209.*st.z+2.2*abs(vane)+1.17*nap),6.);
   let tip=smoothstep(.29,.51,span);
   base*=1.-close*(.21*scallop*coverts+.27*tip*trailing);
   base+=vec3<f32>(.074,.091,.137)*quill*plume*close;
   let eye=length(st.yz-vec2<f32>(.058,.147));
   let iris=1.-smoothstep(.005,.008+bodyPixel*.12,eye);
   base=mix(base,vec3<f32>(.007,.009,.013),iris*close);
   bump=.00034*close*(nap+plume*(quill-edge));
   bump-=.00038*close*scallop*coverts;
   gloss=.09+.63*iris*close;rough=54.;
 }else if mat==13. {
   let shell=chitin(i,base,bodyPixel);
   let eye=abs(i.info.y-6.)<.35;
   base=shell.rgb; bump=shell.w;
   gloss=select(.26,.84,eye);rough=select(46.,91.,eye);
 }else if (abs(mat-6.)<.01 || abs(mat-9.)<.1) && footprint<.12 {
   let cell=lithic_polyp(i,base,footprint);
   let fade=1.-smoothstep(.029,.12,footprint);
   base=mix(base,cell.rgb,fade);
   bump=mix(rC*.005,cell.w,fade);
   let bubble=polyp_family(mat)==4.;
   gloss=select(.124,.34,bubble);
   rough=select(38.,73.,bubble);
 }else if abs(mat-6.03125)<.001 {
   gloss=.31; rough=68.;bump=0.;
 }else if mat>=70. && mat<80. && mat!=74. {
   let detailed=tide_hide(i,base,bodyPixel);
   base=detailed.rgb;bump=detailed.w;
   gloss=select(.139,.27,mat==72. || mat==73. || mat==75. || mat==76.);
   rough=select(39.,68.,mat==72. || mat==73.);
 }else if mat==74.{
   // A polished pearl should reflect the arch without the grit of a rock.
   bump=0.; gloss=.52;rough=74.;
 }else if fish{
   gloss=.32;rough=51.;
 }else{
   let pores=smoothstep(.61,.87,noise(uv*131.));
   base*=1.+.3*(rC-.5)+.16*(rB-.5)-pores*.32;
   bump=rC*.005+pores*.002;gloss=.095;
 }
 // Forest duff, trail gravel and sunlit grass share their edges with the seeded plant maps.
 if mainland && i.lum< -1.5 && mat<3.5 && p.y>.33 {
    let blot=noise(p.xz*.77+rA*.79);
    let litter=noise(p.xz*6.2+blot);
    let fibre=noise(p.xz*vec2<f32>(39.,19.)+litter*1.6);
    let gritL=(fibre-.5)*(1.-smoothstep(.022,.11,footprint));
    let canopy=smoothstep(.14,.89,i.rest.x+.25*(blot-.5));
    let pathL=smoothstep(.14,.75,i.rest.z+.34*(litter-.5)+.23*(blot-.5));
    let dry=vec3<f32>(.34,.215,.078);
    let green=mix(vec3<f32>(.18,.235,.048),vec3<f32>(.042,.114,.024),smoothstep(.25,.87,i.rest.y*.66+blot*.43));
    let duff=mix(vec3<f32>(.091,.049,.021),vec3<f32>(.051,.101,.028),smoothstep(.23,.71,blot*.6+litter*.4));
    let turf=mix(green,duff,canopy);
    let chips=smoothstep(.66,.81,litter+.17*gritL);
    let cover=smoothstep(.36,1.63,p.y+.37*(blot-.5))*smoothstep(.53,.9,up+.27*(litter-.5))*smoothstep(.035,.21,i.rest.y);
    let earth=mix(turf,dry*(1.-canopy*.54),pathL)*(.62+.58*litter+.67*gritL+.33*(blot-.31))+chips*vec3<f32>(.146,.099,.052);
    base=mix(base,earth,cover);
    bump=mix(bump,litter*.024+gritL*.009+chips*.004,cover);
    gloss=mix(gloss,.022+rain*.077,cover);
    seamShade*=1.-.32*cover*canopy;
    if g.lighting.w>.5{
        // Wind-scoured crests break into angular bedding. Banks shelter
        // warm grass at lower elevations and retain moss in the gullies.
        let belt=smoothstep(11.,23.,p.y+3.6*(blot-.5)+1.9*(litter-.5));
        let grain=stone_noise(p*vec3<f32>(2.1,7.4,2.9)+rB*.27);
        let strataH=p.y*3.5+p.z*.64+p.x*.49+grain*.81+blot*1.7;
        let laminaH=1.-smoothstep(.02,.21,abs(fract(strataH)-.5));
        let slabs=smoothstep(.28,.73,.57*grain+.43*litter+.4*(.94-up));
        let deposit=mix(vec3<f32>(.071,.086,.113),vec3<f32>(.324,.329,.288),.57*grain+.43*blot);
        let shale=deposit*(1.13-.38*laminaH+.54*gritL-.18*chips);
        let scree=belt*smoothstep(.14,.78,slabs+.44*(1.-up))*(1.-.66*pathL);
        let windward=(1.-belt)*(1.-canopy)*(1.-pathL)*cover*(1.-smoothstep(.19,.56,i.rest.y));
        base=mix(base,vec3<f32>(.326,.227,.061)*(.47+.79*litter+.57*gritL),windward*.71);
        base=mix(base,shale,scree*.91);
        bump+=scree*(.013*grain-.006*laminaH);
    }
 }
   if mainland && g.lighting.w>1.5 && mat<3.5 && p.y> -0.7 {
       // Per-triangle pigments, water retention and woody litter come from
       // the same habitat map used to place trees and vegetation.
       let coverMap=clamp(-i.lum-2.,0.,1.);
       let crest=smoothstep(11.,23.,p.y);
       let trail=smoothstep(.08,.81,i.rest.z+.36*(rA-.5)+.22*(rB-.5));
       let damp=clamp(i.rest.y,0.,1.);
       let canopy=smoothstep(.21,.85,i.rest.x);
       let swath=noise(spin(p.xz,.91)*vec2<f32>(.67,1.81)+.37*rA);
       let roughness=noise(p.xz*8.1+.46*swath);
       let cover=smoothstep(.39,1.71,p.y)*smoothstep(.41,.87,up)*coverMap;
       let hue=mix(base,pigment,.74);
       let meadows=(1.-canopy)*(1.-trail)*(1.-crest);
       let turf=hue*(.68+.51*swath+.22*rC+.32*(roughness-.5));
       let track=mix(vec3<f32>(.294,.171,.064),vec3<f32>(.083,.055,.037),damp*.65+.34*canopy);
       let dapple=clamp(.87+.41*(rB-.5)+.62*(roughness-.5)+.38*(rC-.5),.42,1.52);
       let layer=mix(turf,track*dapple,trail*.81);
       let natural=mix(layer,base,.15+.27*crest);
       let carpet=fallen(p.xz,footprint,canopy,damp,swath,meadows*.15);
       let litter=natural*(1.-carpet.w)+carpet.rgb;
       var stone=trail_chips(p.xz,footprint,clamp(.21+.54*trail+.54*crest+.48*(rA-.5),0.,1.));
       if g.lighting.w>2.5 && cover>.002 {
          let bank=noise(p.xz*.95+vec2<f32>(.73*swath,.64*rB));
          let gully=smoothstep(.29,.84,.68*bank+.34*swath+.21*crest+.24*(roughness-.5));
          let gravel=scree(p.xz,footprint,gully*(.15+.54*trail+.26*crest)*(1.-.56*canopy));
          stone=stone*(1.-gravel.a)*(.11+.73*gully)+gravel;
          let veins=noise(spin(p.xz,-.23)*vec2<f32>(6.2,1.87)+.53*bank);
          let moss=smoothstep(.49,.76,bank*.48+veins*.42+swath*.23+.31*(rC-.5)-.42*trail);
          let blades=noise(p.xz*47.+rB)-.5;
          let shoots=mix(vec3<f32>(.136,.165,.037),vec3<f32>(.027,.079,.023),clamp(.76*canopy+damp*.41,0.,1.));
          let tone=mix(vec3<f32>(.088,.053,.031),vec3<f32>(.30,.221,.126),smoothstep(.22,.85,bank*.72+.31*roughness));
          let flecks=1.-smoothstep(.008,.042,footprint);
          let carpetBase=mix(tone,shoots,moss)*(1.+.53*(roughness-.5)+.43*blades*flecks);
          let coverWeight=clamp(.34*trail+.68*moss,0.,.76)*(1.-carpet.w);
          stone=stone+vec4<f32>(carpetBase,1.)*coverWeight*(1.-stone.w);
          bump+=cover*(.034*veins+.0045*blades*flecks+.007*gravel.w);
       }
       var ground=litter*(1.-stone.w)+stone.rgb;
       if cover>.014 && g.lighting.w>2.5 {
          let mulch=forest_floor(p.xz,dx.xz,dy.xz,footprint,damp,canopy,trail,swath);
          let fleck=mown_grass(p.xz,footprint,swath,damp)*meadows;
          ground=ground*(1.-mulch.w)+mulch.rgb;
          ground=ground*(1.-fleck.w)+fleck.rgb;
          bump+=cover*(.0032*mulch.w+.0014*fleck.w);
          // Contact darkening in the thatch and light travelling across
          // the short grass between the individually modelled clumps.
          let wind=mix(vec2<f32>(.85,.52),g.wind.xy,g.solar.w);
          let roll=sin(dot(p.xz,wind)*.49-g.eye.w*1.82+1.1*sin(dot(p.xz,vec2<f32>(-wind.y,wind.x))*.34-.4*g.eye.w));
          let matting=meadows*smoothstep(.18,.75,swath*.48+damp*.37+roughness*.39);
          let color=mix(vec3<f32>(.126,.162,.023),vec3<f32>(.029,.091,.023),damp);
          ground=mix(ground,color*(.51+.69*roughness+.12*roll),.45*matting);
          seamShade*=1.-.23*cover*matting;
       }
       base=mix(base,ground,cover*.89);
       let soilgrain=pore_noise(p.yzx,wt.yzx,footprint,141.);
       bump+=cover*(.0021*carpet.w+.008*stone.w+.0018*soilgrain+.0021*roughness);
       let ledge=max(1.-smoothstep(.43,.91,up),crest*.77*(1.-trail)*smoothstep(.32,.81,swath));
       let reach=ledge*smoothstep(-.7,.71,p.y);
       if reach>.001 {
           var finish=mountain_finish(p,wt,up,footprint,hue,base,swath,damp);
           if g.lighting.w>2.5 { finish=scarp_face(p,wt,up,footprint,damp,finish.rgb); }
           base=mix(base,finish.rgb,.89*reach);
           bump+=finish.w*reach;
       }
       gloss=mix(gloss,.025+rain*.15,.73*cover);
       if p.y>9. && g.solar.w>.5 {
           // Snow collects on shelves and thins on steep rock and worn trails.
           let snowpack=smoothstep(13.2,19.,p.y+(swath-.5)*4.1+(roughness-.5)*1.9)
               *smoothstep(.24,.76,up)*(1.-.52*trail);
           let ice=mix(vec3<f32>(.42,.58,.78),vec3<f32>(.84,.915,.97),up);
           base=mix(base,ice*(.86+.15*roughness+.046*soilgrain),snowpack);
           gloss=mix(gloss,.124,snowpack);
       }
   }
 if beachMix>.001 {
   // The retreating wave leaves dark packed sand and a thin glint. The
   // high water band is fixed to the beach, even between passing swells.
   let bankNoise=noise(spin(q,.67)*.237+vec2<f32>(rA,rB)*.16);
   let gravel=smoothstep(.19,.86,i.rest.x+.31*(bankNoise-.5)+.22*(rB-.5));
   let wrack=smoothstep(.13,.84,i.rest.z+.34*(rA-.5));
   let high=smoothstep(.23,.61,i.rest.y);
   let pack=1.-smoothstep(.07,.68,p.y-.12*(bankNoise-.5)-.064*(rB-.5)-max(shore,0.)*.41);
   let film=1.-smoothstep(.025,.22,abs(p.y-shore));
   let salt=vec3<f32>(.89,.742,.491);
   let quartz=mix(vec3<f32>(.61,.439,.253),salt,.71*bankNoise+.15+.1*high);
   let mixStone=mix(vec3<f32>(.128,.114,.107),vec3<f32>(.32,.35,.34),rA);
   var strand=mix(quartz,mixStone,gravel);
   let scanSand=scan(30,q*.53,dx.xz*.53,dy.xz*.53,1);
   let scanShell=scan(33,q*.86,dx.xz*.86,dy.xz*.86,1);
   let bits=clamp(.67*gravel+.55*wrack+.52*smoothstep(.55,.89,.46*bankNoise+.29*rB+.25*rA),0.,1.);
   let sorting=deposit(scanSand,scanShell,bits);
   let tint=dot(sorting.pigment,vec3<f32>(.27,.58,.15));
   let saltEdge=pow(clamp(1.-abs(.49-p.y+.13*bankNoise+.057*rA)*5.,0.,1.),2.);
   let windRidges=sin(p.y*52.+8.*bankNoise+3.*noise(q*.67))*(1.-smoothstep(.014,.075,footprint));
   let sift=clamp(.85+.78*(tint-.28)+.23*(rC-.5)+.33*(rB-.5)+.27*grain*gritFade,.48,1.37);
   strand*=sift*(1.-.14*saltEdge+.032*windRidges*(1.-gravel));
   let driedKelp=smoothstep(.29,.71,.27*rB+.51*bankNoise+.22*rA)*wrack;
   strand=mix(strand,vec3<f32>(.164,.091,.031)*(.56+.93*rC),.74*driedKelp);
   var stone=vec4<f32>(0.);
   if footprint<.085 && gravel+wrack>.22 {
      stone=scree(q*1.74,footprint*1.74,clamp(.94*gravel+.29*wrack,0.,1.));
      strand=strand*(1.-stone.a)+stone.rgb;
   }
   strand*=mix(vec3<f32>(1.),vec3<f32>(.48,.53,.58),max(pack*.85,.43*rain));
   base=mix(base,strand,beachMix);
   mineral=mix(mineral,.51*gravel,beachMix);
   let slopes=sorting.slope-normal0*dot(normal0,sorting.slope);
   n=normalize(mix(n,normal0+.79*slopes,beachMix));
   let grainHeight=.0034*rC+.0017*rB+.008*stone.a+.0016*windRidges;
   bump=mix(bump,grainHeight,beachMix);
   gloss=mix(gloss,.036+.14*pack+.37*film+.10*rain,beachMix);
   rough=mix(rough,37.+78.*pack,beachMix);
   seamShade=mix(seamShade,1.-.11*driedKelp,beachMix);
   glazes*=1.-beachMix;
 }
 var coals=vec3<f32>(0.);
 if mat==111.{
    // Pocket stones use a continuous, local mineral cross section. The
    // nearest pickup carries one sunlit vein without changing material.
    let selected=i.rest.z>2.;
    let loc=i.rest-vec3<f32>(0.,0.,select(0.,4.,selected));
    let cloudy=stone_noise(loc*2.8+vec3<f32>(.5,.3,3.2));
    let quartz=stone_noise(loc*10.4+cloudy);
    let micro=stone_noise(loc*43.7+quartz);
    let detail=1.-smoothstep(.002,.016,footprint);
    let fault=dot(loc,vec3<f32>(.46,.76,-.28))+.25*(cloudy-.5)+.043*(quartz-.5);
    let vein=(1.-smoothstep(.012,.048+.2*footprint,abs(fault-.19)))*(.54+.36*quartz);
    let fine=(1.-smoothstep(.003,.018,abs(fault+.23)))*.38;
    let mica=detail*smoothstep(.85,.97,micro)*smoothstep(.57,.82,quartz);
    let pits=detail*(1.-smoothstep(.16,.33,micro));
    let iron=smoothstep(.49,.82,cloudy+.21*(quartz-.5));
    let salt=vec3<f32>(.39,.33,.264);
    base*=vec3<f32>(1.,.955,.91)*(.37+.77*cloudy+.43*quartz+.35*detail*(micro-.5));
    base=mix(base,base*vec3<f32>(1.19,.82,.61),iron);
    base=mix(base,salt,(vein+fine)*(.19+.5*quartz));
    base=base*(1.-.31*pits)+vec3<f32>(.087,.071,.056)*mica;
    bump=.0026*cloudy+.00112*quartz+.00029*detail*micro-.00032*vein-.00023*pits;
    gloss=.024+.072*rain+.07*mica;
    rough=24.+42.*mica;
    if selected{
        let edge=pow(clamp(1.-abs(dot(n,v)),0.,1.),3.);
        coals=vec3<f32>(1.,.60,.22)*(.12*edge+.042*vein);
    }
 }else if mat==105.{
    let grains=stone_noise(p*23.);
    let sand=stone_noise(p*77.+grains);
    let cleft=1.-smoothstep(.004,.038+footprint*.37,abs(grains-.38+.11*sand));
    let flecks=smoothstep(.73,.89,sand)*gritFade;
    base*=max(.38,.68+.54*grains+.21*sand-.32*cleft+.63*flecks+.16*grain*gritFade);
    bump=.004*grains+.002*sand-.0013*cleft;
    gloss=.057+.22*rain;
 }else if mat==106.{
    let scale=stone_noise(p*28.+rB);
    base*=.66+.54*scale+.13*grain*gritFade;
    bump=.0011*scale;
    gloss=.44;
    rough=57.;
    if i.rest.z==42.{
        let u=i.rest.x-.49*g.eye.w;
        let crossFlow=i.rest.y+.085*sin(13.*u);
        let ripple=sin(29.*u+2.7*crossFlow)+.46*sin(62.*u-3.*crossFlow+.84*g.eye.w);
        let glint=smoothstep(.93,1.41,ripple);
        let edge=smoothstep(.72,1.,abs(crossFlow));
        base=base*(.82+.16*ripple)+vec3<f32>(.32,.48,.39)*(glint+.42*edge);
        bump=.0019*ripple;
        gloss=.61;
        rough=89.;
    }
 }else if mat==107.{
    let k=i.rest.xy;
    let grooves=noise(k*vec2<f32>(33.,4.)+.59*rB);
    let scorch=1.-smoothstep(.19,.45,abs(k.y-.5)+.12*(grooves-.5));
    let cracks=1.-smoothstep(.002,.065,abs(grooves-.37+.08*rC));
    base*=vec3<f32>(.72+.36*grooves+.16*rC)*(1.-.88*scorch);
    let fire=.52+.31*sin(5.24*g.eye.w+5.*rA)+.11*sin(9.32*g.eye.w+.91*rB);
    coals=vec3<f32>(2.5,.245,.012)*cracks*fire*scorch;
    bump=.0038*grooves+.0008*rC-.0017*cracks;
 }else if mat==108.{
    let radius=length(i.rest.xy);
    let rings=sin(radius*53.+2.1*rC);
    let pith=1.-smoothstep(.008,.048,abs(i.rest.x+.2*i.rest.y+.036*rB));
    base*=(1.-.41*pith+.13*rings)*mix(1.,.25,smoothstep(.81,.96,radius));
    bump=rings*.00084-.0008*pith;
 }else if mat==109.{
    let ash=stone_noise(p*35.+rB);
    let ragged=smoothstep(.30,.61,ash+.17*rC);
    let pulse=.77+.19*sin(g.eye.w*4.6+15.*rB);
    base=vec3<f32>(.016,.013,.012)*(.56+rC);
    coals=i.color*pulse*(.21+3.56*ragged);
    bump=.0014*ash;
 }
 if g.lighting.w>2.5 && bed6 && p.y>-.3 {
   // Let the material's dry layer take over the displaced ocean floor.
   // Otherwise distant cliff faces alias into a moving dither.
   let dryLand=smoothstep(-.3,.68,p.y);
   let falloff=1.-smoothstep(.019,.19,footprint);
   bump*=mix(1.,.56+.44*falloff,dryLand);
 }
 let r1=cross(dy,n);let r2=cross(n,dx);let det=dot(dx,r1);
 // A soft inverse near tangency avoids checkerboard seams where a
 // smooth normal diverges from the geometric normal of a steep face.
 let area2=dot(cross(dx,dy),cross(dx,dy));
 let inv=det/max(det*det+.078*area2,1.e-16);
 let slope=(r1*dpdx(bump)+r2*dpdy(bump))*inv;
 // Use the surface gradient of the complete triplanar height field.
 // Limiting the length keeps the direction intact. Clamping each axis
 // independently made the sharpest shell and fracture normals line up.
 let relief=slope*inverseSqrt(1.02+1.34*dot(slope,slope));
 n=normalize(n-select(clamp(slope,vec3<f32>(-.39),vec3<f32>(.39))*.69,relief,bed6));
 if mainland && g.lighting.w>2.5 && range<122. && (mat==96. || (bed6 && (p.y>-.55 || (rock && p.y> -11.))) || (abs(mat-4.)<.001 && p.y>.3)){
   let dryMask=select(smoothstep(-.55,.75,p.y),1.,rock || mat>3.5);
   var layer:Coat;
   if mat==4. && i.lum< -8.5 {
      layer=tree_coat(p,wt,dx,dy,base,i.lum< -9.5);
   } else {
      layer=islandCoat(p,normal0,wt,dx,dy,base,i.rest,i.lum< -1.5,mat>3.5 && mat<4.5);
   }
   let opacity=(1.-beachMix)*dryMask*(1.-smoothstep(75.,122.,range))*mix(.49,1.,smoothstep(-4.,.5,p.y));
   base=mix(base,layer.pigment,opacity);
   let detail=layer.slope-normal0*dot(normal0,layer.slope);
   n=normalize(n+detail*opacity);
 }
 // Close relief is fixed to the substrate. Blend by the local bank
 // instead of a hard material ID at the edge of a habitat.
 if mainland && g.lighting.w>2.5 && range<66. && (bed6||mat==96.||relic) {
   let clarity=(1.-smoothstep(22.,66.,range))*(1.-smoothstep(.015,.085,footprint));
   let facet=abs(normal0);
   let upWeight=smoothstep(.43,.91,facet.y);
   let drift=clamp(.44*rA+.35*rB+.21*rC,0.,1.);
   var detail=Coat(base,vec3<f32>(0.));
   var weight=0.;
   if bed6 && p.y < .26 {
      let sand=.78*smoothstep(.43,.96,normal0.y)*(1.-mineral);
      let skin=scan(30,p.xz*.48,dx.xz*.48,dy.xz*.48,1);
      let rubble=scan(33,p.zx*.65,dx.zx*.65,dy.zx*.65,1);
      let shells=deposit(skin,rubble,smoothstep(.33,.68,drift+.11*g.biomes.y-.12*g.biomes.w));
      let flow=vec3<f32>(.48,.32,.48);
      let plates=sampleCliff(32,p*flow,wt,dx*flow,dy*flow);
      let pits=sampleCliff(31,p*.61,wt,dx*.61,dy*.61);
      let exposure=clamp(.27+.93*(drift-.4)+.19*g.biomes.z-.35*g.biomes.w,.03,.93);
      detail=deposit(deposit(plates,pits,exposure),shells,sand);
      weight=clarity*(1.-smoothstep(-.81,.26,p.y))*.77;
   }else if mat==96. || (bed6 && p.y>.36) {
      let exposed=mat==96. || i.lum> -2.5 || upWeight<.16;
      if exposed {
        detail=sampleCliff(46,p*.32,wt,dx*.32,dy*.32);
        weight=.73*clarity;
      }else{
        // Displace the colour transitions at a much larger wavelength than the
        // photographed leaves. A path can open naturally into litter or turf.
        let canopy=smoothstep(.12,.81,i.rest.x+.39*(drift-.5));
        let footpath=smoothstep(.21,.83,i.rest.z+.34*(rC-.4));
        let wet=smoothstep(.02,.63,i.rest.y+.36*(rA-.5));
        let meadow=scan(select(43,42,wet>.37),p.xz*.47,dx.xz*.47,dy.xz*.47,1);
        let leaves=scan(44,p.zx*.59,dx.zx*.59,dy.zx*.59,1);
        let tinting=deposit(meadow,leaves,canopy);
        let dirt=scan(47,p.xz*.53,dx.xz*.53,dy.xz*.53,1);
        detail=deposit(tinting,dirt,footpath);
        weight=clarity*upWeight*smoothstep(.32,.98,p.y);
        base=mix(base,detail.pigment*vec3<f32>(1.12,1.25,.88),.36*weight*(1.-beachMix));
      }
   }else if relic && (style==21.||style==22.||style==18.||style==20.||style==27.||style==28.||style==31.){
      // Pore detail on old stone and oxide below the larger, object-space
      // panel breaks. The model carries local plank grain under its growth.
      if style==22. && p.y> -4. {
        let stone=sampleCliff(41,p*.31,wt,dx*.31,dy*.31);
        let moss=sampleCliff(40,p*.46,wt,dx*.46,dy*.46);
        let blocks=deposit(stone,moss,smoothstep(.39,.73,drift+.15*(rA-.5)));
        let paving=scan(45,p.xz*.36,dx.xz*.36,dy.xz*.36,1);
        detail=deposit(blocks,paving,upWeight);
        weight=clarity*.92;
        base=mix(base,detail.pigment*vec3<f32>(1.32,1.21,.94),.38*weight);
      }else{
        detail=sampleCliff(select(31,34,style==22.),p*.84,wt,dx*.84,dy*.84);
        weight=clarity*select(.36,.64,style==22.)*(.76+.22*drift);
      }
   }
   weight*=1.-beachMix;
   let surfaceLum=dot(detail.pigment,vec3<f32>(.23,.67,.1));
   let tint=detail.pigment/(surfaceLum+.047);
   let value=clamp(.69+.42*sqrt(max(surfaceLum,0.))+.57*surfaceLum,.67,1.4);
   base*=mix(vec3<f32>(1.),value*(.86+.14*tint),weight);
   let projected=detail.slope-normal0*dot(detail.slope,normal0);
   n=normalize(n+.83*weight*projected);
 }
 // Collect snow on exposed rock shelves as well as on the soil under
 // them. Frozen pockets survive below the crest in wind shadows.
 if p.y>10. && ((mat<3.5 && !castaway) || foliage) {
    let dust=noise(p.xz*.44+vec2<f32>(p.y*.21))-.5;
    let windblown=noise(p.xz*2.3+vec2<f32>(dust*.83))-.5;
    let exposure=normal0.y+windblown*.31+dot(normal0.xz,g.wind.xy)*.075;
    let line=smoothstep(11.5,17.5,p.y+dust*3.7+windblown*1.4);
    let collect=select(smoothstep(.04,.64,exposure),.48*smoothstep(-.4,.76,exposure),foliage);
    let frost=mix(vec3<f32>(.46,.63,.83),vec3<f32>(.96,.977,1.),clamp(exposure,0.,1.))*(.81+windblown*.17+dust*.13);
    base=mix(base,frost,line*collect*.95);
    gloss=mix(gloss,.126,line*collect);
 }
 // The upper range of the trail channel measures distance into a road.
 // Blend the packed tread into loose shoulders after the snow and shore
 // passes, keeping the same relief, shadows and foot contacts as the hill.
 if bed6 && !castaway && i.rest.z>1. && p.y>.06 {
    let wash=noise(p.xz*.61+.21*rA);
    let speck=noise(p.xz*17.2+.67*wash);
    let edge=i.rest.z+.32*(wash-.5)+.22*(rB-.5)+.17*(speck-.5);
    let wear=smoothstep(1.01,1.37,i.rest.z)*smoothstep(1.12,1.74,edge)
        *smoothstep(.06,.37,p.y)*smoothstep(.57,.81,normal0.y);
    let shoulder=1.-smoothstep(1.53,2.14,edge);
    let rockDust=smoothstep(6.,16.,p.y+2.7*(wash-.5));
    let clay=mix(vec3<f32>(.346,.209,.102),vec3<f32>(.21,.148,.096),wash);
    let earth=mix(clay,vec3<f32>(.278,.253,.216),rockDust);
    let packed=mix(earth,vec3<f32>(.423,.301,.171),.51*beachMix);
    let detail=scan(47,p.xz*.58,dx.xz*.58,dy.xz*.58,1);
    let grainL=dot(detail.pigment,vec3<f32>(.26,.61,.13));
    let soil=packed*clamp(.79+.87*grainL+.34*(rB-.5)+.32*(speck-.5)+.23*(rC-.5),.42,1.57);
    let chips=trail_chips(p.xz,footprint,clamp(.19+.59*shoulder+.2*rockDust+.28*(wash-.5),0.,1.));
    let worn=soil*(1.-.26*shoulder)*(1.-chips.a)+chips.rgb;
    base=mix(base,worn,wear*(.94-.13*rain));
    let gritN=detail.slope-normal0*dot(normal0,detail.slope);
    n=normalize(mix(n,normal0+.72*gritN,wear*.79));
    bump=mix(bump,.004*speck+.013*chips.a+.007*grainL,wear);
    gloss=mix(gloss,.027+.18*rain,wear);
 }
 // A pore normal should not move the shadow receiver through the ground.
 // Both hands sample the same world light at the viewer. Crawling bands
 // across the blade used to come from the coarse world shadow texels.
 var light=shadow(select(p,g.eye.xyz,inHand),select(normal0,vec3<f32>(0.,1.,0.),inHand));
 if inHand {light=.25+.75*light;}
 else if range<22. && light>.001 {
    let crop=actor_light(p+normal0*.017);
    let qNear=crop.xy*vec2<f32>(.5,-.5)+.5;
    let fade=(1.-smoothstep(.80,.99,max(abs(crop.x),abs(crop.y))))*(1.-smoothstep(15.,22.,range));
    let z=crop.z-.000026;
    let aNear=textureSampleCompareLevel(actorsDepth,compareSun,qNear,z);
    let bNear=textureSampleCompareLevel(actorsDepth,compareSun,qNear+vec2<f32>(.00051,.00033),z);
    let cNear=textureSampleCompareLevel(actorsDepth,compareSun,qNear-vec2<f32>(.00033,.00051),z);
    light*=mix(1.,(aNear+bNear+cNear)/3.,.72*fade);
 }
 let field=q+s.xz*depth*.44+vec2<f32>(p.y*.38,p.y*.26);
 let curl=vec2<f32>(noise(q*.75+g.eye.w*.14),noise(q.yx*.89-g.eye.w*.16))-.5;
 let bend=vec2<f32>(sin(field.y*3.15+g.eye.w*.64),sin(field.x*2.65-g.eye.w*.56));
 let driftTime=g.eye.w*.43;
 let swell=vec2<f32>(sin(dot(field,vec2<f32>(.47,.29))+driftTime),cos(dot(field,vec2<f32>(-.45,.58))-driftTime*.84));
 let rippled=field*.72+curl*.56+bend*.074+swell*.25;
 let lines=focused(rippled);
 let fine=focused(spin(rippled,1.91)*1.72-curl*.57);
 let strength=mix(1.,.52+.81*g.physical.z+.23*g.biomes.y,g.habitat.y);
 let skyOcclusion=sky_shadow(p);
 let cloud=skyOcclusion*g.solar.w;
 let weatherReach=exp(-depth*.066);
 let glint=smoothstep(.015,.18,abs(g.solar.y));
 let filtered=clamp(mix(1.,(.27+.73*glint)*(1.-.82*cloud)*(1.-.39*rain),g.solar.w),0.,1.);
 let caustics=(.67*lines+.32*fine*(.44+lines))*strength*filtered;
 let province=i32(g.habitat.x);
 let nocturnal=mix(select(0.,1.,province==0 || province==5),g.water.a,g.habitat.y)*sub;
 let shade=mix(vec3<f32>(1.),vec3<f32>(.38,.44,.86),nocturnal);
 let overcast=mix(1.-.68*rain,1.-.46*rain*weatherReach,g.solar.w);
 let bright=(.18+.82*lum)*overcast*(1.-.67*nocturnal);
 let bankLight=g.ocean.y*g.depths.x*sub;
 let dim=exp(-depth*(vec3<f32>(.059,.033,.018)-bankLight*vec3<f32>(.019,.008,.002)));
 let clear=vec3<f32>(1.,.96,.85);
 let sunset=mix(vec3<f32>(1.,.45,.18),clear,smoothstep(mix(.31,.19,g.solar.w),.72,s.y));
 let sun=mix(vec3<f32>(.41,.6,.86),sunset,smoothstep(.04,.19,lum));
 let diffuse=select(max(0.,dot(n,s)),.27+.73*abs(dot(n,s)),foliage);
 let scatter=select(0.,.31*pow(clamp(dot(v,-s),0.,1.),3.),foliage);
 let sunlight=mix(1.-.62*g.weather.x,(1.-.76*cloud*weatherReach)*sky_direct(),g.solar.w);
 let sunray=(.07+.93*light)*bright*sunlight;
 let caustic=g.lighting.x*sub*exp(-depth*.048)*max(0.,caustics);
 let bounce=mix(vec3<f32>(.149,.121,.10),vec3<f32>(.32,.42,.53),n.y*.5+.5)*mix(vec3<f32>(.38,.65,1.08),vec3<f32>(1.),smoothstep(.04,.24,lum));
 let fill=mix(bounce,vec3<f32>(.175,.296,.37)*(.76+.31*n.y),sub);
 let occlusion=mix(.29,1.,ao*ao)*seamShade;
 if !bed6 && mat<3.5 && mineral<1. && sub>.15{
   let marble=base;
   let sediment=noise(uv*1.61+curl*.07)*.43+noise(uv*5.3)*.26+rB*.21+rC*.10;
   let mica=noise(uv*152.1);
   base*=mix(vec3<f32>(.53,.46,.42),vec3<f32>(1.16,1.05,.9),smoothstep(.2,.79,sediment));
   base*=1.-.36*smoothstep(.63,.84,mica)*gritFade;
   base=mix(base,marble,mineral);
 }
 let reef=mat>5.5 && mat<9.5;
 let crust=g.ocean.x*sub*(1.-smoothstep(.45,.99,n.y))*(1.-smoothstep(57.,125.,range));
 var polyp_light=glazes;
 if !bed6 && crust>.001 && mat<3.5{
    // Coralline crust and soft colonies wind down the face of a cliff.
    // Sample a volume so growth never stretches into bands on a slope.
    let face=p*vec3<f32>(1.,1.17,1.);
    let cape=stone_noise(.47*face);
    let moss=stone_noise(1.65*face+vec3<f32>(cape*1.8,rB*.17,cape));
    let stain=smoothstep(.37,.71,.56*cape+.33*moss+.19*rB);
    let algae=mix(vec3<f32>(.035,.128,.093),vec3<f32>(.34,.057,.14),smoothstep(.28,.65,cape+.19*g.biomes.w));
    let film=mix(algae,g.water.rgb*vec3<f32>(.45,.27,.43),rC*.69);
    base=mix(base,film*(.46+rB*.85+grain*.33),crust*stain*.88);
    let field=stone_noise(face*13.1+vec3<f32>(rC*.32));
    let rim=smoothstep(.48,.52,moss)*(1.-smoothstep(.53,.63,moss));
    let buds=smoothstep(.63,.88,field+.09*rB);
    let neon=mix(vec3<f32>(.041,.55,.49),vec3<f32>(.45,.25,.73),smoothstep(.49,.89,cape));
    polyp_light=crust*stain*(neon+g.biomes.w*vec3<f32>(.65,.11,0.))*(.63*buds+.15*rim)*(.082+nocturnal*.25+smoothstep(8.,40.,depth)*.253);
 }
 if mat>8.5 && mat<9.5{
    let shell=noise(uv*56.+rB);
    let groove=sin(uv.x*52.+uv.y*63.+rA*4.);
    let lace=smoothstep(.37,.51,shell)*(1.-smoothstep(.54,.68,shell));
    base*=.917+.154*lace+.084*groove*gritFade;
    if mat>9.031 {
       let rimAge=clamp((i.info.y-.42)/.58,.0,1.);
       let fanCoord=i.rest*vec3<f32>(19.,21.,17.);
       let fibers=stone_noise(fanCoord);
       let polyp=stone_noise(fanCoord*3.4+fibers);
       let rings=sin(rimAge*52.+.91*fibers);
       let thin=smoothstep(.74,.991,rimAge);
       let fanDetail=1.-smoothstep(.006,.048,footprint);
       let calyx=smoothstep(.59,.81,polyp)*fanDetail;
       let fanRelief=.28*(fibers-.5)+.19*(polyp-.5)+.078*rings+.17*calyx;
       base*=max(vec3<f32>(.14),vec3<f32>(.56+.48*rimAge+fanDetail*fanRelief));
       let edgeTint=mix(base,vec3<f32>(1.,.79,.53),.13+.2*calyx);
       polyp_light+=edgeTint*(thin*.49+.17*calyx+.048)*(.31+.62*nocturnal);
    }else{
       polyp_light+=base*pow(i.info.y,4.)*(.26+lace*.29+nocturnal*.4);
    }
 }
 if reef{
   let fleck=noise(uv*42.+rC*1.6);
   base*=.77+.37*fleck+.19*(rB-.5);
 }
 let weatherDim=mix(1.-rain*.23,1.-(.21*cloud+.097*rain)*weatherReach,g.solar.w);
 let ambient=fill*(.24+.76*lum)*weatherDim*mix(vec3<f32>(1.),vec3<f32>(.35,.30,.73),nocturnal);
 var color=base*occlusion*(ambient+sun*sunray*shade*(diffuse+scatter)*(1.+caustic*mix(1.35,.82,g.ocean.y*select(0.,1.-mineral,mat<3.5))))*dim;
 if g.solar.w>.5 {
    // Sediment is most visible on the crest side of a disturbed sand bed.
    // Restrict this pass to sand and projected depth to keep caves clear.
    if mat<3.5 && sub>.01 && depth<17. {
        let grainWind=g.wind.z*weatherReach*sub*(1.-mineral);
        let cell=vec2<f32>(dot(q,g.wind.xy),dot(q,vec2<f32>(-g.wind.y,g.wind.x)));
        let plume=noise(cell*vec2<f32>(.52,1.75)-vec2<f32>(g.weather.z*.59,0.)+rA*.19);
        let dust=smoothstep(.46,.77,plume)*(.51+.49*gritFade);
        let turbidity=dust*grainWind*grainWind*smoothstep(.57,.94,n.y);
        color+=vec3<f32>(.193,.165,.121)*(.19+.81*lum)*turbidity*(.42+rB);
    }
    color+=base*vec3<f32>(.22,.351,.633)*sky_flash()*occlusion*weatherReach*(.63+.37*n.y);
 }
 // Soft fill from the water column preserves wall relief at depth.
 let twilight=smoothstep(7.,35.,depth)*g.habitat.y;
 let red=g.biomes.w*(.66+.34*g.physical.w);
 let vent=red*vec3<f32>(.52,.105,.046);
 let bounceDeep=vec3<f32>(.043,.134,.217)+vec3<f32>(.069,.032,.122)*g.depths.y+vent;
 let filmRock=select(select(.65,1.,reef || rock),.65+.35*mineral,mat<3.5);
 color+=twilight*filmRock*(base+.018)*bounceDeep*(.8+.31*n.y)*(.39+.62*occlusion);
 // Grazing light catches the outward ribs of the big colonies. The
 // slower variation follows a current across the relief, so neighboring
 // crests can be bright against a shaded saddle instead of reading flat.
 let midnight=g.ocean.y*smoothstep(27.,59.,depth)*sub;
 if midnight>.001 {
    let facing=dot(n,normalize(vec3<f32>(-.59,.59,.49)));
    let grazing=1.-clamp(dot(n,v),0.,1.);
    let ribs=pow(grazing,2.3);
    let spurs=.56+.44*sin(.235*p.x+.093*p.z+.097*p.y+.69*sin(.173*p.z-.09*g.eye.w));
    let crest=pow(smoothstep(-.31,.98,facing),2.)*(.46+.54*spurs);
    let bounceLight=mix(vec3<f32>(.105,.024,.176),vec3<f32>(.076,.343,.431),crest);
    let thinEdge=select(.063,.24,reef || fish || relic);
    let layer=base*(.52+.18*n.y)+vec3<f32>(thinEdge*ribs);
    color+=midnight*layer*bounceLight*(.15+.85*occlusion)*(.48+.51*crest+ribs);
 }
 let ruins=g.habitat.y*g.depths.z*sub;
 color+=base*ruins*(.34+.66*mix(.48,light,sky_direct()))*vec3<f32>(.142,.114,.054);
 var pulse=.82+.18*sin(tanh(p.x)+p.y*.8+p.z*.51+g.eye.w*1.31);
 if g.ocean.y>.5 && (abs(mat-6.)<.01 || abs(mat-9.)<.1) {
   // Light spreads across the living rim of a hard plate in small
   // patches. Its limestone skeleton remains rigid in the current.
   let phase=dot(skin,vec3<f32>(2.34,1.92,-1.14))+.72*rA-1.37*g.eye.w;
   let buds=smoothstep(.46,.79,rB+.13*sin(phase));
   let near=1.-smoothstep(.4,2.45,range);
   let rim=smoothstep(.59,1.,i.info.y);
   let response=rim*(.16+.32*near)*buds;
   pulse+=response;
   polyp_light*=1.+response;
 }
 let reef_glow=clamp(i.lum+select(0.,.09,abs(mat-9.)<.1),0.,1.);
 let outcrop=mat>9.031 && mat<9.1;
 let bloomPower=select(1.,.52+.17*smoothstep(.76,1.,i.info.y),outcrop);
 let radiated=polyp_light+pow(base,vec3<f32>(.81))*reef_glow*reef_glow*pulse*bloomPower*(.47+nocturnal*1.72+(1.-lum)*1.78+smoothstep(10.,26.,depth)*1.53);
 // As the eye approaches a colony, preserve its local texture instead of clipping
 // a broad area to the same bloom threshold. Retain bright tips at distance.
 let exposure=select(0.,(1.-smoothstep(.55,4.4,range))*g.ocean.y,reef);
 let peak=max(radiated.x,max(radiated.y,radiated.z));
 color+=radiated/(1.+exposure*(.48+.26*peak));
 if abs(mat-7.)<.4 && sub>.2 {
   let back=clamp(.45-.55*dot(v,s),0.,1.);
   let rim=pow(1.-clamp(dot(n,v),0.,1.),2.);
   let blade=vec3<f32>(1.54,1.06,.32)*(.19+.42*back+.18*rim);
   color+=base*blade*light*bright*dim*(.44+.56*sky_direct());
 }
 if bed6{
   // Retain directional relief in shaded blue canyons.
   let skylight=clamp(.36+.69*dot(n,normalize(vec3<f32>(-.45,.84,.40))),.03,1.);
   let sheen=mix(vec3<f32>(.18,.21,.19),vec3<f32>(.139,.285,.342),mineral);
   let side=pow(max(0.,dot(n,normalize(vec3<f32>(.71,.53,-.37)))),3.);
   let backscatter=side*vec3<f32>(.162,.103,.067)*mineral;
   color+=base*(sheen*skylight+backscatter)*(.22+.8*lum)*occlusion*sub;
 }
 if bed6 {
   let glow=vec3<f32>(.50,.89,1.)*mix(vec3<f32>(1.),vec3<f32>(.68,.62,1.),nocturnal);
   let reach=(.54+.46*light)*(.14+.86*lum)*(.19+.81*abs(normal0.y));
   // Sand scatters the bright ribbons into a broader halo. Coarse
   // stone reflects just a cool sliver on the exposed edges.
   let sandGlint=(1.-mineral)*exp(-depth*.037);
   let concentrated=mix(glow,vec3<f32>(.84,1.,.89),sandGlint);
   let glitter=(.21+.79*smoothstep(.05,.56,lines))*(.69+.63*fine);
   let flux=caustic*(.69+.31*sunlight)*(.88+.56*glitter)
        +g.lighting.x*sub*exp(-depth*.063)*lines*lines*filtered*.45;
   // Keep focused light separate from the occlusion and albedo fields.
   // Diffuse side lighting is stronger on worn rock than in the old pass.
   let ribbon=concentrated*(.23+.39*base+.29*sandGlint)*reach;
   let stoneLight=vec3<f32>(.11,.177,.222)*(.18+.69*lum)*(.39+.61*normal0.y*normal0.y);
   color+=base*stoneLight*mineral*sub;
   color+=max(vec3<f32>(0.),ribbon*flux*(1.-.58*nocturnal));
 }
 // Broken sunlight above the bank and cool open-water fill below it.
 // The blend follows water composition across the edge of the shelf.
 if bankLight>.001 && (bed6 || reef || relic) {
   let slopeLight=clamp(.61+.39*dot(n,normalize(vec3<f32>(-.44,.58,.69))),0.,1.);
   let soft=vec3<f32>(.096,.153,.216)*slopeLight*occlusion;
   let glint=vec3<f32>(.46,.65,.69)*caustic*max(.03,n.y)*sunlight;
   let lip=pow(1.-clamp(abs(dot(n,v)),0.,1.),2.);
   let bounceTint=select(vec3<f32>(.05,.091,.108),vec3<f32>(.27,.14,.093),reef);
   color+=bankLight*(.26+.74*lum)*base*(soft+glint+lip*bounceTint);
 }
 if reef{
   let edge=pow(1.-clamp(dot(n,v),0.,1.),2.36);
   color+=edge*base*vec3<f32>(.159,.28,.43)*(.24+.76*lum);
 }
 let rim=pow(1.-clamp(dot(n,v),0.,1.),3.);
 let spec=pow(max(0.,dot(n,normalize(s+v))),rough)*smoothstep(-.22,.06,dot(n,v));
 color+=dim*bright*(spec*(gloss+rim*.23)*light*(1.-.58*cloud*weatherReach)*sky_direct()+.043*rim*occlusion);
 if relic{
   // Diffuse sky light and grazing reflections stay legible in the dark
   // basins. The model's own lamps use the same bloom path as polyps.
   color+=base*occlusion*(.5+.29*n.y+.35*max(0.,dot(n,v)))*(.17+.22*twilight+.21*nocturnal);
   if style==31.{
     let rim=pow(1.-clamp(dot(n,v),0.,1.),2.7);
     color+=vec3<f32>(.61,.335,.104)*(.19+rim)*occlusion*gloss;
   }else if style==32.{
     let tide=.83+.17*sin(1.57*g.eye.w-p.y*.94+.19*p.x);
     let blueGlass=vec3<f32>(.047,.77,1.11);
     var lantern=blueGlass;
     if p.y>.05{
       // Keep the upper amber lanterns distinguishable from the lower
       // blue lamps. A cloudy glass core and a polished lip catch light
       // from different angles. Fade the smallest inclusions at distance.
       let dye=max(i.color*i.color,vec3<f32>(.007));
       let tint=dye/max(max(dye.x,dye.y),dye.z);
       let flecks=smoothstep(.69,.91,stone_noise(p*63.))*(1.-smoothstep(.004,.026,footprint));
       let cloudy=stone_noise(p*vec3<f32>(16.,7.,16.));
       let fresnel=pow(1.-clamp(dot(n,v),0.,1.),1.84);
       let core=.56+.29*cloudy+.17*flecks+.23*fresnel;
       let glow=mix(tint,vec3<f32>(1.,.96,.82),.042+.115*fresnel+.34*flecks);
       lantern=mix(blueGlass,glow*core,smoothstep(.05,.47,p.y));
     }
     color+=lantern*tide*(.8+.36*twilight)*(.64+.36*occlusion);
   }else if style==19. || style==23.{
     color+=vec3<f32>(.15,.43,.61)*(.07+rim*.64);
   }else if midnight>.001{
     // Only the living edge fluoresces. Pores remain attached while
     // the material's response eases over the local current cycle.
     color+=phosphor*midnight*occlusion*(.79+.21*sin(.84*g.eye.w+dot(p,vec3<f32>(.32,1.21,.67))));
   }
 }
 if fish{
   color+=base*vec3<f32>(.31,.4,.46)*(.34+.66*lum)+rim*vec3<f32>(.06,.13,.17)*bright;
 }
 if abs(mat-9.)<.1 || abs(mat-6.)<.01 {color=coral_skin(i,color,n,v,footprint);}
 if mat>24.5 && mat<29.5 {color=algae_light(i,base,color,n,v);}
 if mat>=70. && mat<80.{color=tide_color(i,color,n,v,bodyPixel);}
 if abs(mat-6.03125)<.001 {color=bell_light(i,color,n,v,bodyPixel);}
 if live{
   let glow=.83+.17*sin(g.eye.w*1.6+p.x*.66+p.y*1.89);
   color+=base*glow*(2.06+nocturnal*.99+1.55*(1.-lum))*(1.-g.habitat.y*(.08+.26*nocturnal));
 }
 if depth>18. && g.ocean.y<.5{
   let cavern=1.-smoothstep(5.,14.,abs(p.z-51.));
   let aura=exp(-.057*abs(p.x-57.))*cavern;
   color+=aura*vec3<f32>(.018,.112,.143)*(.3+rA)*(.48+.52*sin(.6*p.x+p.z+g.eye.w*.38))*(base+.19);
 }
 // A small buffer keeps stray blades and the near side of a plate off
 // the lens. Preserve the centre of view, tapering toward the edges.
 // Screen-space coverage in the narrow transition stays still at rest.
 // This excludes terrain, wrecks and animals and runs after derivatives.
 if g.ocean.y>.5 && (reef || (mat>24.5 && mat<29.5)) && range<1.1 && g.eye.y< -0.12 && abs(mat-6.03125)>.001 {
   let headOn=smoothstep(.51,.98,dot(-v,g.gaze.xyz));
   let closeLimit=(.43+.36*headOn)*smoothstep(.12,.68,-g.eye.y);
   let amount=smoothstep(closeLimit,closeLimit+.125,range);
   if amount<grit(floor(i.clip.xy)){discard;}
 }
 if mat>20.5 && mat<21.5 {
   // Distorted 3-D contour fields cut through the entire mineral crust,
   // including creases and faces that turn away from the camera.
   let unheated=color;
   let melt=i.rest.x;
   let heat=i.rest.y;
   let scaleM=max(.28,i.rest.z);
   let cell=p*vec3<f32>(1.54,.96,1.54)/scaleM;
   let splinter=stone_noise(cell*1.77);
   let basalt=stone_noise(cell+vec3<f32>(.33,.16,.25)*splinter);
   let fleck=stone_noise(cell*5.17+basalt*.47);
   let broken=abs(.51-basalt+.081*(fleck-.48)+.038*(rC-.5));
   let fine=abs(.52-splinter+.096*(fleck-.5));
   let widen=min(.06,.22*footprint/scaleM);
   let split=(1.-smoothstep(.006,.036+widen,broken))*(.18+.82*smoothstep(.17,.67,splinter));
   let line=(1.-smoothstep(.003,.022+widen,fine))*.61*(1.-smoothstep(.11,.28,broken));
   let fire=clamp(max(split,line)*heat/(1.+widen*29.),0.,1.);
   let haze=(1.-smoothstep(.02,.16,broken))*heat;
   let thread=.8+.14*sin(4.*p.y-g.eye.w*1.68+5.*splinter)+.06*sin(7.*fleck+g.eye.w*2.04);
   let lava=clamp(melt+fire*thread,0.,1.);
   let molten=mix(vec3<f32>(2.8,.113,.006),vec3<f32>(4.2,1.94,.18),lava*lava);
   let grains=smoothstep(.57,.84,fleck+.04*rC)*(.33+.67*up);
   color=color*(.54+.33*rB+.55*fleck)+base*(.12+.32*up+.31*grains);
   color+=vec3<f32>(.14,.043,.009)*grains*(.21+.65*heat);
   color+=vec3<f32>(.41,.033,.001)*(haze*haze+.39*melt);
   color+=molten*lava*lava*(.91+.12*thread);
   if i.rest.z<0. {
      // As a skin of basalt drifts along the fissure it pulls apart in hot
      // filaments. The cold margins retain silvery black, glass-like plates.
      let pulse=sin(.66*g.eye.w-.44*abs(i.rest.z)+1.66*rA);
      let shear=vec3<f32>(0.,.116*g.eye.w-.21*abs(i.rest.z),0.);
      let qflow=p*vec3<f32>(1.1,.8,1.1)+shear;
      let swirl=stone_noise(qflow*1.23+.38*stone_noise(qflow*2.09));
      let quench=stone_noise(qflow*3.8+vec3<f32>(swirl))*.26;
      let seam=abs(swirl+quench-.646);
      let thaw=(1.-smoothstep(.009,.058+footprint*.21,seam));
      let center=smoothstep(.06,.89,heat);
      let warmth=clamp(melt*.75+center*.25+.083*pulse,0.,1.);
      let plate=smoothstep(.24,.51,swirl+.10*rC)*smoothstep(.037,.134,seam);
      let chill=clamp(.93-.63*plate+.14*pulse+.12*(rC-.5),.18,1.);
      let hot=clamp(.72*warmth*chill+thaw*(.36+.39*warmth),0.,1.)*smoothstep(.01,.33,heat+.12*melt);
      let edge=mix(vec3<f32>(.012,.021,.039),vec3<f32>(.126,.063,.038),swirl*warmth);
      let magma=mix(vec3<f32>(2.38,.096,.003),vec3<f32>(4.33,1.61,.136),hot*hot);
      let cinder=mix(unheated,edge*(.61+.52*rA)+vec3<f32>(.027,.018,.012)*fleck,.49);
      color=cinder+magma*hot*hot*(.74+.18*thaw+.064*pulse)+vec3<f32>(.16,.012,.003)*center;
   }
 }else if mat>21.5 && mat<22.5 {
   let rise=i.info.y;
   let current=i.rest*vec3<f32>(4.24,3.73,4.24)-vec3<f32>(0.,g.eye.w*2.27,0.);
   let billow=stone_noise(current);
   let soot=stone_noise(current*2.37+.58*billow);
   let churn=.65*billow+.35*soot;
   // A broken wispy margin avoids drawing a hard cap. Screen-door
   // coverage lets the actual reef show through this opaque pass.
   let density=(1.-smoothstep(.23,.99,rise))*(1.34-.68*rim+.94*(churn-.51));
   if density<grit(floor(i.clip.xy)) {discard;}
   let ash=vec3<f32>(.013,.016,.026)*(.65+churn*1.6+.69*up);
   let reflected=vec3<f32>(.047,.068,.089)*(.39+.61*churn)*(rim+.43*rise);
   let firelight=vec3<f32>(1.94,.231,.026)*(1.-smoothstep(0.,.29,rise))*(.22+.96*churn);
   color=ash+reflected+firelight;
 }else if mat>22.5 && mat<23.5 {
   let life=1.-smoothstep(.53,1.,i.info.y);
   color=base*(1.63+2.9*life)*(.74+.26*dot(n,v));
 }
 if i.lum< -6.5 && foliage {
    let edge=pow(1.-abs(clamp(dot(v,n),-1.,1.)),2.);
    let back=pow(clamp(-dot(v,s),0.,1.),3.)*(.18+.82*light);
    let thin=mix(.36,1.,smoothstep(.04,.88,i.rest.y));
    let scatterLeaf=(.074+edge*.39+thin*.71*back)*(.19+.81*lum);
    color+=base*scatterLeaf*vec3<f32>(1.25,1.04,.56);
 }
 // Pin the light from the mouths, oculus and mineral beds to the rock.
 // Projecting into island space keeps the tint stable when crossing the threshold.
 if g.limestone[1].z!=0. && p.y> -3. && p.y<14. {
    let atlas0=g.limestone[0];
    let atlas1=g.limestone[1];
    let delta=p.xz-atlas0.xy;
    let u=dot(delta,atlas0.zw);
    let b=dot(delta,vec2<f32>(-atlas0.w,atlas0.z));
    let z=abs(b);
    let axis=mix(atlas1.y,atlas1.x,smoothstep(-9.,9.,b));
    let gate=1.-smoothstep(29.,38.,z);
    let cross=1.-smoothstep(5.1,9.2,abs(u-axis));
    let turn=1.-smoothstep(1.9,5.9,length(vec2<f32>(u-46.7,b-atlas1.z*clamp(b*atlas1.z,6.,21.))));
    let span=max(turn,1.-smoothstep(2.,5.,length(vec2<f32>(u-clamp(u,31.,46.7),b-21.*atlas1.z))));
    let wet=smoothstep(-3.,2.,p.y);
    let hall=gate*wet*max(cross,span)*(1.-smoothstep(9.,13.,p.y))*smoothstep(3.,11.,z);
    if hall>.001 {
        let di=length(vec2<f32>(abs(u-axis)-3.74,z-25.5));
        let lamp=exp(-.115*di*di-.078*(p.y-4.5)*(p.y-4.5));
        let sunwell=vec2<f32>(u-axis+1.4,b+21.*atlas1.z);
        let pool=exp(-.088*dot(sunwell,sunwell))*(.56+.44*lum);
        let glow=vec3<f32>(.091,.43,.66)*span;
        let gilt=select(vec3<f32>(1.4,.57,.16),vec3<f32>(.12,.88,1.13),b>0.);
        let indirect=gilt*lamp+glow+vec3<f32>(1.,.81,.49)*pool;
        let bounce=base*(vec3<f32>(.042,.073,.114)+indirect*(.49+.56*up));
        let compartment=color*vec3<f32>(.35,.39,.56)+bounce+indirect*.024;
        color=mix(color,compartment,hall);
    }
 }
 if mat==63. {
    let quartz=.35+pow(max(0.,1.-abs(dot(n,v))),2.)+.31*rB;
    color+=base*quartz*1.24;
 }
 if mat==83. {
    let radius=length(i.rest.xy);
    let angle=atan2(i.rest.y,max(.0001,i.rest.x));
    let vein=smoothstep(.92,1.,cos(angle*13.+i.rest.x*32.));
    let fine=1.-smoothstep(.00064,.0036,bodyPixel);
    let silk=.5+.5*cos(vec3<f32>(.36,2.1,4.8)+angle*3.+dot(n,v)*7.);
    let fleck=stone_noise(i.rest*437.);
    let dots=pow(.5+.5*cos(23.*angle+.62*fleck),4.)
            *(1.-smoothstep(.0009,.0057,abs(radius-.054+.008*cos(angle*5.))));
    color+=base*(.24+.36*lum);
    color*=1.-vein*.43+.19*fine*(fleck-.5);
    color+=fine*(vec3<f32>(.88,.62,.26)*dots*.63+silk*base*.27);
 }
 if g.lighting.w>2.5 && p.y>-.28 {
    // Cool fill beneath the canopy and warm edges on exposed ledges.
    // Work in scene-linear space before the common distance haze.
    let inland=smoothstep(-.28,.46,p.y);
    let noon=smoothstep(.14,.63,lum)*(1.-.6*rain);
    let skyFill=vec3<f32>(.72,.83,.98);
    let lit=mix(skyFill,vec3<f32>(1.14,1.073,.993),clamp(light*(.48+.67*diffuse),0.,1.));
    let indirect=mix(.81,1.,light);
    let trans=pow(max(vec3<f32>(.0001),color),vec3<f32>(1.061));
    let warm=trans*lit*indirect;
    color=mix(color,warm,.87*inland*noon);
 }
 if g.lighting.w>2.5{color=vaultLight(p,n,v,i.color,color,mat,rC);}
 color+=coals+hearth_bounce(p,n,v,base,foliage||mat==100.);
 if mat==112. || mat==113. || abs(mat-20.25)<.001 {
    // Soft indirect fill under eaves keeps eyes readable in daylight.
    let wrap=clamp(.57+.32*n.y+.19*dot(n,v),0.,1.);
    let bounce=mix(vec3<f32>(.128,.093,.074),vec3<f32>(.184,.204,.244),wrap);
    color+=base*bounce*lum*(1.-.72*light)*(1.-sub);
 }
 if mat==110.{
    // Warm sign paint picks up the board grain and fades in low light.
    let board=vec2<f32>(p.x+p.z,p.y);
    let brush=noise(board*vec2<f32>(14.,95.))-.5;
    let mottling=noise(board*24.)-.5;
    let noon=clamp(.27+.53*lum+.19*light, .25,1.);
    let finish=1.+.13*mottling+.16*brush*(1.-smoothstep(1.2,4.5,range));
    color=i.color*finish*noon+coals;
 }
 let fogged=water_fog(color,p);
 // Clear flexible blades only along the locked shoulder shot. Fade a
 // narrow edge in screen space, leaving the far side of the fight intact.
 if foliage && g.focus.w>.5 {
    let axis=g.focus.xyz;
    let len2=max(dot(axis,axis),.001);
    let along=dot(i.p,axis)/len2;
    let gap=length(i.p-axis*along);
    let radius=min(.52+.18*range,1.22);
    let clear=(1.-smoothstep(radius*.82,radius,gap))*(1.-smoothstep(.94,1.06,along));
    let seed=fract(52.982*fract(dot(floor(i.clip.xy),vec2<f32>(.06711,.00584))));
    if clear>seed{discard;}
 }
 return vec4<f32>(fogged,1.);
}


@vertex fn vs_placement(v:Model)->Surface{
 if v.data.y>1.5 {
  let sx=length(vec3<f32>(g.vp[0].x,g.vp[1].x,g.vp[2].x));
  let sy=length(vec3<f32>(g.vp[0].y,g.vp[1].y,g.vp[2].y));
  let aspect=sy/max(.001,sx);
  let small=v.data.y>2.5;
  let origin2=select(vec2<f32>(-.355,.012),vec2<f32>(-.72,.32),small);
  let limit=select(vec2<f32>(1.10,1.26),vec2<f32>(.43,.58),small);
  let scale=min(limit.x*aspect/v.motion.x,limit.y/v.motion.y);
  let clip=vec4<f32>(origin2+v.pos.xy*vec2<f32>(scale/aspect,scale),.028-.045*v.pos.z/v.motion.z,1.);
  return Surface(clip,v.pos,v.normal,v.color,v.data,0.,vec3<f32>(0.));
 }
 return Surface(g.vp*vec4<f32>(v.pos,1.),v.pos-g.eye.xyz,v.normal,v.color,v.data,0.,vec3<f32>(0.));
}
@fragment fn fs_placement(i:Surface)->@location(0) vec4<f32>{
 let n=normalize(i.n+vec3<f32>(.00001));
 if i.info.y>1.5 {
  let diffuse=max(0.,dot(n,normalize(vec3<f32>(-.42,.78,.54))));
  let rim=pow(max(0.,1.-abs(n.z)),3.);
  let light=.33+.80*diffuse+.14*n.y;
  let grain=.975+.025*sin(dot(i.p,vec3<f32>(37.,311.,83.)));
  let paint=clamp(i.color,vec3<f32>(.02),vec3<f32>(1.));
  return vec4<f32>(paint*light*grain+vec3<f32>(.09,.11,.14)*rim,1.);
 }
 let edge=pow(1.-abs(dot(n,normalize(i.p))),2.);
 let shade=.54+.54*max(0.,dot(n,normalize(vec3<f32>(.34,.86,-.29))));
 let color=mix(vec3<f32>(1.04,.052,.025),vec3<f32>(.052,.78,.42),i.info.y);
 let base=clamp(i.color,vec3<f32>(0.),vec3<f32>(1.));
 let glaze=mix(color,base,.28)*shade;
 return vec4<f32>(glaze+edge*(color*.64+vec3<f32>(.17)),.305+.39*edge);
}
