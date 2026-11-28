#version 330 core
out vec4 FragColor;

// flat in float ourColor;
in vec2 TexCoord;
in vec3 Normal;

uniform int has_ambientTexture;
uniform sampler2D ambientTexture;
uniform int has_diffuseTexture;
uniform sampler2D diffuseTexture;
uniform int has_alpha_tex;
uniform sampler2D alphaTexture;
uniform int has_normal_tex;
uniform sampler2D normalTexture;
uniform int has_metalness_tex;
uniform sampler2D metalnessTexture;

flat in int TexMode;

struct Light {
    vec3 position;
    vec3 ambient;
    vec3 diffuse;
    vec3 specular;

    float constant;
    float linear;
    float quadratic;

    vec3 color;
};

uniform Light light;
// uniform vec3 objectColor;
uniform vec3 lightColor;

uniform vec3 viewPos;

in vec3 FragPos;

float distance = length(light.position - FragPos);
float attenuation = 1.0 / (light.constant + (light.linear * distance) + (light.quadratic * distance * distance));

struct Material {
    vec3 ambient;
    vec3 diffuse;
    vec3 specular;
    float d;
};

uniform Material material;

void main()
{
        vec4 color_tex = vec4(1.0);
        if (has_diffuseTexture == 1) {
          color_tex = texture(diffuseTexture, TexCoord);
        }
        else {
            color_tex = vec4(1.0,1.0,1.0,1.0);
        }
        vec4 alpha_tex;
        if (has_alpha_tex == 1) {
            alpha_tex = texture(alphaTexture, TexCoord);
            if (alpha_tex.a == 0.0)
                discard;
        }
        else {
            alpha_tex.a = material.d;
        }
        color_tex.a = alpha_tex.a;
        FragColor =  color_tex;
}
