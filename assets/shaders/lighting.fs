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
uniform int uDoorCount;
uniform vec4 uDoorAperture[5]; // 왼쪽 끝, 오른쪽 끝, 문 깊이, 조명 배수
uniform float uHouseThreshold;
uniform int uAnnex; // 0 세대, 1 로비, 2 지하, 3 옥상, 4 지하 비상등
uniform vec4 uOverflow; // 5호 컵 xz, 번짐 배율(0이면 꺼짐), 시간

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
uniform vec2 uClip;

out vec4 finalColor;

float torch(vec3 ray, float dist)
{
    float cone = smoothstep(uFlashCos - 0.035, uFlashCos + 0.054, dot(ray, normalize(uFlashDir)));
    return cone * (1.0 - smoothstep(4.0, 9.0, dist)) / (1.0 + 0.105 * dist * dist);
}

vec3 doorwayLight(vec3 pos, vec3 normal)
{
    vec3 light = vec3(0.0);
    for (int i = 0; i < uDoorCount; i++) {
        vec4 door = uDoorAperture[i];
        float depth = door.z - pos.z;
        float distance = abs(depth);
        float reach = 1.0 - smoothstep(0.15, 2.8, distance);
        float feather = 0.09 + distance * 0.23;
        // 문짝이 가리는 쪽은 좁게, 열린 쪽은 방 안으로 갈수록 넓고 부드럽게 번진다.
        float lateral = smoothstep(door.x - feather, door.x + feather, pos.x)
            * (1.0 - smoothstep(door.y - feather, door.y + feather, pos.x));
        float opening = clamp((door.y - door.x) / 1.76, 0.0, 1.0);
        float floorMask = (1.0 - smoothstep(0.05, 1.05, pos.y)) * mix(0.30, 1.0, max(normal.y, 0.0));
        vec3 tint = mix(vec3(0.93, 0.80, 0.65) * 0.32, vec3(0.88, 0.94, 0.90) * 0.72,
            smoothstep(-0.18, 0.18, depth));
        light += tint * reach * lateral * opening * floorMask * door.w;
    }
    return light;
}

// 장판에 비친 빛. 원래 바닥색에 습윤 효과를 섞어 결, 이음새와 그림자를 남긴다.
vec3 wetFloor(vec3 floorColor, vec3 pos) {
    vec2 p = (pos.xz-uOverflow.xy) / uOverflow.z;
    vec2 q = p-vec2(.265,.094);
    vec2 warp = sin(p.yx*55. + sin(p*41.))*.009 + sin(p.yx*29.)*.021;
    vec2 b = q + warp;
    float d = length(b*vec2(.71,1.))-.205;
    d = min(d, length((b-vec2(.176,.059))*vec2(.71,1.))-.121);
    d = min(d, length((b+vec2(.136,.06))*vec2(.70,1.))-.146);
    // 장판 이음매를 타고 갈라진 작은 물방울
    d = min(d,length(p-vec2(.522,-.044))-.022);
    d = min(d,length(p-vec2(.558,-.063))-.009);
    d = min(d,length(p-vec2(.168,.323))-.016);
    if (d>.004) return floorColor;
    vec3 view = normalize(uCamPos-pos);
    float fresnel = pow(1.-max(0.,view.y),3.);
    float beam = torch(-view, distance(pos,uCamPos))*uFlashOn;
    float light = .34 + .76*beam + .30*(uLightCount > 0 ? min(1.,uLightInt[0]) : 0.);
    vec2 drop = q - vec2(.047,.014);
    float radius = length(drop);
    float wave = radius - .162*fract(uOverflow.w*.56);
    float ripple = sin(wave*160.) * exp(-1150.*wave*wave) * (1.-smoothstep(.07,.16,radius));
    // 작은 수면의 기울기와 시점에 따라 흐트러지는 등기구 반사
    vec2 r = q + vec2(.066,.02)*view.xz + warp*.55 + .023*ripple*drop/max(.001,radius);
    float shade = r.y + r.x*.43;
    float strip = exp(-720.*shade*shade) * (1.-smoothstep(.065,.246,abs(r.x-.096)));
    float rim = 1.-smoothstep(.0,.014,abs(d+.005));
    float broken = .5+.5*sin(25.*p.x+38.*p.y+6.*view.x);
    float gloss = strip*(.205+.075*sin(154.*shade)) + .16*max(0.,ripple)
                + rim*(.045+.30*broken*broken) + .32*fresnel;
    vec3 wet = floorColor*vec3(.52,.63,.68) + vec3(.032,.058,.072);
    wet += vec3(.84,.94,.97)*light*gloss;
    return mix(wet, floorColor, smoothstep(-.004,.004,d));
}

