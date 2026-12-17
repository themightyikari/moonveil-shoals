// Wet archaeological materials. Frequencies are cycles per metre relative
// to the artefact's rest pose. All relief is in metres and is filtered
// before it joins the tangent-space derivative in the land pass.
struct SalvageSurface {
 albedo:vec3<f32>,
 lift:f32,
 sheen:f32,
 exponent:f32,
 phosphor:vec3<f32>,
};
fn grain_edge(x:f32, w:f32, aa:f32)->f32 {
 return 1.-smoothstep(max(0.,w-aa),w+aa,abs(x));
}

// Narrow latewood lines bend around knots. The keel's UVs are recovered
// before world placement so a listing hull retains the curve of each plank.
fn historic_oak(q:vec3<f32>, pigment:vec3<f32>, px:f32)->SalvageSurface {
 let fine=1.-smoothstep(.001,.009,px);
 let broad=1.-smoothstep(.012,.092,px);
 let grain=1.-smoothstep(.005,.024,px);
 let warp=noise(q.xy*vec2<f32>(1.8,9.4)+.41*q.z);
 let strake=q.y/.16;
 let band=floor(strake);
 let stock=noise(vec2<f32>(band*6.173,7.71+floor(q.z*.07)));
 let along=q.x*.45+1.72*stock;
 let key=vec2<i32>(i32(floor(along)),i32(band));
 let growth=corner(key+vec2<i32>(19,127));
 let seam=grain_edge(fract(strake+.5)-.5,.021,max(.018,px*3.7))*broad;
 let nail=grain_edge(fract(along+.5)-.5,.003,.003+px*.38)*grain;
 let wood=vec2<f32>(fract(along)-.21-.55*growth,fract(strake)-.5);
 let zone=wood*vec2<f32>(17.3,3.61);
 let d=length(zone);
 let bulge=exp(-.72*d*d)*smoothstep(.31,.65,growth);
 let knot=(1.-smoothstep(.17,.77,d))*smoothstep(.43,.8,growth)*broad;
 let splitWarp=warp+.21*(noise(q.xy*vec2<f32>(4.1,25.9))-.5);
 let path=q.y*38.+.52*(splitWarp-.5)+.88*stock+.98*bulge*zone.y;
 let fibre=noise(vec2<f32>(q.x*2.81+stock*7.,path*2.41));
 let vessels=noise(vec2<f32>(q.x*8.8,path*6.24)+fibre*.53);
 let vein=sin(path*6.283+1.07*fibre);
 let heart=sin(d*13.1+.81*fibre)*bulge;
 let loose=smoothstep(.67,.89,.69*fibre+.33*vessels-.065*vein);
 let scars=grain*loose*smoothstep(.42,.74,.56*warp+.21*stock+.31*growth);
 let dry=stone_noise(vec3<f32>(q.x*2.8,q.y*11.4,q.z*2.7)+fibre*.36);
 let wash=grain_edge(fract(strake+.5)-.5,.061,.042+px*2.61)*broad;
 let bleach=smoothstep(.51,.78,.59*warp+.24*fibre+.31*dry+.13*wash);
 let pulp=vec3<f32>(.286,.115,.041)*(.61+.68*stock+.42*growth);
 let oak=mix(pigment,pulp,.19+.37*bleach);
 var body=oak*(.81+.47*stock+.36*(warp-.5)+.33*(dry-.5));
 body*=1.+grain*(.135*vein+.54*(fibre-.51)+.34*heart)+.5*(vessels-.46)*fine;
 body+=vec3<f32>(.164,.129,.085)*bleach*(.51+.86*vessels);
 body*=1.-.44*scars-.39*knot-.48*seam-.19*wash-.22*nail;
 let high=.0014*fine*(vessels-.5)+grain*(.0028*fibre+.0007*vein+.0003*heart-.0037*scars);
 let lip=.0031*wash+.0058*seam+.0022*nail;
 return SalvageSurface(body,high-lip-.0017*knot,.083+.079*bleach,34.,vec3<f32>(0.));
}

