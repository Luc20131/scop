#version 140

/**
-------------- outline vertex shader -------------

    author: Richman Stewart

    simple vertex shader that sets the position
    to the specified matrix and position while
    passing the vertex colour and tex coords
    to the fragment shader

**/

in vec3 aPos;
in vec2 aTexCoord;
in float aColor;

uniform mat4 transform;
uniform mat4 view;
uniform mat4 projection;

out vec4 v_colour;
out vec2 TexCoord;
out vec3 FragPos;


void main() {
   v_colour = vec4(aColor,aColor,aColor,1.0);
   TexCoord = vec2(aTexCoord.x, aTexCoord.y);

   FragPos = vec3(transform * vec4(aPos, 1.0));
   gl_Position = projection * view * vec4(FragPos, 1.0);
}
