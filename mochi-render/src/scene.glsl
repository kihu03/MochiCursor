#version 450
layout(std140, set=0, binding=0) uniform Scene {
 mat4 camera;
 mat4 pieces[15];
 vec4 meta[15];
 vec4 block[10];
 vec4 colors[4];
 vec4 face;
 vec4 params;
 vec4 ground[10];
 vec4 shadowColor;
 vec4 mood;
 vec4 marks[12];
 vec4 looks[12];
};
#define span params.x
#define center vec3(0.,params.y,0.)
#define coat int(params.z)
#define border params.w