// Chipped carbonate stone. Magnesium-rich seams wander through several
// exposed faces. Smaller dark veins bifurcate around harder inclusions.
fn cut_marble(p:vec3<f32>, pigment:vec3<f32>, px:f32)->SalvageSurface {
 let broad=1.-smoothstep(.04,.28,px);
 let fine=1.-smoothstep(.004,.031,px);
 let mid=1.-smoothstep(.013,.072,px);
 let fold=stone_noise(p*vec3<f32>(.96,1.81,.83));
 let mass=stone_noise(p.zxy*vec3<f32>(1.18,1.87,3.4)+fold*.77);
 let body=stone_noise(p.yzx*vec3<f32>(6.6,3.06,4.78)+mass*.43);
 let salt=stone_noise(p*11.7+body*.33);
 let quartz=stone_noise(p.zxy*53.62+.22*salt);
 let vein=.49*mass+.23*fold+.18*body+.082*salt+.018*quartz;
 let fault=grain_edge(vein-.501,.019,.009+px*.61)*broad;
 let thread=grain_edge(vein-.484,.005,.003+px*.39)*mid;
 let branch=grain_edge(vein-.525+.085*(salt-.51),.004,.005+px*.71)*mid;
 let pits=smoothstep(.63,.81,quartz+.061*salt)*fine;
 let pith=(1.-smoothstep(.013,.148,abs(vein-.52)));
 let warm=smoothstep(.29,.74,.69*mass+.34*body+.12*quartz);
 let limestone=mix(vec3<f32>(.34,.39,.398),vec3<f32>(.75,.56,.364),warm);
 let wet=mix(pigment,limestone,.26);
 let patina=smoothstep(.37,.74,fold+.25*mass);
 let detail=.43*(body-.5)+.24*(salt-.5)+.51*(quartz-.5)*fine;
 var skin=wet*(1.+detail-.22*pith-.27*fault-.31*branch-.34*pits);
 skin+=vec3<f32>(.28,.24,.21)*thread*(.43+.84*body);
 let emboss=(.013*body+.004*salt)*broad+.003*fine*quartz-.007*fault-.002*branch-.004*pits;
 return SalvageSurface(skin,emboss,.094+.09*patina,38.,vec3<f32>(0.));
}

fn wet_bronze(p:vec3<f32>, pigment:vec3<f32>, style:f32, up:f32, px:f32)->SalvageSurface {
 let copper=style==31. || style==20.;
 let wash=stone_noise(p*vec3<f32>(5.3,1.62,4.3));
 let drain=stone_noise(p*vec3<f32>(31.,4.32,24.)+.37*wash);
 let stain=stone_noise(p.yzx*8.1+.37*wash);
 let grit=stone_noise(p.zxy*73.+.35*stain);
 let near=1.-smoothstep(.004,.043,px);
 let stainLine=.43*stain+.41*wash+.15*drain+.12*grit-.05*up;
 let metal=smoothstep(.49,.66,stainLine);
 let salt=grain_edge(stainLine-.571,.022,.013+px*.91)*near;
 let oxide=select(vec3<f32>(.222,.066,.018),vec3<f32>(.028,.269,.213),copper);
 let rim=select(vec3<f32>(.42,.193,.031),vec3<f32>(.23,.54,.42),copper);
 var ink=mix(pigment*(.86+.32*grit),oxide*(.38+.66*stain+.49*drain),metal);
 ink=mix(ink,rim,.38*salt);
 return SalvageSurface(ink,near*(.0037*metal+.0013*grit+.0018*salt),mix(.48,.092,metal),57.-31.*metal,vec3<f32>(0.));
}

