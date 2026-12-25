struct Lamp { pos:vec4f, color:vec4f }
struct Frame {
 vp:mat4x4f, ivp:mat4x4f,
 eye:vec4f, // xyz, seconds
 lens:vec4f, // resolution, number of lights, camera focus
 fx:vec4f, // hurt, slow, flash, title
 sky:vec4f, // time of night, rain, black, vignette
 sunlight:vec4f, // direction to light, district
 mood:vec4f, // fear level, power dip, flashes allowed, reserved
 lamp_pos:vec4f, // shoulder torch, switch
 lamp_dir:vec4f,
 light_vp:mat4x4f,
 lamps:array<Lamp,64>,
 tiles:array<vec4u,256>,
}
@group(0) @binding(0) var<uniform> f:Frame;
@group(0) @binding(1) var linear_sampler:sampler;
@group(0) @binding(2) var glyphs:texture_2d<f32>;
@group(0) @binding(3) var mirror:texture_2d<f32>;
@group(0) @binding(4) var scene:texture_2d<f32>;
@group(0) @binding(5) var glow:texture_2d<f32>;
@group(0) @binding(6) var art:texture_2d<f32>;
@group(0) @binding(7) var shadow_map:texture_depth_2d;
@group(0) @binding(8) var shadow_sampler:sampler_comparison;
@group(0) @binding(9) var mist_field:texture_2d<f32>;
fn district()->u32 { return u32(f.sunlight.w); }
struct Vert {
 @location(0) pos:vec3f, @location(1) normal:vec3f,
 @location(2) color:vec4f, @location(3) data:vec4f
}
struct Vary {
 @builtin(position) clip:vec4f, @location(0) p:vec3f, @location(1) n:vec3f,
 @location(2) col:vec4f,@location(3) data:vec4f
}
@vertex fn shadow_vs(a:Vert)->@builtin(position) vec4f {
 // Floating sign glyphs should never cast a rectangular shadow.
 if a.data.y==3. {return vec4f(2.,2.,2.,1.);}
 return f.light_vp*vec4f(a.pos,1.);
}
@vertex fn world(a:Vert)->Vary {return Vary(f.vp*vec4f(a.pos,1.),a.pos,a.normal,a.color,a.data);}
@vertex fn reflect_vs(a:Vert)->Vary {return Vary(f.vp*vec4f(a.pos*vec3f(1,-1,1),1.),a.pos,a.normal,a.color,a.data);}
@vertex fn ui_vs(a:Vert)->Vary {return Vary(vec4f(a.pos,1.),a.pos,a.normal,a.color,a.data);}
@fragment fn ui_fs(a:Vary)->@location(0) vec4f {
 let d=fwidth(a.data.zw);
 var cov=1.;
 if a.data.z>=0. {
    cov=0.;
    for(var i=0;i<4;i++){
      for(var j=0;j<4;j++){
        let o=(vec2f(f32(i),f32(j))-1.5)*.25;
        cov+=textureSampleLevel(glyphs,linear_sampler,a.data.zw+o*d,0.).r*.0625;
      }
    }
    cov=pow(cov,.78);
 }
 return vec4f(pow(a.col.rgb,vec3f(2.2)),a.col.a*cov);
}
fn hash(p:vec2f)->f32 {
 let p3=fract(vec3f(p.xyx)*vec3f(.1031,.1030,.0973));
 let h=p3+dot(p3,p3.yzx+33.33);
 return fract((h.x+h.y)*h.z);
}
fn noise(p:vec2f)->f32 {
 let i=floor(p);let t=fract(p);let w=t*t*(3.-2.*t);
 return mix(mix(hash(i),hash(i+vec2f(1,0)),w.x),mix(hash(i+vec2f(0,1)),hash(i+1.),w.x),w.y);
}
// All palette entries are in linear HDR space, before the film response.
struct Climate {
 zenith:vec3f, horizon:vec3f, fog:vec3f, density:f32,
 ambient:vec3f, direct:vec3f, disc:vec3f, radius:f32
}
fn climate()->Climate {
 switch district() {
   case 1u: {
     return Climate(vec3f(.002,.005,.01),vec3f(.078,.13,.116),vec3f(.029,.064,.063),.014,
        vec3f(.036,.065,.081),vec3f(.27,.42,.44),vec3f(.81,.55,.32),.052);
   }
   case 2u: {
     return Climate(vec3f(.016,.003,.014),vec3f(.19,.024,.035),vec3f(.076,.015,.027),.012,
        vec3f(.071,.042,.069),vec3f(.39,.23,.29),vec3f(1.73,.121,.051),.143);
   }
   case 3u: {
     return Climate(vec3f(.004,.009,.012),vec3f(.094,.16,.17),vec3f(.04,.08,.09),.014,
        vec3f(.046,.072,.083),vec3f(.4,.54,.59),vec3f(.75,.96,1.04),.046);
   }
   case 4u: {
     return Climate(vec3f(.014,.008,.013),vec3f(.29,.077,.026),vec3f(.095,.032,.019),.015,
        vec3f(.081,.048,.039),vec3f(.62,.241,.084),vec3f(1.2,.22,.04),.058);
   }
   case 5u: {
     return Climate(vec3f(.008,.004,.015),vec3f(.157,.042,.066),vec3f(.068,.029,.054),.011,
        vec3f(.074,.04,.087),vec3f(.52,.27,.25),vec3f(1.2,.32,.15),.078);
   }
   default: {
     return Climate(vec3f(.002,.006,.017),mix(vec3f(.049,.105,.126),vec3f(.17,.027,.028),f.sky.x),
        mix(vec3f(.021,.047,.064),vec3f(.091,.022,.027),f.sky.x),.012,
        vec3f(.041,.063,.089),vec3f(.29,.42,.52),vec3f(.99,1.16,1.18),.059);
   }
 }
}

