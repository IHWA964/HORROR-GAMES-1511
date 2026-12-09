#version 330

// 후처리 프래그먼트 셰이더 (GLSL 330). 저해상도 렌더 텍스처를 받아 창에 그린다.
// 기본 버텍스 셰이더가 넘기는 fragTexCoord, fragColor를 쓴다.
// 깊이를 쓰지 않으므로 거리 안개 대신 가장자리 안개를 쓴다.
// v9 visual_mood: 색수차, 어두운 곳의 색 번짐, 공포 순간 채도 감소를 더했다. 체액 같은 일그러짐은 없다.

in vec2 fragTexCoord;
in vec4 fragColor;

uniform sampler2D texture0;
uniform vec4 colDiffuse;

uniform float uTime;        // 경과 시간(초)
uniform vec2 uResolution;   // 렌더 텍스처 해상도(예: 640x360)
uniform float uVignette;    // 비네팅 세기 0~1
uniform float uGrain;       // 필름 노이즈 세기
uniform float uDesat;       // 색 바램 세기 0~1
uniform float uFog;         // 가장자리 안개 세기 0~1
uniform float uWobble;      // 화면 떨림 세기(텍셀 단위)
uniform float uChroma;      // 색수차 세기(가장자리에서 R/B가 벌어지는 정도) 0~1.5
uniform float uDarkBleed;   // 어두운 곳의 색 번짐 세기 0~1.5
uniform float uDread;       // 공포 순간 채도 감소 0~1.5 (0이면 없음)
uniform float uBloom;       // 밝은 곳 번짐(형광등, 컵) 0~0.6
uniform float uGradeGreen;  // 낡은 형광등 녹색 틴트 0~1
uniform float uGradeWarm;   // 따뜻한 전구 틴트 0~1
uniform float uShadowCool;  // 차갑고 탁한 그림자 0~1
uniform float uCornerAO;    // 화면 모서리 가짜 AO 0~1
uniform float uDust;        // 렌즈 먼지 점 0~1
uniform float uBreath;      // 숨 쉬는 노출 진폭 0~0.2
uniform float uPixelate;    // 1이면 저해상도 픽셀화(PS1 느낌), 0이면 끔
uniform float uScan;        // 스캔라인 0~1
uniform float uDither;      // 디더링 0~1
uniform float uCalm;        // 접근성 감쇠: 1 기본, reduce_flicker/motion이면 0.3 안팎

out vec4 finalColor;

