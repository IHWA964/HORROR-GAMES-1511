#version 330
// v13_lightshader: 픽셀 단위 조명(공포 연출용). 디버그 모드(uDebug)는 data/lit_debug.txt 의 lit_debug=N 으로 고른다.
// uDebug 0 정상, 1 albedo(texture*colDiffuse), 2 vertexColor, 3 colDiffuse, 4 면 법선, 5 fragWorld fract,
// 15 거리/20, 16 카메라 거리 /20, 17 순수 빨강(셰이더 동작 확인), 6 최종 라이팅 계수(흰 albedo), 7 정점색 없이, 8 라이팅 항 RGB 분리, 9 높이, 10 안개, 11 광원 수, 12 최근접 거리 texture*colDiffuse 로 조명.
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
uniform int uDebug;
uniform int uWorldMode;
uniform vec3 uCamRight;
uniform vec3 uCamUp;
uniform vec3 uCamFwd;
uniform float uTanHalf;
uniform float uAspect;
uniform vec2 uScreen;

out vec4 finalColor;

void main()
{
    // 월드 위치: 모드 2 는 깊이와 화면 좌표로 복원한다(모델 행렬에 의존하지 않는다).
    if (uDebug == 17) { finalColor = vec4(1.0, 0.0, 0.0, 1.0); return; } // 모델이든 큐브든 순수 빨강: 셰이더가 실제로 도는지 확인
    vec3 wp = fragWorld;
    if (uWorldMode == 2) {
        vec2 ndc = (gl_FragCoord.xy / uScreen) * 2.0 - 1.0;
        float zn = gl_FragCoord.z * 2.0 - 1.0; // NDC z (비선형 깊이)
        float nearD = 0.01;   // raylib 5.5 RL_CULL_DISTANCE_NEAR
        float farD = 1000.0;  // raylib 5.5 RL_CULL_DISTANCE_FAR
        float d = 2.0 * nearD * farD / ((farD + nearD) - zn * (farD - nearD));
        wp = uCamPos + uCamFwd * d + uCamRight * (ndc.x * uTanHalf * uAspect * d) + uCamUp * (ndc.y * uTanHalf * d);
    }
    vec4 smp = texture(texture0, fragTexCoord);
    vec3 tint = colDiffuse.rgb;

    // 면 법선: 월드 위치의 도함수 외적. 카메라 쪽을 향하게 뒤집는다.
    vec3 n = normalize(cross(dFdx(wp), dFdy(wp)));
    if (dot(n, uCamPos - wp) < 0.0) n = -n;

    // 디버그 모드: 항목별로 그대로 보여준다(검정이 어느 항에서 나는지 찾는다).
    if (uDebug == 15) { finalColor = vec4(vec3(clamp(length(wp - uCamPos) / 20.0, 0.0, 1.0)), 1.0); return; }
    if (uDebug == 16) { finalColor = vec4(vec3(clamp(length(uCamPos) / 20.0, 0.0, 1.0)), 1.0); return; }
    if (uDebug == 13) { finalColor = vec4(fract(wp.x / 2.0), fract(wp.z / 2.0), 0.0, 1.0); return; }
    if (uDebug == 14) {
        float dd14 = (uLightCount > 0) ? length(uLightPos[0].xz - wp.xz) : 99.0;
        finalColor = vec4(vec3(clamp(dd14 / 8.0, 0.0, 1.0)), 1.0);
        return;
    }
    if (uDebug == 8 || uDebug == 9 || uDebug == 10 || uDebug == 11 || uDebug == 12) {
        float sumAtt = 0.0; float minD = 1e9;
        for (int i = 0; i < uLightCount; i++) {
            vec3 dd = uLightPos[i] - wp;
            float dist = length(dd);
            minD = min(minD, dist);
            float a2 = clamp(1.0 - dist / uLightRad[i], 0.0, 1.0);
            sumAtt += a2 * a2 * uLightInt[i];
        }
        float fdd = length(wp - uCamPos);
        float fogF = clamp(1.0 - exp(-fdd * uFogDensity), 0.0, 1.0);
        if (uDebug == 8) {
            vec3 dv = normalize(uFlashDir);
            vec3 vv = wp - uFlashPos; float dl2 = length(vv); vec3 vnn = vv / max(dl2, 0.0001);
            float fl = smoothstep(uFlashCos, uFlashCos + 0.012, dot(vnn, dv)) * clamp(1.0 - dl2 / 9.0, 0.0, 1.0) * uFlashOn;
            finalColor = vec4(clamp(sumAtt, 0.0, 1.0), clamp(fl, 0.0, 1.0), clamp(uAmbient * 5.0, 0.0, 1.0), 1.0);
        } else if (uDebug == 9) {
            finalColor = vec4(vec3(clamp(wp.y / 3.0, 0.0, 1.0)), 1.0);
        } else if (uDebug == 10) {
            finalColor = vec4(vec3(fogF), 1.0);
        } else if (uDebug == 11) {
            finalColor = vec4(vec3(float(uLightCount) / 8.0), 1.0);
        } else {
            finalColor = vec4(vec3(clamp(minD / 8.0, 0.0, 1.0)), 1.0);
        }
        return;
    }
    if (uDebug == 1) { finalColor = vec4(smp.rgb * tint, 1.0); return; }
    if (uDebug == 2) { finalColor = vec4(fragColor.rgb, 1.0); return; }
    if (uDebug == 3) { finalColor = vec4(tint, 1.0); return; }
    if (uDebug == 4) { finalColor = vec4(n * 0.5 + 0.5, 1.0); return; }
    if (uDebug == 5) { finalColor = vec4(fract(wp), 1.0); return; }

    // 정점색이 0으로 들어오는 경로가 있으므로, 정점색이 살아 있을 때만 곱한다. 모드 7은 정점색을 아예 쓰지 않는다.
    float hasVc = step(0.02, dot(fragColor.rgb, vec3(1.0)));
    vec3 albedo = smp.rgb * tint;
    if (uDebug != 7) albedo *= mix(vec3(1.0), fragColor.rgb, hasVc);
    float alpha = smp.a * colDiffuse.a;

    // 면 방향별 고정 음영: 윗면 밝고 아랫면 어둡다
    float faceShade = 0.8 + 0.2 * n.y;
    // 최소 주변광: 회청색 바닥값
    vec3 lit = vec3(uAmbient) * vec3(0.9, 0.95, 1.1) * faceShade;

    // 다중 점광원: 거리 감쇠(제곱) + 반 람베르트
    for (int i = 0; i < uLightCount; i++) {
        vec3 d = uLightPos[i] - wp;
        float dist = length(d);
        vec3 L = d / max(dist, 0.0001);
        float att = clamp(1.0 - dist / uLightRad[i], 0.0, 1.0);
        att *= att;
        float ndl = dot(n, L) * 0.5 + 0.5;
        lit += uLightCol[i] * att * ndl * uLightInt[i];
    }

    // 손전등 스포트라이트
    if (uFlashOn > 0.5) {
        vec3 v = wp - uFlashPos;
        float dl = length(v);
        vec3 vn = v / max(dl, 0.0001);
        float c = dot(vn, normalize(uFlashDir));
        float cone = smoothstep(uFlashCos, uFlashCos + 0.012, c);
        float att = clamp(1.0 - dl / 9.0, 0.0, 1.0);
        float ndl = dot(n, -vn) * 0.5 + 0.5;
        lit += vec3(1.0, 0.95, 0.8) * cone * att * att * ndl * 1.2;
    }

    // 모서리 가짜 AO(단순식)
    vec2 g = fract(wp.xz / 2.0);
    float edge = min(min(g.x, 1.0 - g.x), min(g.y, 1.0 - g.y));
    float ao = mix(0.6, 1.0, smoothstep(0.0, 0.12, edge));
    ao *= mix(0.7, 1.0, smoothstep(0.0, 0.3, wp.y));

    if (uDebug == 6) { finalColor = vec4(clamp(lit * ao, 0.0, 1.0), 1.0); return; }

    vec3 col = albedo * lit * ao;
    // 바닥 보장: 알베도 대비 최소 밝기
    col = max(col, albedo * vec3(0.07, 0.08, 0.10));

    // 거리 안개
    float fd = length(wp - uCamPos);
    float ff = 1.0 - exp(-fd * uFogDensity);
    // 안개 혼합은 최대 0.85 로 제한한다(albedo 가 완전히 사라지지 않게).
    col = mix(col, uFogColor, clamp(ff, 0.0, 0.85));

    // 톤 계단(약하게)
    vec3 q = floor(col * 5.0 + 0.5) / 5.0;
    col = mix(col, q, uQuant);

    finalColor = vec4(clamp(col, 0.0, 1.0), alpha);
}