// 긴 복도에서는 카메라 기준 가장 가까운 8개 광원 밖에서도 등이 보여야 한다.
// 각 픽셀에서 가까운 등 한 개로 빛의 웅덩이와 젖은 바닥의 반사를 근사한다.
void utilityLighting(vec3 p, vec3 n, inout vec3 lit, out vec3 spec)
{
    vec3 eye = normalize(uCamPos - p);
    if (uAnnex == 3) {
        vec3 moon = normalize(vec3(-.53,.65,-.49));
        float facing = max(0.,dot(moon,n));
        lit += vec3(.39,.66,1.21) * (.32 + facing);
        float reflected = max(0.,dot(n,normalize(eye+moon)));
        spec = vec3(.13,.25,.39) * pow(reflected,22.);
        float rim = 1. - max(0.,dot(n,eye));
        spec += vec3(.048,.107,.17) * rim*rim * smoothstep(.5,1.9,p.y);
        return;
    }
    bool lobby = uAnnex == 1;
    float axis = lobby ? 15. : 13.;
    float lamp = clamp(floor((p.x-2.)/6.),0.,12.);
    bool red = uAnnex == 4 && mod(lamp,2.) < .5;
    vec3 tint = red ? vec3(1.8,.085,.04) : (lobby ? vec3(.55,1.13,1.27) : vec3(.5,.91,1.18));
    vec3 delta = vec3(5.+6.*lamp,2.54,axis) - p;
    // 2m 형광등의 가장 가까운 지점으로부터 받는 조도.
    delta.x -= clamp(delta.x,-.83,.83);
    vec3 L = delta / max(length(delta),.001);
    // 등 사이 경계에 도달하기 전에 감쇠해 적색/청색의 수직 이음새를 피한다.
    float pool = pow(max(0.,1.-length(delta)/5.65),2.) * (1.-smoothstep(1.17,2.17,abs(delta.x)));
    float under = 1. - smoothstep(.8,3.1,abs(delta.x));
    float diffuse = .42 + .58*max(0.,dot(n,L));
    lit += tint * pool * diffuse * (1.45 + 2.86*under);
    float stripe = max(0.,dot(n,normalize(eye+L)));
    float floorMask = 1.-smoothstep(.04,.3,p.y);
    spec = tint * pool * (.34*pow(stripe,29.) + .21*floorMask*under);
    // 지하 벽면 경광등의 붉은 반사와 하부 배관의 가느다란 하이라이트.
    if (!lobby) {
        vec3 lampDelta = vec3(mod(p.x+1.,12.)-6., p.y-1.89, p.z-15.8);
        float falloff = max(0.,1.-length(lampDelta)/2.8);
        vec3 local = vec3(1.,.074,.025) * falloff*falloff;
        lit += local*3.5;
        spec += local*(.23+.76*pow(max(0.,dot(n,normalize(eye-lampDelta))),16.));
    }
}

// 장판 위의 얇은 나뭇결과 줄눈은 화면이 아니라 바닥 좌표를 따라간다.
vec3 parquet(vec2 p, vec3 base, float pixel) {
    float row = floor(p.y * 5.);
    float seed = fract(0.618034 * row);
    vec2 line = vec2(p.x / 1.25 + seed, p.y * 5.);
    vec2 edge = abs(fract(line + .5) - .5) * vec2(1.25,.2);
    float seam = 1. - smoothstep(.0005,.0018 + pixel, min(edge.x,edge.y));
    float warp = p.y + .004*sin(4.*p.x+seed*12.) + .0019*sin(9.*p.x+row);
    float grain = sin(390.*warp + 2.*sin(92.*warp))*.043 + sin(107.*warp)*.055;
    float board = .94 + .13 * fract(seed + floor(line.x) * .371);
    float fade = 1.-smoothstep(.004,.028,pixel);
    vec3 oak = vec3(.405,.300,.207) * board * (1.+grain*fade);
    return mix(base,oak,.83) * (1.-seam*.30*fade);
}