// Layered, ragged colonies accumulate in sheltered pockets. The boundary
// forms a pale accretion lip around older, deeper colored algae. The
// patches are continuous across UV islands and shared masonry corners.
fn submerged_garden(input:SalvageSurface,q:vec3<f32>,hard:f32,up:f32,depth:f32,px:f32)->SalvageSurface{
 let far=1.-smoothstep(.051,.204,px);
 let medium=1.-smoothstep(.013,.067,px);
 let close=1.-smoothstep(.003,.017,px);
 let water=1.-smoothstep(9.,46.,depth);
 let pool=stone_noise(q*vec3<f32>(1.19,1.47,1.05));
 let fold=stone_noise(q.zxy*3.07+vec3<f32>(.41,-.37,.48)*pool);
 let spores=stone_noise(q*9.17+.51*fold);
 let tube=stone_noise(q.yzx*27.11+.44*spores);
 let rosette=stone_noise(q*63.74+vec3<f32>(.62,.37,.26)*tube);
 let pock=stone_noise(q.zxy*137.64+.46*rosette);
 let light=clamp(.53+.5*up,0.,1.);
 let bent=.52*pool+.24*fold+.19*spores+.106*tube+.041*rosette;
 let heat=g.biomes.w;
 let key=bent+.061*light+.028*water-.035*heat;
 let fleece=smoothstep(.638,.721,key);
 let outline=grain_edge(key-.674,.013,.006+.28*px);
 let membranes=grain_edge(key-.701,.009,.008+.42*px);
 let red=smoothstep(.54,.71,.48*fold+.27*spores+.31*tube+.13*heat-.095*light);
 let green=mix(vec3<f32>(.031,.055,.016),vec3<f32>(.172,.296,.046),light*.51+.49*tube);
 let ochre=mix(vec3<f32>(.151,.041,.025),vec3<f32>(.46,.081,.013),.79*tube+.21*red);
 let crust=mix(vec3<f32>(.083,.03,.068),vec3<f32>(.332,.071,.117),spores);
 let ink=mix(mix(crust,green,water),ochre,red);
 let tipColor=mix(vec3<f32>(.341,.151,.226),vec3<f32>(.389,.502,.166),water);
 // Exposed carbonate rims of filter feeders, with a depressed center.
 let bud=smoothstep(.55,.77,.52*tube+.49*rosette+.13*pock)*medium;
 let rim=grain_edge(rosette-.686,.047,.026+px*2.1)*smoothstep(.48,.66,tube)*medium;
 let old=smoothstep(.23,.68,.57*fold+.41*light+.09*spores);
 let calcify=smoothstep(.39,.72,.61*spores+.31*pool+.12*old);
 let cover=(fleece+.163*outline)*hard;
 var colony=ink*(.68+.39*spores+.31*tube+.58*(rosette-.5)*medium+.61*(pock-.5)*close);
 colony+=tipColor*(outline*.41+membranes*.27)*far;
 colony=mix(colony,vec3<f32>(.57,.505,.321),calcify*rim*.87);
 colony*=1.-.54*bud*calcify;
 let shadeLip=smoothstep(.612,.673,key)*(1.-fleece);
 var s=input;
 s.albedo=mix(s.albedo*(1.-.36*shadeLip*hard*far),colony,clamp(cover,0.,1.));
 s.lift+=hard*far*(fleece*(.0062+.0032*tube+.0038*medium*rosette+.0021*close*pock+.0031*rim)-.0022*shadeLip+.0021*outline);
 s.sheen*=1.-.58*cover;
 let lit=calcify*cover*rim*(.38+.54*spores);
 s.phosphor=mix(vec3<f32>(.026,.58,.46),vec3<f32>(.41,.146,.62),red)*lit;
 return s;
}

