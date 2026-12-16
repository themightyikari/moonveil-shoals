// Inline DXR 1.1. Reconstruct the visible surface from the jittered raster depth.
// Color is the aquarium's display-encoded scene before DLSS, bloom already included.
RaytracingAccelerationStructure tank : register(t0);
Texture2D<float4> scene : register(t1);
Texture2D<float> depth : register(t2);
RWTexture2D<unorm float4> lit : register(u0);
cbuffer Params : register(b0) {
    column_major float4x4 inverseVP;
    column_major float4x4 VP;
    float4 eyeTime;
    float4 sun;
    float4 sunColor;
    float4 settings; // shadow, contact, gloss, samples
    float4 water; // surface Y, haze coefficient, roughness, contact radius
};
float3 localAt(int2 p, uint2 size) {
    p=clamp(p,0,int2(size)-1);
    float2 ndc=(p+0.5)/float2(size)*float2(2,-2)+float2(-1,1);
    float4 w=mul(inverseVP,float4(ndc,depth[p],1));
    return w.xyz/w.w;
}
float3 at(int2 p,uint2 size) {
    return localAt(p,size)+(water.y<0 ? eyeTime.xyz : float3(0,0,0));
}
float3 closer(float3 a,float3 b){ return dot(a,a)<dot(b,b)?a:b; }
float trace(float3 p,float3 d,float limit,out uint objectID) {
    RayDesc ray;
    ray.Origin=p;
    ray.Direction=d;
    ray.TMin=0.018;
    ray.TMax=limit;
    RayQuery<RAY_FLAG_FORCE_OPAQUE | RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> query;
    query.TraceRayInline(tank,RAY_FLAG_NONE,255,ray);
    while(query.Proceed()) {}
    bool hit=query.CommittedStatus()==COMMITTED_TRIANGLE_HIT;
    objectID=hit?query.CommittedInstanceID():0;
    return hit?query.CommittedRayT():limit;
}
// Use the actual visible material when possible. Off-camera hits use submerged
// diffuse colors. Visibility is always determined by the world-space BVH.
float3 reflectedColor(float3 p,float3 d,uint2 size,float3 sky) {
    uint id;
    float dist=trace(p,d,48,id);
    if(dist>=48) return sky;
    float3 hit=p+d*dist;
    float4 clip=mul(VP,float4(hit,1));
    float2 uv=clip.xy/clip.w*float2(0.5,-0.5)+0.5;
    float3 color=id>=2 ? float3(.10,.26,.32):float3(.035,.075,.116);
    if(clip.w>0 && all(uv>=0) && all(uv<1)) {
        int2 texel=int2(uv*size);
        float err=length(at(texel,size)-hit);
        color=lerp(color,scene[texel].rgb,1-smoothstep(0.15,1.3,err));
    }
    return lerp(sky,color,exp(-dist*max(0.018,abs(water.y)*0.5)));
}
#define REEF_ROOT "RootConstants(num32BitConstants=52,b0),SRV(t0),DescriptorTable(SRV(t1,numDescriptors=2),UAV(u0))"
[RootSignature(REEF_ROOT)]
[numthreads(8,8,1)]
void main(uint3 tid:SV_DispatchThreadID) {
    uint2 size;
    scene.GetDimensions(size.x,size.y);
    if(any(tid.xy>=size)) return;
    int2 pix=tid.xy;
    float4 src=scene[pix];
    if(depth[pix]>=0.999999) {lit[pix]=src;return;}
    float3 p=at(pix,size);
    float3 V=normalize(eyeTime.xyz-p);
    float3 local=localAt(pix,size);
    float3 dx=closer(local-localAt(pix-int2(1,0),size),localAt(pix+int2(1,0),size)-local);
    float3 dy=closer(local-localAt(pix-int2(0,1),size),localAt(pix+int2(0,1),size)-local);
    float3 N=cross(dx,dy);
    if(dot(N,N)<1e-13){lit[pix]=src;return;}
    N=normalize(N);
    if(dot(N,V)<0) N=-N;
    bool island=water.y<0;
    float height=water.x;
    if(island){
        float2 q=p.xz;
        float a=(.16+.43*sunColor.w)*(.23+.77*smoothstep(31.,79.,length(q*float2(.85,1.))-max(0.,q.y)*.28));
        float t=eyeTime.w;
        height=a*(sin(dot(q,float2(.255,.169))-1.73*t)+.47*sin(dot(q,float2(-.34,.408))-2.28*t)+.22*sin(dot(q,float2(.835,.233))-2.92*t)+.09*sin(dot(q,float2(-.62,1.21))-3.65*t));
    }
    bool surface=abs(p.y-height)<0.055;
    if(surface && !island){
        float t=eyeTime.w;
        float2 ripple=sin(p.xz*float2(1.15,1.43)+t*float2(.55,-.66))
                     +0.38*cos(p.zx*float2(3.1,4.4)+t*.76);
        N=normalize(float3(ripple.x*.071,-1,ripple.y*.06));
    }
    float3 origin=p+N*(island?.056:.034);
    float3 T=normalize(cross(N,abs(N.y)<.92?float3(0,1,0):float3(0,0,1)));
    float3 B=cross(N,T);
    float3 L=-normalize(sun.xyz);
    float3 R=reflect(-V,N);
    float3 sky=lerp(float3(.018,.054,.107),float3(.17,.51,.67),saturate(R.y*.68+.39));
    float3 refl=0;
    float shade=0, occlusion=0;
    uint count=(uint)settings.w;
    for(uint i=0;i<count;i++){
        float x=(i+.5)/count;
        float a=2.39996323*i;
        float2 u=float2(cos(a),sin(a))*sqrt(x);
        float3 offset=T*u.x+B*u.y;
        uint obj;
        if(!surface && settings.x>0 && dot(N,L)>0) {
            float3 lightDir=normalize(L+float3(u.x,0,u.y)*.115);
            float reach=max(.08,(water.x-p.y)/max(.05,lightDir.y));
            float blocker=trace(origin,lightDir,reach,obj);
            shade+=blocker<reach ? exp(-.04*blocker):0;
        }
        if(!surface && settings.y>0) {
            float3 dir=normalize(offset+N*sqrt(1-x));
            float hit=trace(origin,dir,water.w,obj);
            occlusion+=1-smoothstep(0,water.w,hit);
        }
        if(settings.z>0) {
            float3 dir=normalize(R+offset*water.z*(surface?.22:1));
            refl+=reflectedColor(origin,dir,size,sky);
        }
    }
    float3 color=src.rgb;
    float fade=1-smoothstep(26,65,length(p-eyeTime.xyz));
    if(!surface) {
        float damp=(.42*settings.x*shade*saturate(dot(N,L)*1.65)+.53*settings.y*occlusion)/count;
        color*=1-saturate(damp)*float3(1,.88,.72);
    }
    float fresnel=pow(1-saturate(abs(dot(N,V))),3);
    float weight=surface?(.44+.43*fresnel):(.058+.34*fresnel);
    color=lerp(color,refl/count,settings.z*weight);
    lit[pix]=float4(lerp(src.rgb,color,fade),src.a);
}
