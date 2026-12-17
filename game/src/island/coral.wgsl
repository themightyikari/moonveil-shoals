// Keep the sorus patches, scars and raised midrib fixed to each
// moving blade. Only resolve features wider than a screen pixel.
fn kelp_skin(i:Surface,base:vec3<f32>,pixel:vec2<f32>)->vec4<f32>{
 let u=i.info.y;
 let t=clamp(-1.-i.lum,0.,1.);
 let e=abs(u);
 let uv=vec2<f32>(u,t);
 let broad=1.-smoothstep(.17,.69,pixel.x);
 if broad<.001 {return vec4<f32>(base,0.);}
 let vein=1.-smoothstep(.022,.069+.42*pixel.x,e);
 let rim=smoothstep(.85,.987,e);
 let mottle=stone_noise(i.rest*2.16);
 let fold=noise(uv*vec2<f32>(5.9,8.)+1.46*mottle);
 let q=uv*vec2<f32>(11.,43.)+vec2<f32>(fold,3.4*e+mottle);
 let spots=noise(q);
 let pocks=noise(q*2.63+.76*spots);
 let edgeWear=smoothstep(.51,.81,spots)*smoothstep(.4,1.,e);
 let detail=1.-smoothstep(.021,.11,max(pixel.x,pixel.y*5.));
 let fine=1.-smoothstep(.006,.037,max(pixel.x,pixel.y*4.));
 let veins=sin(89.*u+2.9*fold+4.1*t);
 let striae=sin(238.*t-23.6*e+1.57*fold);
 let flare=smoothstep(.37,.66,mottle+.13*fold);
 let sori=smoothstep(.58,.73,spots+.18*mottle)*flare*(1.-vein);
 let crust=smoothstep(.55,.66,spots)*smoothstep(.61,.85,pocks)*flare;
 let amber=sqrt(max(base,vec3<f32>(0.)))*vec3<f32>(1.23,.84,.43);
 var film=base*(.59+.47*fold+.29*mottle+.33*t);
 film*=1.+detail*(.17*veins+.15*(spots-.42))+.071*striae*fine;
 film=mix(film,vec3<f32>(.42,.145,.021)*(.47+pocks),detail*sori*.47);
 film=mix(film,amber,.52*vein+.27*rim+.42*edgeWear*detail);
 film+=fine*crust*vec3<f32>(.45,.49,.29);
 let h=.0023*vein+.0012*fold+.00042*detail*veins+fine*(.0009*crust+.00018*striae);
 return vec4<f32>(mix(base,film,broad),h*broad);
}

// The offshore mantle and the coastal specimens share these families.
// Material 6 has ten fraction bits, 9 has eight. The jellyfish occupy
// a separate slot outside both ranges.
fn polyp_family(mat:f32)->f32{
 return round(max(0.,select((mat-6.)*1024.,(mat-9.)*256.,mat>8.)));
}

// Three-dimensional ridges run around the back of a branch as well as
// across its crown. Screen derivatives of the resulting height field
// perturb the lighting normal before the clear-water specular pass.
fn lithic_polyp(i:Surface,base:vec3<f32>,pixel:f32)->vec4<f32>{
 let p=i.rest;
 let family=polyp_family(i.info.x);
 let sharp=1.-smoothstep(.006,.041,pixel);
 let scale=select(select(9.6,23.,family==1.||family==2.||family==3.),6.6,family==7.);
 let q=p*scale;
 let fine=1.-smoothstep(.104,.58,pixel*scale);
 let curl=stone_noise(p*2.32);
 let rough=stone_noise(p*5.8+curl*.64);
 let tissue=stone_noise(q+2.4*rough);
 let stain=clamp(.42*curl+.36*rough+.22*tissue,.02,.98);
 let age=smoothstep(.36,.69,stain);
 let tip=smoothstep(.72,.93,i.info.y);
 let core=mix(base*vec3<f32>(.84,.69,.91),base*vec3<f32>(1.19,1.18,1.07),age);
 let a=q+vec3<f32>(.86,.33,.61)*tissue+.62*rough;
 let gyroid=dot(sin(a*2.78),cos(a.yzx*2.78));
 let rim=1.-smoothstep(.17,.83,abs(gyroid));
 let notch=1.-smoothstep(.006,.15,abs(gyroid));
 let cell=stone_noise(q*2.73+1.4*tissue);
 let crest=smoothstep(.56,.8,cell);
 let pore=smoothstep(.69,.82,cell);
 var surface=core*(.81+.38*rough+.14*tip);
 var bump=.0038*rough+.0032*tissue;
 if family==7. || family==0. || family>=15.{
   let width=select(.49,.83,family==7.);
   let bone=mix(core,sqrt(max(core,vec3<f32>(.0001)))*vec3<f32>(1.03,1.12,.86),width);
   surface=mix(surface,bone,fine*rim*.83)*(1.-.31*notch*sharp);
   bump+=fine*width*(.0073*rim-.002*notch+.0013*cell);
 }else if family==4. {
   surface*=.96+.07*rough+.21*tip;
   bump+=.0008*cell*sharp;
 }else{
   let lime=.31*crest-.68*pore;
   let field=mix(lime,.21*rim+.25*crest,select(0.,1.,family==5.||family==6.));
   surface*=1.+fine*(field+.27*(cell-.54));
   bump+=fine*(.0029*crest-.0014*pore+.0008*gyroid);
 }
 return vec4<f32>(max(surface,vec3<f32>(.00001)),bump);
}

