#version 330 core
layout (location = 0) in vec3 aPos;
layout (location = 1) in vec3 aNormal;
layout (location = 2) in vec2 aTexCoord;

uniform mat4 view;
uniform mat4 projection;
uniform mat4 model;

out vec3 fragNormal;
out vec2 texCoord;

out vec4 clipPos;

void main() {
    clipPos = projection * view * model * vec4(aPos, 1.0);
    gl_Position = clipPos;
    fragNormal = mat3(model) * aNormal;
    texCoord = aTexCoord;
}