fn skyshade(dir:vec3f)->vec3f{
 let id=district();
 let atmo=climate();
 let l=max(dir.y,.001);
 let t=f.eye.w;
 let uv=dir.xz/(l+.12);
 let cloud=uv*vec2f(1.,1.62)+vec2f(.017,.008)*t;
 let v=noise(cloud*1.5)*.56+noise(cloud*3.5)*.28+noise(cloud*8.2)*.16;
 let top=atmo.zenith*(1.22-.96*v);
 var color=mix(atmo.horizon,top,smoothstep(0.,.58,l+v*.087));
 let sun=select(f.sunlight.xyz,normalize(vec3f(-.29,.46,-1.)),id==0u);
 let angle=length(dir-sun);
 let radius=atmo.radius;
 let disc=1.-smoothstep(radius-.0017,radius+.0017,angle);
 let halo=.26*exp(-angle*angle*22.)+.16*exp(-abs(angle-radius)*35.);
 if id==4u {
    let soot=noise(uv*vec2f(3.,5.)+t*.025+v*1.3);
    let fire=pow(max(0.,1.-l),4.)*(.53+.42*sin(t*.6+uv.x*2.)+.46*soot);
    color*=.32+.9*smoothstep(.25,.65,v);
    color+=vec3f(.72,.117,.017)*fire;
 }else if id==3u {
    let arc=dir.y-.31-.12*sin(dir.x*5.+dir.z*2.+t*.07);
    let streaks=noise(vec2f(dir.x*84.+dir.z*29.+t*.11,t*.04));
    let veil=exp(-abs(arc)*7.)*smoothstep(-.04,.05,arc)*(.44+.62*streaks);
    color+=vec3f(.021,.072,.063)*veil;
 }else if id==5u {
    color+=vec3f(.128,.016,.039)*exp(-abs(l-.22)*7.)*smoothstep(.26,.68,v);
 }else if id==1u {
    color=mix(color,atmo.fog*1.43,.44*(1.-smoothstep(.03,.31,l+v*.04)));
 }
 if id==2u || id==3u || id==0u {
    let cell=dir.xz/(1.+l)*112.;
    let point=1.-smoothstep(.018,.105,length(fract(cell)-.5));
    color+=vec3f(.58,.74,1.)*point*step(.92,hash(floor(cell)))*smoothstep(.07,.52,l)*(1.-disc);
 }
 let cloud_cover=select(.94-.58*v,.43-.4*v,id==4u);
 var body=disc;
 if disc>0. && (id==0u || id==2u || id==3u) {
    let lunar=(dir.xy-sun.xy)/radius;
    let basalt=noise(lunar*3.8)*.74+noise(lunar*10.)*.26;
    let markings=smoothstep(.35,.69,basalt);
    body*=1.03-.19*markings-.14*smoothstep(.64,1.,angle/radius);
 }
 let storm=noise(cloud*4.3+1.9*v)*.45+noise(cloud*12.7+v)*.14+.41*v;
 color*=.28+.94*smoothstep(.27,.69,storm);
 color+=atmo.disc*(body+halo)*cloud_cover*(1.-.72*smoothstep(.52,.78,storm));
 return color;
}
fn haze(color:vec3f,p:vec3f,d:f32)->vec3f{
 let atmo=climate();
 let low=exp(-.22*max(0.,p.y*.72+f.eye.y*.28));
 var density=atmo.density*(1.+low*.46);
 if district()==1u || district()==4u {
    let drift=noise(p.xz*.028+vec2f(.043,.011)*f.eye.w);
    density*=1.+low*drift*.8;
 }
 // Keep local colour contrast in the plaza and distant detail from the roofs.
 let extinction=max(0.,d-3.)*density + .11*(1.-exp(-d*.032));
 return mix(atmo.fog,color,exp(-extinction));
}

fn visibility(p:vec3f,n:vec3f)->f32 {
 let q=(f.light_vp*vec4f(p+n*.029,1.)).xyz;
 let edge=max(abs(q.x),abs(q.y));
 if edge>=1. || q.z<=0. || q.z>=1. {return 1.;}
 let uv=q.xy*vec2f(.5,-.5)+.5;
 let dx=1./vec2f(textureDimensions(shadow_map));
 let z=q.z+.000046;
 var lit=0.;
 for(var i=0;i<4;i++){
   let d=array<vec2f,4>(vec2f(.29,.67),vec2f(-.67,.29),vec2f(-.29,-.67),vec2f(.67,-.29));
   lit+=textureSampleCompareLevel(shadow_map,shadow_sampler,uv+dx*d[i],z);
 }
 return mix(.25*lit,1.,smoothstep(.76,.99,edge));
}

