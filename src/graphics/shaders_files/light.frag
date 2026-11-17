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
    vec3 ambient = (light.ambient * vec3(0.05)) * material.ambient;
    vec3 norm = normalize(Normal);
    // diffuse
    if (has_normal_tex == 1) {
        vec4 normal_color = texture(normalTexture, TexCoord);
        norm = norm * (vec3(normal_color.r, normal_color.g, normal_color.b));
    }
    vec3 lightDir = normalize(light.position - FragPos);
    float diff = max(dot(norm, lightDir), 0.0);
    vec3 diffuse = light.diffuse * (diff * material.diffuse);

    // specular
    vec3 specular = vec3(0.0);
    vec3 viewDir = normalize(viewPos - FragPos);
    float spec = 1.0;
    if (diff > 0.0)
    {
        vec3 reflectDir = reflect(-lightDir, norm);
        spec = pow(max(dot(viewDir, reflectDir), 0.0), 16.0);
        specular = light.specular * (spec * material.specular);
    }

    ambient *= attenuation;
    diffuse *= attenuation;
    specular *= attenuation;

    vec3 result = (ambient + diffuse + specular);


    if (TexMode == 1) {
        // FragColor = vec4(result, 1.0) * vec4(0.2, 0.2, 0.2, 1.0);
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
            if (alpha_tex.a < 0.05)
                discard;
        }
        else {
            alpha_tex.a = material.d;
        }
        color_tex.a = alpha_tex.a;
        FragColor =  color_tex * vec4(result, 1.0);
    }
    else
        FragColor = vec4(normalize(norm) * 0.5 + 0.5, 1.0);
}
