// The sky pass and both sides of the water use precisely the same lighting.
// Frame, sea_wave, sea_exposure, sea_rain and water_fog come from the common header.
@group(1) @binding(0) var sceneColor: texture_2d<f32>;
@group(1) @binding(1) var sceneDepth: texture_depth_2d;
@group(1) @binding(2) var linearSampler: sampler;

fn sea_hash(q:vec2<f32>)->f32 {
    var p=fract(q.xyx*vec3<f32>(.1031,.1030,.0973));
    p+=dot(p,p.yzx+33.33);
    return fract((p.x+p.y)*p.z);
}

fn sea_noise(p:vec2<f32>)->f32 {
    let i=floor(p);
    let k=fract(p);
    let f=k*k*(3.-2.*k);
    let a=mix(sea_hash(i),sea_hash(i+vec2<f32>(1,0)),f.x);
    let b=mix(sea_hash(i+vec2<f32>(0,1)),sea_hash(i+1.),f.x);
    return mix(a,b,f.y);
}

fn sea_turbulence(p:vec2<f32>)->f32 {
    // The rotations keep the octaves from following the same grid.
    let m=mat2x2<f32>(vec2<f32>(1.61,1.27),vec2<f32>(-1.27,1.61));
    let q=m*p+5.3;
    let s=m*q+22.8;
    let r=m*s+2.7;
    return .52*sea_noise(p)+.25*sea_noise(q)+.13*sea_noise(s)
        +.071*sea_noise(r)+.029*sea_noise(m*r);
}

fn sea_daylight()->f32 {
    return clamp(g.sun.w,0.,1.);
}

// A thin rain veil below a localized front. Integrate over distance to
// avoid a hard vertical seam as the front passes across the swimmer.
fn sea_squall(v:vec3<f32>)->f32 {
    if (g.weather.x<.001 || v.y>.52) {return 0.;}
    let stripe=v.xz*10.+vec2<f32>(.012,-.005)*g.eye.w+v.y*vec2<f32>(.41,-.13);
    let veil=.22*sea_rain(g.eye.xz+v.xz*38.)
        +.35*sea_rain(g.eye.xz+v.xz*91.)
        +.43*sea_rain(g.eye.xz+v.xz*182.);
    let sheet=.5*sea_noise(stripe)+.35*sea_noise(stripe*3.8)+.15*sea_noise(stripe*14.);
    return (1.-smoothstep(.12,.46,v.y))*smoothstep(.03,1.,veil)*(.40+.64*sheet);
}

// Distant steep-sided islands above the outer sea, rendered in atmosphere.
// Parameterize by direction to avoid seam lines where the azimuth wraps.
fn sea_islets(air:vec3<f32>,v:vec3<f32>,level:f32,nearby:f32)->vec3<f32> {
    if(v.y>.19 || v.y<-.03){return air;}
    let bearing=normalize(v.xz+vec2<f32>(.00001));
    let q=3.75*bearing+level*vec2<f32>(9.34,48.7)+g.eye.xz*(.00091+.00041*nearby)+17.*g.climate.xy;
    let mountain=.62*sea_noise(q)+.38*sea_turbulence(q*1.38);
    let foothills=sea_noise(q*4.8);
    let rock=sea_noise(q*12.2)+.65*sea_noise(q*27.)-0.825;
    let shape=mix(smoothstep(.596,.86,mountain),smoothstep(.605,.862,mountain+.069*rock),g.solar.w);
    let top=shape*(.055+.016*foothills+.013*sea_noise(11.*q))+.0022*sea_noise(38.*q);
    let edge=smoothstep(.01,.17,shape)*(1.-smoothstep(top-.0014,top+.0014,v.y));
    let sharp=smoothstep(.1,.75,foothills);
    let tint=mix(vec3<f32>(.051,.135,.198),vec3<f32>(.091,.199,.249),sharp);
    let base=tint*mix(.075,1.,sea_daylight());
    let body=mix(base,base*.57,smoothstep(.008,.11,v.y));
    let ink=mix(.36,.58,nearby)*mix(.58,1.,smoothstep(.0,.018,v.y));
    return mix(air,body,edge*ink);
}

fn sea_evening()->f32 {
    if g.solar.w>.5{return smoothstep(-.22,-.021,g.solar.y)*(1.-smoothstep(.05,.53,g.solar.y));}
    return smoothstep(.066,.175,g.sun.w)*(1.-smoothstep(.245,.63,g.sun.w));
}

// Slant depth through a wind-sheared deck. Sample the same cloud field
// through the sky and at reflected and refracted directions.
fn sea_billow(q:vec2<f32>,sun:vec3<f32>,v:vec3<f32>,sky:vec3<f32>,solar:vec3<f32>)->vec3<f32> {
    let day=sea_daylight();
    let warm=sea_evening();
    let front=sea_rain(g.eye.xz+v.xz*132.);
    let local=sea_rain(g.eye.xz);
    let storm=.35*g.weather.x+.37*front+.28*local;
    let sd=max(0.,dot(sun,v));
    let light=pow(sd,26.);
    let shadow=mix(vec3<f32>(.177,.309,.53),vec3<f32>(.146,.064,.152),warm);
    let base=mix(shadow,vec3<f32>(.043,.094,.157),storm*.83);
    let top=mix(vec3<f32>(1.24,1.28,1.39),vec3<f32>(1.46,.534,.182),warm);
    let wind=vec2<f32>(.0056,.002)*g.eye.w;
    let spread=.104*v.xz/max(.31,v.y+.13);
    let eddies=sea_noise(q*1.93-wind*1.4);
    let p=q+vec2<f32>(eddies,-eddies)*.127;
    let low=sea_turbulence(p);
    let high=sea_turbulence(p+spread);
    let plume=sea_turbulence((p+spread*.4)*3.8+wind*.91-eddies*.22);
    let lit=sea_turbulence(p+sun.xz*.132+spread*.45);
    let strength=.47*low+.36*high+.17*plume+.137*storm+.062*(g.climate.w-.49)+.094*local;
    let density=smoothstep(.466,.609,strength);
    let trans=clamp(.75+3.14*(mix(low,high,.47)-lit)+1.71*(.57-strength),.10,1.);
    let illumination=trans*(.87-.4*storm)*(.58+.42*high);
    let rim=1.-smoothstep(.506,.594,strength);
    let vapour=mix(base,top,illumination)+solar*(.42+1.23*light)*rim*(1.-storm*.82);
    let soft=mix(sky,vapour*(.017+.94*day+.55*warm),density*smoothstep(.008,.102,v.y));
    let stratus=smoothstep(.46,.86,sea_noise((q-wind*.41)*vec2<f32>(.61,4.2)+.86*eddies));
    let skyColor=mix(soft,solar*(.023+.91*day),.14*stratus*(1.-density)*smoothstep(0.,.30,v.y));
    // The moving curtain of rain is bluer and darker from inside.
    let cloudCover=smoothstep(.005,.18,v.y)*local;
    let veil=vec3<f32>(.098,.154,.224)*(.06+.94*day)*(.65+low*.64);
    return mix(skyColor,veil,cloudCover*(.42+.15*(1.-front)));
}