// Oxidation and uneven power distribution. Reflections and their sources
// use the same per-building and per-circuit voltage.
fn voltage(p:vec3f,col:vec3f)->f32 {
    let building=floor(p.xz*.061);
    let feed=hash(building+floor(p.y*.295));
    let red=smoothstep(.09,.56,col.r-max(col.g,col.b));
    let sick=.55+.45*smoothstep(.025,.14,abs(sin(f.eye.w*.9+feed*153.)));
    let live=mix(.083,.57,smoothstep(.21,.72,feed));
    return mix(live*mix(1.,sick,step(.51,feed)),.76,red);
}
// A shoulder-mounted spot with a soft spill and a brighter central beam.
// This profile is shared by the surface and in-scattering calculations.
fn spot(p:vec3f)->f32 {
 let v=p-f.lamp_pos.xyz;
 let z=dot(v,f.lamp_dir.xyz);
 let d2=dot(v,v);
 let cone=z*inverseSqrt(max(.0001,d2));
 let beam=.33*smoothstep(.831,.949,cone)+.67*smoothstep(.937,.992,cone);
 return f.lamp_pos.w*beam*smoothstep(.1,.78,z)*(1.-smoothstep(12.,26.,z))/(1.+.029*d2);
}
fn outage()->f32 {
 return min(.98,.23*f.mood.x+.68*smoothstep(.66,1.,f.mood.x)+.32*f.mood.y);
}
fn ink(a:Vary)->vec3f{
 let uv=a.data.zw;
 let dx=dpdx(uv)*.27;
 let dy=dpdy(uv)*.27;
 var coverage=1.;
 if a.data.y==3. {
    coverage=.25*(textureSampleLevel(glyphs,linear_sampler,uv+dx+dy,0.).r
                 +textureSampleLevel(glyphs,linear_sampler,uv+dx-dy,0.).r
                 +textureSampleLevel(glyphs,linear_sampler,uv-dx+dy,0.).r
                 +textureSampleLevel(glyphs,linear_sampler,uv-dx-dy,0.).r);
    if coverage<.27 {discard;}
 }
 return a.col.xyz*a.col.xyz*min(1.,coverage*1.55);
}
// A signed distance along the posed body's long axis is packed into the
// dark emission channel by wither.rs. The mirror sees the same torn edge.
fn cinders(p:vec3f,front:f32,lit:vec3f)->vec3f {
 let uv=p.xz+vec2f(.51,-.83)*p.y;
 let swell=noise(uv*5.9);
 let grain=noise((uv+vec2f(p.y*.74,0.))*22.4+swell*.72);
 let ash=noise(uv*63.+grain);
 let d=front+.14*(swell-.5)+.066*(grain-.5)+.027*(ash-.5);
 if d<=0. {discard;}
 let charred=vec3f(.013,.006,.014)*(.55+grain)+lit*.09;
 let edge=1.-smoothstep(.002,.028,d);
 let cracks=(1.-smoothstep(.003,.037,abs(grain-.56)))*(1.-smoothstep(.032,.115,d));
 let heat=(edge+.43*cracks)*(.19+.81*smoothstep(.23,.82,ash));
 let fire=mix(vec3f(.93,.024,.009),vec3f(3.2,.75,.15),heat*heat);
 return mix(charred,lit,smoothstep(.027,.18,d))+fire*heat*f.mood.z;
}
@fragment fn reflection(a:Vary)->@location(0) vec4f{
 if a.p.y<.045||a.data.y==1.{discard;}
 let base=ink(a);
 var lit=base*(climate().ambient*1.55+max(0.,a.data.x)*voltage(a.p,base))*(1.-outage()*.87);
 if a.data.x < -1. {lit=cinders(a.p,a.data.x+2.,lit);}
 return vec4f(haze(lit,a.p,distance(a.p,f.eye.xyz)),1.);
}
@fragment fn painted(input:Vary)->@location(0) vec4f{
 var a=input;
 a.data.x=max(0.,input.data.x);
 // Derivatives must be evaluated before the glyph cutout.
 let dx=dpdx(a.p);
 let dy=dpdy(a.p);
 let sx=dpdx(a.data.zw);
 let sy=dpdy(a.data.zw);
 let footprint=abs(sx)+abs(sy);
 let base=ink(a);
 if a.col.a < .998 && fract(52.982 * fract(dot(floor(a.clip.xy),vec2f(.06711,.00584)))) > a.col.a {discard;}
 let kind=a.data.y;
 let flesh=kind==5.;
 let metal=kind==6.;
 let cloth=kind==7.;
 let actor=kind==2. || flesh || cloth || metal;
 let wet=a.data.y==1.;
 let p=a.p;
 let delta=f.eye.xyz-p;
 let d=length(delta);
 let view=delta/d;
 var n=normalize(a.n+vec3f(.00001));
 n=select(n,-n,dot(view,n)<0.);
 var uv=a.data.zw;
 var bevel=0.;
 if uv.x>1.5 && a.data.x==0. {
    uv.x-=2.;
    let det=sx.x*sy.y-sx.y*sy.x;
    let tu=(dx*sy.y-dy*sx.y)*sign(det);
    let tv=(dy*sx.x-dx*sy.x)*sign(det);
    let side=vec2f(length(tu),length(tv));
    let width=clamp(vec2f(select(.035,.008,actor))*abs(det)/max(side,vec2f(1e-10)),vec2f(.002),vec2f(.16));
    let local=uv-.5;
    let roll=smoothstep(.5-width-footprint*.42,vec2f(.5),abs(local));
    let w=sign(local)*roll*width/max(width,footprint*.67);
    let normal=tu*(w.x/max(side.x,1e-10))+tv*(w.y/max(side.y,1e-10));
    n=normalize(n+.88*normal);
    bevel=length(w);
 }
 let key=f.sunlight.xyz;
 let atmo=climate();
 let sun=visibility(p,n);
 let id=district();
 let rim=1.-clamp(dot(n,view),0.,1.);
 var L=atmo.ambient*(.72+.28*sun)+atmo.direct*max(0.,dot(n,key))*(.18+.82*sun);
 if id==4u { L+=vec3f(.28,.057,.009)*max(0.,.6-n.y)*(.87+.13*sin(f.eye.w*3.)); }
 let reflectedView=reflect(-view,n);
 let sheen=select(.021,select(.049,.24,metal),actor);
 var spec=atmo.direct*sun*(sheen*pow(max(0.,dot(reflectedView,key)),30.)+.073*bevel);
 let energy=1.-outage();
 L*=.82-.33*f.mood.x-.19*f.mood.y;
 if actor{
    let b=dot(n,normalize(vec3f(.45,.84,.3)));
    // Broad diffuse wrap and a narrow cool source behind the subject.
    let wrap=smoothstep(-.46,.65,b);
    L=mix(vec3f(.081,.089,.105),vec3f(.56,.63,.71),smoothstep(.02,.99,wrap));
    L+=atmo.direct*sun*max(0.,dot(n,key))*.38;
    L*=(.79+.21*sun)*(1.-.32*f.mood.x);
    let fringe=pow(rim,2.85)*(.16+.84*max(0.,dot(n,key)));
    spec+=mix(vec3f(.39,.61,.72),atmo.direct,.4)*fringe*1.43;
    if metal {
        spec+=mix(vec3f(.026,.034,.053),atmo.horizon,.48+.48*reflectedView.y)*(.34+.73*rim);
        L*=.76;
    }
    if cloth {spec*=.51;}
    if flesh {L*=vec3f(.89,.72,.82);}
 
 }
 let tile=vec2u(clamp(floor(p.xz/16.+8.),vec2f(0.),vec2f(15.)));
 let masks=f.tiles[tile.y*16u+tile.x].xy;
 for(var word=0u;word<2u;word++){
   var bits=masks[word];
   while bits!=0u {
    let i=word*32u+countTrailingZeros(bits);
    bits&=bits-1u;
    let l=f.lamps[i];
    let dp=l.pos.xyz-p;
    let sq=dot(dp,dp);
    if sq<l.pos.w*l.pos.w {
       let dis=sqrt(sq);
       let t=1.-dis/l.pos.w;
       let u=dp/max(.001,dis);
       let lamp=l.color.rgb*l.color.rgb;
       let red=smoothstep(.26,.75,lamp.r-lamp.b);
       let rgb=lamp*l.color.a*t*t*(.14+.86*energy)*mix(.50,.86,red);
       let nl=dot(n,u);
       L+=rgb*select(max(0.,.11+.86*nl),.04+.49*smoothstep(-.22,.85,nl),actor);
       if actor || bevel>.04 {
           let shine=max(0.,dot(reflectedView,u));
           spec+=rgb*sheen*pow(shine,select(23.,65.,metal));
       }
       if wet{
           let r=normalize(u+view);
           spec+=rgb*(.1*pow(max(0.,r.y),13.)+.55*pow(max(0.,r.y),84.));
       }
    }
   }
 }
 let beam=spot(p);
 let toLamp=normalize(f.lamp_pos.xyz-p+vec3f(.00001));
 let tungsten=vec3f(.98,.94,.83)*beam*(1.68+1.9*f.mood.x)*select(1.,.58*smoothstep(2.65,3.5,d),actor);
 L+=tungsten*(.105+.895*max(0.,dot(n,toLamp)));
 spec+=tungsten*sheen*pow(max(0.,dot(toLamp,reflectedView)),34.);
 var albedo=base;
 // Continuous local coordinates over each close-up mask. Damp surface
 // speckle is band-limited so it never sparkles as the wearer turns.
 if actor && uv.x < -10. {
    let face=vec2f(uv.x+16.,uv.y);
    let span=max(footprint.x,footprint.y);
    let fine=1.-smoothstep(.00085,.0047,span);
    let coarse=1.-smoothstep(.0048,.019,span);
    let stain=noise(face*27.+noise(face*74.)*.54);
    let wicking=noise(face*vec2f(99.,14.)+stain*.48);
    let pore=noise(face*441.);
    let inkline=(1.-smoothstep(.002,.036+span*12.,abs(stain-.49)))*fine;
    let pit=smoothstep(.76,.96,pore)*fine;
    let streak=pow(wicking,3.)*coarse;
    albedo*=1.+(.17*(stain-.48)-streak*.36)*coarse+((pore-.5)*.26-.33*pit)*fine;
    if flesh {
        albedo*=mix(vec3f(1.),vec3f(.58,.11,.21),inkline*.79);
        albedo*=mix(vec3f(1.),vec3f(1.,.54,.7),streak);
        spec+=vec3f(.08,.005,.012)*rim*rim;
    }else if metal || cloth {
        let line=noise(face*vec2f(49.,520.));
        albedo*=.98+fine*(line-.49)*.25;
        spec*=.89+.32*line*fine;
    }else{
        albedo*=1.-.29*inkline;
    }
    spec*=.88+.24*stain+fine*(pore-.5)*.64;
    spec+=vec3f(.091,.121,.154)*pit*smoothstep(.35,.91,n.y+rim*.64);
 }else if flesh {
    let veins=uv*vec2f(10.,6.);
    let field=noise(veins+noise(veins*1.71)*.92);
    let blood=1.-smoothstep(.013,.066,abs(field-.45));
    let detail=1.-smoothstep(.018,.07,max(footprint.x,footprint.y));
    albedo*=mix(vec3f(1.),vec3f(.56,.083,.15),blood*.82*detail);
    albedo*=.78+.42*field;
    spec*=.47+field*1.36;
    spec+=vec3f(.11,.004,.018)*rim*rim;
 }else if cloth {
    let fade=1.-smoothstep(.007,.043,max(footprint.x,footprint.y));
    let weave=sin(uv.x*163.)*sin(uv.y*221.);
    albedo*=.92+fade*(.069*weave+.11*noise(uv*13.));
 }else if metal {
    albedo*=.87+.22*noise(uv*vec2f(7.,87.));
 }

 // World-locked material layers. Runoff follows gravity, collects on ledges
 // and darkens the lower wall. Fade high frequencies with the pixel footprint.
 let uvWall=vec2f(p.x+p.z,p.y);
 let uvStone=mix(uvWall,p.xz,smoothstep(.38,.82,abs(n.y)));
 let detail=1.-smoothstep(.018,.085,max(length(dx),length(dy)));
 let matrix=noise(uvStone*1.34)+.33*noise(uvStone*5.81);
 let grit=noise(uvStone*25.21+matrix*.83);
 let oxide=noise(uvStone*vec2f(8.1,.66)+.53*matrix);
 if !actor && !wet && a.data.x<=0. {
    let crack=abs(noise(uvStone*3.6+vec2f(.42,.23)*matrix+grit*.087)-.48);
    let drips=noise(uvWall*vec2f(48.,1.3)+matrix*.23);
    let runoff=clamp((oxide-.22)*.91+drips*.5*detail,0.,1.)*(1.-abs(n.y));
    let rust=smoothstep(.91,1.22,matrix+.28*oxide+.20*grit);
    let scale=.55+.41*smoothstep(.1,.92,matrix);
    albedo=mix(albedo,vec3f(.129,.052,.026),rust*(.31+.37*detail));
    albedo*=scale*(1.-.58*runoff)*(.97-.32*detail*(1.-smoothstep(.003,.038,crack)));
    albedo*=1.-.63*exp(-abs(p.y)*1.9)*(.44+.7*oxide);
    spec*=.24+.72*grit;
 }
 if !actor && a.data.x>0. {
    albedo*=voltage(p,base)*(.58+.52*smoothstep(.06,.91,matrix+grit*.17));
 }
 if id==3u && !actor && a.data.x==0. && n.y>.65 {
    let settled=smoothstep(.63,.89,noise(p.xz*.87)+.16*noise(p.xz*6.));
    albedo=mix(albedo,vec3f(.36,.42,.4),settled*select(.41,.13,wet));
 }
 // Indirect spill from the player's flashlight, especially where the camera
 // sits against a wall or a wet roof absorbs the direct reflection.
 let spill=f.lamp_pos.w*(1.-smoothstep(1.8,12.,d));
 L+=vec3f(.16,.22,.26)*spill*select(1.,.35,actor);
 var c=albedo*(L+a.data.x);
 if wet{
    let uv=a.clip.xy/f.lens.xy;
    let grain=mix(hash(floor(p.xz*150.)),.5,smoothstep(4.,22.,d)*.79);
    let t=f.eye.w;
    let rip=noise(p.xz*vec2f(5.,32.)+vec2f(0,t*.9))-.5;
    let puddle=smoothstep(.24,.69,noise(p.xz*1.2)+rip*.22);
    let spread=(.008+.023*(1.-puddle))*(1.+abs(uv.y-.5));
    let q=uv+vec2f((grain-.5)*.003+rip*.003,rip*spread+sin(t+p.x)*.001);
    let reflected=textureSampleLevel(mirror,linear_sampler,q,0.);
    var glass=reflected.xyz*.42;
    for(var j=1;j<=3;j++){
        let v=vec2f(0.,f32(j)*spread*.55);
        glass+=.097*(textureSampleLevel(mirror,linear_sampler,q+v,0.).xyz+textureSampleLevel(mirror,linear_sampler,q-v,0.).xyz);
    }
    glass+=atmo.horizon*(1.-reflected.w)*.22;
    let reflectivity=select(1.,.52,id==3u || id==4u);
    c=c*(.65+grain*.45)+glass*(.125+.52*rim*rim)*(.24+puddle*.98)*reflectivity;
    // Corroded tarmac with pooled oil, aggregate and broken paving seams.
    let tar=abs(noise(p.xz*1.09+matrix*.39+grit*.065)-.547);
    let fissure=(1.-smoothstep(.002,.023,tar))*smoothstep(.37,.75,oxide)*detail;
    c*=mix(.48,1.18,puddle)*(.79+.31*grit)*(1.-fissure*.86);
    c+=vec3f(.021,.019,.018)*max(0.,grit-.53)*detail*(1.-puddle);
    spec*=(.10+.48*puddle+grain*.21)*(1.-fissure);
    
    if id<=1u {
       let tile=p.xz*2.;
       let k=hash(floor(tile));let life=fract(t*1.42+k*7.);
       let rd=length(fract(tile)-vec2f(.5));
       c+=vec3f(.085,.145,.18)*(1.-smoothstep(.0,.022,abs(rd-life*.38)))*(1.-life)*step(.59,k);
    }
 }
 if !actor && !wet && a.data.x==0. {
    let panel=vec2f(p.x+p.z,p.y+.17*p.z);
    let grime=noise(panel*vec2f(4.35,.73))*.6+noise(panel*19.)*.4;
    c*=.76+.39*grime;
    c*=1.-.22*exp(-abs(p.y)*4.);
 }
 if !actor && a.data.x>0. && a.data.y!=3.{
    let b=smoothstep(.60,.94,f.sky.x)*select(.58,1.,id==0u);
    let fade=select(.45,.87,base.r>base.g*1.5);
    let emergency=step(base.g*1.6+.05,base.r);
    c*=mix(1.,fade,b)*mix(energy,.91,emergency*.78);
 }
 // Local outages kill the saturated signage. Retain the eyes and the lamp.
 if !actor && !wet && a.data.x>0. {
     c*=mix(.92,select(.065,.235,district()==4u),smoothstep(.45,.98,f.mood.x))*(1.-.32*f.mood.y);
 }
 let z=1./a.clip.w;
 if input.data.x < -1. {
     return vec4f(haze(cinders(p,input.data.x+2.,c+spec),p,d),-z);
 }
 if kind==9. {return vec4f(haze(base*0.17,p,d),-z);}
 return vec4f(haze(c+spec,p,d),select(z,-z,actor));
}
// Advected turbulence on a rotating billboard. UVs travel with each plume,
// including in a paused simulation or a replay at a different frame rate.
fn plume(a:Vary)->vec4f {
 let uv=a.data.zw;
 let heat=a.data.x;
 let age=a.col.g*4.;
 let seed=a.col.r*97.;
 let drift=vec2f(seed+age*.24,seed*.38-age*(.84+heat*1.46));
 let field=uv*vec2f(1.28,1.03)+drift;
 let curl=vec2f(noise(field+2.71),noise(field*.83-1.37))-.5;
 let p=field+curl*(.92+heat*.48);
 let flow=noise(p)*.51+noise(p*2.14+age*.25)*.27+noise(p*4.21+seed)*.15+noise(p*8.49)*.07;
 let shape=length((uv+.23*curl)*vec2f(1.+heat*uv.y*.18,.93));
 let fuel=1.-shape+1.46*(flow-.5)-uv.y*.11;
 let mask=smoothstep(-.13,.44,fuel)*(1.-smoothstep(.66,1.,length(uv)))*a.col.a;
 let smoke=mix(vec3f(.009,.009,.015),vec3f(.077,.053,.048),flow*flow);
 let fire=heat*(.72*fuel+.61*flow+.06);
 var rgb=mix(smoke,vec3f(.68,.024,.004),smoothstep(.13,.43,fire));
 rgb=mix(rgb,vec3f(2.4,.26,.009),smoothstep(.37,.66,fire));
 rgb=mix(rgb,vec3f(4.72,1.73,.035),smoothstep(.58,.83,fire));
 rgb=mix(rgb,vec3f(6.,4.25,1.25),smoothstep(.8,1.14,fire));
 return vec4f(rgb*mask,mask*(1.-.37*smoothstep(.41,.84,fire)));
}
@fragment fn transparent(a:Vary)->@location(0) vec4f {
 if a.data.y==8. {return plume(a);}
 var fade=a.col.a;
 if a.data.y==4.{
    let r=length(a.data.zw);
    fade*=max(0.,exp(-r*r*6.)-.0025);
 }
 let add=a.data.x>0.;
 return vec4f(a.col.rgb*a.col.rgb*select(.7,a.data.x,add)*fade,select(fade,0.,add));
}
// A moving volume of anchored particles. Modulo wraps occur beyond the
// fade distance. The opaque pass supplies depth so roofs can occlude flakes.
struct Flake {
 @builtin(position) clip:vec4f,
 @location(0) uv:vec2f,
 @location(1) color:vec4f,
}
@vertex fn weather_vs(@builtin(vertex_index) i:u32, @builtin(instance_index) j:u32)->Flake {
 let seed=f32(j);
 let id=district();
 let t=f.eye.w;
 let rnd=vec3f(hash(vec2f(seed,3.4)),hash(vec2f(seed,7.3)),hash(vec2f(seed,33.1)));
 let offset=seed*3.17;
 let phase=t*(1.4+rnd.z)+offset;
 var motion=vec3f(.79,-.82-rnd.z*.55,.21)*t;
 var size=vec2f(.012+.025*rnd.x*rnd.x);
 var color=vec4f(.68,.94,1.18,.86);
 if id==2u {
    motion=vec3f(1.36,-.78-rnd.x*.39,.35)*t;
    size=vec2f(.059,.043*(.14+.86*abs(cos(phase))));
    color=vec4f(1.36,.127+.32*rnd.z,.37+.31*rnd.z,.87);
 }else if id==4u {
    motion=vec3f(.63,1.58+rnd.x*1.5,-.23)*t;
    size=vec2f(.008+.016*rnd.z,.023+.042*rnd.z);
    color=vec4f(4.4,.39+.87*rnd.z,.065,.64+.28*sin(phase));
 }else if id==5u {
    motion=vec3f(-.59,.42+rnd.z*.6,.32)*t;
    size=vec2f(.034);
    color=vec4f(2.,.49+rnd.z,1.72-rnd.z,.5+.38*sin(phase));
 }
 motion+=vec3f(.45*sin(phase*.62),.28*cos(phase*.58),.32*sin(phase*.81));
 let delta=(fract(rnd+(motion-f.eye.xyz)/34.+.5)-.5)*34.;
 let p=f.eye.xyz+delta;
 let d=length(delta);
 color.a*=smoothstep(.56,2.2,d)*(1.-smoothstep(10.,16.8,d))*smoothstep(.03,.38,p.y);
 let corners=array<vec2f,6>(vec2f(-1,-1),vec2f(1,-1),vec2f(1,1),vec2f(1,1),vec2f(-1,1),vec2f(-1,-1));
 let uv=corners[i];
 let a=select(phase,.25*sin(phase),id==4u);
 let axis=vec2f(cos(a),sin(a));
 let q=axis*uv.x*size.x+vec2f(-axis.y,axis.x)*uv.y*size.y;
 let right=normalize(vec3f(f.vp[0].x,f.vp[1].x,f.vp[2].x));
 let up=normalize(vec3f(f.vp[0].y,f.vp[1].y,f.vp[2].y));
 return Flake(f.vp*vec4f(p+right*q.x+up*q.y,1.),uv,color);
}
@fragment fn weather_fs(a:Flake)->@location(0) vec4f{
 let uv=a.uv;
 let r=length(uv);
 let id=district();
 var density=1.-smoothstep(.08,.97,r);
 if id==2u {
    let petals=length(vec2f(uv.x,uv.y*(1.+.48*uv.x)));
    density=(1.-smoothstep(.69,.94,petals))*(.66+.34*uv.y);
 }else if id==5u {
    density=pow(max(0.,1.-r),2.)+.54*exp(-26.*abs(uv.x*uv.y))*(1.-smoothstep(.36,1.,r));
 }
 let alpha=a.color.w*density;
 return vec4f(a.color.rgb*alpha,select(alpha,0.,id>=4u));
}