// Irregular crustose growth along fractures. Reusing the host stone's
// low-frequency fields keeps growth attached through changes in lighting.
fn coastal_film(p:vec3<f32>,rock:vec3<f32>, q:vec4<f32>, grit:f32, up:f32, px:f32, strength:f32)->vec4<f32> {
 let near=1.-smoothstep(.026,.105,px);
 let raw=clamp(strength*near,0.,1.);
 if raw<.001 {return vec4<f32>(rock,0.);}
 let fine=1.-smoothstep(.003,.022,px);
 let high=smoothstep(-.44,1.55,p.y);
 let shallow=smoothstep(-32.,-6.,p.y);
 let stem=stone_noise(p.zxy*vec3<f32>(5.01,5.82,8.15)+q.z*.73);
 let veins=stone_noise(p*vec3<f32>(20.21,27.43,19.88)+q.w*.51+.62*stem);
 let f=.34*q.x+.25*q.y+.18*q.z+.21*stem+.09*veins+.055*q.w;
 let age=f+.037*up+.028*g.biomes.z-.066*g.biomes.w;
 let shell=smoothstep(.615,.673,age);
 let frill=grain_edge(age-.648,.016,.007+.31*px);
 let cluster=grain_edge(age-.701,.013,.008+.47*px);
 let border=grain_edge(age-.619,.021,.017+.61*px);
 let maroon=vec3<f32>(.25,.053,.137)+vec3<f32>(.071,.021,.099)*g.biomes.x;
 let purple=mix(maroon,vec3<f32>(.415,.064,.029),g.biomes.w);
 let brown=mix(vec3<f32>(.078,.061,.034),vec3<f32>(.298,.197,.077),q.z);
 let green=mix(vec3<f32>(.037,.155,.083),vec3<f32>(.209,.338,.043),veins);
 let shield=mix(brown,green,smoothstep(.33,.63,.72*q.y+.31*q.w));
 let exposed=mix(vec3<f32>(.558,.401,.112),vec3<f32>(.267,.403,.228),q.x);
 let bloom=mix(mix(purple,shield,shallow*(1.-g.biomes.w)),exposed,high);
 let thick=clamp(raw*(.74*shell+.18*frill),0.,.9);
 let shine=mix(vec3<f32>(.47,.29,.341),vec3<f32>(.44,.496,.199),shallow);
 let edge=shine*(.084*frill+.077*cluster*fine);
 let pile=bloom*(.67+.49*veins+.46*(q.w-.5)+.61*(grit-.5)*fine);
 let skin=mix(rock,pile+edge,thick)*(1.-.054*raw*border);
 let z=raw*(shell*(.0047+.0032*veins+.0021*fine*grit)+.0023*frill-.0028*border);
 return vec4<f32>(skin,z);
}

// Finished building stock is independent of the erosion and marine growth on wrecks.
// Work from the cut face UVs so a post, rafter or moving door keeps its grain.
struct BuildingFinish {
 albedo:vec3<f32>,
 detail:vec3<f32>,
 lift:f32,
 sheen:f32,
 exponent:f32,
};

fn joinery_slope(bump:vec2<f32>,dx:vec3<f32>,dy:vec3<f32>,du:vec2<f32>,dv:vec2<f32>,n:vec3<f32>)->vec3<f32>{
 let sense=sign(du.x*dv.y-du.y*dv.x);
 let t=dx*dv.y-dy*du.y;
 let b=dy*du.x-dx*dv.x;
 let tilt=sense*(t*(bump.x*inverseSqrt(max(dot(t,t),1.e-18))) - b*(bump.y*inverseSqrt(max(dot(b,b),1.e-18))));
 return tilt-n*dot(tilt,n);
}