// Directions are projected onto a smooth hemisphere. Blending two
// irregular stellar fields avoids stripes near zenith and longitude seams.
fn sea_stars(v:vec3<f32>,elevation:f32)->vec3<f32>{
    if v.y<=.004 || elevation>-.013 {return vec3<f32>(0.);}
    let dark=smoothstep(.013,.271,-elevation)*smoothstep(.009,.165,v.y);
    let a=(g.solar.x-1.)*.2617994;
    let frame=mat2x2<f32>(vec2<f32>(cos(a),sin(a)),vec2<f32>(-sin(a),cos(a)));
    let uv=frame*(v.xz/(v.y+1.));
    let trail=v.y*.83+dot(uv,vec2<f32>(.47,.92))-.34;
    let belt=exp(-13.*trail*trail);
    let flecks=sea_turbulence(uv*8.+g.climate.xy*24.);
    let tint=vec3<f32>(.066,.073,.15);
    var field=tint*belt*smoothstep(.19,.89,flecks)*.42;
    for(var i=0;i<2;i++){
        let scale=select(119.,208.,i==1);
        let p=uv*scale+g.climate.yx*439.;
        let id=floor(p);
        let seed=sea_hash(id);
        let minimum=select(.962,.981,i==1)-.054*belt*flecks;
        if seed<minimum{continue;}
        let r=vec2<f32>(sea_hash(id+1.1),sea_hash(id+6.21));
        let d=length(fract(p)-.27-r*.46);
        let lum=sea_hash(id+14.73);
        let width=.059+.068*lum;
        let glow=exp(-d*d/(width*width))+.067*exp(-d*d*28.);
        let bright=pow(lum,4.)*1.4+.069;
        let spectrum=mix(vec3<f32>(.52,.76,1.),vec3<f32>(1.,.81,.58),smoothstep(.34,.87,r.x));
        field+=spectrum*glow*bright*(.89+.11*sin(g.weather.z*(1.2+r.y)+33.*r.x));
    }
    return field*dark;
}
fn sea_moon(v:vec3<f32>,moon:vec3<f32>)->vec3<f32>{
    let sd=clamp(dot(v,moon),0.,1.);
    if sd<.785 || moon.y<-.047{return vec3<f32>(0.);}
    let star=vec3<f32>(.64,.802,1.);
    let veil=star*(pow(sd,52.)*.094+pow(sd,920.)*.263);
    if sd<.998{return veil;}
    let tangent=normalize(cross(moon,vec3<f32>(0.,1.,0.)));
    let disk=vec2<f32>(dot(v,tangent),dot(v,cross(moon,tangent)))/.031;
    let edge=1.-smoothstep(.964,1.051,length(disk));
    let z=sqrt(max(0.,1.-dot(disk,disk)));
    let dim=sea_turbulence(disk*2.91+vec2<f32>(5.16,14.74));
    let craters=sea_noise(disk*16.1+.21*dim);
    let albedo=1.05+.46*smoothstep(.29,.76,dim)+.14*craters;
    let side=normalize(vec3<f32>(-.62,.21,.26+.68*g.climate.x));
    let light=smoothstep(-.022,.09,dot(vec3<f32>(disk,z),side));
    let ink=mix(vec3<f32>(.12,.209,.336),vec3<f32>(1.06,1.12,1.19),light);
    return veil+edge*ink*albedo*(.75+.52*z);
}
// A low cloud bank, a lit intermediate deck and a high veil. Main mass,
// shadow projection, curtain and cloud tops move with the same forecast.
fn sea_clouds(v:vec3<f32>,sun:vec3<f32>,background:vec3<f32>,day:f32,dusk:f32)->vec3<f32>{
    let h=max(0.,v.y);
    let edge=smoothstep(.008,.103,h);
    if edge<.0001{return background;}
    let baseHeight=max(12.,86.-g.eye.y);
    let travel=baseHeight/sqrt(.0073+h*h);
    let q=sky_chart(g.eye.xz+v.xz*travel);
    let cover=sky_coverage(q);
    let litSide=sun.xz*(2.*smoothstep(-.132,-.024,g.solar.y)-1.);
    let direction=vec2<f32>(dot(litSide,g.wind.xy),dot(litSide,vec2<f32>(-g.wind.y,g.wind.x)));
    let veilQ=q*vec2<f32>(.0075,.037)+vec2<f32>(-.0021*g.wind.w,0.)+38.2*g.climate.yx;
    let wave=sea_noise(q*.016+g.climate.xy*14.);
    let fibres=sea_turbulence(veilQ+vec2<f32>(.24,.94)*wave);
    let clear=1.-g.forecast.w;
    let silver=vec3<f32>(.121,.193,.341);
    let blue=mix(vec3<f32>(.71,.862,1.),vec3<f32>(1.75,.585,.221),dusk);
    let glow=clamp(dot(v,sun),0.,1.);
    let cirrus=blue*(.79*day+.52*dusk)+silver*.14+blue*pow(glow,36.)*day*.45;
    let filaments=smoothstep(.47,.75,fibres)*edge*clear*(.215+.23*cover);
    let higher=mix(background,cirrus,filaments);
    let qi=q*vec2<f32>(.022,.017)+g.climate.yx*37.+.53*wave;
    let ragged=sea_turbulence(qi+vec2<f32>(-.005,.0025)*g.wind.w);
    let tufts=sea_turbulence(qi*3.86+2.71*ragged+wave+.009*g.wind.w);
    let filament=sea_turbulence(qi.yx*vec2<f32>(11.,18.41)+5.58*tufts-3.7*ragged);
    let footprint=travel*g.viewport.w/max(.12,h);
    let wisps=mix(filament,.41*tufts+.59*ragged,smoothstep(1.48,6.9,footprint)*.75);
    let lower=sky_deck(q);
    let along=vec2<f32>(dot(v.xz,g.wind.xy),dot(v.xz,vec2<f32>(-g.wind.y,g.wind.x)));
    let drift=along*min(22.,6./max(.04,v.y));
    let rise=sky_deck(q+drift);
    let upper=sky_deck(q+.5*drift+direction*9.);
    let texture=(.44*ragged+.35*tufts+.21*wisps)-.5;
    let billow=.68*lower+.32*rise+.57*texture+.12*(wave-.5);
    let sheet=smoothstep(.098,.237,billow);
    let thin=smoothstep(.066,.176,billow);
    let plume=.38*(tufts-.5)+.17*(wisps-.5);
    let lit=clamp(.59+2.31*(billow-upper-plume)-1.02*(billow-.18)+.34*texture,.04,.97);
    let edgeLight=(1.-smoothstep(.159,.285,billow))*thin;
    let cell=sky_streak(q);
    let storm=clamp(.68*g.forecast.w+.51*cell+.19*cover,0.,1.);
    let fire=pow(glow,3.);
    let penumbra=mix(vec3<f32>(.12,.216,.363),vec3<f32>(.197,.085,.17),dusk);
    let dark=mix(penumbra,vec3<f32>(.023,.044,.091),storm);
    let litTop=mix(vec3<f32>(1.24,1.361,1.47),vec3<f32>(1.31,.389,.179)+vec3<f32>(.94,.421,.141)*fire,dusk);
    let night=1.-smoothstep(-.23,.10,g.solar.y);
    let key=.91*day+.48*dusk+.042;
    let backlight=pow(glow,23.)+.27*pow(glow,3.);
    let daylight=mix(dark,litTop,lit*(1.-.77*storm))*key;
    let moonlight=silver*(.052+.33*lit+.4*pow(max(0.,dot(-sun,v)),18.))*(1.-.66*storm);
    let burning=litTop*(edgeLight*(.068+1.18*backlight))*key*(1.-.78*storm)*(.42+ragged);
    let flash=sky_flash()*smoothstep(.12,.53,billow);
    let charge=vec3<f32>(.46,.624,1.)*flash*(.21+ragged*.93);
    let color=mix(daylight+burning,moonlight,night)+charge;
    return mix(higher,color,edge*max(sheet,.43*thin));
}
// Low, streaked curtains of rain below an incoming front. Sample down
// the sightline rather than darkening the full dome around the viewer.
fn sea_curtain(v:vec3<f32>,back:vec3<f32>)->vec3<f32>{
    let h=max(0.,v.y);
    if h>.78 || g.forecast.x<.001{return back;}
    let travel=min(329.,max(4.,82.-g.eye.y)/max(.047,h));
    var optical=0.;
    var shaft=0.;
    for(var j=0;j<6;j++){
        let f=(.5+f32(j))/6.;
        let q=sky_chart(g.eye.xz+v.xz*travel*f);
        let cloud=sky_streak(q);
        let y=g.eye.y+v.y*travel*f;
        let shear=vec2<f32>(.18*g.wind.z*y,0.);
        let grain=sky_noise((q+shear)*.116);
        optical+=cloud*(.62+.62*grain);
        shaft+=cloud*(1.-f);
    }
    let slope=g.wind.xy*(.22*g.wind.z);
    let streak=(v.xz-h*slope)*vec2<f32>(31.,26.)+g.climate.xy*31.-.026*g.wind.xy*g.wind.w;
    let ribs=.66*sea_noise(streak)+.34*sea_noise(streak*3.7);
    let amount=min(.88,(1.-exp(-travel*.00149*optical))*(1.-smoothstep(.11,.67,h))*(.96+.091*ribs));
    let front=mix(sky_haze()*.89,vec3<f32>(.11,.165,.251)*(.15+.85*g.sun.w),smoothstep(.4,2.6,shaft));
    return mix(back,front+sky_flash()*vec3<f32>(.26,.35,.58),amount);
}
fn sea_forecast(v:vec3<f32>)->vec3<f32>{
    let sun=select(-g.sun.xyz,g.sun.xyz,g.solar.y>=0.);
    let day=sea_daylight();
    let h=clamp(v.y,0.,1.);
    let sd=clamp(dot(v,sun),0.,1.);
    let after=1.-smoothstep(-.26,.015,g.solar.y);
    let dusk=smoothstep(-.23,-.02,g.solar.y)*(1.-smoothstep(.04,.45,g.solar.y));
    let horizon=pow(1.-h,6.1);
    let gold=mix(vec3<f32>(1.,.385,.094),vec3<f32>(1.,.92,.76),smoothstep(.11,.62,g.solar.y));
    let zenith=mix(vec3<f32>(.018,.041,.183),vec3<f32>(.019,.131,.44),day);
    let blue=mix(zenith,vec3<f32>(.76,.926,1.036),horizon);
    let ember=mix(vec3<f32>(.036,.039,.148),vec3<f32>(1.237,.197,.058),horizon);
    let twilight=ember+vec3<f32>(.513,.097,.083)*exp(-24.*(h-.163)*(h-.163));
    let midnight=mix(vec3<f32>(.002,.004,.021),vec3<f32>(.024,.061,.156),horizon);
    var sky=mix(mix(blue,twilight,dusk),midnight,after);
    sky+=sea_stars(v,g.solar.y);
    sky+=gold*(1.-after)*(.19*sd*sd+.43*pow(sd,24.)+1.71*pow(sd,470.));
    let disk=1.-smoothstep(.0094,.0127,length(sun-v));
    sky+=gold*disk*12.*smoothstep(-.012,.016,g.solar.y);
    sky+=sea_moon(v,-sun)*smoothstep(-.01,.11,-g.solar.y);
    sky=sea_clouds(v,sun,sky,day,dusk);
    sky=sea_islets(sky,v,1.,0.);
    sky=sea_islets(sky,v,2.,1.);
    let mist=1.-exp(-(.0012+g.forecast.z*.147+g.forecast.w*.021)/(h+.029));
    sky=mix(sky,sky_haze(),mist);
    return sea_curtain(v,sky);
}
fn sea_sky(v:vec3<f32>)->vec3<f32> {
    if g.solar.w>.5{return sea_forecast(v);}
    let day=sea_daylight();
    let storm=g.weather.x;
    let sun=normalize(g.sun.xyz);
    let h=max(v.y,0.);
    let horizon=pow(1.-min(1.,h),4.);
    let warm=sea_evening();
    let night=1.-smoothstep(.065,.165,day);
    let sd=clamp(dot(sun,v),0.,1.);
    let disk=1.-smoothstep(.007,.012,length(sun-v));
    let aureole=pow(sd,36.);
    let glare=pow(sd,640.);
    let solar=mix(vec3<f32>(1.00,.91,.72),vec3<f32>(1.,.415,.126),warm);
    let high=mix(mix(vec3<f32>(.002,.004,.021),vec3<f32>(.026,.175,.51),day),vec3<f32>(.078,.068,.26),warm);
    let low=mix(mix(vec3<f32>(.016,.043,.099),vec3<f32>(.64,.875,1.04),day),vec3<f32>(1.14,.316,.121),warm);
    var sky=mix(high,low,horizon)+vec3<f32>(.032,.096,.138)*day*pow(1.-min(1.,h),.6);
    let radiance=day+warm*.66;
    sky+=solar*radiance*(.17*sd*sd+.61*aureole);
    sky+=warm*vec3<f32>(.42,.079,.061)*exp(-25.*(h-.26)*(h-.26))*(.13+.87*sd);
    sky=mix(sky,vec3<f32>(.10,.16,.24)*(.20+.80*day)+sky*.22,storm*.74);
    sky+=solar*radiance*(1.-night)*(glare*1.45+disk*14.);
    if(night>0.){
        let axis=normalize(cross(sun,vec3<f32>(0.,1.,0.)));
        let m=vec2<f32>(dot(v,axis),dot(v,cross(sun,axis)))/.028;
        let sphere=1.-smoothstep(.914,1.04,length(m));
        let maria=sea_turbulence(m*3.+57.);
        let limb=sqrt(max(.0,1.-dot(m,m)));
        let moon=vec3<f32>(.81,.91,1.)*(.42+.58*limb)*(.73+1.87*maria);
        sky+=night*(moon*sphere*sd+vec3<f32>(.143,.192,.30)*(.68*glare+.19*aureole));
        let uv=v.xz/(.65+h)*311.;
        let spark=smoothstep(.997,1.,sea_hash(floor(uv)));
        sky+=vec3<f32>(.79,.89,1.)*spark*(1.-smoothstep(.03,.39,length(fract(uv)-.5)))*night;
    }

    // Two decks of wind-driven vapor. A second sample shifted toward
    // the sun separates the illuminated cloud edge from its cooler body.
    let uv=vec2<f32>(v.x,v.z)*2.32/(h+.105)+g.eye.xz*.0023+g.climate.yx*28.;
    let season=g.habitat.y;
    sky*=mix(vec3<f32>(1.),mix(vec3<f32>(1.032,1.04,.96),vec3<f32>(.76,.9,1.03),g.climate.y),season*day);
    if(g.ocean.y>.5){
        let upperGlow=pow(max(0.,v.y),.65);
        sky*=mix(vec3<f32>(.96,.93,.97),vec3<f32>(.68,.85,.99),upperGlow);
        let moving=uv-vec2<f32>(.0059,.0029)*g.eye.w*(1.+storm);
        sky=sea_billow(moving,sun,v,sky,solar);
        let twilight=vec3<f32>(.14,.051,.013)*warm*exp(-h*10.)*(.16+.84*sd);
        sky+=twilight;
    }else{
    let drift=vec2<f32>(.006,.0028)*g.eye.w*(1.+2.*storm);
    let cirrus=sea_noise((uv-drift*.71)*vec2<f32>(.8,4.1)+.58*sea_noise(uv*.72));
    sky=mix(sky,vec3<f32>(.97,1.,1.)*day, .16*smoothstep(.46,.94,cirrus)*smoothstep(0.,.26,h));
    let q=uv-drift;
    let field=sea_turbulence(q);
    let plume=sea_turbulence(q*3.3+vec2<f32>(.19,.12)*field+drift*.51);
    let mass=.78*field+.22*plume+.165*storm-.096*glare*(1.-storm)+.071*(g.climate.w-.56)*season;
    let density=smoothstep(.50,.618,mass);
    let upper=sea_turbulence(q+.105*sun.xz+vec2<f32>(0.,.095));
    let shade=clamp(.56+3.*(field-upper)-1.64*(mass-.54),0.,1.);
    let silver=(1.-smoothstep(.51,.587,mass))*(.78+1.3*aureole);
    let lit=mix(vec3<f32>(1.09,1.16,1.23),vec3<f32>(1.33,.577,.235),warm);
    let base=mix(mix(vec3<f32>(.37,.53,.72),vec3<f32>(.197,.089,.208),warm),vec3<f32>(.065,.104,.155),storm);
    let cloud=mix(base,lit,shade*(.85-.51*storm))+solar*silver*(.54-.36*storm);
    sky=mix(sky,cloud*(.043+.957*day+.45*warm),density*smoothstep(.004,.115,h));
    }
    sky=sea_islets(sky,v,1.,0.);
    sky=sea_islets(sky,v,2.,1.);
    let rain=sea_squall(v);
    return mix(sky,vec3<f32>(.28,.38,.47)*(.22+.78*day),rain);
}

