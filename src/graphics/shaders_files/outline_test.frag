#version 140

/**
------------ one pass outline shader ------------

    author: Richman Stewart

    applies a gaussian blur horizontally and vertically
    behind the original texture and makes it black

------------------ use ------------------------

    outline_thickness - outline spread amount
    outline_colour - colour of the outline

**/

in float ourColor;
in vec2 TexCoord;

out vec4 FragColor;

uniform sampler2D diffuseTexture;
uniform float outline_thickness = .2;
uniform vec3 outline_colour = vec3(0.0, 0.0, 1.0);
uniform float outline_threshold = .5;

void main() {
    FragColor = texture(diffuseTexture, TexCoord);

    if (FragColor.a <= outline_threshold) {
        ivec2 size = textureSize(diffuseTexture, 0 );

        float uv_x = TexCoord.x * size.x;
        float uv_y = TexCoord.y * size.y;

        float sum = 0.0;
        for (int n = 0; n < 9; ++n) {
            uv_y = (TexCoord.y * size.y) + (outline_thickness * float(n - 4.5));
            float h_sum = 0.0;
            h_sum += texelFetch(diffuseTexture, ivec2(uv_x - (4.0 * outline_thickness), uv_y), 0).a;
            h_sum += texelFetch(diffuseTexture, ivec2(uv_x - (3.0 * outline_thickness), uv_y), 0).a;
            h_sum += texelFetch(diffuseTexture, ivec2(uv_x - (2.0 * outline_thickness), uv_y), 0).a;
            h_sum += texelFetch(diffuseTexture, ivec2(uv_x - outline_thickness, uv_y), 0).a;
            h_sum += texelFetch(diffuseTexture, ivec2(uv_x, uv_y), 0).a;
            h_sum += texelFetch(diffuseTexture, ivec2(uv_x + outline_thickness, uv_y), 0).a;
            h_sum += texelFetch(diffuseTexture, ivec2(uv_x + (2.0 * outline_thickness), uv_y), 0).a;
            h_sum += texelFetch(diffuseTexture, ivec2(uv_x + (3.0 * outline_thickness), uv_y), 0).a;
            h_sum += texelFetch(diffuseTexture, ivec2(uv_x + (4.0 * outline_thickness), uv_y), 0).a;
            sum += h_sum / 9.0;
        }

        if (sum / 9.0 >= 0.0001) {
            FragColor = vec4(outline_colour, 1.0);
        }
    }
}
