#version 330
// v13_lightshader: 픽셀 단위 조명(공포 연출용). 소수의 높은 대비 광원, 짙은 어둠, 거리 안개,
// 면 방향별 고정 음영, 모서리 가짜 AO, 손전등 원뿔(경계가 또렷함), 집별 광원 색, 약한 톤 계단.
// 면 법선은 월드 위치의 도함수로 구한다. 카메라 쪽을 향하도록 뒤집는다.
in vec2 fragTexCoord;
in vec4 fragColor;
in vec3 fragWorld;

uniform sampler2D texture0;
uniform vec4 colDiffuse;

uniform int uLightCount;
uniform vec3 uLightPos[8];
uniform vec3 uLightCol[8];
uniform float uLightRad[8];
uniform float uLightInt[8];

uniform vec3 uFlashPos;
uniform vec3 uFlashDir;
uniform float uFlashCos;
uniform float uFlashOn;

uniform vec3 uCamPos;
uniform float uAmbient;
uniform float uFogDensity;
uniform vec3 uFogColor;
uniform float uQuant;

out vec4 finalColor;

void main()
{
    // 정점색이 0으로 들어오는 경로가 있으므로, 정점색이 살아 있을 때만 곱한다.
    vec4 smp = texture(texture0, fragTexCoord);
    float hasVc = step(0.02, dot(fragColor.rgb, vec3(1.0)));
    vec3 albedo = smp.rgb * colDiffuse.rgb * mix(vec3(1.0), fragColor.rgb, hasVc);
    float alpha = smp.a * colDiffuse.a;

    // 면 법선: 월드 위치의 도함수 외적. 카메라 쪽을 향하게 뒤집는다.
    vec3 n = normalize(cross(dFdx(fragWorld), dFdy(fragWorld)));
    if (dot(n, uCamPos - fragWorld) < 0.0) n = -n;

    // 면 방향별 고정 음영: 윗면 밝고 아랫면 어둡다
    float faceShade = 0.8 + 0.2 * n.y;
    // 최소 주변광: 회청색 바닥값. 완전한 흑색 덩어리를 막는다.
    vec3 lit = vec3(uAmbient) * vec3(0.9, 0.95, 1.1) * faceShade;

    // 다중 점광원: 거리 감쇠(제곱) + 반 람베르트
    for (int i = 0; i < uLightCount; i++) {
        vec3 d = uLightPos[i] - fragWorld;
        float dist = length(d);
        vec3 L = d / max(dist, 0.0001);
        float att = clamp(1.0 - dist / uLightRad[i], 0.0, 1.0);
        att *= att;
        float ndl = dot(n, L) * 0.5 + 0.5;
        lit += uLightCol[i] * att * ndl * uLightInt[i];
    }

    // 손전등 스포트라이트: 원뿔 경계를 좁은 폭으로 자른다
    if (uFlashOn > 0.5) {
        vec3 v = fragWorld - uFlashPos;
        float dl = length(v);
        vec3 vn = v / max(dl, 0.0001);
        float c = dot(vn, normalize(uFlashDir));
        float cone = smoothstep(uFlashCos, uFlashCos + 0.012, c);
        float att = clamp(1.0 - dl / 9.0, 0.0, 1.0);
        float ndl = dot(n, -vn) * 0.5 + 0.5;
        lit += vec3(1.0, 0.95, 0.8) * cone * att * att * ndl * 1.2;
    }

    // 모서리 가짜 AO(단순식): 2m 격자 경계 근처와 바닥 근처를 어둡게
    vec2 g = fract(fragWorld.xz / 2.0);
    float edge = min(min(g.x, 1.0 - g.x), min(g.y, 1.0 - g.y));
    float ao = mix(0.6, 1.0, smoothstep(0.0, 0.12, edge));
    ao *= mix(0.7, 1.0, smoothstep(0.0, 0.3, fragWorld.y));

    vec3 col = albedo * lit * ao;
    // 바닥 보장: 어떤 면도 알베도 대비 최소 밝기 이하로 떨어지지 않는다.
    col = max(col, albedo * vec3(0.07, 0.08, 0.10));

    // 거리 안개: 먼 곳은 단색 어둠으로 녹인다
    float fd = length(fragWorld - uCamPos);
    float ff = 1.0 - exp(-fd * uFogDensity);
    col = mix(col, uFogColor, clamp(ff, 0.0, 1.0));

    // 톤 계단(약하게 섞음). uQuant가 0이면 끈다
    vec3 q = floor(col * 5.0 + 0.5) / 5.0;
    col = mix(col, q, uQuant);

    finalColor = vec4(clamp(col, 0.0, 1.0), alpha);
}