// A raised survey lens looks past the far plane. Extend the sea into
// the haze along the same sightline, on both sides of the mesh edge.
fn sea_outer(v:vec3<f32>)->vec3<f32>{
    let distance=g.eye.y/max(.0001,-v.y);
    if g.solar.w>.5{
        return mix(vec3<f32>(.021,.168,.224)*(.135+.865*sea_daylight()),sky_haze(),1.-exp(-distance*(.00077+.0033*g.squall.x+.018*g.forecast.z)));
    }
    let air=1.-exp(-distance*(.00067+.0036*g.weather.x));
    let color=mix(vec3<f32>(.021,.168,.224),vec3<f32>(.584,.771,.883),air);
    return color*(.069+.931*sea_daylight())*(1.-.41*g.weather.x);
}

@vertex
fn vs_sky(@builtin(vertex_index) i:u32)->@builtin(position) vec4<f32> {
    let p=vec2<f32>(f32((i<<1u)&2u),f32(i&2u));
    return vec4<f32>(p*2.-1.,1.,1.);
}

@fragment
fn fs_sky(@builtin(position) position:vec4<f32>)->@location(0) vec4<f32> {
    let xy=position.xy*g.viewport.zw*vec2<f32>(2.,-2.)+vec2<f32>(-1.,1.);
    let world=g.inv*vec4<f32>(xy,.998,1.);
    let v=normalize(world.xyz/world.w-g.eye.xyz);
    let eye_height=g.eye.y-g.weather.w;
    let air=smoothstep(-.04,.04,eye_height);
    var color=sea_haze(v);
    if(eye_height>-.04){
        let daylight=sea_sky(v);
        if(eye_height<.04){
            // Unrefracted backdrop for screen-space composition. Refraction
            // and the critical angle are applied only on the water mesh.
            color=mix(color,daylight,smoothstep(.025,.23,v.y)*exp(-.04*max(0.,-eye_height)));
        }
        let sea=mix(vec3<f32>(.008,.056,.12),daylight*.40,smoothstep(-.088,.0,v.y));
        color=mix(color,mix(sea,daylight,smoothstep(-.0009,.0001,v.y)),air);
        if(g.ocean.y>.5 && g.eye.y>5.){
            let edge=mix(sea_outer(v),daylight,smoothstep(-.002,.002,v.y));
            color=mix(color,edge,smoothstep(5.,20.,g.eye.y));
        }
    }
    return vec4<f32>(color,1.);
}

