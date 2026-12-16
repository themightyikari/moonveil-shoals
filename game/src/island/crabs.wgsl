// Each diner shares one local clock with its neighbour. The track, root
// and role are constant across a whole animal, including shadow vertices.
// Keeping this in rest space lets a returning visitor rejoin mid-encounter.
// Each address is a stable burrow or feeding spot. Query it once in
// rest coordinates so both claws, antennae and the shell agree.
fn learned_caution(p:vec3<f32>,reach:f32)->f32 {
 var nearest=reach*reach;
 var attention=0.;
 for(var k=0u;k<20u;k++){
    let record=g.habits[k];
    let delta=p-record.xyz;
    let dist=dot(delta,delta);
    if dist<nearest && abs(record.w)>.00001{nearest=dist;attention=record.w;}
 }
 return attention;
}
fn crab_window(a:f32,b:f32,c:f32,d:f32,x:f32)->f32{
 return smoothstep(a,b,x)*(1.-smoothstep(c,d,x));
}
fn benthos(v:Model,p:vec3<f32>)->vec3<f32>{
 let cells=floor(v.motion.xyz/256.);
 let root=cells/32.-1024.;
 let axis=normalize((v.motion.xyz-cells*256.)-127.);
 let key=floor(v.motion.w/1024.);
 let size=(v.motion.w-key*1024.)/1024.;
 let travel=axis*size;
 let seed=floor(key/8.)/256.;
 let role=key-floor(key/8.)*8.;
 let t=g.eye.w;
 let phase=seed*6.2831853+role*1.51;
 let cycle=seed+t/(15.5+seed*9.);
 let beat=fract(cycle);
 let call=crab_window(.04,.13,.29,.37,beat);
 let answer=crab_window(.23,.32,.54,.63,beat);
 let meet=crab_window(.30,.37,.46,.54,beat);
 let return_trip=crab_window(.57,.68,.79,.91,beat);
 let hold=crab_window(.12,.21,.53,.65,beat);
 var urge=call+.75*answer+.23*return_trip;
 var signal=.19+.51*return_trip;
 var feed=call+.75*return_trip;
 var backing=.0;
 if role>0. {
   // Change who gets to arrive first each cycle. In a dispute the
   // second animal yields when its rival raises both claws. At a truce
   // both pick together. At a relay one feeds while its partner waits.
   let first=((u32(role)&1u)==1u)!=(fract(floor(cycle)*.5)>.25);
   if role<=2. {
     urge=select(answer-.95*crab_window(.385,.42,.56,.66,beat)+return_trip,hold,first);
     signal=select(answer*(1.-meet),meet,first);
     feed=select(return_trip,call+.55*answer,first);
   }else if role<=4. {
     urge=select(answer+.78*return_trip,hold+.47*return_trip,first);
     signal=select(return_trip,call,first)*.53;
     feed=select(answer+return_trip,hold,first);
   }else{
     urge=select(crab_window(.35,.48,.66,.76,beat),call+return_trip,first);
     signal=select(call,answer,first);
     feed=select(crab_window(.47,.51,.59,.65,beat),call+return_trip,first);
   }
   backing=.07*sin(phase+t*1.8);
 }else{
   // Isolated foragers alternate between a cautious short probe and
   // a full traverse, with quiet periods for grooming.
   urge=call*(.67+.3*sin(phase+t*.44))+.89*crab_window(.38,.53,.62,.77,beat);
   backing=.1*sin(phase+.93*t);
 }
 // One rigid reaction per individual. A passing large fish sends the
 // nearer diner back across its ledge before the further one notices.
 var alarm=.0;
 if distance(g.eye.xyz,root)<19.{
   let recall=learned_caution(root,.19);
   let zone=clamp(1.+.78*recall,.56,1.8);
   let distanceToSwimmer=distance(root,g.eye.xyz)/size;
   alarm=1.-smoothstep(.61*zone,1.84*zone,distanceToSwimmer);
   alarm=max(alarm,.53*max(0.,recall)*(1.-smoothstep(2.1,8.,distanceToSwimmer)));
   for(var i=0u;i<20u;i++){
     let q=g.neighbors[i];
     let dst=distance(root,q.xyz);
     alarm=max(alarm,smoothstep(.15,.39,q.w)*(1.-smoothstep(.32+q.w,1.34+q.w*2.+.64*max(0.,recall),dst)));
   }
 }
 let scuttle=mix(clamp(-.51+1.08*urge+backing,-.636,.636),-.655,alarm);
 let pace=clamp(1.-abs(scuttle)*1.67,.08,1.);
 let tag=floor(abs(v.data.y));
 let w=fract(abs(v.data.y));
 let s=sign(v.data.y);
 let lift=vec3<f32>(0.,size,0.);
 var offset=travel*scuttle;
 if tag==1. || tag==2. {
   let step=scuttle*19.+select(0.,3.14159,tag==2.);
   offset+=w*(-travel*.060*sin(step)+lift*max(.0,-cos(step))*.092*pace);
 }else if tag==3. || tag==5. || tag==8.{
   let wave=sin(t*4.9+phase+s*1.67);
   let scoop=sin(t*3.53+phase+s*1.8+.81*sin(t*.91+phase));
   let reach=select(w,.91,tag==5.);
   let display=clamp(signal+alarm,0.,1.);
   let rise=mix(.016+(.022+.075*feed)*scoop,.097+.021*wave,display);
   offset+=reach*(lift*rise+travel*(s*.044*cos(phase+t*1.13+s)));
   if tag==8. {
     let tug=smoothstep(.15,.54,scuttle)*smoothstep(.17,.95,feed);
     let fold=lift*.022*sin(t*3.07+phase+s);
     return (root-p)*(.93*(1.-tug))+tug*(offset-travel*.55+fold)*w;
   }
   if tag==5. {offset+=lift*w*(.018+.024*wave);}
 }else if tag==4. {
   offset+=w*w*(travel*.173*sin(phase+t*1.77+s)+lift*.143*sin(t*2.35+s+phase));
 }else if tag==6. {
   offset+=w*(travel*.026*sin(t*1.63+s+phase)+lift*.009*cos(t*2.04+phase));
 }else if tag==7. {
   offset+=w*(lift*.035*(1.+sin(t*1.7+phase))+travel*.037*sin(t*2.1+phase));
 }
 return offset;
}