float hash(vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

void main() {
    vec2 res = uResolution;

    // 1) 미세한 화면 떨림: 줄마다 위상이 달라 가로로 아주 조금 흔들린다
    float row = floor(fragTexCoord.y * res.y);
    float wob = sin(uTime * 1.3 + row * 0.21) * sin(uTime * 0.37 + 1.7);
    vec2 uv = fragTexCoord + vec2(wob * uWobble / res.x, 0.0);

    // 2) 최근접 샘플링: 텍셀 중심으로 맞춘다. 텍스처 필터 설정과 상관없이 픽셀이 뭉개지지 않는다
    uv = (floor(uv * res) + 0.5) / res;
    if (uPixelate > 0.5) {
        vec2 pres = res * 0.5;
        uv = (floor(uv * pres) + 0.5) / pres;
    }

    // 3) 색수차: 화면 가장자리에서 빨강은 바깥, 파랑은 안쪽으로 한 텍셀 안쪽만 벌어진다
    vec2 q = fragTexCoord - 0.5;
    float r = length(q) * 1.6;
    float edgeC = smoothstep(0.30, 1.10, r);
    vec2 dir = normalize(q + vec2(0.00001));
    vec2 offC = dir * uChroma * edgeC / res.x;
    float cr = texture(texture0, uv + offC).r;
    float cg = texture(texture0, uv).g;
    float cb = texture(texture0, uv - offC).b;
    vec3 col = vec3(cr, cg, cb) * colDiffuse.rgb * fragColor.rgb;

    // 4) 어두운 곳의 색 번짐: 밝기가 낮은 곳일수록 옆 텍셀을 섞어 색이 조금 번진다
    vec2 t1 = vec2(1.0 / res.x, 0.0);
    vec2 t2 = vec2(0.0, 1.0 / res.y);
    vec3 blur = (texture(texture0, uv + t1).rgb + texture(texture0, uv - t1).rgb
               + texture(texture0, uv + t2).rgb + texture(texture0, uv - t2).rgb) * 0.25;
    float lumIn = dot(col, vec3(0.299, 0.587, 0.114));
    float dark = 1.0 - smoothstep(0.05, 0.35, lumIn);
    col = mix(col, blur * colDiffuse.rgb, clamp(dark * uDarkBleed * 0.5, 0.0, 0.6));

    // 5) 색 바램 + 공포 순간 채도 감소(uDread를 더한다)
    float lum = dot(col, vec3(0.299, 0.587, 0.114));
    float desat = clamp(uDesat + uDread * 0.4, 0.0, 0.95);
    col = mix(vec3(lum), col, 1.0 - desat);
    col = mix(col, vec3(0.55, 0.52, 0.48), uDesat * 0.18);

    // 6) 비네팅 + 가장자리 안개(거리 안개 대체): 화면 가장자리로 갈수록 어두워지고 탁해진다
    float edge = smoothstep(0.35, 1.25, r);
    col *= 1.0 - uVignette * edge;
    col = mix(col, vec3(0.03, 0.03, 0.04), uFog * smoothstep(0.2, 1.0, r));

    // 7) 필름 노이즈: 프레임마다 값이 바뀐다. 어두운 곳에서 조금 더 보인다
    float n = hash(floor(fragTexCoord * res) + fract(uTime * 7.0) * vec2(17.0, 31.0)) - 0.5;
    col += n * uGrain * (1.0 + dark * 0.5);

    // 8) 블룸: 밝은 곳 주변을 넓게 번지게(형광등, 컵 반사)
    vec3 glow = (texture(texture0, uv + t1 * 2.0).rgb + texture(texture0, uv - t1 * 2.0).rgb
               + texture(texture0, uv + t2 * 2.0).rgb + texture(texture0, uv - t2 * 2.0).rgb) * 0.25;
    float lumG = dot(glow, vec3(0.299, 0.587, 0.114));
    col += glow * smoothstep(0.6, 1.0, lumG) * uBloom;

    // 9) 컬러 그레이딩: 그림자는 차갑고 탁하게, 형광등은 녹색, 전구는 따뜻하게
    float l2 = dot(col, vec3(0.299, 0.587, 0.114));
    col = mix(col, col * vec3(0.92, 0.98, 1.04), uShadowCool * (1.0 - smoothstep(0.0, 0.5, l2)));
    col = mix(col, col * vec3(0.92, 1.03, 0.92), uGradeGreen);
    col = mix(col, col * vec3(1.06, 1.0, 0.90), uGradeWarm);

    // 10) 화면 모서리 가짜 AO + 숨 쉬는 비네트(중심이 살짝 아래로 치우친다)
    vec2 cq = abs(fragTexCoord - 0.5) * 2.0;
    float corner = smoothstep(0.55, 1.0, cq.x) * smoothstep(0.55, 1.0, cq.y);
    col *= 1.0 - uCornerAO * corner;
    vec2 vc = fragTexCoord - vec2(0.48 + 0.03 * sin(uTime * 0.4), 0.55);
    float vAsym = smoothstep(0.25, 0.85, length(vc * vec2(1.0, 1.2)));
    col *= 1.0 - uVignette * 0.35 * vAsym;

    // 11) 숨 쉬는 노출(천천히 밝아졌다 어두워짐)
    float breath = sin(uTime * 0.6) * 0.5 + 0.5;
    col *= 1.0 + (breath - 0.5) * uBreath * uCalm;

    // 12) 렌즈 먼지 점(화면 좌표에 고정, 가장자리에 더 보인다)
    vec2 dc = floor(fragTexCoord * vec2(160.0, 90.0));
    float speck = step(0.992, hash(dc));
    col = mix(col, col + vec3(0.25), speck * uDust * (0.5 + 0.5 * edge));

    // 13) 스캔라인과 디더링(기본은 끔 또는 약하게)
    float scan = 0.5 + 0.5 * sin(fragTexCoord.y * res.y * 3.14159);
    col *= 1.0 - uScan * 0.25 * scan;
    col += (hash(gl_FragCoord.xy) - 0.5) * uDither / 64.0;

    finalColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