struct SeaOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
};

@vertex
fn vs_water(@location(0) p:vec2<f32>)->SeaOut {
    var o:SeaOut;
    let coord=g.eye.xz+p;
    let h=sea_wave(coord);
    o.world=vec3<f32>(coord.x,h,coord.y);
    o.clip=g.vp*vec4<f32>(o.world,1.);
    return o;
}

// Evaluate the wave slopes where the ray hits the water. Interpolating
// normals on the stretched outer grid imprints its axes on Snell's window.
fn sea_swell(p:vec2<f32>)->vec2<f32> {
    if(g.ocean.y>.5){
        let x=vec2<f32>(.08,0.);
        let z=x.yx;
        return vec2<f32>(sea_wave(p+x)-sea_wave(p-x),sea_wave(p+z)-sea_wave(p-z))/.16;
    }
    let t=g.weather.z;
    let a=vec2<f32>(.255,.169);
    let b=vec2<f32>(-.34,.408);
    let c=vec2<f32>(.835,.233);
    let d=vec2<f32>(-.62,1.21);
    let s=a*cos(dot(p,a)-1.73*t)+.47*b*cos(dot(p,b)-2.28*t)
        +.22*c*cos(dot(p,c)-2.92*t)+.09*d*cos(dot(p,d)-3.65*t);
    return s*(.16+.43*g.weather.x)*sea_exposure(p);
}

// Wavelengths too short for the water grid live in the pixel normal.
// Each train fades out before its period approaches a pixel.
// Each impact has its own birth time, position and velocity. The train
// dies inside the source cell, and a second rotated field fills the gaps.
fn sea_impact(p:vec2<f32>,size:f32,rain:f32)->vec4<f32>{
    if rain<.001 || size>.135 {return vec4<f32>(0.);}
    let m=mat2x2<f32>(vec2<f32>(.816,.578),vec2<f32>(-.578,.816));
    let t=g.weather.z;
    var result=vec4<f32>(0.);
    for(var i=0;i<2;i++){
        let scale=select(1.8,3.26,i==1);
        let point=select(p,m*p+43.,i==1)*scale;
        let cell=floor(point);
        let cycle=t*(1.93+.72*sea_hash(cell+4.))+17.*sea_hash(cell);
        let seed=cell+floor(cycle)*vec2<f32>(19.78,-4.651);
        let age=fract(cycle);
        let jitter=vec2<f32>(sea_hash(seed+47.),sea_hash(seed+11.))-.5;
        let delta=fract(point)-.5-.321*jitter;
        let radial=length(delta);
        let r=radial-(.285+.052*sea_hash(seed+33.))*age;
        let grad=delta/(radial+.002);
        let radius=size*scale;
        let fade=1.-smoothstep(.013,.116,radius);
        let attenuation=(1.-age)*smoothstep(.0,.083,age)*(1.-smoothstep(.29,.332,radial))*fade;
        let pulse=exp(-426.*r*r)*sin(95.*r);
        let ring=exp(-1802.*r*r)+.39*exp(-1654.*(r+.068)*(r+.068));
        let crater=exp(-1742.*radial*radial)*(1.-smoothstep(.02,.22,age));
        let strength=smoothstep(.0,.47,rain-.759*sea_hash(seed-14.));
        let d=select(grad,transpose(m)*grad,i==1);
        result+=vec4<f32>(d*pulse*.224,ring,crater)*attenuation*strength;
    }
    return result;
}
// Analytic derivative of an advected patch of capillary waves. In
// particular at a grazing angle the reflection turns perfectly periodic
// wave trains into ruler-straight bars. Distort the crests and cross them
// with shorter capillaries that travel independently of the long swell.
fn sea_wavelet(p:vec2<f32>)->vec2<f32>{
    let cell=floor(p);
    let f=fract(p);
    let k=f*f*(3.-2.*f);
    let a=sea_hash(cell);
    let b=sea_hash(cell+vec2<f32>(1.,0.));
    let c=sea_hash(cell+vec2<f32>(0.,1.));
    let d=sea_hash(cell+1.);
    return 6.*f*(1.-f)*vec2<f32>(mix(b-a,d-c,k.y),mix(c-a,d-b,k.x));
}
fn sea_ripples(p:vec2<f32>,size:f32,rain:f32)->vec2<f32> {
    let t=g.weather.z;
    let drift=vec2<f32>(-.31,-.13)*t;
    let warp=sea_noise(p*.83+drift);
    let extent=vec2<f32>(sea_noise(p*.51+drift.yx),sea_noise(p*.59+drift+3.1));
    var q=p+vec2<f32>(.49,.31)*warp+.69*(extent-.5);
    if g.solar.w>.5{
        let scroll=g.wind.xy*(.21+.6*g.wind.z)*t;
        let a=(p-scroll)*2.19+extent;
        q+=.19*vec2<f32>(sea_noise(a),sea_noise(a.yx+34.))-.095;
    }
    let a=dot(q,vec2<f32>(2.16,1.56))-5.12*t;
    let b=dot(q,vec2<f32>(-1.84,4.91))-7.17*t;
    let c=dot(q,vec2<f32>(7.4,3.17))-8.85*t;
    let d=dot(q,vec2<f32>(3.58,-11.83))-10.69*t;
    let e=dot(q,vec2<f32>(16.18,11.32))-14.22*t;
    let f=dot(q,vec2<f32>(-12.91,27.81))-17.28*t;
    let trains=(vec2<f32>(.031,.022)*cos(a)+vec2<f32>(-.011,.029)*cos(b))*(1.-smoothstep(.21,.61,size))
        +(vec2<f32>(.023,.009)*cos(c)+vec2<f32>(.006,-.018)*cos(d))*(1.-smoothstep(.09,.26,size))
        +(vec2<f32>(.012,.008)*cos(e)+vec2<f32>(-.004,.009)*cos(f))*(1.-smoothstep(.028,.10,size));
    var micro=trains*(.43+sea_exposure(p)*.84+rain*.8)*(.76+.6*warp);
    if g.solar.w>.5{
        let k=dot(q,g.wind.xy);
        let gust=sin(k*11.31-t*9.68)+.35*sin(k*16.98-t*13.81+warp);
        micro*=.277+g.wind.z*.16;
        micro+=g.wind.xy*(.019*g.wind.z*gust)*(1.-smoothstep(.05,.24,size));
        let scroll=g.wind.xy*(.16+.31*g.wind.z)*t;
        let m=mat2x2<f32>(vec2<f32>(.64,.768),vec2<f32>(-.768,.64));
        let e=sea_wavelet(m*(p-1.37*scroll)*3.77+1.68*extent);
        let a=sea_wavelet((p-scroll)*9.12+1.43*warp);
        let b=sea_wavelet(m*(p-.58*scroll)*19.82+2.1*extent);
        let ripple=transpose(m)*(e*.71*(1.-smoothstep(.056,.31,size))+b*.42*(1.-smoothstep(.012,.075,size)))
            +a*.63*(1.-smoothstep(.032,.13,size));
        let chop=sea_wavelet(m*(p-.75*scroll)*33.27+2.41*extent);
        let tiny=transpose(m)*chop*(1.-smoothstep(.005,.049,size));
        micro+=(ripple+tiny*.47)*(.051+.057*g.wind.z+.026*rain)*(.66+.68*warp);
    }
    if(rain>.002 && size<.14 && g.solar.w<.5){
        let cell=p*1.56;
        let id=floor(cell);
        let seed=sea_hash(id);
        let age=fract(1.23*t+seed*14.);
        let off=fract(cell)-.5+.29*(vec2<f32>(seed,sea_hash(id+34.))-.5);
        let wave=length(off)-.29*age;
        let pulse=sin(85.*wave)*exp(-920.*wave*wave);
        micro+=off/(length(off)+.003)*pulse*(1.-age)*rain*.24*(1.-smoothstep(.026,.14,size));
    }
    if(g.ocean.y>.5){
        // Cross-ripples break up the regular sinusoidal trains. Their
        // shortest wavelengths fade before they fall below two pixels.
        let u=vec2<f32>(.84*q.x+.47*q.y,-.47*q.x+.84*q.y)+drift*.36;
        let r=sea_noise(u*5.17+warp);
        let jitter=vec2<f32>(sea_noise(u*14.2+drift*.84),sea_noise(u.yx*13.6-r*1.8))-.5;
        micro+=jitter*(.021+.035*rain)*(1.-smoothstep(.009,.08,size));
        micro*=.79+.34*r;
    }
    return micro;
}