// Decode the same frame used for scuttling, before moving any segment.
// The packed horizontal tangent points along a pair of walking legs.
fn crab_coords(v:Model,p:vec3<f32>,size:f32)->vec3<f32>{
 let cells=floor(v.motion.xyz/256.);
 let home=cells/32.-1024.;
 let side=normalize((v.motion.xyz-cells*256.)-127.);
 let forward=normalize(cross(side,vec3<f32>(0.,1.,0.))+vec3<f32>(.00001,0.,0.));
 let up=cross(forward,side);
 let q=(p-home)/size;
 return vec3<f32>(dot(q,side),dot(q,up),dot(q,forward));
}

fn chitin(i:Surface,pigment:vec3<f32>,px:f32)->vec4<f32>{
 let joint=round(i.info.y);
 if joint==6. {return vec4<f32>(pigment,0.);}
 let raw=i.rest;
 let q=vec3<f32>(abs(raw.x),raw.y,raw.z);
 let shield=joint==0. || joint==7.;
 let claw=joint==3. || joint==5.;
 let near=1.-smoothstep(.018,.06,px);
 let fine=1.-smoothstep(.0017,.013,px);
 let stain=stone_noise(q*6.4);
 let lacquer=stone_noise(raw*17.7+stain*.74);
 let enamel=stone_noise(raw*54.3+lacquer*.91);
 let salt=stone_noise(raw*136.7);
 let high=vec3<f32>(.973,.674,.329);
 let pearl=mix(high,vec3<f32>(.98,.876,.73),stain);
 let ink=vec3<f32>(.044,.029,.048);
 let field=.37*stain+.46*lacquer+.17*enamel;
 let patches=smoothstep(.29,.71,field);
 let pore=smoothstep(.651,.784,enamel+.22*(salt-.5))*fine;
 let width=abs(q.x-.132-.081*q.z);
 let seam=(1.-smoothstep(.004,.032,width))*smoothstep(.23,.43,q.y);
 let web=(1.-smoothstep(.011,.054,abs(field-.491)))*near;
 let row=.5+.5*cos(51.*q.z+3.1*(stain-.5)+.62*enamel);
 let nacre=pow(row,7.);
 let band=.5+.5*cos(42.*q.x+29.*q.z+5.*lacquer+13.*q.y);
 var paint=pigment*(.72+.47*patches+.26*fine*(salt-.5));
 var emboss=.00064*(salt-.5)*fine+.00092*pore;
 if shield{
    paint=mix(paint,ink,.22*seam);
    paint=mix(paint,pearl,.167*web+.365*pore);
    if joint==7. {
        paint=mix(paint,pearl,.21*nacre*near);
        emboss+=.0014*nacre*near;
    }else{
        let spot=pow(.5+.5*cos(62.*raw.x+3.4*lacquer),5.)*nacre;
        paint=mix(paint,pearl,.39*spot*near);
        emboss+=.00139*spot*near-.0013*seam;
    }
 }else if claw {
    let tips=smoothstep(.63,1.13,q.z);
    paint=mix(paint,ink,.56*tips*tips);
    let pits=smoothstep(.513,.691,enamel+.15*stain);
    paint=mix(paint,pearl,.28*pits*near+.17*pore);
    emboss+=.0015*pits*fine;
 }else{
    paint=mix(paint,pearl,.26*pow(band,5.)*near);
    paint*=.91+.19*band;
 }
 return vec4<f32>(mix(pigment,paint,.54+.46*near),emboss);
}