// Pigment, tissue and skeletal relief use the unswayed colony position.
// The spatial frequency is in world metres. Derivative-based fades retain
// the broad pigment mottling after the septa and individual cups disappear.
fn coral_skin(i:Surface,lit:vec3<f32>,n:vec3<f32>,v:vec3<f32>,footprint:f32)->vec3<f32>{
 let fade=1.-smoothstep(.023,.083,footprint);
 if fade<.001 {return lit;}
 let family=polyp_family(i.info.x);
 let cup=family==5. || family==6.;
 let bubble=family==4.;
 let soft=family==3. || family==6.;
 let fan=family==2.;
 let plate=family==0. || family>=15.;
 let p=i.rest;
 let tip=smoothstep(.61,.995,i.info.y);
 let mottle=stone_noise(p*3.12+7.);
 let tissue=stone_noise(p*12.5+mottle*.81);
 let fold=stone_noise(p*6.31-tissue*.47);
 let build=vec3<f32>(tissue,fold,stone_noise(p*8.34+.62));
 let marrow=mix(mottle,tissue,.58);
 let islands=smoothstep(.32,.73,marrow);
 let channels=abs(fold-.41-.1*tissue);
 let vein=1.-smoothstep(.016,.067+min(.18,footprint*4.),channels);
 let chalk=mix(vec3<f32>(.84,.83,.91),vec3<f32>(1.16,1.11,1.03),islands);
 let tint=mix(chalk,chalk.bgr,step(i.color.r,i.color.b));
 let warmth=vec3<f32>(1.08,1.,.91);
 let rind=lit*tint*(.98+.18*vein+.28*(tissue-.48));
 let grazing=pow(1.-clamp(dot(n,v),0.,1.),2.);
 let paint=max(i.color,vec3<f32>(0.));
 let luster=mix(paint,vec3<f32>(.67,.89,1.)*sqrt(max(0.,dot(lit,vec3<f32>(.23,.6,.17)))),.52);
 var result=rind+luster*(.05*tip+.068*grazing);
 let size=select(select(select(21.,14.,plate),32.,fan || soft),10.5,cup || bubble);
 let f=footprint*size;
 let detail=1.-smoothstep(.21,.79,f);
 if detail>.001 {
   // A warped lattice of individual polyps. Adjacent mouths share
   // meandering raised walls where the two nearest skeletons meet.
   let q=p*size+build*select(.67,.36,fan || soft);
   let zone=floor(q);
   let d=fract(q);
   var near=vec3<f32>(2.);
   var dist=5.;
   var second=5.;
   var phase=0.;
   for(var k=0u;k<8u;k++){
     let cell=vec3<f32>(f32(k&1u),f32((k>>1u)&1u),f32((k>>2u)&1u));
     var h=fract((zone+cell)*vec3<f32>(.1031,.11369,.13787));
     h+=dot(h,h.yzx+33.33);
     let offset=fract((h.xxy+h.yzz)*h.zyx)-.5;
     let r=d-cell+offset*.53;
     let l2=dot(r,r);
     second=min(second,max(l2,dist));
     if l2<dist {near=r;dist=l2;phase=offset.y;}
   }
   let u=sqrt(dist);
   let gap=sqrt(second)-u;
   let wall=1.-smoothstep(.012,.185,gap);
   let inside=1.-smoothstep(.117,.304,u);
   let rim=smoothstep(.12,.31,u)*(1.-smoothstep(.31,.53,u));
   let finer=1.-smoothstep(.033,.228,f);
   let radial=vec2<f32>(near.x-.38*near.z,near.y+.84*near.z);
   let theta=atan2(radial.y,radial.x+.00001);
   let rays=cos(select(11.,18.,cup)*theta+phase*5.+u*4.);
   let septa=(.5+.5*rays)*finer*smoothstep(.06,.23,length(radial));
   let grain=(stone_noise(p*132.3+build*1.1)-.5)*(1.-smoothstep(.002,.013,footprint));
   let side=dot(near,vec3<f32>(-.47,.83,.29));
   let throat=1.-smoothstep(.024,.089,abs(radial.x+.26*radial.y));
   let crowns=rim*(.18+.32*septa+.51*side);
   var relief=crowns-.46*inside+.11*phase+.36*grain;
   var glint=rim*(.075+.22*septa);
   if plate || cup {
     relief=.73*crowns+wall*(.31-.59*side)-.36*inside-.23*inside*throat+.23*grain-.082;
     glint=wall*(.093+.19*septa)+.09*rim;
   }
   if fan || soft {
     let buds=inside*(.92+phase*.61);
     relief=buds*.22+.52*grain+.24*crowns-.043;
     glint=buds*(.19+tip*.22)+.2*rim*septa;
   }
   if family==7. {
     // On dome corals neighbouring polyps connect in lengthwise
     // channels. A lighter shared ridge encloses the darker mouths.
     relief=wall*(.28+.17*septa-.64*side)-inside*.37+.14*grain;
     glint=wall*(.14+.13*septa)+.021*vein;
   }
   if family==1. {
     let stalk=rim*(.29+.52*side+.43*septa)-.42*inside;
     relief=.49*grain+stalk+.085*vein;
     glint=rim*(.17+.26*tip)+.13*tip*septa;
   }
   if bubble {
     let reflected=pow(max(0.,dot(n,normalize(v+vec3<f32>(-.32,1.3,.44)))),22.);
     relief=.16*grain+.076*rim+.11*inside+.33*grazing-.105;
     glint=.45*reflected+.21*grazing+.07*vein;
   }
   let rimcolor=mix(luster,paint*warmth,.17);
   result+=detail*(rind*relief+glint*rimcolor);
 }
 return max(vec3<f32>(0.),mix(lit,result,fade));
}
