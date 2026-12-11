#version 330
// 유리에 닿은 광선을 실내 벽/창 밖의 가상 평면으로 연장한다. 장면을 다시 그리지 않는다.
in vec3 world;
out vec4 finalColor;
uniform vec3 uEye;
uniform vec3 uTorch;
uniform vec4 uPane;   // xyz 유리 중심, w 거울 -1 또는 창문 호수
uniform vec3 uEffect; // 실내 밝기, 반사 지연 거리, 실루엣 강도

float hash(vec2 p) {
    vec3 q = fract(p.xyx * vec3(.1031,.1030,.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
float noise(vec2 p) {
    vec2 i = floor(p), a = fract(p);
    a = a*a*(3.-2.*a);
    return mix(mix(hash(i),hash(i+vec2(1,0)),a.x),
               mix(hash(i+vec2(0,1)),hash(i+1.),a.x),a.y);
}
float rect(vec2 p, vec2 radii, float blur) {
    vec2 d = abs(p) - radii;
    return 1.-smoothstep(-blur,blur,max(d.x,d.y));
}

// 반사광의 시차. 욕실 타일, 문설주, 수건걸이와 천장등만 단순화한다.
vec3 bathroom(vec2 ray, vec2 glass) {
    vec2 wall = glass + 1.95*ray;
    wall.x += uEffect.y;
    vec2 grid = abs(fract(wall / vec2(.41,.28))-.5);
    float joint = smoothstep(.467,.503,max(grid.x,grid.y));
    float light = .58 + .42*exp(-dot(wall,wall)*.42);
    vec3 col = vec3(.35,.406,.405) * light * (1.-.33*joint);
    col += .028*noise(wall*vec2(14.,2.));
    vec2 door = wall-vec2(1.28,-.41);
    col = mix(col, vec3(.32,.253,.193), rect(door,vec2(.61,1.14),.012));
    col = mix(col, vec3(.066,.077,.079), rect(door,vec2(.547,1.075),.009));
    col += vec3(.16,.109,.07)*rect(door-vec2(.31,.0),vec2(.052,1.065),.009);
    vec2 rail = wall+vec2(.35,.03);
    col += vec3(.225,.225,.20)*rect(rail,vec2(.34,.015),.012);
    vec2 towel = rail+vec2(.07,.26);
    col = mix(col,vec3(.41,.31,.27)*(.88+.12*sin(towel.x*54.)),
              rect(towel,vec2(.169,.294),.016));
    vec2 lamp = wall-vec2(-.18,.81);
    col += vec3(.57,.525,.408)*rect(lamp, vec2(.44,.047),.019);
    col += vec3(.26,.22,.125)*exp(-7.*dot(lamp,lamp));
    // 몸은 거울 안에만 보이고 고개를 돌리면 테두리에서 잘린다.
    vec2 q = glass - vec2(.055,.11);
    q.x -= .048*ray.x;
    float head = length(vec2(q.x+.024*q.y, q.y*.72))-.111;
    float shoulders = length(vec2(q.x*.54,q.y+.314))-.156;
    float body = max(abs(q.x)-.27, q.y+.30);
    float neck = max(abs(q.x)-.064, abs(q.y+.137)-.085);
    float person = min(min(head,neck),min(shoulders,body));
    float opacity = 1.-smoothstep(-.01,.014,person+.013*noise(q*95.));
    return mix(col,vec3(.018,.019,.021),opacity*uEffect.z);
}

// 멀리 떨어진 아파트 창과 가까운 방충망의 무늬는 다른 속도로 움직인다.
vec3 outside(vec2 ray, vec2 glass) {
    float sky = smoothstep(-.6,.55,ray.y);
    vec3 col = mix(vec3(.064,.096,.122),vec3(.226,.323,.423),sky);
    vec2 p = ray*vec2(11.9,10.7) + glass*.21 + uPane.w*1.4;
    float tower = floor(p.x/4.);
    float top = uPane.w*1.4 - 1.8 + 4.*hash(vec2(tower,2.));
    if (p.y < top && fract(p.x/4.)>.084) {
        col *= .46;
        vec2 unit = fract(p)-.5;
        float room = hash(floor(p));
        float window = rect(unit,vec2(.328,.201),.033);
        float bulb = smoothstep(.62,.98,room);
        vec3 light = mix(vec3(.285,.43,.514),vec3(.82,.589,.301),hash(floor(p)+4.));
        float frame = smoothstep(.0,.048,abs(unit.x-.058)) * smoothstep(.0,.046,abs(unit.y+.092));
        float blind = smoothstep(-.36,.31,unit.x)*hash(floor(p)-2.);
        col += window*(.025+bulb*light*(.59+.41*frame)*(1.-blind));
        col += vec3(.028,.026,.024)*rect(unit-vec2(.0,-.246),vec2(.36,.024),.024);
        col += .11*light*bulb*exp(-9.*dot(unit,unit));
    }
    // 욕실은 불투명한 요철 유리, 마지막 집은 바깥 불빛이 모두 사라진다.
    if (uPane.w == 3.) col = vec3(.198,.269,.292)*(.85+.15*sin(190.*glass.x));
    if (uPane.w == 5.) col = vec3(.027,.047,.057) + .057*sky;
    return col;
}

void main() {
    vec2 p = world.xy-uPane.xy;
    vec3 v = normalize(world-uEye);
    vec2 slope = v.xy / max(.06,-v.z);
    bool mirror = uPane.w<0.;
    vec2 dim = mirror ? vec2(.49,.51) : vec2(.77,.62);
    vec2 d = dim-abs(p);
    float seam = min(d.x,d.y);
    float rim = 1.-smoothstep(.0,.105,seam);
    float wet = noise(p*vec2(73.,3.))*.24 + noise(p*vec2(28.,40.))*.37 + noise(p*7.)*.39;
    float beam = smoothstep(.888,.998,dot(v,uTorch))/(1.+.12*distance(world,uEye));
    vec2 reflected = slope + (wet-.5)*(.014+.029*rim);
    float ambient = sqrt(clamp(uEffect.x,.06,1.));
    vec3 col;
    if (mirror) {
        col = bathroom(reflected,p) * (.42 + .56*ambient);
    } else {
        col = outside(reflected,p);
        vec2 reflection = p + slope*2.6;
        float lamp = rect(reflection-vec2(.1,.91),vec2(.46,.09),.075);
        col += vec3(.23,.199,.144) * lamp * ambient;
        col += vec3(.047,.051,.052)*rect(reflection+vec2(.54,.12),vec2(.29,.86),.051);
    }
    col += vec3(.156,.167,.167)*beam*(.55+wet*.72);
    // 광원을 눈보다 조금 낮게, 옆으로 두어 잠금쇠와 빛이 겹치지 않게 한다.
    vec2 shine = slope-vec2(.083,-.096);
    float r2 = dot(shine,shine);
    col += vec3(.94,.913,.793)*beam*(.57*exp(-800.*r2)+.18*exp(-44.*r2));
    col += (wet-.36)*(.051 + .075*beam + .12*rim);
    col *= 1.-.62*(1.-smoothstep(.0,.046,seam));
    col += vec3(.182,.203,.21)*rect(vec2(seam-.018,0.),vec2(.002,.1),.002);
    col = mix(col,vec3(.019,.024,.032),1.-exp(-.094*distance(world,uEye)));
    finalColor = vec4(col,1.);
}
