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
    if dist<nearest && abs(record.w)>.00001 && record.w<8.{nearest=dist;attention=record.w;}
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
 let species=floor(v.motion.w/2097152.);
 let key=floor(v.motion.w/1024.)-species*2048.;
 let size=fract(v.motion.w/1024.);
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
 // Only the near, reacting animals carry a short-lived stance record.
 // The CPU freezes aim for the last part of the wind-up, so a diver
 // passing the claw will actually see it close on the previous bearing.
 var scuttle=mix(clamp(-.51+1.08*urge+backing,-.636,.636),-.655,alarm);
 var angle=.0;
 var brace=.0;
 var snap=.0;
 var recoil=.0;
 var fold_time=.0;
 var settle=.0;
 if g.habits[19].w>=8. && distance(root,g.eye.xyz)<17. {
   for(var j=14u;j<20u;j++){
     let entry=g.habits[j];
     if entry.w<8. || distance(root,entry.xyz)>.055 {continue;}
     let code=entry.w-8.;
     let bin=floor(code*.125);
     let stage=floor(code)-bin*8.;
     let progress=fract(code);
     var turn=.0;
     if stage==0.{
       recoil=sin(progress*3.14159265);
       scuttle=mix(scuttle,-.55,recoil);
     }else if stage==1.{
       turn=smoothstep(.0,.59,progress);
       brace=smoothstep(.0,.7,progress);
     }else if stage==2.{
       turn=1.;
       brace=1.-smoothstep(.0,.37,progress);
       snap=crab_window(.0,.15,.37,1.,progress);
     }else if stage==3.{
       turn=1.-smoothstep(.12,.85,progress);
       settle=crab_window(.0,.09,.19,.68,progress);
     }else if stage==4.{
       scuttle=mix(scuttle,-.62,crab_window(.0,.24,.55,1.,progress));
     }else if stage==5.{
       fold_time=progress;
       recoil=crab_window(.0,.11,.18,.41,progress);
       turn=1.;
     }
     angle=(bin-32.)*.09817477*turn;
     scuttle*=1.-turn;
   }
 }
 let pace=clamp(1.-abs(scuttle)*1.67,.08,1.);
 let long_body=species==0. || species==4. || species==6.;
 let stride=array<f32,7>(21.1,17.8,19.8,18.2,20.7,21.5,17.5)[u32(species)];
 let progress=scuttle*stride;
 let tag=floor(abs(v.data.y));
 let w=fract(abs(v.data.y));
 let s=sign(v.data.y);
 // Resolve the stance in the same frame as the ledge. Distance drives
 // the stride, so reversing the animal also reverses the foot sequence.
 let forward=normalize(cross(axis,vec3<f32>(0.,1.,0.))+vec3<f32>(.00001,0.,0.));
 let lift=cross(forward,axis)*size;
 var offset=travel*scuttle;
 let thrust=forward*size*(.29*snap-.17*recoil-.085*brace-.066*settle)
            +lift*(.11*brace-.063*recoil-.041*settle);
 offset+=thrust;
 if tag==1. || tag==2. {
   // Keep a planted tip fixed to the bank for 58% of each stride.
   // The shell can rear or recoil without dragging all eight feet.
   let step=fract(progress/6.2831853+select(0.,.5,tag==2.));
   let swing=sin(3.14159265*clamp((step-.58)/.42,0.,1.));
   let push=(6.2831853/stride)*(step-.29-smoothstep(.58,1.,step));
   let arch=select(.093,.078,long_body);
   let forwardStep=select(.017,.046,species==1.)*swing;
   let plant=1.-.93*max(brace,snap);
   offset+=w*(-travel*push+lift*swing*swing*arch*pace+size*forward*forwardStep*pace)*plant;
   offset-=w*thrust*(1.-.56*snap);
   let delay=select(.0,.12,tag==2.)+select(.09,.0,s>0.);
   let tuck=smoothstep(delay,delay+.48,fold_time);
   offset+=w*tuck*(lift*.164-travel*s*.234);
 }else if tag==3. || tag==5. || tag==8.{
   let wave=sin(t*4.9+phase+s*1.67);
   let scoop=sin(t*3.53+phase+s*1.8+.81*sin(t*.91+phase));
   let reach=select(w,.91,tag==5.);
   let display=clamp(signal+alarm,0.,1.);
   let rise=mix(.016+(.022+.075*feed)*scoop,.097+.021*wave,display);
   offset+=reach*(lift*rise+travel*(s*.044*cos(phase+t*1.13+s)));
   offset+=reach*(lift*(.29*brace+.072*snap)+forward*size*(.28*snap-.076*brace)+travel*s*(.13*brace-.097*snap));
   offset-=reach*smoothstep(.12,.72,fold_time)*(forward*size*.18+lift*.13+travel*s*.087);
   if tag==8. {
     let tug=smoothstep(.15,.54,scuttle)*smoothstep(.17,.95,feed);
     let fold=lift*.022*sin(t*3.07+phase+s);
     return (root-p)*(.93*(1.-tug))+tug*(offset-travel*.55+fold)*w;
   }
   if tag==5. {
     let bite=smoothstep(.29,.84,feed)*max(0.,-scoop);
     let open=select(.028,.018,species==4.);
     offset+=lift*w*(open+.024*wave-.032*bite+.015*signal);
     offset+=lift*w*(.094*brace*(1.-snap)-.038*snap);
   }
 }else if tag==4. {
   let probe=select(1.77,2.32,species==4.);
   let sway=phase+t*probe+s-.73*w;
   let flick=.24*sin(6.3*t+s+phase)*smoothstep(.37,.68,feed);
   offset+=w*w*(travel*.163*sin(sway+flick)+lift*.127*sin(t*2.35+s+phase-.66*w));
 }else if tag==6. {
   let scan=sin(t*1.63+s+phase)+.23*sin(t*4.57+.8*s+phase);
   offset+=w*(travel*.024*scan+lift*(.009*cos(t*2.04+phase)-.043*alarm));
 }else if tag==7. {
   let wave=phase+t*1.7-w*1.18;
   let curl=alarm*w*w;
   offset+=w*(lift*.034*(1.+sin(wave))+travel*.037*sin(t*2.1+phase-w));
   offset+=curl*(lift*.082+forward*size*.058);
 }
 if abs(angle)>.0001 {
    let q=p+offset-root;
    let x=dot(q,axis);
    let z=dot(q,forward);
    let sn=sin(angle);
    let cs=cos(angle)-1.;
    offset+=axis*(x*cs+z*sn)+forward*(z*cs-x*sn);
 }
 if fold_time>.0 {
    let tip=smoothstep(.12,.73,fold_time)*.49;
    let up=lift/size;
    let q=p+offset-root-lift*.29;
    let c=cos(tip)-1.;
    let sn=sin(tip);
    let x=dot(q,axis);
    let y=dot(q,up);
    offset+=axis*(x*c-y*sn)+up*(y*c+x*sn);
    offset-=lift*(.11*smoothstep(.0,.69,fold_time)+.74*smoothstep(.71,1.,fold_time));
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
 let species=round((i.info.y-joint)*32.);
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
 if joint==6. {
    // Dark compound eyes share a joint with the brighter eyestalk.
    let pupil=1.-smoothstep(.022,.11,max(pigment.x,max(pigment.y,pigment.z)));
    let dots=vec2<f32>(q.x+.58*q.z,q.y-.41*q.z)*109.;
    let cell=fract(dots+vec2<f32>(floor(dots.y)*.5,0.))-.5;
    let facets=1.-smoothstep(.21,.51,length(cell));
    let resolved=1.-smoothstep(.0012,.005,px);
    let haze=vec3<f32>(.021,.068,.079)*(.42+.58*facets)*resolved;
    let paint=pigment*(1.+.27*near*(lacquer-.5))+haze*pupil;
    return vec4<f32>(paint,.00031*pupil*facets*resolved);
 }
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
    // Paired gastric lobes run back toward the hinge. The centre groove
    // and rings share the walking model's local frame.
    let dorsal=smoothstep(.19,.38,q.y);
    let lobe=(q.xz-vec2<f32>(.136,.038))*vec2<f32>(7.31,4.8);
    let r=length(lobe)+.15*(lacquer-.5);
    let valley=(1.-smoothstep(.014,.119,abs(r-.83)))*dorsal*near;
    let banding=.5+.5*cos(49.*r+4.5*enamel);
    let grainRing=pow(banding,5.)*fine*dorsal*(1.-smoothstep(.43,1.21,r));
    let boss=smoothstep(.63,.79,lacquer*.47+enamel*.53)*near*dorsal;
    paint*=1.-.34*valley+.18*grainRing;
    paint=mix(paint,pearl,.38*boss);
    emboss+=.0019*boss-.0016*valley+.0007*grainRing;
    let crest=dorsal*near;
    if species==0. {
       // Pale violet and turquoise ripples across the squat lobster.
       let ridge=pow(.5+.5*cos(42.*q.z+9.*q.x+3.8*stain),6.)*crest;
       paint=mix(paint,vec3<f32>(.33,.83,.79),.51*ridge);
       emboss+=.00091*ridge;
    }else if species==1. {
       let d=length((q.xz-vec2<f32>(.281,-.012))*vec2<f32>(1.,.84));
       let rim=1.-smoothstep(.003,.025,abs(d-.067));
       paint=mix(paint,ink,.68*(1.-smoothstep(.037,.061,d))*crest);
       paint=mix(paint,pearl,.81*rim*crest);
    }else if species==2. {
       let moss=smoothstep(.41,.73,field+.13*salt)*crest;
       paint=mix(paint,mix(vec3<f32>(.037,.15,.016),vec3<f32>(.37,.46,.07),lacquer),.73*moss);
       emboss+=moss*(.0017+.00094*salt);
    }else if species==3. {
       let marble=1.-smoothstep(.006,.073,abs(field-.56));
       paint=mix(paint,vec3<f32>(.95,.32,.034),.47*marble*crest);
       emboss-=.00081*marble*crest;
    }else if species==4. {
       let belt=pow(.5+.5*cos(59.*q.z+stain*2.),5.)*near;
       paint=mix(paint,pearl,.36*belt);
       emboss+=.00118*belt;
    }else if species==5. {
       let down=stone_noise(raw*vec3<f32>(91.,21.,128.));
       paint=mix(paint,vec3<f32>(.98,.91,.77),.51*down*fine);
       emboss+=.00129*(down-.5)*fine;
    }else{
       let mottled=smoothstep(.43,.69,patches*.39+.61*enamel)*near;
       paint=mix(paint,vec3<f32>(.034,.17,.42),.49*mottled);
    }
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
    let scratches=pow(.5+.5*cos(q.y*294.+q.z*38.+3.87*lacquer),12.)*fine*tips;
    let wear=smoothstep(.53,.78,salt*.54+enamel*.46)*fine*tips;
    paint=mix(paint,pearl,.35*scratches+.29*wear);
    emboss+=.0015*pits*fine-.00081*scratches;
 }else{
    paint=mix(paint,pearl,.26*pow(band,5.)*near);
    paint*=.91+.19*band;
    if joint==1. || joint==2. || joint==4. {
       let ring=pow(.5+.5*cos(q.x*87.+q.y*21.+.94*stain),6.);
       let ankle=1.-smoothstep(.043,.17,q.y);
       paint*=1.-.42*ankle;
       paint=mix(paint,pearl,ring*near*select(.19,.54,species==4.));
       emboss+=.00091*ring*fine;
    }
 }
 return vec4<f32>(mix(pigment,paint,.54+.46*near),emboss);
}