fn building_finish(tag:f32,p:vec3<f32>,q:vec3<f32>,n:vec3<f32>,base:vec3<f32>,axes:vec3<f32>,px:f32,stockPixel:f32,
                   dx:vec3<f32>,dy:vec3<f32>,du:vec2<f32>,dv:vec2<f32>,rain:f32)->BuildingFinish {
 let groupID=round(tag);
 let variant=tag-groupID>.125;
 let fine=1.-smoothstep(.003,.029,px);
 let mid=1.-smoothstep(.019,.105,px);
 let exposed=smoothstep(.14,.86,n.y);
 let splash=1.-smoothstep(-.19,.38,p.y+.061*stone_noise(p*5.7));
 let wet=clamp(splash+.64*rain*exposed,0.,1.);
 let dryColor=base*(1.-.216*wet);
 if groupID==34. {
    var uv=q.xy;
    var scale=1.;
    var layer=49;
    if !variant {
       layer=48;
       scale=.477;
       uv=q.xy*scale;
    }
    let u=du*scale;
    let v=dv*scale;
    var color=textureSampleGrad(strataMaps,strataWrap,uv,layer*2,u,v).rgb;
    var norm=textureSampleGrad(strataMaps,strataWrap,uv,layer*2+1,u,v).xy*2.-1.;
    // Avoid drawing a second set of plank joints across real boards. The
    // atlas has twelve planks. Crossfade across each baked bevel using grain
    // from inside the same board. Both reads keep the original gradients.
    if !variant {
       let edge=abs(fract(uv.y*12.+.5)-.5);
       let replace=1.-smoothstep(.036,.128,edge);
       let alternate=uv+vec2<f32>(.217,.041667);
       let grain=textureSampleGrad(strataMaps,strataWrap,alternate,96,u,v).rgb;
       let slope=textureSampleGrad(strataMaps,strataWrap,alternate,97,u,v).xy*2.-1.;
       color=mix(color,grain,replace);
       norm=mix(norm,slope,replace);
    }
    let reference=select(vec3<f32>(.247,.1765,.137),vec3<f32>(.447,.318,.259),variant);
    let texel=clamp(color/reference,vec3<f32>(.51),vec3<f32>(1.68));
    let luma=dot(texel,vec3<f32>(.29,.58,.13));
    let clear=1.-smoothstep(.023,.092,max(px,stockPixel));
    let clean=mix(vec3<f32>(luma),texel,.46);
    let tint=select(1.04,.89,variant);
    let tone=mix(vec3<f32>(1.),clean*clean,.71*mid);
    let stain=stone_noise(p*.59+vec3<f32>(.46,.15,.82));
    let high=joinery_slope(norm,dx,dy,du,dv,n)*(.84*clear);
    let lift=(luma-1.)*.0011*fine;
    let albedo=dryColor*tone*tint*(.93+.152*stain);
    return BuildingFinish(albedo,high,lift,.088+.13*wet+.036*clamp(luma-.72,0.,.72),39.);
 }
 if groupID==35. {
    // Woven panels and bound reeds use the long axis from the physical strip.
    let clear=1.-smoothstep(.002,.018,max(px,stockPixel));
    let bend=noise(q.xy*vec2<f32>(2.1,5.1));
    let cord=noise(q.xy*vec2<f32>(5.8,152.)+vec2<f32>(0.,bend*2.));
    let weft=noise(q.yx*vec2<f32>(7.2,122.)+bend);
    let reed=select(.43*cord+.57*weft,cord,variant);
    let body=(reed-.5)*clear;
    let fibre=noise(q.xy*vec2<f32>(3.51,25.7)+.415*bend);
    let value=1.+.31*body+.22*(fibre-.51)*mid+.13*(bend-.48);
    return BuildingFinish(dryColor*value,vec3<f32>(0.),.0016*body+.0018*mid*(fibre-.5),.047+.06*wet,21.);
 }
 if groupID==36. || groupID==39. {
    let lime=groupID==39.;
    let rate=select(select(.53,1.73,variant),1.37,lime);
    // Reuse the CC0 rock grain without superimposing masonry joints. Stone
    // courses and mortar are real geometry. Plaster carries finer aggregate.
    let layer=select(8,0,lime);
    let scanData=sampleCliff(layer,p*rate,axes,dx*rate,dy*rate);
    let roughness=clamp(dot(scanData.pigment,vec3<f32>(.27,.61,.12)) / select(.204,.190,lime),.37,2.);
    let tooth=scanData.slope-n*dot(scanData.slope,n);
    let strength=select(select(.87,.52,variant),.34,lime);
    let wear=stone_noise(p*vec3<f32>(2.61,.974,2.53));
    let sporadic=stone_noise(p.zxy*12.05+.27*wear);
    let dust=stone_noise(p*63.9+.38*sporadic);
    let pits=(dust-.5)*fine;
    let modulation=1.+.72*strength*(roughness-1.)+.18*(wear-.51)+.19*(sporadic-.52)*mid+.36*pits;
    let pigment=dryColor*modulation;
    var finish=BuildingFinish(pigment,tooth*strength*mid,.0018*mid*(sporadic-.5)+.0012*pits,.055+.117*wet,27.);
    if !lime && !variant && base.x>.46 && base.y>.34 {
       let vein=cut_marble(p,pigment,px);
       finish.albedo=mix(pigment,vein.albedo,.58);
       finish.lift+=vein.lift*.46;
    }
    return finish;
 }
 // Forged fittings show small variations in polish. Keep their base patina.
 let grain=stone_noise(p*vec3<f32>(34.,122.,18.));
 let forge=stone_noise(p.zxy*5.3+.21*grain);
 let scuff=(grain-.5)*fine;
 let gold=groupID==38.;
 let rubbed=dryColor*(.86+.33*forge+.34*scuff);
 return BuildingFinish(rubbed,vec3<f32>(0.),.00064*scuff,select(.31,.43,gold)+.09*wet,select(48.,75.,gold));
}