struct UV { @builtin(position) pos:vec4f,@location(0) uv:vec2f }
@vertex fn screen(@builtin(vertex_index) i:u32)->UV{
 let p=vec2f(f32((i<<1u)&2u),f32(i&2u));
 return UV(vec4f(2.*p-1.,0.,1.),vec2f(p.x,1.-p.y));
}
fn lamp_haze(p:vec3f)->vec3f {
 let tile=vec2u(clamp(floor(p.xz/16.+8.),vec2f(0.),vec2f(15.)));
 let masks=f.tiles[tile.y*16u+tile.x].xy;
 var color=vec3f(0.);
 for(var word=0u;word<2u;word++){
    var bits=masks[word];
    while bits!=0u {
       let i=word*32u+countTrailingZeros(bits);
       bits&=bits-1u;
       let l=f.lamps[i];
       let v=l.pos.xyz-p;
       let q=dot(v,v)/(l.pos.w*l.pos.w);
       let intensity=max(0.,1.-q)/(1.+20.*q);
       color+=l.color.rgb*l.color.rgb*(intensity*l.color.a);
    }
 }
 return min(color,vec3f(4.));
}

// Integrate light scattering up to the first opaque surface, at one third
// resolution. The stratified offset stays fixed between frames. The shadow
// comparison breaks up moonbeams at awnings, railings and passing actors.
@fragment fn atmosphere(a:UV)->@location(0) vec4f{
 let point=f.ivp*vec4f(a.uv*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.);
 let ray=normalize(point.xyz);
 let depth=abs(textureSampleLevel(scene,linear_sampler,a.uv,0.).w);
 let distanceToEnd=select(46.,min(46.,depth*length(point.xyz)),depth>.0001);
 let stepSize=distanceToEnd/14.;
 let jitter=.17+.66*hash(a.pos.xy);
 let t=f.eye.w;
 let atmo=climate();
 let fear=f.mood.x;
 let phase=.075+.48*pow(max(0.,dot(ray,f.sunlight.xyz)),7.);
 let gust=vec2f(-.17,.041)*t;
 var transmittance=1.;
 var scattering=vec3f(0.);
 for(var i=0;i<14;i++) {
    let dist=(f32(i)+jitter)*stepSize;
    let p=f.eye.xyz+ray*dist;
    let q=(f.light_vp*vec4f(p,1.)).xyz;
    let uv=q.xy*vec2f(.5,-.5)+.5;
    let vis=textureSampleCompareLevel(shadow_map,shadow_sampler,uv,q.z);
    let sun=mix(vis,1.,smoothstep(.79,.99,max(abs(q.x),abs(q.y))));
    let planar=p.xz+vec2f(.26,-.32)*p.y;
    let swirl=noise(planar*.29+gust)+.46*noise(planar*.79+gust*1.43);
    let layer=exp(-abs(p.y-.73)*.82);
    let cloud=layer*smoothstep(.46,1.13,swirl);
    let density=(.0024+.019*cloud)*(1.+fear*.79);
    let scatter=1.-exp(-stepSize*density);
    var lit=atmo.fog*.63+atmo.direct*(phase*sun);
    lit+=lamp_haze(p)*.25;
    lit*=1.-outage()*.68;
    lit+=vec3f(1.1,.98,.75)*spot(p)*(.84+fear*.48);
    scattering+=lit*scatter*transmittance;
    transmittance*=1.-scatter;
 }
 return vec4f(scattering,transmittance);
}