fn sea_uv(clip:vec4<f32>)->vec2<f32> {
    return .5+vec2<f32>(.5,-.5)*clip.xy/max(clip.w,.0001);
}
fn sea_depth(uv:vec2<f32>)->f32 {
    let z=textureLoad(sceneDepth,vec2<i32>(clamp(uv,vec2<f32>(0.),1.-g.viewport.zw)*g.viewport.xy),0);
    // Inverse perspective returns 1 / view distance in its homogeneous row.
    // Read it from the current lens so the shore test tracks clip changes.
    return 1./max(.00001,g.inv[2].w*z+g.inv[3].w);
}
fn sea_border(uv:vec2<f32>)->f32 {
    let edge=abs(uv-.5);
    return 1.-smoothstep(.456,.5,max(edge.x,edge.y));
}

fn sea_gloss(uv:vec2<f32>,radius:vec2<f32>)->vec3<f32> {
    let diagonal=radius*vec2<f32>(-.75,.75);
    let main=textureSampleLevel(sceneColor,linearSampler,uv,0.).rgb;
    let soft=textureSampleLevel(sceneColor,linearSampler,uv+radius,0.).rgb
       +textureSampleLevel(sceneColor,linearSampler,uv-radius,0.).rgb
       +textureSampleLevel(sceneColor,linearSampler,uv+diagonal,0.).rgb
       +textureSampleLevel(sceneColor,linearSampler,uv-diagonal,0.).rgb;
    return main*.28+soft*.18;
}

// Follow both air-side reflections and internal reflections in the same
// depth buffer. Refine the first crossing and fade silhouettes at misses.
fn sea_trace(origin:vec4<f32>,ray:vec3<f32>,fallback:vec3<f32>,internal:bool)->vec3<f32> {
    let dir=g.vp*vec4<f32>(ray,0.);
    var t=.16;
    var last=0.;
    for(var i=0;i<13;i++){
        let probe=origin+t*dir;
        let uv=sea_uv(probe);
        if(probe.w<=.044 || any(uv<=vec2<f32>(0.)) || any(uv>=vec2<f32>(1.))){break;}
        let dep=sea_depth(uv);
        if(probe.w>dep && dep>origin.w-.02){
            var lo=last;
            var hi=t;
            for(var j=0;j<4;j++){
                let mid=.5*(lo+hi);
                let h=origin+mid*dir;
                if(h.w>sea_depth(sea_uv(h))){ hi=mid; } else { lo=mid; }
            }
            let hit=origin+hi*dir;
            let pos=sea_uv(hit);
            let z=sea_depth(pos);
            // Round the corners of the reflection footprint. At the meniscus
            // nearly all the reflected rays hit the edge of the camera view.
            let span=abs(pos-.5);
            let radial=pow(dot(span*span,span*span),.25);
            let fade=1.-smoothstep(select(.38,.274,internal),.5,radial);
            let confidence=fade*(1.-smoothstep(.19,.81+.048*t,abs(hit.w-z)));
            let blur=g.viewport.zw*vec2<f32>(.83,1.27)*select(1.,1.61,internal)*(.92+.73*min(1.,t*.09));
            let sample_color=sea_gloss(pos,blur);
            return mix(fallback,sample_color,confidence*select(.96,.66,internal));
        }
        last=t;
        t=t*1.54+.29;
    }
    return fallback;
}

// Project a refracted direction through the resolved terrain. Stop at
// occluders and reject samples that cross the water surface the wrong way.
// Refracted rays leaving the frame fade towards the site-specific scatter.
fn sea_bottom(o:vec4<f32>,v:vec3<f32>,n:vec3<f32>,uv:vec2<f32>,fallback:vec3<f32>,sky:f32)->vec3<f32>{
    let ray=refract(v,n,.75019);
    let stepClip=g.vp*vec4<f32>(ray,0.);
    if(stepClip.w<.04){return fallback;}
    var depth=sea_depth(uv);
    var loc=uv;
    var column=0.;
    var certainty=1.;
    for(var i=0;i<4;i++){
        let t=clamp((depth-o.w)/max(.045,stepClip.w),0.,120.);
        let next=o+t*stepClip;
        let q=sea_uv(next);
        if(next.w<.04 || any(q<=vec2<f32>(.0)) || any(q>=vec2<f32>(1.))){certainty=0.;break;}
        let d=sea_depth(q);
        let dt=abs(next.w-d);
        if(d<=o.w){certainty=0.;break;}
        certainty=sea_border(q)*(1.-smoothstep(.27,.89+t*.56,dt));
        depth=mix(depth,d,.74);
        column=t;
        loc=q;
    }
    let rgb=textureSampleLevel(sceneColor,linearSampler,loc,0.).rgb;
    // The source color already includes attenuation along the eye ray.
    let caustic=mix(vec3<f32>(1.),vec3<f32>(.86,1.06,1.09),smoothstep(.8,5.8,column));
    return mix(fallback,rgb*caustic,certainty*.87*(1.-sky));
}

// Reflections grazing the left or right border can fall just outside
// the camera frustum. Continue the nearest strip of shoreline softly
// through that region before fading to the open water environment.
fn sea_mirror_uv(q:vec2<f32>)->vec2<f32>{
    let delta=abs(q.x-.5);
    let shift=.009*smoothstep(.478,.527,delta)+.048*max(0.,delta-.527);
    return vec2<f32>(clamp(q.x,.003+shift,.997-shift),q.y);
}

