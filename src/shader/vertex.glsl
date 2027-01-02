#version 330 core
layout (location = 0) in vec3 aPos;
layout (location = 1) in vec3 aNormal;
layout (location = 2) in vec3 aColor;
layout (location = 3) in vec2 aTexCoord;
layout (location = 4) in float aLightLevel;

uniform mat4 view;
uniform mat4 projection;
uniform mat4 model;
uniform mat4 lightSpaceMatrix;

out vec3 fragNormal;
out vec2 texCoord;
out vec4 fragPosLightSpace;
out vec3 fragPos;
out vec3 fragColor;
out float fragLightLevel;

out vec4 clipPos;

void main() {
    fragNormal = mat3(model) * normalize(aNormal);
    fragPos = vec3(model * vec4(aPos, 1.0));
    fragPosLightSpace = lightSpaceMatrix * vec4(fragPos, 1.0);
    clipPos = projection * view * vec4(fragPos, 1.0);
    gl_Position = clipPos;
    texCoord = aTexCoord;
    fragColor = aColor;
    fragLightLevel = aLightLevel;
}
