
layout(location=0) in vec3 pos;
layout(location=1) in vec3 norm;
layout(location=2) in vec2 uv;
layout(location=0) out vec3 q;
layout(location=1) out vec3 N;
layout(location=2) out vec2 st;
layout(location=3) out float contact;
layout(location=4) flat out vec3 attr;
#define part int(attr.x)
#define side attr.y
#define pad attr.z
#define view mat3(camera)
#define bodyFrame mat3(pieces[0])
#define headFrame mat3(pieces[1])
float occlude(vec3 p,vec3 n,vec4 s){
 vec3 d=s.xyz-p;
 float k=length(d)+.0001;
 float w=clamp((dot(n,d)/k+.92)*.73,0.,1.);
 float r=min(1.,s.w/k);
 vec3 key=normalize(vec3(-.54,1.,.25));
 float h=dot(view*d,key);
 float off=length(view*d-key*h);
 float shadow=smoothstep(-.19,.26,h)*(1.-smoothstep(.44*s.w,s.w+.40*k,off));
 return w*r*r*r+.57*shadow*smoothstep(.075,.40,s.w);
}
void main(){
 mat4 piece=pieces[gl_InstanceIndex];
 mat3 model=mat3(piece);
 vec3 shift=piece[3].xyz;
 attr=meta[gl_InstanceIndex].xyz;
 q=pos;st=uv;
 vec3 p=model*pos+shift;
 vec3 n=normalize(transpose(inverse(model))*norm);
 float a=0.;
 // Round the sockets where the moving limbs, ear backs and tail meet the coat.
 if(part==2 || part==4 || part==5) {
  bool ears=part==5;
  mat3 inv=inverse(ears?headFrame:bodyFrame);
  vec3 local=inv*(p-(ears?block[0].xyz:block[1].xyz));
  vec3 parent=normalize(transpose(inv)*local);
  float weight=1.-smoothstep(.97,1.19,length(local));
  if(ears)weight*=smoothstep(.84,1.17,uv.x);
  if(part==4 && coat==5){
   // Only the rim that sinks into the rump; the heart itself stands proud.
   weight=smoothstep(.40,.62,uv.y);
   a=.95*weight;
  }else if(part==4)weight*=1.-smoothstep(.20,.34,uv.y);
  n=normalize(mix(n,parent,.78*weight));
 }
 N=view*n;
 vec3 v=view*(p-center);
 gl_Position=vec4(v.xy/span,0.5-v.z*.105,1.);
 if(part!=0)a+=occlude(p,n,block[0]);
 if(part!=1)a+=occlude(p,n,block[1]);
 if(part!=2&&part!=3)for(int i=2;i<6;++i)a+=occlude(p,n,block[i])*.54;
 if(part!=4)for(int i=6;i<10;++i)a+=occlude(p,n,block[i])*.56;
 a+=.81*(1.-smoothstep(.0,.23,p.y));
 contact=min(1.35,a)*(part==6?.0:part==5?.55:part==3?.385:part==2?.68:part==4?.71:1.);
}