fn salvage_finish(style:f32, p:vec3<f32>,rest:vec3<f32>,n:vec3<f32>,base:vec3<f32>,depth:f32,px:f32,stockPixel:f32)->SalvageSurface {
 var s=SalvageSurface(base,0.,.11,38.,vec3<f32>(0.));
 let fibre=1.-smoothstep(.002,.019,max(px,stockPixel));
 var cover=.8;
 if style==21.{
   s=historic_oak(rest,base,max(px,stockPixel));
   let filtered=smoothstep(.037,.109,stockPixel);
   s.albedo=mix(s.albedo,base*.93+vec3<f32>(.054,.032,.014),filtered);
   s.lift*=1.-filtered;
   cover=.73;
 }else if style==25.{
   let phase=dot(rest,vec3<f32>(171.,229.,-137.));
   let weft=cos(phase+.36*sin(phase*2.));
   s.albedo*=.83+.32*weft*fibre;
   s.lift=.0021*weft*fibre;
   cover=.41;
 }else if style==22.{
   s=cut_marble(p,base,px);
   cover=.91;
 }else if style==18.||style==20.||style==27.||style==28.||style==31.{
   s=wet_bronze(p,base,style,n.y,px);
   cover=select(.79,.34,style==31.);
 }else if style==26.{
   let warp=dot(rest,vec3<f32>(181.,12.,137.));
   let weft=dot(rest,vec3<f32>(8.,197.,-9.));
   let threads=cos(warp)*sin(weft);
   let stained=stone_noise(rest*vec3<f32>(5.,1.32,4.2));
   s.albedo*=.83+.16*fibre*threads+.39*(stained-.43);
   s.lift=.00069*threads*fibre;
   cover=.38;
 }else if style==19.||style==23.||style==32.{
   s.sheen=.73;s.exponent=72.;
   return s;
 }else if style==30.{
   let ivory=stone_noise(p*vec3<f32>(9.,17.,14.));
   let porous=stone_noise(p*52.1+.43*ivory);
   s.albedo*=.84+.29*ivory+.32*(porous-.5)*fibre;
   s.lift=.0019*ivory+.0012*fibre*porous;
   cover=.24;
 }else{
   return s;
 }
 return submerged_garden(s,select(p,rest,style==26.),cover,n.y,depth,px);
}