@fragment fn bloom(a:UV)->@location(0) vec4f{
 var v=vec3f(0.);
 let inv=1./vec2f(textureDimensions(scene));
 for(var x=-2;x<=2;x++){
    for(var y=-2;y<=2;y++){
        let sm=textureSampleLevel(scene,linear_sampler,a.uv+inv*vec2f(f32(x),f32(y))*1.5,0.).xyz;
        v+=max(sm-.48,vec3f(0.));
    }
 }
 return vec4f(v/25.,1.);
}
fn rain(p:vec2f,seed:f32)->f32{
 let t=f.eye.w;
 let x=(p.x+p.y*.128)*357.;
 let phase=hash(vec2f(floor(x),seed));
 let q=vec2f(x,p.y*5.9+phase-t*(3.8+seed));
 let id=floor(q);
 let uv=fract(q);
 let k=hash(id+seed);
 return step(.865,k)*(1.-smoothstep(.015,.26,abs(uv.x-.47)))*(1.-smoothstep(.01,.26,abs(uv.y-.35)))*.18;
}
fn film(c:vec3f)->vec3f{
 let v=max(vec3f(0.),c);
 return clamp((v*(2.51*v+.03))/(v*(2.43*v+.59)+.14),vec3f(0.),vec3f(1.));
}
@fragment fn composite(a:UV)->@location(0) vec4f{
 let uv=a.uv;
 let u=uv-.5;
 let radial=dot(u,u);
 let sz=1./f.lens.xy;
 let fxscale=max(.62,f.lens.y/1080.);
 let t=f.eye.w;
 // Title after the last cut. Backlit iron dust in a rain-darkened void.
 if f.sky.z>1.5 {
   let q=max(0.,t-47.);
   let p=u*vec2f(3.6,1.5);
   let turbulent=noise(p*3.+vec2f(3.9,-q*.09))*.62+noise(p*9.+vec2f(q*.03,0.))*.24+noise(p*23.)*.14;
   let vapor=noise(p*1.38+turbulent*.97-vec2f(q*.07,-q*.038));
   let halo=exp(-dot(p,p)*1.9)*(.2+.75*turbulent);
   let color=vec3f(.021,.0031,.0022)*pow(vapor,2.7)*(.12+halo*5.)+vec3f(.002,.004,.0047)*halo;
   let dust=rain(uv,.75)+.32*rain(uv*1.42,2.);
   let grain=(hash(a.pos.xy+floor(24.*t))-.5)*.0015;
   let flare=vec3f(.055,.006,.0013)*exp(-q*5.6);
   return vec4f(max(vec3f(0.),color+grain+(.003+dust*.19)*flare+dust*vec3f(.23,.05,.025)+flare*halo)*(1.-smoothstep(3.91,4.89,q)),1.);
 }
 var c=vec3f(0.);
 let id=district();
 var mist=0.;
 if id<=1u || f.fx.w>.5 {
    let rain_uv=uv+vec2f(select(0.,.22*uv.y,id==1u),0.);
    mist=rain(rain_uv,1.)+.53*rain(rain_uv*1.42,2.)+.37*rain(rain_uv*.55,3.);
 }
 if f.fx.w>.5{
     let pic=textureSampleLevel(art,linear_sampler,uv,0.).rgb;
     let cold=vec3f(.72,.84,.92)*dot(pic,vec3f(.21,.72,.07));
     c=mix(pic,cold,.47*(1.-smoothstep(.05,.4,pic.r-pic.g)))*(.14+.71*smoothstep(.075,.68,uv.x))*(1.-radial*1.32);
     c+=vec3f(.22,.45,.68)*mist*.45;
 }else{
    let center=textureSampleLevel(scene,linear_sampler,uv,0.);
    let z=abs(center.a);
    c=center.rgb;
    if z<.001{
       let ray=f.ivp*vec4f(2.*uv.x-1.,1.-2.*uv.y,0.,1.);
       c+=skyshade(normalize(ray.xyz));
    }
    var lights=vec3f(0.);
    var occlusion=0.;
    var blur=vec3f(0.);
    var edge=0.;
    var aa=vec3f(0.);
    let coc=select(0.,clamp(8.*abs(1.-f.lens.w/max(.01,z)),0.,9.),f.lens.w>0.);
    for(var i=0;i<12;i++){
      let angle=f32(i)*2.39996;
      let axis=vec2f(cos(angle),sin(angle))*sz*fxscale;
      let radius=sqrt((f32(i)+1.)/12.);
      let pt=uv+axis*radius;
      let neighbour=textureSampleLevel(scene,linear_sampler,pt,0.);
      lights+=textureSampleLevel(glow,linear_sampler,uv+axis*(1.5+radius*18.),0.).xyz;
      lights+=.52*textureSampleLevel(glow,linear_sampler,uv+axis*(5.+radius*55.),0.).xyz;
      if center.a<0. && abs(neighbour.a)-z>max(.047,z*.038){edge+=1.;}
      aa+=neighbour.xyz;
      if z>.1 && z<30. {
         let spread=clamp(31./z,2.3,16.);
         let offset=axis*spread*radius;
         let depth=abs(textureSampleLevel(scene,linear_sampler,uv+offset,0.).w);
         let gap=z-depth;
         occlusion+=smoothstep(.008,.068,gap)*(1.-smoothstep(.09,.41,gap))*step(.02,depth);
      }
      if coc>.0{
         blur+=textureSampleLevel(scene,linear_sampler,uv+axis*(coc*radius),0.).xyz;
      }
    }
    if z>.001 {c=mix(c,aa/12.,.17);}
    c*=1.-.058*occlusion;
    c*=1.-.39*smoothstep(.65,3.3,edge);
    c=mix(c,blur/12.,smoothstep(.4,2.6,coc)*.86);
    let air=textureSampleLevel(mist_field,linear_sampler,uv,0.);
    let distanceFade=select(1.,smoothstep(.35,5.,z),z>.001);
    c=mix(c,c*air.a+air.rgb,distanceFade);
    c+=lights*.021;
    // Restrained anamorphic halation on the brightest signs and fire.
    let flare=vec2f(25.*sz.x*fxscale,0.);
    let spread=textureSampleLevel(glow,linear_sampler,uv+flare,0.).rgb
              +textureSampleLevel(glow,linear_sampler,uv-flare,0.).rgb;
    c+=max(spread-.26,vec3f(0.))*vec3f(.022,.013,.007);
    // Keep the red alert local to the streets. Distant landmarks retain
    // their own district palette when the boss arrives.
    let alarm=f.sky.x*smoothstep(2.,16.,z)*select(.62,1.,id==0u);
    c*=mix(vec3f(1.),vec3f(.93,.65,.73),alarm);
    if id<=1u {
       let stormlight=.5+.5*sin(t*.81);
       c*=mix(vec3f(1.),vec3f(.76,.92,1.14),smoothstep(.95,1.35,f.sky.y)*(1.-.36*stormlight));
       let storm=max(0.,1.-abs(fract(t/14.2)-.79)*125.);
       let rain_tint=select(vec3f(.37,.56,.85),vec3f(.31,.75,.78),id==1u);
       c+=rain_tint*(storm*.15*f.mood.z+mist*f.sky.y*.81)*(1.+length(c)*.32);
    }
    let grade=array<vec3f,6>(vec3f(.95,1.,1.04),vec3f(.91,1.05,1.03),vec3f(1.07,.92,1.04),
                              vec3f(.9,1.055,1.04),vec3f(1.11,.925,.88),vec3f(1.06,.94,1.06));
    c*=grade[min(id,5u)];
    // Keep the reticle clear while threat drains the colour and light
    // around it. Emergency reds persist through a local power failure.
    let fear=f.mood.x;
    let pulse=pow(.5+.5*cos(t*8.3),7.);
    let corner=smoothstep(.037,.445,radial);
    let red=clamp(c.r-max(c.g,c.b),0.,1.);
    let luma=dot(c,vec3f(.2126,.7152,.0722));
    let cold=vec3f(.52,.83,.94)*luma;
    c=mix(c,cold,fear*(.18+.42*corner)*(1.-red));
    c*=1.-fear*corner*(.48+.16*pulse);
    let gloom=smoothstep(.40,.98,fear)*select(1.,.64,district()==4u);
    c*=mix(vec3f(.96,.98,1.),vec3f(.36,.48,.58),gloom*(1.-red*.84));
    c*=(.83+.17*smoothstep(.0,.68,luma));
    c+=vec3f(.038,.002,.004)*fear*corner*pulse;
    c=mix(c,c*vec3f(.47,1.4,1.65),f.fx.y);
    c+=vec3f(.5,.012,.023)*f.fx.x*radial*2.;
    // Bleached highlights, iron-blue shadows. Retain emergency lamps,
    // the rescue scarf and warm muzzle flash against a nearly drained city.
    let energy=dot(c,vec3f(.25,.65,.10));
    let crimson=smoothstep(.015,.31,c.r-max(c.g,c.b));
    let metal=mix(vec3f(.69,.93,1.03),vec3f(1.09,1.03,.87),smoothstep(.024,.55,energy));
    let chroma=mix(.45,.94,crimson);
    c=mix(metal*energy,c,chroma);
    c*=mix(vec3f(.70,.84,.87),vec3f(1.06,1.01,.94),smoothstep(.01,.41,energy));
    c=film(c*(.81+f.fx.z)*(1.-radial*f.sky.w*1.33));
    c=pow(c,vec3f(1.108,1.072,1.056));
    let adapt=f.lamp_pos.w*(.54+.46*fear)*select(.65,1.,id==1u);
    c+=adapt*vec3f(.004,.006,.0068)*smoothstep(.00024,.011,energy)*(1.-smoothstep(.035,.13,energy));

    c+=vec3f(.0008,.0012,.00142)*(1.-smoothstep(.002,.067,energy));
 }
 if f.sky.z < -0.5 {
    // The casebook uses a separate backdrop, keeping the actual model,
    // surface materials and foreground depth of field.
    let z=abs(textureSampleLevel(scene,linear_sampler,uv,0.).a);
    let fog=noise(u*vec2f(5.,4.)+vec2f(t*.013,-.2))*0.67+noise(u*11.-.018*t)*.33;
    let disk=u*vec2f(1.9,1.)-vec2f(.41,-.038);
    let halo=exp(-4.*dot(disk,disk));
    let bg=vec3f(.003,.004,.007)+vec3f(.11,.011,.006)*halo*(fog+.18);
    let far=max(1.-step(.01,z),smoothstep(9.2,11.7,z));
    c=mix(c,bg+c*.015+mist*.012,far);
 }
 let grain=(hash(a.pos.xy+floor(t*24.))-.5)*(.019+.008*f.mood.x);
 return vec4f((c+grain*sqrt(max(c,vec3f(.005))))*(1.-max(0.,f.sky.z)),1.);
}