// On the air side, the analytic mirror direction reprojects the actual
// shore behind a facet. Search for the nearest depth crossing rather
// than sampling the already refracted color of another wave.
fn sea_mirror(p:vec3<f32>,o:vec4<f32>,ray:vec3<f32>,sky:vec3<f32>,submerged:bool)->vec3<f32>{
    let dir=g.vp*vec4<f32>(ray,0.);
    var last=.0;
    var t=.085;
    var back=sky;
    var score=0.;
    for(var k=0;k<17;k++){
        let probe=o+t*dir;
        let q=sea_uv(probe);
        if(probe.w<.044 || abs(q.x-.5)>.675 || q.y<=.0 || q.y>=1.){break;}
        let depth=sea_depth(sea_mirror_uv(q));
        if(probe.w>=depth && depth>o.w-.006){
            var lo=last;var hi=t;
            for(var j=0;j<5;j++){
                let mid=(lo+hi)*.5;
                let h=o+mid*dir;
                if(h.w>sea_depth(sea_mirror_uv(sea_uv(h)))){hi=mid;}else{lo=mid;}
            }
            let h=o+hi*dir;
            let proj=sea_uv(h);
            let uv=sea_mirror_uv(proj);
            let z=sea_depth(uv);
            let hit=p+hi*ray;
            let above=hit.y-sea_wave(hit.xz);
            let side=smoothstep(-.13,.144,select(above,-above,submerged));
            let support=(1.-smoothstep(.437,.5,abs(proj.y-.5)))*(1.-smoothstep(.531,.675,abs(proj.x-.5)));
            let valid=side*support*(1.-smoothstep(.114+.019*hi,.38+.066*hi,abs(h.w-z)));
            if(valid>score){
                let blur=g.viewport.zw*vec2<f32>(.89,1.22)*(1.+.006*hi+2.*smoothstep(.485,.547,abs(proj.x-.5)));
                let tex=sea_gloss(uv,blur);
                back=mix(sky,tex,valid*select(.986,.76,submerged));
                score=valid;
            }
            if(score>.73){break;}
        }
        last=t;
        t=t*1.425+.19;
        if(t>265.){break;}
    }
    return back;
}

// Broad curvature selects breaking crests. Small aerated pockets within
// the foam drift with the long wave and pick up a cool shadow edge.
fn sea_spindrift(p:vec2<f32>,h:f32,size:f32,rain:f32,depth:f32,dist:f32,normal:vec3<f32>)->vec2<f32>{
    let t=g.weather.z;
    let spray=1.-smoothstep(.032,.73,depth);
    let age=smoothstep(.12,.42,h)*smoothstep(.02,.20,1.-normal.y);
    let broken=smoothstep(.23,.69,h)*(.28+.45*rain)+age*.37;
    let chop=smoothstep(.18,.51,h)*smoothstep(.27,.83,g.wind.z);
    let roll=max(0.,dot(normal.xz,g.wind.xy));
    let white=g.solar.w*chop*(.56+roll*.68);
    let cover=clamp(max(max(spray,broken),white),.0,1.);
    if(cover<.012 || dist>121.){return vec2<f32>(0.);}
    let windDrift=mix(vec2<f32>(.163,.084),g.wind.xy*(.15+.67*g.wind.z),g.solar.w);
    let q=p-windDrift*t;
    let curl=sea_noise(q*1.78-vec2<f32>(.17,.04)*t);
    let field=sea_turbulence(q*3.42+.47*curl+normal.xz*.56);
    let laceField=sea_noise(q*7.53+curl*2.);
    let breaker=mix(.37,.32-.18*laceField,g.solar.w);
    let froth=smoothstep(.36,.67,field+breaker*cover-.125*sea_noise(q*14.+curl*2.));
    let lace=1.-smoothstep(.015,.095,abs(field-.41+.095*spray));
    let detail=1.-smoothstep(.004,.057,size);
    var bubbles=0.;
    if(detail>.001){
        let point=q*21.+.78*vec2<f32>(curl,field);
        let id=floor(point);
        let seed=sea_hash(id);
        let off=fract(point)-.5+.29*(vec2<f32>(seed,sea_hash(id+9.))-.5);
        let r=length(off)-(.091+.223*seed);
        bubbles=(1.-smoothstep(.007,.074,abs(r)))*detail;
    }
    let weight=cover*(.83*froth+.25*lace+.24*bubbles);
    return vec2<f32>(min(.96,weight)*(1.-smoothstep(73.,121.,dist)),bubbles);
}

fn seasonal_roughness(p:vec2<f32>,dist:f32)->vec2<f32>{
    let band=p*mix(.16,.032,smoothstep(38.,191.,dist))+g.climate.xy*7.;
    let q=band+vec2<f32>(.051,-.106)*g.weather.z;
    return (vec2<f32>(sea_noise(q),sea_noise(q.yx+31.))-.5)*.091;
}
// Small blooms light up on the leading face of a ripple. The two scales
// drift at different speeds and disappear below the pixel footprint.
fn tide_glints(p:vec2<f32>,h:f32,d:f32,foot:f32,rain:f32)->vec3<f32> {
    let glow=g.ocean.y*g.biomes.y*(1.-smoothstep(.075,.29,g.sun.w))*(1.-smoothstep(11.,27.,d));
    if glow<.001 {return vec3<f32>(0.);}
    let t=g.eye.w;
    let q=p+vec2<f32>(.06,-.034)*t;
    let current=sea_noise(q*.67)+.23*sea_noise(p*1.54-vec2<f32>(.07,.11)*t);
    let bloom=smoothstep(.54,.9,current)*(.27+.73*smoothstep(-.07,.20,h+.14*rain));
    let fire=sea_noise(q*8.+.7*current);
    let specks=sea_noise((q+vec2<f32>(.02,.047)*t)*29.);
    let frost=smoothstep(.64,.91,fire)*(1.-smoothstep(.026,.13,foot));
    let dust=smoothstep(.78,.91,specks)*(1.-smoothstep(.011,.051,foot));
    let pulse=.64+.36*sin(2.9*t+27.*fire);
    return vec3<f32>(.04,.86,1.57)*bloom*glow*(.038+frost*.47+dust*1.74)*pulse;
}

// As the water table breaks through, carry suspended sand behind a
// moving lip of foam. The ordinary sea grid is the actual water surface.
fn cut_wash(p:vec2<f32>)->vec4<f32>{
    let t=g.wash.w;
    let q=p-g.wash.xy;
    let rr=dot(q,q);
    if t<=0. || rr>7.5 {return vec4<f32>(0.);}
    let dir=vec2<f32>(cos(g.wash.z),sin(g.wash.z));
    let run=dot(q,dir);
    let side=dot(q,vec2<f32>(-dir.y,dir.x));
    let life=(1.-smoothstep(.16,2.6,t))*(1.-smoothstep(2.1,7.5,rr));
    let front=run+1.38-2.72*t+.17*sin(5.*side+1.9*t);
    let foam=(1.-smoothstep(.06,.45,abs(front)))*life;
    let sediment=(1.-smoothstep(-.49,.16,front))*life;
    let crest=sin(8.*front)*exp(-abs(front)*1.2)*life;
    return vec4<f32>(dir*(crest*.16),foam,sediment);
}

