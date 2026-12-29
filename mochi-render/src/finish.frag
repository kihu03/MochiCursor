
layout(location=0) in vec2 uv;
layout(location=0) out vec4 frag;
layout(set=0,binding=1) uniform texture2D atlas;
layout(set=0,binding=2) uniform sampler linearTap;
vec4 lookup(vec2 p){return textureLod(sampler2D(atlas,linearTap),p,0.);}
void main(){
 vec4 pet=lookup(uv);
 if(pet.a>.999){frag=pet;return;}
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
 frag=pet+bg*(1.-pet.a);
}
