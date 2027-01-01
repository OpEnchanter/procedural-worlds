#version 330 core
out vec4 FragColor;

in vec3 fragNormal;
in vec2 texCoord;
in vec4 clipPos;
in vec4 fragPosLightSpace;
in vec3 fragColor;

uniform mat4 view;
uniform mat4 projection;
uniform mat4 model;

uniform vec2 uWindowSize;
uniform float uMinShading;
uniform float uMaxShading;

uniform float uCrossHatching;
uniform float uColorShading;
uniform int shadowFeathering;

uniform vec3 uCameraPosition;

uniform vec3 uLightDir;

uniform sampler2D shadowMap;

float CalculateShadow(vec4 fragPosLightSpace, int featherKernelSize) {
    vec3 projCoords = fragPosLightSpace.xyz / fragPosLightSpace.w;
    projCoords = projCoords * 0.5 + 0.5;

    float closestDepth = texture(shadowMap, projCoords.xy).r;
    float currentDepth = projCoords.z;
    if (currentDepth > 1.0 || projCoords.x > 1.0 || projCoords.x < 0.0 || projCoords.y > 1.0 || projCoords.y < 0.0) { return 0.0; }
    float bias = max(0.005 * (1.0 - dot(fragNormal, uLightDir)), 0.0005);

    float shadow = 0.0;
    vec2 texelSize = 1.0 / textureSize(shadowMap, 0);

    for (int x = -featherKernelSize; x <= featherKernelSize; ++x) {
        for (int y = -featherKernelSize; y <= featherKernelSize; ++y) {
            float pcfDepth = texture(shadowMap, projCoords.xy + vec2(x,y) * texelSize).r;
            shadow += currentDepth - bias > pcfDepth ? 1.0 : 0.0;
        }
    }
    shadow /= pow((2*shadowFeathering+1), 2);

    return shadow;
}

float line(float position, float phase, float width, float aa) {
    float period = mod(position, phase);
    float dist = abs(period - (phase / 2));
    return smoothstep((width / 2) - aa, (width / 2) + aa, dist);
}

void main() {
    vec3 N = fragNormal;
    vec3 L = normalize(uLightDir);

    float diffuse = max(0, dot(N, vec3(0.0, -1.0, 0.0)));
    float ambient = 0.2;

    float shadow = CalculateShadow(fragPosLightSpace, shadowFeathering);

    float lightIntensity = (ambient + diffuse - shadow);

    float spacing = mix(uMinShading, uMaxShading, max(0.0, min(1.0, lightIntensity)));
    float width = 1.0;
    float aa = 0.0005;

    float x = gl_FragCoord.x;
    float y = gl_FragCoord.y;

    float lines = line(x + y, spacing, width, aa);
    float lines2 = -1.0 + line(x - y, spacing, width, aa);

    vec3 color = vec3(0.2, 0.8, 0.6)
        * mix(lines + lines2, 1.0, mix(lightIntensity, 1.0, 1.0 - uCrossHatching))
        * mix(min(1.0, lightIntensity), 1.0, 1.0 - uColorShading);
    color = min(1.0, max(0.0, diffuse - ambient) + ambient) * fragColor;// * vec3(0.2, 0.8, 0.6);
    // vec3 color = vec3(texCoord.x, 0.0, 0.0);
    FragColor = vec4(color, 1.0);
}
