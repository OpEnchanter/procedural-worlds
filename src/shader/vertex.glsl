#version 330 core
layout (location = 0) in vec3 aPos;
layout (location = 1) in vec3 aNormal;

uniform mat4 view;
uniform mat4 projection;
uniform mat4 model;

out vec3 fragNormal;

void main() {
    gl_Position = projection * view * model * vec4(aPos, 1.0);
    vec4 v4Norm = model * vec4(aNormal, 1.0);
    fragNormal = normalize(vec3(v4Norm.x, v4Norm.y, v4Norm.z));
}