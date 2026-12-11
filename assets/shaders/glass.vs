#version 330
in vec3 vertexPosition;
uniform mat4 mvp;
out vec3 world;
void main() {
    world = vertexPosition;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