void main()
{
    // 월드 위치: 모드 2 는 깊이와 화면 좌표로 복원한다(모델 행렬에 의존하지 않는다).
    if (uDebug == 17) { finalColor = vec4(1.0, 0.0, 0.0, 1.0); return; } // 모델이든 큐브든 순수 빨강: 셰이더가 실제로 도는지 확인
    vec3 wp = fragWorld;
    if (uWorldMode == 2) {
        vec2 ndc = (gl_FragCoord.xy / uScreen) * 2.0 - 1.0;
        float zn = gl_FragCoord.z * 2.0 - 1.0; // NDC z (비선형 깊이)
        float nearD = uClip.x;
        float farD = uClip.y;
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
            vec3 vv = wp - uFlashPos; float dl2 = length(vv); vec3 vnn = vv / max(dl2, 0.0001);
            float fl = torch(vnn, dl2) * uFlashOn;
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
    float alpha = smp.a * colDiffuse.a * fragColor.a;
    if (alpha < 0.004) discard;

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
        if (uHouseThreshold > 0.0) {
            // 복도와 실내 광원은 각 공간을 비춘다. 경계를 넘는 빛은 열린 문으로 계산한다.
            float hall = step(uHouseThreshold, uLightPos[i].z);
            float side = mix(uHouseThreshold - wp.z, wp.z - uHouseThreshold, hall);
            att *= smoothstep(-0.14, 0.22, side);
        }
        float ndl = dot(n, L) * 0.5 + 0.5;
        lit += uLightCol[i] * att * ndl * uLightInt[i];
    }
    lit += doorwayLight(wp, n);
    vec3 spec = vec3(0.);
    if (uAnnex != 0) utilityLighting(wp,n,lit,spec);

    // 손전등 스포트라이트
    if (uFlashOn > 0.5) {
        vec3 v = wp - uFlashPos;
        float dl = length(v);
        vec3 vn = v / max(dl, 0.0001);
        float ndl = dot(n, -vn) * 0.5 + 0.5;
        lit += vec3(1.0, 0.97, 0.89) * torch(vn, dl) * ndl * 1.58;
    }

    float ao = mix(0.83, 1.0, smoothstep(0.0, 0.22, wp.y));

    // 거실에만 적용. 축소되는 무늬의 대비를 줄이고 신문과 컵에는 오른쪽 아래로 얕은 그림자를 둔다.
    vec2 cup = vec2(mod(wp.x - 1.,16.)-8., wp.z - 5.);
    float pixel = length(fwidth(wp.xz));
    // Unit 1. Cooler entrance tiles change to boards at the living-room threshold.
    bool living = abs(cup.x)<3. && wp.z>2. && wp.z<8.;
    bool first = uHouseThreshold>0. && wp.x>8. && wp.x<12. && wp.z>2. && wp.z<14.;
    if (first) {
        living = wp.z<9.98;
        if (abs(wp.y)<.0008 && wp.z>=9.98 && n.y>.95) {
            vec2 seam = abs(fract(wp.xz*2.+.5)-.5);
            float grout=smoothstep(.001,.005+pixel*2.,min(seam.x,seam.y));
            albedo=mix(albedo,vec3(.335,.333,.31),.6)*(.70+.30*grout);
            if(wp.z<10.025) albedo=vec3(.29,.215,.125);
        }
        if(abs(wp.y)<.0008 && n.y>.95){
            // Contact around the settee, reading lamp and the low end table.
            vec2 q = max(abs(wp.xz-vec2(9.2,4.0))-vec2(1.21,.68),0.);
            ao*=.36+.64*smoothstep(0.,.26,length(q));
            ao*=.52+.48*smoothstep(.137,.227,length(wp.xz-vec2(8.22,4.95)));
            ao*=.59+.41*smoothstep(0.,.22,length(max(abs(wp.xz-vec2(10.84,4.26))-vec2(.31,.29),0.)));
        }
        // Warm spill inside the shade and the pool of light under its rim.
        vec3 bulb=wp-vec3(8.467,.768,4.813);
        float r=length(bulb);
        spec+=vec3(1.,.63,.23)*(.48*(1.-smoothstep(.05,.145,r))+.6*(1.-smoothstep(.04,.053,r)));
        if(wp.y<.12){
            vec2 offset=(wp.xz-vec2(8.963,5.01))*vec2(.82,1.5);
            lit+=vec3(1.,.67,.31)*.62*(1.-smoothstep(.17,.99,length(offset)));
        }
    }
    if (uHouseThreshold>0. && living) {
        if (abs(wp.y)<.0008 && n.y>.95) {
            albedo = parquet(wp.xz,albedo,pixel);
            vec2 q = mat2(.996,-.087,.087,.996)*(cup - vec2(.025,.017));
            ao *= .49+.51*smoothstep(-.004,.023,max(abs(q.x)-.199,abs(q.y)-.161));
        }
        if (wp.y>.005 && wp.y<.0086 && length(cup)<.195) {
            vec2 shadow = cup - vec2(.058,.018);
            ao *= .46+.54*smoothstep(.031,.074,length(shadow*vec2(.70,1.)));
        }
        float r=length(cup);
        if (wp.y>.009 && wp.y<.125 && r<.063) {
            vec3 eye = normalize(uCamPos - wp);
            vec3 light = normalize(vec3(-.73,.79,-.24));
            vec3 halfDir=normalize(eye + light);
            float edge = pow(1.-max(0.,dot(n,eye)),3.);
            if (n.y>.98 && wp.y>.019 && wp.y<.119 && r<.057) {
                albedo=mix(albedo,vec3(.28,.48,.53),.34);
                spec+=vec3(.16,.20,.20)*(.32+edge);
            } else {
                vec3 radial=normalize(vec3(cup.x,.0001,cup.y));
                float outside=dot(radial,n);
                if (outside<-.1) ao*=mix(.30,.95,smoothstep(.018,.124,wp.y));
                vec3 normal=abs(outside)>.25 ? normalize(sign(outside)*radial+vec3(0.,n.y,0.)) : n;
                spec+=vec3(.9,.76,.55)*(.10*edge+.7*pow(max(dot(halfDir,normal),0.),85.));
                if (wp.y>.121) spec+=vec3(.22,.195,.138)*(.65-.35*radial.x);
            }
        }
    }

    if (uDebug == 6) { finalColor = vec4(clamp(lit * ao, 0.0, 1.0), 1.0); return; }

    // 근거리에서 강한 빛이 종이와 장판의 무늬를 흰색으로 날리지 않게 한다.
    vec3 exposure = max(lit * ao, vec3(0.0));
    vec3 col = albedo * sqrt(exposure / (vec3(1.0) + exposure * 0.26));
    // 바닥 보장: 알베도 대비 최소 밝기
    col = max(col, albedo * vec3(0.07, 0.08, 0.10));
    col += spec;

    if (uOverflow.z > 0. && abs(wp.y)<.0065 && n.y>.95 &&
        all(lessThan(abs(wp.xz-uOverflow.xy), vec2(1.,.6)))) {
        col = wetFloor(col,wp);
    }

    // 거리 안개
    float fd = length(wp - uCamPos);
    float ff = 1.0 - exp(-fd * uFogDensity);
    // 안개 혼합은 최대 0.85 로 제한한다(albedo 가 완전히 사라지지 않게).
    col = mix(col, uFogColor, clamp(ff, 0.0, 0.85));

    // 추가 의뢰의 청록 표시등과 지붕 밖 창에는 자체 광원이 있다.
    // 거리 감쇠를 약하게 남긴다. 깊이 검사로 문과 벽 뒤의 점등은 가린다.
    if (uHouseThreshold < 0.0) {
        vec3 paint = fragColor.rgb * 255.0;
        if (distance(paint, vec3(53.,255.,222.)) < 0.5) {
            col = max(col, fragColor.rgb * exp(-0.008 * fd));
        } else if (distance(paint,vec3(194.,249.,255.)) < 0.5 || distance(paint,vec3(255.,66.,35.)) < 0.5) {
            col = max(col, fragColor.rgb * (0.38 + 0.7 * exp(-0.025 * fd)));
        } else if (wp.z < 0.0 || wp.z > 24.0 || wp.x < 0.0) {
            if (distance(paint,vec3(255.,198.,134.)) < 0.5 || distance(paint,vec3(146.,186.,203.)) < 0.5)
                col = max(col, fragColor.rgb * (0.32 + 0.56 * exp(-0.032 * fd)));
        }
    }

    // 톤 계단(약하게)
    vec3 q = floor(col * 5.0 + 0.5) / 5.0;
    col = mix(col, q, uQuant);

    finalColor = vec4(clamp(col, 0.0, 1.0), alpha);
}