@fragment
fn fs_water(o:SeaOut)->@location(0) vec4<f32> {
    let p=o.world.xz;
    let ray=o.world-g.eye.xyz;
    let dist=length(ray);
    let v=ray/max(dist,.0001);
    let uv=o.clip.xy*g.viewport.zw;
    let clip=g.vp*vec4<f32>(o.world,1.);
    let size=max(length(dpdx(p)),length(dpdy(p)));
    let air=g.eye.y>=g.weather.w;
    let rain=sea_rain(p);
    let deep=select(smoothstep(2.,21.,dist),0.,air);
    let hits=sea_impact(p,size,rain*g.solar.w);
    let wash=cut_wash(p);
    var slope=sea_swell(p)+sea_ripples(p,size,rain)+hits.xy+wash.xy;
    if(deep>.001){
        // Along a long water path the pupil sees a spread of incident
        // directions. Suppress regular trains, retaining broad deflections
        // from two independently advected disturbance fields.
        let drift=vec2<f32>(-.18,.087)*g.weather.z;
        let q=vec2<f32>(.126*p.x+.184*p.y,.156*p.x-.139*p.y);
        let rough=vec2<f32>(sea_turbulence(q+drift),sea_turbulence(q.yx*.94-drift*.57+22.))-.5;
        slope=mix(slope,.13*slope+.113*rough,deep);
    }
    let high=smoothstep(1.,52.,g.eye.y);
    let distant=seasonal_roughness(p,dist);
    slope=mix(slope,distant,(1.-deep)*max(high,.72*smoothstep(34.,160.,dist))*g.habitat.y);
    let normal=normalize(vec3<f32>(-slope.x,1.,-slope.y))*select(-1.,1.,air);
    let ci=clamp(-dot(v,normal),0.,1.);
    let r=reflect(v,normal);
    var fres=.0204+.9796*pow(1.-ci,5.);
    if(g.ocean.y>.5){
        let ratio=select(1.333,.75019,air);
        let ct=sqrt(max(.0,1.-ratio*ratio*(1.-ci*ci)));
        let rs=(ratio*ci-ct)/max(.0001,ratio*ci+ct);
        let rp=(ci-ratio*ct)/max(.0001,ci+ratio*ct);
        fres=.5*(rs*rs+rp*rp);
        if air && g.solar.w>.5 {
            // A grazing facet sees another wave instead of the horizon.
            // Integrate the unresolved slope distribution rather than
            // clipping every back-facing capillary to the same sky color.
            let width=.033+.072*g.wind.z+.038*rain;
            let edge=1.-smoothstep(.0,width*2.,ci);
            let mean=sqrt(ci*ci+.79*width*width);
            let mask=smoothstep(-width,width, r.y);
            let roughFres=.0204+.9796*pow(max(0.,1.-mean),5.);
            fres=mix(fres,roughFres*(.68+.32*mask),edge);
        }
    }
    let day=sea_daylight();
    let sun=normalize(g.sun.xyz);
    let shade=sky_shadow(o.world)*g.solar.w;
    let sunlit=mix(1.-g.weather.x*.83,1.-.78*shade-.13*rain,g.solar.w)*day*sky_direct();

    if(!air){
        // Snell's window. Outside it the surface mirrors the seabed.
        let lower=select(.627-.157*deep,.646-.043*deep,g.ocean.y>.5);
        let upper=select(.698+.165*deep,.686+.061*deep,g.ocean.y>.5);
        let tir=1.-smoothstep(lower,upper,ci);
        // Below the waterline an off-screen reflection still contains
        // scattered lagoon light and ripples refracted from the bottom.
        let shallow=exp(-.053*dist-.12*max(0.,-g.eye.y));
        let motif=sea_turbulence((r.xz+p*.021)*4.8+g.eye.w*.013);
        let ambient=reef_tint()*vec3<f32>(.046,.366,.403)*(.35+1.41*motif)*(.25+.75*day)*(1.-.4*rain);
        var color=mix(sea_haze(r),ambient,shallow*.82);
        if(tir+fres>.03 && dist<92.){
            if(g.ocean.y>.5){
                color=sea_mirror(o.world,clip,r,color,true);
            }else{color=sea_trace(clip,r,color,true);}
        }
        color+=vec3<f32>(.04,.16,.20)*sunlit*pow(max(0.,dot(v,sun)),9.);
        if(ci>lower){
            let outward=normalize(v*1.333+normal*(1.333*ci-sqrt(max(.0001+.019*deep,1.-1.777*(1.-ci*ci)))));
            var window=sea_sky(outward);
            if(g.ocean.y>.5){
                window=sea_mirror(o.world,clip,outward,window,false);
            }else{window=sea_trace(clip,outward,window,false);}
            let diffuseSky=vec3<f32>(.49,.73,.87)*(.21+.79*day)*(1.-.61*rain);
            let incident=mix(window,diffuseSky,.72*deep);
            let trans=exp(-dist*vec3<f32>(.129,.061,.050));
            let scatter=sea_haze(v);
            color=mix(incident*trans+scatter*(1.-trans),color,mix(fres,1.,tir));
        }
        // Air drawn into each impact sparkles from beneath even when
        // the impact itself lies outside the refracted sky window.
        if g.solar.w>.5 && rain>.001 {
            let silver=vec3<f32>(.49,.68,.756)*(.24+.76*day+.32*sky_flash());
            let salt=smoothstep(.53,.8,sea_noise(p*19.+.52*g.weather.z))*(1.-smoothstep(.06,.53,size));
            let film=hits.z*.57+hits.w*.83+rain*salt*.162;
            color+=silver*film*exp(-.126*dist)*(.56+.44*fres);
            color+=vec3<f32>(.073,.138,.182)*exp(-.065*dist)*sky_flash();
        }
        let seam=1.-smoothstep(.0,.16,abs(g.eye.y-g.weather.w));
        // At grazing angles a long underwater path and the distant
        // rock face need to converge to the same scattered radiance.
        let horizonBlend=g.ocean.y*(1.-smoothstep(.11,.53,v.y))*smoothstep(8.,46.,dist);
        let diffuse=max(.21*deep+.79*smoothstep(61.,184.,dist),horizonBlend);
        if g.ocean.y>.5 && dist<40.{
            // Glancing light caught on changing folds. The two scales move
            // in different directions and disappear before subpixel aliasing.
            let swell=p*.83+g.eye.w*vec2<f32>(-.17,.055);
            let wav=swell+normal.xz*1.9+vec2<f32>(sin(swell.y),sin(swell.x))*.39;
            let edge=sea_noise(wav*2.4);
            let curl=sea_noise(vec2<f32>(wav.x+wav.y,wav.y-wav.x)*4.+vec2<f32>(.19,.24)*g.eye.w);
            let band=1.-smoothstep(.012,.12,abs(edge+.21*curl-.63));
            let crest=band*smoothstep(.34,.8,curl)*(1.-smoothstep(.019,.19,size));
            let facets=clamp(dot(slope,vec2<f32>(1.1,-.84))+.47,0.,1.);
            let glimmer=crest*(.19+.81*facets)*sunlit*(1.-.6*rain)*exp(-.084*dist);
            let light=mix(vec3<f32>(.42,.86,.96),vec3<f32>(.98,1.,.74),.24+.56*facets);
            color*=1.+.28*(edge-.5)*exp(-.044*dist);
            color+=glimmer*light*1.31;

            // Looking up, short ripples ride on the long swell. Reflected
            // sky appears in broken streaks beneath windward crests.
            let fetch=p+vec2<f32>(.16,-.063)*g.eye.w;
            let crossSea=vec2<f32>(.78*fetch.x+.62*fetch.y,-.62*fetch.x+.78*fetch.y);
            let strand=sea_noise(crossSea*vec2<f32>(.76,2.37)+slope*.53);
            let glint=sea_noise(crossSea*vec2<f32>(3.1,10.8)+1.25*slope+.31*strand);
            let silver=(1.-smoothstep(.019,.143,abs(.83*strand+.29*glint-.65)))*
                       smoothstep(.41,.86,glint+.22*normal.x);
            let rippleLight=(1.-smoothstep(.047,.145,size))*exp(-.099*dist);
            let shallowSun=sunlit*(1.-.58*rain)*rippleLight;
            let windowEdge=1.-smoothstep(.033,.27,abs(ci-.642));
            let pearl=vec3<f32>(.65,.92,.93);
            color*=1.+rippleLight*(.53*(strand-.50)+.13*(glint-.50));
            color+=shallowSun*pearl*(.28+.82*windowEdge)*silver;
            color+=pearl*windowEdge*rain*.013*rippleLight;
        }
        color+=tide_glints(p,o.world.y,dist,size,rain);
        return vec4<f32>(mix(color,sea_haze(v),max(seam*.23,diffuse)),1.);
    }

    let gap=max(0.,sea_depth(uv)-clip.w);
    let column=min(65.,gap*dist/max(.044,clip.w));
    let depth=column*max(.22,ci);
    let ndc=g.vp*vec4<f32>(normal.x,0.,normal.z,0.);
    let refUV=uv+ndc.xy*vec2<f32>(-.068,.068)*smoothstep(.0,1.4,column)*(1.-.98*high);
    let refractUV=mix(uv,refUV,sea_border(refUV)*smoothstep(.01,.38,sea_depth(refUV)-clip.w));
    let floorColor=textureSampleLevel(sceneColor,linearSampler,refractUV,0.).rgb;
    let lagoon=mix(vec3<f32>(.018,.37,.39),vec3<f32>(.003,.057,.129),smoothstep(1.,24.,depth));
    let lagoonTint=mix(vec3<f32>(1.),vec3<f32>(.66+.35*g.climate.x,.83+.31*g.climate.w,1.06-.18*g.climate.x),g.habitat.y);
    let shallows=g.ocean.y*g.biomes.y*(1.-smoothstep(1.,15.,depth));
    let scatter=mix(lagoon*lagoonTint,vec3<f32>(.027,.53,.447),shallows*.61)*(.22+.78*day)*(1.-.59*rain);
    var bottom=mix(floorColor,scatter,1.-exp(-vec3<f32>(.26,.076,.065)*column));
    if(g.ocean.y>.5 && ci>.035 && dist<92.){
        let through=sea_bottom(clip,v,normal,uv,bottom,high);
        bottom=mix(bottom,through,smoothstep(.053,.36,ci)*(1.-smoothstep(40.,92.,dist)));
    }
    let horizon=normalize(vec3<f32>(r.x,max(.006,r.y),r.z));
    var sky=sea_sky(horizon);
    let glint=clamp(dot(horizon,sun),0.,1.);
    let sunset=sea_evening();
    let radiance=sunlit+sky_direct()*(sunset*(1.-g.weather.x)*.55+.039*g.solar.w*(1.-day)*(1.-shade));
    let warm=mix(vec3<f32>(1.,.90,.68),vec3<f32>(1.,.41,.093),sunset);
    let gold=mix(warm,vec3<f32>(.409,.65,1.),g.solar.w*(1.-smoothstep(-.19,.015,g.solar.y)));
    sky+=gold*radiance*(13.*pow(glint,1160.)+.87*pow(glint,156.));
    if(g.ocean.y>.5){
        if(dist<193.){
            let shoreMirror=sea_mirror(o.world,clip,r,sky,false);
            sky=mix(sky,shoreMirror,1.-smoothstep(117.,193.,dist));
        }
        let spark=pow(glint,mix(1900.,310.,smoothstep(.0,.19,size)));
        let glitter=pow(glint,164.)*max(0.,1.-ci);
        sky+=gold*radiance*(spark*2.6+glitter*.42)*(1.-.57*rain);
    }else if(dist<110.){
        // Near the left and right framing edges the reflection often
        // extends beyond the captured color. Continue the nearby shore.
        let edge=smoothstep(.34,.49,abs(uv.x-.5));
        let qUV=vec2<f32>(clamp(uv.x,.017,.983),clamp(uv.y-max(.0,ci)*.70,.026,.962));
        let shore=1.-smoothstep(50.,103.,sea_depth(qUV));
        sky=mix(sky,sea_gloss(qUV,g.viewport.zw*vec2<f32>(3.,4.)),edge*shore*.88);
        sky=sea_trace(clip,r,sky,false);
    }
    var color=mix(bottom,sky,mix(fres,.38,smoothstep(65.,380.,dist)*(1.-high)));
    color=mix(color,bottom+vec3<f32>(.022,.084,.085)*(1.-smoothstep(1.,22.,depth))*day,high*.91);
    if g.lighting.w>1.5 && g.eye.y>3. {
        // From a ridge the raw depth buffer can jump directly from a
        // shallow crown to a trench. Integrate suspended sediment over
        // the ray, leaving a softer, blue-green shelf shoulder. Keep some
        // reflected sky even on steep rays and a little capillary shimmer.
        let wind=vec2<f32>(p.x*.71+p.y*.705,p.y*.71-p.x*.705);
        let bank=sea_noise(wind*.041+sea_noise(p*.016)*1.45);
        // Relate the underwater silhouette to the water plane, not a
        // fixed screen radius. Reject samples in front of the waterline.
        let shadeDepth=max(depth,.54*column);
        var shoal=exp(-(.061+.038*bank)*shadeDepth);
        if high>.22 && shadeDepth>3. && ci>.19 {
            var sum=0.;
            var weights=0.;
            let radius=clamp(2.3/max(.02,size),1.,14.);
            for (var j=0; j<10; j++){
                let a=f32(j)*2.399963;
                let at=uv+vec2<f32>(cos(a),sin(a))*radius*sqrt(.1+f32(j)*.10)*g.viewport.zw;
                let delta=sea_depth(at)-clip.w;
                let w=sea_border(at)*smoothstep(0.,1.8,delta);
                let d=clamp(delta*(dist/max(.1,clip.w))*max(.54,ci),0.,65.);
                sum+=w*exp(-(.068+.024*bank)*d);
                weights+=w;
            }
            shoal=mix(shoal,sum/max(weights,.001),.66*smoothstep(1.,6.,weights));
        }
        let turbid=mix(vec3<f32>(.006,.083,.155),vec3<f32>(.026,.331,.322),shoal);
        let mirror=vec3<f32>(.033,.075,.102)+sky*.071;
        let tint=(turbid*(.85+.23*bank)+mirror*.51)*(.14+.86*day)*(1.-.49*rain);
        let veil=smoothstep(3.,34.,g.eye.y)*smoothstep(1.1,7.8,shadeDepth)*(.48+.28*smoothstep(54.,231.,dist));
        color=mix(color,tint,veil);
        // Subpixel wind streaks are already integrated in the sky term.
    }
    let shore=1.-smoothstep(.025,.51,depth);
    let crest=smoothstep(.32,.66,o.world.y)*g.weather.x;
    if(g.ocean.y>.5){
        let white=sea_spindrift(p,o.world.y,size,rain,depth,dist,normal);
        let shallow=(1.-smoothstep(.46,1.26,depth))*smoothstep(.03,.39,ci);
        let face=max(.0,dot(normal,sun))*sky_direct();
        let froth=vec3<f32>(.79,.94,1.)*(.132+.72*day+.24*face*day+.07*white.y)*(1.-.46*rain);
        let crestlight=smoothstep(.06,.6,o.world.y+.13*normal.z);
        let forward=pow(max(.0,dot(v.xz,sun.xz)),4.)*sky_direct();
        color+=vec3<f32>(.007,.132,.126)*(shallow+crestlight*(.24+.83*forward))*(.21+.79*day)*(1.-fres);
        color=mix(color,froth,white.x);
        color+=tide_glints(p,o.world.y,dist,size,rain)*(1.+1.7*white.x);
    }else if(shore+crest>.003 && dist<87.){
        let q=p*3.9+.32*g.weather.z;
        let froth=sea_turbulence(q+sea_noise(p*2.7-.27*g.weather.z)*.7);
        let foam=smoothstep(.45,.67,froth+.39*shore-.16*sea_noise(q*6.));
        color=mix(color,vec3<f32>(.86,.97,1.)*(.12+.88*day)*(1.-.38*rain),foam*max(shore,crest)*.93);
    }
    if g.solar.w>.5 {
        let ringLight=vec3<f32>(.41,.56,.621)*(.18+.82*day+.42*sky_flash());
        color+=ringLight*(hits.z*.41+hits.w*.84)*(.39+.61*ci);
        color+=sky_flash()*vec3<f32>(.112,.191,.27)*(.41+.59*ci);
        color=mix(color,sky_haze(),1.-exp(-dist*(.018*g.forecast.z+.0023*g.forecast.w)));
    }
    if wash.z+wash.w>.001 {
        let grit=sea_noise(p*10.7-g.wash.w*1.6);
        let lit=(.13+.87*day)*(1.-.31*rain);
        color=mix(color,vec3<f32>(.53,.36,.17)*lit,(.14+.21*grit)*wash.w);
        color=mix(color,vec3<f32>(.85,.96,1.)*lit,(.18+.67*grit)*wash.z);
    }
    let mist=1.-exp(-dist*(.0017+.006*rain));
    color=mix(color,sky*.70,mist*.73*(1.-high*.89));
    if(g.ocean.y>.5 && g.eye.y>5.){
        color=mix(color,sea_outer(v),smoothstep(5.,20.,g.eye.y)*smoothstep(397.,1040.,dist));
    }
    return vec4<f32>(color,1.);
}
