#version 330
// v13_lightshader: 정점 셰이더. 법선 속성은 쓰지 않는다(rlgl 즉시 모드 draw_cube 는 법선을 저장하지 않는다).
// 월드 위치만 프래그먼트로 넘기고, 면 법선은 프래그먼트에서 도함수로 구한다.
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec4 vertexColor;
uniform mat4 mvp;
uniform mat4 matModel;
uniform int uWorldMode; // 0 matModel*pos, 1 pos 그대로, 2 fs 에서 깊이로 복원
out vec2 fragTexCoord;
out vec4 fragColor;
out vec3 fragWorld;
void main()
{
    fragTexCoord = vertexTexCoord;
    fragColor = vertexColor;
    vec4 wpos = (uWorldMode == 1) ? vec4(vertexPosition, 1.0) : (matModel * vec4(vertexPosition, 1.0));
    fragWorld = wpos.xyz;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
