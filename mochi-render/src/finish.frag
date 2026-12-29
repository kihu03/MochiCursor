
layout(location=0) in vec2 uv;
layout(location=0) out vec4 frag;
layout(set=0,binding=1) uniform texture2D atlas;
layout(set=0,binding=2) uniform sampler linearTap;
vec4 lookup(vec2 p){return textureLod(sampler2D(atlas,linearTap),p,0.);}
float heart(vec2 p){
 p.x=abs(p.x);p.y+=.55;
 if(p.x+p.y>1.)return length(p-vec2(.25,.75))-.3535;
 vec2 a=p-vec2(0.,1.),b=p-.5*max(p.x+p.y,0.);
 return sqrt(min(dot(a,a),dot(b,b)))*sign(p.x-p.y);
}
float star(vec2 p){
 float a=mod(atan(p.x,p.y)+.6283,1.2566)-.6283,r=length(p);
 vec2 q=r*vec2(cos(a),abs(sin(a)));
 vec2 e=vec2(.42*cos(.6283),.42*sin(.6283))-vec2(.85,0.);
 return dot(q-vec2(.85,0.),normalize(vec2(-e.y,e.x)))*-1.;
}
float bar(vec2 p,vec2 a,vec2 b){
 vec2 v=b-a;return length(p-a-v*clamp(dot(p-a,v)/dot(v,v),0.,1.));
}
float note(vec2 p){
 vec2 h=p-vec2(-.22,-.5);h.y+=.25*h.x;
 float d=length(h*vec2(1.,1.3))-.27;
 d=min(d,bar(p,vec2(.03,-.45),vec2(.03,.6))-.075);
 return min(d,bar(p,vec2(.03,.6),vec2(.42,.3))-.11);
}
float snore(vec2 p){
 float d=min(bar(p,vec2(-.42,.5),vec2(.42,.5)),bar(p,vec2(.42,.5),vec2(-.42,-.5)));
 return min(d,bar(p,vec2(-.42,-.5),vec2(.42,-.5)))-.13;
}
vec4 signs(vec2 p,float behind){
 vec4 sum=vec4(0.);
 for(int i=0;i<12;i++){
  vec4 m=marks[i],k=looks[i];
  if(k.y<=.0||k.w!=behind)continue;
  vec2 q=(p-m.xy)/m.z;
  if(dot(q,q)>4.)continue;
  float s=sin(k.z),c=cos(k.z);
  q=vec2(c*q.x+s*q.y,c*q.y-s*q.x);
  int sign=int(k.x);
  float d=sign==0?heart(q):sign==1?star(q):sign==2?note(q):snore(q);
  vec3 ink=sign==0?vec3(1.,.36,.48):sign==1?vec3(1.,.80,.24):sign==2?vec3(.46,.42,.93):vec3(.42,.58,.92);
  // A pale rim keeps them readable on any wallpaper.
  float w=1.3*span/(m.w*m.z);
  float body=clamp(.5-d/w,0.,1.),rim=clamp(.5-(d-.17)/w,0.,1.);
  vec4 one=vec4(mix(vec3(1.),ink,body),1.)*rim*k.y;
  sum=one+sum*(1.-one.a);
 }
 return sum;
}
void main(){
 vec4 pet=lookup(uv);
 vec4 over=signs((uv*2.-1.)*vec2(1.,-1.)*span,0.);
 if(pet.a>.999){frag=over+pet*(1.-over.a);return;}
 float d=0.;
 vec2 p=(uv*2.-1.)*vec2(1.,-1.)*span;
 for(int i=0;i<10;i++){
  vec4 s=ground[i];vec2 v=p-s.xy;
  v.y*=2.6;
  float k=dot(v,v)/s.z;d+=s.w*(.58*exp(-.91*k)+.49*exp(-2.71*k));
 }
 float a=min(.57,d);
 vec4 bg=vec4(shadowColor.rgb*a,a);
 if(border>.0){
  float edge=0.;
  for(int i=0;i<24;i++){
   float t=float(i)*.261799;
   vec2 r=border*vec2(cos(t),sin(t));
   edge=max(edge,lookup(uv+r).a);
   if(i%2==0)edge=max(edge,lookup(uv+.54*r).a);
  }
  bg=mix(bg,vec4(1.),edge);
 }
 vec4 under=signs(p,1.);
 bg=under+bg*(1.-under.a);
 frag=pet+bg*(1.-pet.a);
 frag=over+frag*(1.-over.a);
}
