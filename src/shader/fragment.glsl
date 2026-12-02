#version 330 core
out vec4 FragColor;

in vec3 fragNormal;
in vec2 texCoord;

uniform vec2 uWindowSize;
uniform float uMinShading;
uniform float uMaxShading;

uniform float uCrossHatching;
uniform float uColorShading;

float line(float position, float phase, float width, float aa) {
    float period = mod(position, phase);
    float dist = abs(period - (phase / 2));
    return smoothstep((width / 2) - aa, (width / 2) + aa, dist);
}

void main() {
    vec3 N = fragNormal;
    vec3 L = normalize(vec3(0.0,0.0,1.0));

    float diffuse = max(0.01, max(0, dot(N, L)));
    float ambient = 0.1;

    float spacing = mix(uMinShading, uMaxShading, min(1.0, diffuse + ambient));
    float width = 0.00085;
    float aa = 0.00005;

    float x = texCoord.x;
    float y = texCoord.y;

    float lines = line(x + y, spacing, width, aa);
    float lines2 = -1.0 + line(x - y, spacing, width, aa);
    

    vec3 color = vec3(0.2, 0.8, 0.6) 
        * mix(lines + lines2, 1.0, mix(diffuse, 1.0, 1.0 - uCrossHatching)) 
        * mix(min(1.0, diffuse + ambient), 1.0, 1.0 - uColorShading);
    // vec3 color = vec3(texCoord.x, 0.0, 0.0);
    FragColor = vec4(color, 1.0);
}