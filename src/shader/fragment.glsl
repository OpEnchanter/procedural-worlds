#version 330 core
out vec4 FragColor;

in vec3 fragNormal;

void main() {
    vec3 N = fragNormal;
    vec3 L = normalize(vec3(0.0,0.0,1.0));

    float diffuse = max(0, dot(N, L));
    float ambient = 0.2;
    vec3 color = vec3(0.4, 0.9, 0.7) * min(1.0, ambient + diffuse);
    FragColor = vec4(color, 1.0);
}