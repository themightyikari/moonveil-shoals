// All coordinates refer to undeformed body parts. Derivatives measure a
// pixel in the same coordinates, so the pores fade before they shimmer.
struct ShellFinish { paint:vec3<f32>, height:f32, gloss:f32 };
struct FishFinish { paint:vec3<f32>, relief:vec2<f32> };

fn hide_noise(q:vec2<f32>,foot:f32)->vec4<f32>{
    let lod=clamp(log2(max(1.,foot*255.)),0.,7.);
    return textureSampleLevel(noise_tex,samp_repeat,q,lod);
}
// Cross-fade neighboring slices in rest space so the grain wraps
// continuously over steep shoulders and the sides of a domed shell.
fn hide_volume(p:vec3<f32>,px:f32)->vec4<f32>{
    let layer=p.y*9.4;
    let d=fract(layer);
    let stride=vec2<f32>(.33873,.73689);
    let q=p.xz+floor(layer)*stride;
    return mix(hide_noise(q,px),hide_noise(q+stride,px),d*d*(3.-2.*d));
}
fn hide_hash(cell:vec2<f32>)->vec3<f32>{
    var h=fract(cell.xyx*vec3<f32>(.1031,.0973,.1099));
    h+=dot(h,h.yzx+33.33);
    return fract((h.xxy+h.yzz)*h.zyx);
}
// Nearest centre, distance to its neighbour, and a stable pigment sample.
// Two independently varying axes prevent regular rows down the flipper.
fn tessera(q:vec2<f32>)->vec4<f32>{
    let grid=floor(q);
    let xy=fract(q);
    var least=4.;
    var next=4.;
    var stamp=vec3<f32>(0.);
    for(var j=0;j<9;j++){
        let cell=vec2<f32>(f32(j%3),f32(j/3))-1.;
        let h=hide_hash(grid+cell);
        let d=xy-cell-.19-h.xy*.62;
        let d2=dot(d,d);
        next=min(next,max(least,d2));
        if d2<least {least=d2;stamp=vec3<f32>(d,h.z);}
    }
    return vec4<f32>(stamp.xy,sqrt(next)-sqrt(least),stamp.z);
}
fn shell_normal(n:vec3<f32>,dx:vec3<f32>,dy:vec3<f32>,rise:vec2<f32>,px:f32)->vec3<f32>{
    // Recover the local-to-world scale without shrinking the relief on a
    // larger turtle. Use the deformed surface tangents for moving limbs.
    let ax=cross(dy,n);
    let ay=cross(n,dx);
    let det=dot(dx,ax);
    let area=cross(dx,dy);
    let inv=det/max(det*det+.098*dot(area,area),1.e-19);
    let unit=max(length(dx),length(dy))/max(px,1.e-6);
    let grad=(ax*rise.x+ay*rise.y)*unit*inv;
    return normalize(n-grad*inverseSqrt(1.1+5.3*dot(grad,grad)));
}

// Relief measured in fractions of the animal's length. Stay in bind space
// so fur and scars turn with the head, even when the jaw is open.
fn visitor_relief(i:VOut,px:f32)->f32{
    let m=round(i.uv.x);
    if px>.014 || (m!=0. && m!=1. && m!=8. && m!=9. && m!=10.) {return 0.;}
    let k=round(i.part-16.);
    let p=i.aux;
    let side=vec2<f32>(p.x,p.y+.54*abs(p.z));
    let seed=i.identity.x;
    let detail=1.-smoothstep(.0017,.014,px);
    let pore=hide_noise(side*vec2<f32>(4.7,7.9)+seed,px*7.9);
    if k<2. {
        let damp=select(.00083,.00042,k==1.);
        let coat=side+vec2<f32>(.007*pore.x,.024*cos(p.x*7.9)+.003*pore.z);
        let shafts=hide_noise(coat*vec2<f32>(3.9,23.)+seed,px*23.);
        return damp*detail*(shafts.b-.5+.52*(pore.r-.5));
    }
    if k==2. {
        let keel=sin(534.*(p.y-.08*p.x)+1.7*pore.g);
        return .00019*detail*(.53*keel+pore.b-.5);
    }
    if k==3. {
        let cell=tessera(vec2<f32>(p.x+.47*abs(p.z),p.y+.76*abs(p.z))*29.1+
                         .18*hide_noise(vec2<f32>(p.x+.47*abs(p.z),p.y+.76*abs(p.z))*vec2<f32>(5.3,7.9)+seed*.41,px*8.3).rb+seed);
        let crest=1.-smoothstep(.03,.235,length(cell.xy));
        let moat=1.-smoothstep(.022,.14,cell.z);
        return .00193*detail*(crest-.48*moat);
    }
    let wrinkle=sin(209.*p.x+2.3*sin(p.z*67.+pore.b)+pore.r*.86);
    return detail*(.00067*wrinkle+.00046*(pore.g-.5));
}

