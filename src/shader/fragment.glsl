#version 330 core
out vec4 FragColor;

in vec3 fragNormal;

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

    float spacing = round(mix(uMinShading, uMaxShading, min(1.0, diffuse + ambient)));
    float width = 1.0;
    float lines = line(gl_FragCoord.x + gl_FragCoord.y, spacing, width, 0.5);
    float lines2 = -1.0 + line(gl_FragCoord.x - gl_FragCoord.y, spacing, width, 0.5);
    

    vec3 color = vec3(0.2, 0.8, 0.6) 
        * mix(lines + lines2, 1.0, mix(diffuse, 1.0, 1.0 - uCrossHatching)) 
        * mix(min(1.0, diffuse + ambient), 1.0, 1.0 - uColorShading);
    FragColor = vec4(color, 1.0);
}