// Pigment, tissue and skeletal relief use the unswayed colony position.
// The spatial frequency is in world metres. Derivative-based fades retain
// the broad pigment mottlees after the septa and individual cups disappear.
fn coral_skin(i:Surface,lit:vec3<f32>,n:vec3<f32>,v:vec3<f32>,footprint:f32)->vec3<f32>{
 let fade=1.-smoothstep(.023,.083,footprint);
 if fade<.001 {return lit;}
 let family=round(max(0.,i.info.x-9.)*256.);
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
