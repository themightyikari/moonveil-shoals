{
    // Render the release gallery along short camera paths relative to each lot.
    // Only runs in the offscreen review mode with a disposable world directory.
    if std::env::args().any(|a|a=="--town-film") {
        use std::io::Write;
        let mut file = std::fs::File::create_new("town.rgba").map_err(|e|e.to_string())?;
        let base=p.cam;
        for name in ["castle","gate","street","market","baker-close","forge","gemologist","hamlet","coast"] {
            let mut cam=base;
            let mut from:Vec3;
            let end:Vec3;
            let mut target:Vec3;
            let final_target:Vec3;
            let field:f32;
            if name=="market" {
                let (view,_) = town::district_visit(base,1).ok_or("No market")?;
                let forward=view.dir().with_y(0.).normalize();
                let right=forward.cross(Vec3::Y);
                from=view.eye-right*0.65;
                end=view.eye+forward*2.6+right*0.42;
                target=view.eye+forward*7.-right*0.6;
                final_target=target+right*1.4;
                field=68.;
            } else {
                let key=if name=="coast"{"castle"}else{name};
                let &(_,district,role,a,b)=shots.iter().find(|s|s.0==key).unwrap();
                let (anchor,f,_)=town::survey(district,role).ok_or("Missing lot")?;
                let local=|[x,y,z]:[f32;3]|anchor+f*z+Vec3::Y*y+Vec3::Y.cross(f)*x;
                from=local(a);
                target=local(b);
                match name {
                    "castle"=>{from=local([35.,32.,26.]);end=local([15.,27.,31.]);target=local([1.,1.,-23.]);field=64.;},
                    "gate"=>{from=local([4.,2.3,11.]);end=local([0.4,2.1,5.9]);field=69.;},
                    "street"=>{end=local([0.25,1.89,-12.]);field=71.;},
                    "baker-close"=>{
                        let id=homes.iter().find(|h|h.role==6).unwrap().id;
                        cam.t=82. - ((id ^ (id>>32))%997) as f32/997.*40.;
                        from=local([0.58,1.61,2.54]);end=local([-0.14,1.51,2.18]);
                        target=local([0.,1.38,1.15]);field=64.;
                    },
                    "forge"=>{end=local([-0.15,1.5,2.54]);field=67.;},
                    "gemologist"=>{end=local([0.05,1.48,2.72]);field=67.;},
                    "hamlet"=>{from=local([6.,12.,19.]);end=local([-3.,9.,16.]);field=69.;},
                    "coast"=>{from=local([-25.,21.,27.]);end=local([-37.,30.,20.]);target=local([0.,1.,-21.]);field=70.;},
                    _=>unreachable!()
                }
                final_target=target;
            }
            eprintln!("Film {name} starting at {from:?}");
            for j in 0..120 {
                let u=j as f32/119.;
                let t=0.55*u+0.45*u*u*(3.-2.*u);
                p.cam=aim_from(cam,from.lerp(end,t),target.lerp(final_target,t));
                p.cam.t+=j as f32/30.;
                p.cam.fov=field;
                town::life::set_clock(p.cam);
                r.ensure(p.cam)?;
                let shown=p.shown();
                p.update_tools(r,shown,true);
                let cmd=r.draw(shown,&gfx::view(out),false);
                let rgba=review::readback(&r.gpu,cmd,out);
                file.write_all(&rgba).map_err(|e|e.to_string())?;
                if j==60 {
                    gfx::renderer::save_png(Path::new(&format!("vista-{name}.png")),out.width(),out.height(),&rgba)?;
                }
                r.check()?;
            }
        }
        p.cam=base;
        town::life::set_clock(base);
    }
}
