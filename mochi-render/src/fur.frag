
layout(location=0) in vec3 q;
layout(location=1) in vec3 N;
layout(location=2) in vec2 st;
layout(location=3) in float contact;
layout(location=4) flat in vec3 attr;
#define part int(attr.x)
#define side attr.y
#define pad attr.z
layout(location=0) out vec4 frag;
#define base colors[0].rgb
#define stripe colors[1].rgb
#define milk colors[2].rgb
#define iris colors[3].rgb
#define corgi (coat==5)
const vec3 ink=vec3(.202,.112,.167);
const vec3 pink=vec3(1.,.52,.57);
const vec3 pale=vec3(1.,.85,.79);
float sq(float x){return x*x;}
float aa(float d){float w=max(.002,fwidth(d)*.55);return 1.-smoothstep(-w,w,d);}
float disc(vec2 p,vec2 r){return aa(length(p/r)-1.);}
float stroke(vec2 p,vec2 a,vec2 b,float r){
 vec2 v=b-a;
 return aa(length(p-a-v*clamp(dot(p-a,v)/dot(v,v),0.,1.))-r);
}
float oval(vec3 p,vec3 r){return aa(length(p/r)-1.);}
bool tabby(){return coat==1||coat==3;}
vec3 headPaint(vec3 p,vec2 uv){
 float x=abs(uv.x),y=uv.y;
 vec3 c=base;
 if(corgi){
  // A blaze that widens over the muzzle, then curls up around the cheeks.
  float blaze=.109+.075*exp(-sq((y-.61)/.29))+.30*exp(-sq((y+.29)/.27));
  float chin=-.39+.17*exp(-sq((x-1.13)/.43))+.28*exp(-sq(x/.46));
  chin+=.32*smoothstep(1.65,3.16,x);
  float white=max(aa(y-chin),disc(vec2(p.x,max(.59-p.z,0.)),vec2(blaze,.28)));
  c=mix(c,stripe,.28*smoothstep(.38,.96,y));
  c=mix(c,milk,white);
  float brow=disc(vec2(abs(p.x)-.50,y-.26+.22*(abs(p.x)-.50)),vec2(.122,.062));
  c=mix(c,vec3(1.,.83,.52),brow*.87*smoothstep(.2,.65,p.z));
 }else if(tabby()){
  // The three little forehead flames flow into a single crown.
  float u=p.x+.023*sin(4.*p.z);
  float crown=aa(length(vec2(u/.092,(p.z-.40)/.58))-1.);
  crown=max(crown,aa(length(vec2((abs(u)-.29+.09*p.z)/.077,(p.z-.38)/.50))-1.));
  crown*=smoothstep(.095,.20,y);
  float bands=0.;
  for(int i=0;i<2;i++){
   float j=float(i);
   float edge=y-.15+j*.26-.105*sin(1.55*x+.4)+.09*cos(3.1*x-.35);
   bands=max(bands,aa(length(vec2((x-1.84+j*.04)/(.95-.13*j),edge/(.088-.008*j)))-1.));
  }
  c=mix(c,stripe,max(crown,bands)*.86);
  float bib=aa(-.343+.184*exp(-sq(x/.325))-.103*x-.048*sin(x*4.2)-uv.y);
  c=mix(c,milk,(1.-bib)*(1.-smoothstep(1.32,2.26,x)));
 }else if(coat==2){
  float a=oval(p-vec3(.76,.61,.34),vec3(.70,.74,.92));
  float b=oval(p-vec3(-.66,.68,-.08),vec3(.58,.73,.94));
  float d=oval(p-vec3(-.05,.49,-.79),vec3(.57,.69,.47));
  c=mix(milk,base,max(a,d));c=mix(c,stripe,b);
 }else if(coat==0){
  c=mix(base,milk,1.-smoothstep(.28,.64,length(vec2(uv.x,y+.49))));
 }
 return c;
}
vec3 bodyPaint(vec3 p){
 vec3 c=base;
 if(corgi){
  float bib=aa(.28+.11*p.y-.46*p.y*p.y-.052*cos(6.*p.x)-p.z);
  float belly=aa(p.y+.49-.18*p.z-.07*cos(7.*p.z));
  // Red fades through apricot into two cream cheeks below the heart.
  float rise=p.y-.74+1.5*sq(p.x)/(1.+.5*sq(p.x));
  float rump=(1.-smoothstep(-.20,.16,rise))*(1.-smoothstep(-.78,-.42,p.z));
  // A cream halo sets the whole heart off from the red.
  float halo=length(vec2(p.x/.80,(p.y-.29)/.85));
  rump=max(rump,(1.-smoothstep(.66,1.02,halo))*step(p.z,0.));
  belly*=smoothstep(-.62,-.50,p.z);
  c=mix(c,stripe,.26*smoothstep(.34,.98,p.y));
  c=mix(c,milk,max(bib,max(belly,rump)));
  c*=1.-vec3(.074,.105,.094)*rump*exp(-sq(p.x/.13)-sq((p.y+.55)/.42));
 }else if(tabby()){
  float a=atan(p.x,p.y);
  for(int i=0;i<3;i++){
   float j=float(i)-1.;
   float b=p.z+j*.415+.065+.18*(1.-cos(a*2.1))*(.5+j*.34)+.02*sin(a*5.);
   c=mix(c,stripe,.82*aa(length(vec2(a/(1.35-j*.1),b/(.095+.018*j)))-1.));
  }
  float bib=aa(p.y+.66-.62*p.z-.19*p.z*p.z);
  c=mix(c,milk,bib);
 }else if(coat==2){
  float a=oval(p-vec3(-.70,.38,-.30),vec3(.64,.82,.64));
  float b=oval(p-vec3(.67,.67,.08),vec3(.78,.83,.71));
  float d=oval(p-vec3(.19,.29,-.92),vec3(.56,.56,.41));
  c=mix(milk,base,max(a,d));c=mix(c,stripe,b);
 }
 return c;
}
vec3 tailPaint(float t){
 vec3 c=base;
 // Paler than the back, warmer than the cheeks, so the heart reads on both.
 if(corgi)return mix(base,vec3(1.,.86,.60),.34);
 if(tabby()){
  float k=sin(27.*t-1.+.27*sin(6.283*st.x));
  c=mix(c,stripe,.84*aa(.05-k)*smoothstep(.133,.222,t));
  c=mix(c,milk,aa(.78-t+.018*sin(st.x*6.283)));
 }
 if(coat==2)c=mix(mix(stripe,base,aa(.48-t)),milk,aa(.792-t));
 if(coat==0)c=mix(base,milk,smoothstep(.68,.86,t));
 return c;
}
vec3 earPaint(){
 float r=st.x,h=st.y;
 vec3 c=(coat==2&&side<0.)?stripe:base;
 if(corgi){
  c=mix(c,stripe,.34*smoothstep(.52,.96,h));
  vec3 inner=mix(vec3(.8,.31,.32),vec3(1.,.69,.63),smoothstep(.10,.84,h));
  return mix(c,inner,1.-smoothstep(.62,.71,r));
 }
 c=mix(c,milk,.18*smoothstep(.65,.92,h));
 vec3 inside=mix(vec3(.87,.37,.46),vec3(1.,.69,.69),smoothstep(.12,.92,h));
 inside+=.053*(1.-smoothstep(.23,.70,r));
 return mix(c,inside,1.-smoothstep(.606,.69,r));
}
vec3 pawPaint(){
 vec3 c=coat==2?milk:base;
 // The backs of the thighs carry on the cream of the rump; the socks are white.
 if(corgi)c=mix(base,milk,part==2?max(max(1.-pad,smoothstep(.08,.16,-q.y)),smoothstep(-.70,.45,-q.z)):1.);
 if(tabby())c=mix(c,milk,part==2?smoothstep(.032,.342,-q.y+.04*sin(6.*q.x)):1.);
 if(part==3){
  vec2 p=q.xz;
  float b=disc(p-vec2(0.,-.18),vec2(.41,.32));
  b=max(b,disc(vec2(abs(p.x)-.425,p.y-.28),vec2(.17,.204)));
  b=max(b,disc(vec2(p.x,p.y-.452),vec2(.165,.21)));
  c=mix(c,pink,b*pad*smoothstep(.36,.62,-q.y));
 }
 return c;
}
vec3 smile(vec3 c,vec2 p){
 float x=abs(p.x),y=p.y+.454;
 float open=min(1.4,face.y);
 float top=y+.036-.10*sq(x/.29);
 float width=.265+.025*open;
 float rim=stroke(vec2(x,top),vec2(0.),vec2(width,0.),.024);
 float depth=(.03+.195*open)*(1.-sq(x/width));
 float gap=aa(max(top,-top-depth));
 c=mix(c,ink,max(rim,stroke(vec2(x,y),vec2(0.,.10),vec2(0.,-.028),.019)));
 c=mix(c,mix(ink,vec3(.54,.16,.23),smoothstep(.02,.18,-top)),gap);
 return c;
}
vec3 features(vec3 c,vec2 uv){
 float x=abs(uv.x),y=uv.y,sg=sign(uv.x);
 vec3 pencil=coat==4?pale:ink;
 if(corgi){
  float blush=length(vec2((x-.765)/.215,(y+.284)/.139));
  c=mix(c,vec3(1.,.46,.48),.57*(1.-smoothstep(.2,1.2,blush)));
 }else{
 // Watercolour cheeks and short whisker roots.
 float blush=length(vec2((x-.737)/.235,(y+.332)/.158));
 c=mix(c,vec3(1.,.46,.54),(coat==4?.46:.69)*(1.-smoothstep(.25,1.26,blush)));
 vec2 a=vec2(x,y);
 for(int i=0;i<2;i++){
  float j=float(i);
  vec2 s=vec2(.902+j*.012,-.302-j*.108);
  c=mix(c,pencil,.54*stroke(a,s,s+vec2(.232-.014*j,.037-.076*j),.0145));
 }
 float fleck=stroke(a,vec2(.683,-.331),vec2(.708,-.285),.013);
 fleck=max(fleck,stroke(a,vec2(.764,-.337),vec2(.79,-.295),.013));
 c=mix(c,vec3(1.,.94,.84),.54*fleck);
 }
 float open=face.x;
 vec2 e=corgi?vec2(uv.x-sg*.491,y+.056):vec2(uv.x-sg*.449,y+.089);
 vec2 k=vec2(e.x,e.y+.066);
 float shut=stroke(vec2(k.x,k.y-mix(.068,-.12,mood.x)*(sq(k.x/.162)-.5*mood.x)),vec2(-.162,0.),vec2(.162,0.),.029);
 vec2 lens=vec2(e.x/.197,(e.y+.06*(1.-open))/(.236*max(open,.04)));
 float rad=length(lens);
 vec2 z=lens-face.zw;
 float rim=aa(rad-1.);
 vec3 Iris=mix(iris*.43,iris*1.07,smoothstep(-.08,.89,-z.y));
 float pip=aa(length((z-vec2(0.,.12*(1.-mood.z)))/(vec2(.763,.754)*(1.-.42*mood.z)))-1.);
 vec3 eye=mix(Iris,mix(vec3(.075,.044,.102),vec3(.20,.115,.14),(1.-smoothstep(-.77,.55,z.y))),pip);
 eye=mix(eye,vec3(.122,.064,.103),smoothstep(.78,.99,rad));
 eye+=vec3(.105,.087,.13)*smoothstep(.18,.88,z.y);
 if(coat==4)eye=mix(eye,iris,.84*smoothstep(.815,.985,rad));
 float glint=disc(z-vec2(-.31,.386),vec2(.248,.222));
 glint=max(glint,disc(z-vec2(.298,-.27),vec2(.108,.099)));
 eye=mix(eye,vec3(1.,1.,.99),glint);
 // Seeing stars: a slowly turning spiral on a pale eye.
 float turn=fract(rad*1.75-atan(z.y,z.x*sg)/6.2832-mood.w*.16);
 float coil=smoothstep(.0,.12,turn)*(1.-smoothstep(.40,.52,turn));
 vec3 dazed=mix(vec3(1.,.97,.93),ink,max(coil,smoothstep(.86,.95,rad)));
 eye=mix(eye,dazed,mood.y);
 c=mix(c,pencil,shut*(1.-smoothstep(.0,.19,open)));
 c=mix(c,eye,rim*smoothstep(.0,.17,open));
 if(corgi)return smile(c,uv);
 // Curved split lip with a little tongue when springing.
 vec2 lip=vec2(x,y+.325);
 float mouth=face.y;
 vec2 m=vec2(x,y+.392+.05*mouth);
 float gap=disc(m,vec2(.092+.035*mouth,.123*mouth+.001));
 c=mix(c,mix(ink,pink,smoothstep(.0,.04,-m.y)),gap*smoothstep(.06,.26,mouth));
 float line=aa(abs(length(lip-vec2(.074,.0))-.074)-.017)*(1.-smoothstep(-.008,.014,lip.y));
 line=max(line,stroke(lip,vec2(0.,.037),vec2(0.,-.012),.014));
 c=mix(c,pencil,line);
 return c;
}
void main(){
 vec3 n=normalize(N);
 vec2 uv=vec2(atan(q.x,q.z),q.y);
 vec3 c=base;
 if(part==0)c=headPaint(q,uv);
 if(part==1)c=bodyPaint(q);
 if(part==2||part==3)c=pawPaint();
 if(part==4)c=tailPaint(st.y);
 if(part==5)c=earPaint();
 if(part==6)c=corgi?vec3(.164,.104,.143):vec3(.89,.37,.425);
 if(part==7){
  c=mix(vec3(1.,.34,.40),vec3(1.,.63,.67),smoothstep(-.15,.96,-q.y));
  c-=vec3(.14,.16,.11)*stroke(q.xy,vec2(0.,.92),vec2(0.,-.12),.065);
 }
 // Broad apricot key, lilac fill, and a soft grazing sheen on the nap.
 float key=dot(n,normalize(vec3(-.73,.91,.60)));
 float w=.82*smoothstep(-.61,1.,key)+.18*n.z;
 float edge=pow(1.-max(0.,n.z),2.);
 vec3 shadow=mix(vec3(.68,.51,.61),vec3(.81,.691,.822),.5+.5*n.x);
 vec3 lit=mix(c*shadow,c*vec3(1.018,1.014,1.008),w);
 float velvet=pow(max(0.,dot(n,normalize(vec3(.85,.64,-.28)))),3.);
 lit+=vec3(.073,.059,.048)*pow(max(key,0.),3.)*(1.12-c.b*.50);
 lit+=vec3(.106,.132,.18)*velvet;
 lit+=vec3(.176,.146,.155)*edge*(.66+.4*n.y);
 lit+=vec3(.128,.095,.076)*sq(max(0.,-n.y));
 lit*=1.-min(1.4,contact)*vec3(.167,.221,.232);
 lit+=vec3(.052,.034,.058)*smoothstep(.28,.94,key)*float(coat==4);
 if(part==0&&q.z>.08)lit=features(lit,corgi?q.xy:uv);
 if(part==6)lit+=.33*disc(q.xy-vec2(-.33,.39),vec2(.25,.185));
 float grain=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711,.005837))));
 frag=vec4(lit+(grain-.5)*.014,1.);
}