fn chelonian(i:VOut,px:f32)->ShellFinish{
    let kind=round(i.part-16.);
    let hawk=kind==6.;
    let leather=kind==7.;
    let m=round(i.uv.x);
    let p=i.aux;
    let tag=i.identity.x;
    let side=abs(p.z);
    let seed=vec2<f32>(tag,tag*.681);
    let anchor=p.xyz+vec3<f32>(seed.x,.6*tag,seed.y);
    let hue=hide_volume(anchor*1.49,px*1.49);
    let stain=hide_volume(anchor*5.72,px*5.72);
    let pore=hide_volume(anchor*15.08,px*15.08);
    let grit=pore.b-.5;
    let warp=stain.r-.5;
    let grown=1.-smoothstep(.012,.04,px);
    let micro=1.-smoothstep(.0015,.007,px);
    let ivory=vec3<f32>(.82,.733,.468);
    let umber=select(vec3<f32>(.052,.071,.023),vec3<f32>(.051,.015,.006),hawk);
    let honey=select(vec3<f32>(.47,.415,.119),vec3<f32>(.95,.445,.087),hawk);
    let tint=mix(umber,honey,.19+.43*hue.r);
    var paint=tint;
    var h=0.;
    var sheen=.17;
    if leather {
        // Follow the seven longitudinal keels of the actual mesh.
        let ink=vec3<f32>(.023,.037,.061);
        let specks=smoothstep(.612,.741,pore.g+.29*(stain.g-.5)+.25*(hue.b-.5));
        paint=ink*(.72+.84*hue.g+.38*grit)+vec3<f32>(.32,.41,.49)*specks*(.55+.45*grown);
        if m==15. {
            let ridge=pow(abs(cos(10.5*p.z/.208)),14.);
            paint+=vec3<f32>(.067,.085,.114)*ridge;
            h=.0024*ridge;
            let streak=hide_noise(vec2<f32>(p.x,p.z)*vec2<f32>(1.7,7.8)+seed,px*7.8);
            let freckles=smoothstep(.56,.76,streak.r+.14*warp);
            paint+=vec3<f32>(.085,.13,.17)*freckles*grown;
            h+=.0007*(streak.b-.5)*micro;
        }
        return ShellFinish(paint,h+grit*.00078*micro,.31);
    }
    if m==15. || m==16. {
        // Derive a normalized elliptical map from the same shell widths
        // used in rig.rs. Five vertebrals share staggered joints with the
        // four costals on each side and a rim of small marginal scutes.
        let u=(p.x+.0575)/.3325;
        let z=side/select(.255,.224,hawk);
        let angle=atan2(z,u+.00001);
        let w=z/(.962+.038*cos(angle));
        let radial=length(vec2<f32>(u,w));
        let ring=radial+.014*warp;
        let lane=sqrt(max(.038,.785-u*u));
        let bend=sin(3.4*u)*.019;
        let s=(u+.003*warp)/.89;
        let body=clamp(.5*s+.5,0.,.99999);
        let a=body*5.;
        let b=body*4.;
        let mid=fract(a)-.5;
        let flank=fract(b)-.5;
        let boundary=.399-.129*abs(2.*mid)+bend+.021*warp;
        let across=w/lane;
        let center=across<boundary;
        let width=max(.061,lane*boundary);
        var d=vec2<f32>(mid*2.,w/width);
        var col=floor(a);
        var rim=min((.5-abs(mid))*.118,width-w);
        if !center {
            let splay=(across-boundary)/max(.14,1.-boundary);
            d=vec2<f32>(flank*2.,2.*splay-1.);
            rim=min((.5-abs(flank))*.148,w-width);
            col=floor(b)+5.;
        }
        rim=min(rim,(.885-ring)*.255);
        let border=ring>=.885 || m==16.;
        if border {
            let segment=angle*(11./PI)+.032*warp;
            d=vec2<f32>((fract(segment)-.5)*2.,(ring-.944)*16.);
            rim=min((.5-abs(fract(segment)-.5))*.083,abs(ring-.885)*.255);
            col=10.+floor(segment);
        }
        let id=hide_hash(vec2<f32>(col+tag*2.,tag*11.));
        let seam=1.-smoothstep(.0003,.0029+px*.51,abs(rim));
        let bevel=1.-smoothstep(.001,.008+px*.47,abs(rim));
        // Pigment fans spread out from the previous growth centre. Dark
        // bands break up and interleave with translucent horn near the lip.
        d+=vec2<f32>(.51,.0)+.54*(id.xy-.5)+.147*(stain.gb-.5);
        let r=length(d);
        let theta=atan2(d.y,d.x+.00001);
        let veins=hide_noise(vec2<f32>(cos(theta),sin(theta))*.69+seed+.31*d+.22*(stain.gb-.5)+id.yz,
                             px*12./max(.21,r));
        let striae=smoothstep(.21,.85,veins.r+.24*veins.b+.17*warp-.13);
        let clouds=hide_volume(anchor*2.41+.084*(stain.xyz-.5),px*2.41);
        let amber=smoothstep(.221,.794,.19*striae+.36*stain.g+.19*hue.r+.26*clouds.b+.21*(id.z-.5));
        let age=.5+.5*sin(37.*r+7.7*warp+4.7*veins.g);
        let marrow=mix(tint,honey,.15+.55*amber);
        paint=mix(umber,marrow,.11+.89*amber);
        paint*=.88+.19*id.x+.145*micro*(age-.5)+.57*micro*grit+.31*(stain.b-.5);
        let marks=smoothstep(.42,.67,clouds.g+.25*warp+.24*grit);
        paint=mix(paint,umber,.48*marks);
        paint+=honey*max(0.,stain.r-.51)*.53;
        paint+=ivory*micro*.13*smoothstep(.64,.79,pore.g);
        paint=mix(paint,ivory,.055+.21*bevel+.073*smoothstep(.83,1.21,r));
        if border {paint=mix(paint,ivory,.09+.18*striae+.09*stain.b);}
        paint=mix(paint,umber*.44,seam*.89*grown);
        let ridge=pow(age,5.)*micro;
        let rays=smoothstep(.54,.81,striae*(.72+.49*stain.r))*micro;
        paint*=1.+.17*rays-.25*ridge;
        paint+=honey*.078*rays*(1.-seam);
        h=grown*(.0035*bevel-.0051*seam+.0016*amber)+micro*(grit*.00035+age*.00041)-.00077*ridge+.00042*rays;
        sheen=.17+.18*amber-.095*seam*grown;
    }else if m==0. || m==9. {
        let flipper=m==9.;
        let snout=smoothstep(.375,.5,p.x);
        let face=vec2<f32>(p.x+.43*p.y,p.y+.79*side);
        let fin=vec2<f32>(p.x-.46*side+.17*p.y,side+.38*p.y);
        let uv=select(face*vec2<f32>(48.,55.),fin*vec2<f32>(26.,31.),flipper);
        let cell=tessera(uv+seed*7.+.088*(stain.rg-.5));
        let scale=smoothstep(.013,.089,cell.z+.038*grit);
        let upper=mix(umber,tint,.072+.67*cell.w);
        let lower=mix(ivory,honey,.39*stain.g)*(.51+.58*stain.g);
        let ventral=1.-smoothstep(-.037,.014,p.y);
        let thickness=select(1.-.46*ventral,1.,flipper);
        let edge=select(1.-smoothstep(.005,.017,px),1.-smoothstep(.01,.023,px),flipper);
        paint=mix(tint,mix(lower,upper,scale*thickness),edge);
        let brow=length((vec2<f32>(p.x,p.y)-vec2<f32>(.442,.042))*vec2<f32>(.76,1.));
        if !flipper {paint*=.64+.36*smoothstep(.013,.022,brow);}
        paint+=ivory*(.021+.036*snout);
        paint*=.71+.53*stain.g+.47*micro*grit;
        h=edge*scale*(.00075+.00067*cell.w)+micro*.00032*grit;
        sheen=.139+.081*scale;
    }else if m==1. {
        let u=5.9*(p.x+.0575);
        let furrow=min(side,abs(fract(u*1.61+side*.63)-.5)/9.5);
        let line=(1.-smoothstep(.0,.003+px*.75,furrow))*grown;
        paint=ivory*(.71+.28*hue.b+.17*warp-.31*line);
        h=-.0018*line;
    }else if m==19. {
        let grain=sin((p.x+.35*p.y)*1031.+3.2*warp);
        paint=mix(ivory,umber,.22+.53*smoothstep(.441,.512,p.x)+.14*warp);
        paint*=1.+.145*micro*grain;
        sheen=.32;
    }
    return ShellFinish(paint,h,sheen);
}

