#version 330 core
out vec4 FragColor;

in vec3 fragNormal;
in vec2 texCoord;
in vec4 clipPos;

uniform mat4 view;
uniform mat4 projection;
uniform mat4 model;

uniform vec2 uWindowSize;
uniform float uMinShading;
uniform float uMaxShading;

uniform float uCrossHatching;
uniform float uColorShading;

uniform vec3 uCameraPosition;

float line(float position, float phase, float width, float aa) {
    float period = mod(position, phase);
    float dist = abs(period - (phase / 2));
    return smoothstep((width / 2) - aa, (width / 2) + aa, dist);
}

void main() {
    vec3 N = fragNormal;
    vec3 L = normalize(vec3(0.0,1.0,1.0));

    float diffuse = max(0.01, max(0, dot(N, L)));
    float ambient = 0.1;

    float spacing = mix(uMinShading, uMaxShading, min(1.0, diffuse + ambient));
    float width = 1.0;
    float aa = 0.0005;

    float x = gl_FragCoord.x;
    float y = gl_FragCoord.y;

    float lines = line(x + y, spacing, width, aa);
    float lines2 = -1.0 + line(x - y, spacing, width, aa);
    

    vec3 color = vec3(0.2, 0.8, 0.6) 
        * mix(lines + lines2, 1.0, mix(diffuse, 1.0, 1.0 - uCrossHatching)) 
        * mix(min(1.0, diffuse + ambient), 1.0, 1.0 - uColorShading);
    // vec3 color = vec3(texCoord.x, 0.0, 0.0);
    FragColor = vec4(color, 1.0);
}