// Pigment and microrelief for Cove fish. The two atlas halves have
// opposite orientations. Body coordinates run nose to tail on both sides.
fn reef_hide(i:VOut,base:vec3<f32>,n:vec3<f32>,v:vec3<f32>,px:f32,fin:bool)->FishFinish{
    let id=S.anatomy.x;
    let seed=i.identity.x;
    let age=i.identity.y;
    let q=i.aux.xy;
    let u=q.x;
    let h=q.y;
    let near=1.-smoothstep(.017,.066,px);
    let fine=1.-smoothstep(.0018,.011,px);
    if near<.001 {return FishFinish(base,vec2<f32>(0.));}
    let offset=vec2<f32>(seed*.634,seed*.811);
    let broad=hide_noise(q*vec2<f32>(1.48,.83)+offset,px*1.48);
    let salt=hide_noise(q*vec2<f32>(5.38,4.24)+offset,px*5.);
    let fleck=hide_noise(q*vec2<f32>(17.5,9.12)+offset,px*17.5);
    let wash=broad.g-.5;
    let tissue=salt.r-.5;
    let grain=fleck.b-.5;
    let light=1.-clamp(dot(n,v),0.,1.);
    let gold=vec3<f32>(.89,.664,.241);
    let ice=vec3<f32>(.46,.814,.896);
    var paint=base;
    var bump=vec2<f32>(0.);
    if fin {
        let supple=id<=7.;
        if supple {
            // The dorsal and caudal rays emerge in a fan. A second set
            // branches off below the distal half of each fin.
            let phase=(u+.023*sin(6.4*h+3.3*u)+.003*tissue)*select(16.,23.,i.part<1.5);
            let primary=1.-smoothstep(.019,.123,abs(fract(phase)-.5));
            let tips=smoothstep(.41,.87,h);
            let fork=1.-smoothstep(.021,.118,abs(fract(phase+.35*tips)-.5));
            let stripe=primary+fork*tips*.54;
            let weight=1.-smoothstep(.006,.018,px);
            let ray=weight*(stripe-.16);
            paint*=.94+.43*ray+.32*tissue;
            paint+=max(0.,ray)*(.084+.118*tips)*mix(base,ice,.31);
            paint+=tips*light*light*mix(ice,gold,broad.r)*.095;
            bump.x=sin(phase*TAU)*.081*weight;
        }else{
            let ray=sin(93.*h+2.6*wash+8.*u);
            paint*=1.+.23*tissue+.19*wash+.063*ray*fine;
            bump=vec2<f32>(tissue,ray)*.03*fine;
        }
    }else if id<8. {
        // One oriented arc per exposed scale, darker at the root and
        // translucent on the trailing edge. Narrowing rows converge at
        // the caudal peduncle. Use a coarser layer for large highlights.
        let body=smoothstep(.12,.31,u)*(1.-smoothstep(.8,.99,u));
        let line=h-.497+.029*sin(u*6.7+.2*wash);
        let rim=exp(-(line*line)*3100.)*body;
        let count=select(S.anatomy.z,79.,id==6.);
        let size=count*px;
        let resolved=1.-smoothstep(.29,.92,size);
        let plate=body*resolved;
        let side=vec2<f32>(u,h+.058*sin(5.4*u)+.003*wash);
        let local=side*count*vec2<f32>(.78,mix(.295,.54,sin(clamp(u,0.,1.)*PI)));
        let r=floor(local.y);
        let along=local.x+.5*(r-floor(r*.5)*2.);
        let rnd=hide_hash(vec2<f32>(floor(along),r)+offset);
        let b=fract(local.y)-.5;
        let a=fract(along)-.839+.98*b*b+.031*(rnd.y-.5);
        let edge=1.-smoothstep(.011,.13+size*.12,abs(a));
        let foil=exp(-42.*(a+.18)*(a+.18));
        let highlight=smoothstep(.54,.95,rnd.x)*foil;
        let strength=select(.77,.44,id==0. || id==6.);
        paint*=1.+.19*wash+.13*tissue+fine*.23*grain
                 +plate*strength*(.19*foil-.39*edge+.27*(rnd.z-.5));
        bump=plate*vec2<f32>(edge*.15-.066*foil,.31*b*foil)+fine*(fleck.rg-.5)*.097;
        let film=vec3<f32>(.47,.73,.91)+vec3<f32>(.18,.18,.09)*cos(vec3<f32>(1.,3.,4.)+light*8.+rnd.z*4.);
        let sheen=plate*highlight*(.024+.19*light+.098*strength);
        paint+=film*sheen+rim*(.042*ice+.07*base);
        // Overlapping translucent posterior margins and small growth rings.
        let closeScale=plate*(1.-smoothstep(.065,.24,size));
        let etching=sin(a*33.+.8*tissue)*closeScale;
        let edgeTint=mix(ice,gold,.15+.57*salt.g);
        paint*=1.+.081*etching-.12*closeScale*edge;
        paint+=edgeTint*closeScale*foil*(.031+.118*light);
        bump.x+=.036*etching;
        // Reuse the gill cover curve from the species' breathing mesh.
        let ys=cos(h*PI);
        let lip=u-S.anatomy.y+.055*(ys-.05)*(ys-.05);
        let cheek=fine*smoothstep(-.86,-.57,ys)*(1.-smoothstep(.42,.67,ys));
        let rimLip=exp(-16400.*(lip+.011)*(lip+.011))*cheek;
        paint+=rimLip*edgeTint*(.068+.14*light);
        bump.x+=.09*rimLip;
        if id==0. {
            let pin=exp(-90.*line*line)*body;
            paint+=pin*(.19+.27*light)*mix(ice,vec3<f32>(.51,.88,.49),broad.r);
            if i.tint.w < -1.5 {paint*=.9+.23*salt.r;}
            if i.tint.w<-.5 && i.tint.w> -1.5 {
                let row=h-.603-.031*sin(u*8.);
                let lamp=fract(u*9.)-.5;
                let halo=exp(-31.*(lamp*lamp+row*row*29.))*body;
                paint+=vec3<f32>(.05,.89,1.09)*halo;
            }
        }else if id==1. {
            let amber=exp(-37.*(h-.32)*(h-.32))*body;
            paint=mix(paint,gold,.13*amber*(1.+tissue));
            paint+=.035*rim*gold;
        }else if id==2. {
            let band=smoothstep(.35,.86,base.g);
            paint=mix(paint,paint*vec3<f32>(1.16,.81,.66),.53*(1.-band));
            paint+=ice*.11*band*(.32+light+plate*foil);
        }else if id==3. {
            let blue=smoothstep(.015,.24,base.b-base.r);
            paint+=vec3<f32>(.007,.12,.26)*blue*(.29+light+.37*wash);
        }else if id==4. {
            let canary=exp(-11.*(h-.36)*(h-.36));
            paint*=mix(vec3<f32>(1.16,.86,.69),vec3<f32>(1.08,1.1,.74),canary);
            paint+=vec3<f32>(.14,.111,.017)*rim;
        }else if id==5. {
            let dark=1.-smoothstep(.018,.16,base.x);
            paint+=dark*(.011+.055*light)*vec3<f32>(.26,.51,.94);
            paint+=.067*ice*plate*foil;
        }else if id==6. {
            let dorsal=(1.-smoothstep(.28,.53,h))*body;
            let hook=.5+.5*cos(65.*u+6.3*line+2.*wash);
            paint*=1.-dorsal*.22*hook;
            paint+=.092*mix(ice,vec3<f32>(.14,.48,.37),dorsal)*rim;
        }else{
            let bloom=tessera(side*vec2<f32>(19.,13.)+offset+.26*(broad.gb-.5));
            let spot=1.-smoothstep(.048,.158+px*4.,length(bloom.xy));
            let iris=smoothstep(.19,.67,bloom.w)*spot*body;
            let cheek=exp(-102.*(u-.16)*(u-.16));
            paint=mix(paint,vec3<f32>(.037,.33,.54),iris*.71);
            paint+=.11*gold*cheek*smoothstep(.61,.81,salt.g);
        }
    }else if id==8. || id==12. {
        let denticle=q*vec2<f32>(137.,94.);
        let ridge=sin(6.28*denticle.y+.96*salt.r)*(.3+.7*smoothstep(.0,.17,u));
        let cusp=.5+.5*cos(6.28*denticle.x+.83*ridge);
        let teeth=(1.-smoothstep(.001,.0048,px))*smoothstep(.07,.15,u);
        paint*=1.+.19*wash+.23*tissue+.14*grain*fine+.094*ridge*cusp*teeth;
        bump=teeth*vec2<f32>(.034*cusp,.059*ridge);
        // Small pores cluster at the end of the nose. Giants have fewer,
        // wider pale rake marks behind the shoulder.
        let nose=(1.-smoothstep(.022,.084,u))*smoothstep(.19,.43,h);
        let pores=smoothstep(.631,.76,salt.b+.16*grain);
        paint*=1.-.37*nose*pores;
        let pits=tessera(q*vec2<f32>(124.,46.)+offset);
        let radius=length(pits.xy);
        let snout=nose*fine*smoothstep(.49,.91,pits.w);
        paint*=1.-.58*snout*(1.-smoothstep(.074,.217,radius));
        paint+=ice*.083*snout*(1.-smoothstep(.02,.088,abs(radius-.25)));
        bump+=pits.xy*snout*max(0.,.42-radius);
        let mark=(h-.35+.77*(u-.42)+.24*seed-.18+.004*wash);
        let slash=exp(-mark*mark*1421.-170.*(u-.43)*(u-.43));
        paint+=ice*slash*pow(.5+.5*cos(mark*523.),8.)*age*select(.095,.22,id==12.)*fine;
    }else if id==10. {
        let cut=abs(.53-h-.11*sin(3.2*u)+.006*tissue);
        let pore=smoothstep(.59,.77,fleck.g+.24*tissue);
        let grainy=1.-smoothstep(.0037,.014,px);
        paint*=1.+.19*wash+.24*tissue+.28*grain*grainy;
        paint+=ice*(.021*exp(-28.*cut)+.083*pore*grainy);
        bump=.164*grainy*(fleck.rg-.5);
        let rosette=tessera(q*vec2<f32>(18.,13.)+offset+.19*broad.gb);
        let wing=grainy*smoothstep(.53,.86,rosette.w);
        let d=length(rosette.xy);
        paint+=ice*wing*(.15*(1.-smoothstep(.057,.21,d))+.09*(1.-smoothstep(.0,.064,abs(d-.23))));
    }else{
        let gloss=1.-smoothstep(.001,.012,px);
        let fold=sin(h*242.+9.*u+3.4*wash+.5*tissue);
        let flank=exp(-63.*(h-.51)*(h-.51));
        let flecked=smoothstep(.61,.751,salt.b+.14*wash);
        let along=exp(-21.*(u-.45)*(u-.45))*flank;
        paint*=1.+.18*wash+.14*tissue+.22*grain*fine;
        bump=gloss*vec2<f32>(tissue*.081,fold*.047);
        if id==9. {
            let throat=smoothstep(.56,.77,h)*(1.-smoothstep(.18,.57,u));
            paint*=1.-.184*throat*gloss*(.5+.5*fold);
            let pleat=cos(h*242.+9.*u+3.4*wash+.5*tissue);
            bump.y+=.166*pleat*throat*gloss;
            paint+=ice*.051*throat*gloss*max(0.,pleat);
            let patchy=smoothstep(.51,.74,broad.g+.24*tissue+.12*grain);
            paint+=vec3<f32>(.063,.092,.128)*patchy;
        }else{
            // Pods and solitary orcas use independent atlas materials.
            let dolphin=S.mat.y<.38;
            let weathered=select(.036,.119,dolphin);
            paint+=ice*flecked*along*age*weathered;
            let shadow=exp(-216.*(h-.61-.052*sin(u*6.))*(h-.61-.052*sin(u*6.)));
            if dolphin {paint*=1.-.14*shadow;}
            let curl=h-.42+.58*(u-.58)+.087*seed+.003*wash;
            let rake=exp(-720.*curl*curl-406.*(u-.58)*(u-.58))*pow(.5+.5*cos(curl*414.),9.);
            paint+=ice*fine*age*rake*select(.061,.13,dolphin);
        }
    }
    return FishFinish(max(vec3<f32>(0.),mix(base,paint,near)),bump*near);
}
