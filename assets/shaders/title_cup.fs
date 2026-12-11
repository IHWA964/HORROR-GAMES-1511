#version 330
// 메뉴 전용 정물. 관찰자는 수평에서 약 28도 위, 컵 바닥의 중심이 원점이다.
out vec4 finalColor;
uniform vec2 uResolution;
uniform float uTime;

const float slope = .465;
const float height = .424;
const float topR = .226;
const float footR = .166;
const vec3 blue = vec3(.64,.88,.97);
const vec3 warm = vec3(1.,.7,.415);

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
float band(float x, float r, float b) { return 1.-smoothstep(r-b,r+b,abs(x)); }
float bell(float x) { return exp(-x*x); }
float rect(vec2 p, vec2 r) { vec2 v=abs(p)-r; return max(v.x,v.y); }
float pool(vec2 p, vec2 scale) { vec2 q=p/scale; return exp(-dot(q,q)); }

// 초점에서 멀어진 맞은편 주택과 창살.
vec3 room(vec2 p) {
    vec2 q = p - vec2(.14,.59);
    float aperture = band(q.x,.44,.068) * smoothstep(-.27,-.16,q.y);
    float mullion = band(q.x-.127,.038,.024) + band(q.x+.265,.035,.033);
    float air = .35+.65*pool(q-vec2(.2,.07),vec2(.27,.38));
    vec3 c = vec3(.016,.031,.036) + vec3(.086,.188,.213)*air*aperture*(1.-.91*mullion);
    vec2 blocks = q * vec2(8.,13.);
    vec2 local = fract(blocks)-.5;
    float lamp = hash(floor(blocks)+.23);
    float bokeh = 1.-smoothstep(.04,.26,length(local*vec2(.68,1.)));
    c += warm * bokeh * smoothstep(.73,.995,lamp) * .55*aperture*(1.-.88*mullion);
    c += warm * .16 * pool(q+vec2(.35,-.02),vec2(.05,.064));
    vec2 night = q - vec2(.233,-.061);
    c += warm*(.53*band(length(night),.016,.012)+.13*pool(night,vec2(.041)));
    c += warm*.27*band(length(night-vec2(.041,.002)),.012,.01);
    c += blue*.31*band(length(night-vec2(.069,.079)),.012,.009);
    c += blue * .065 * pool(q-vec2(.24,-.07),vec2(.18,.43));
    return c;
}

float stroke(vec2 p, vec2 a, vec2 b) {
    vec2 v = b-a;
    return length(p-a-v*clamp(dot(p-a,v)/dot(v,v),0.,1.));
}
// 사회면의 두 글자. 본문과 다른 굵기로 인쇄한다.
float section(vec2 p) {
    float d = stroke(p,vec2(.33,.92),vec2(.1,.16));
    d = min(d,stroke(p,vec2(.25,.68),vec2(.54,.2)));
    d = min(d,stroke(p,vec2(.74,.94),vec2(.74,.05)));
    d = min(d,stroke(p,vec2(.74,.55),vec2(.92,.55)));
    p.x -= 1.055;
    d = min(d,stroke(p,vec2(.26,.94),vec2(.44,.94)));
    d = min(d,stroke(p,vec2(.08,.79),vec2(.62,.79)));
    d = min(d,abs(length(p-vec2(.35,.519))-.156));
    d = min(d,stroke(p,vec2(.35,.36),vec2(.35,.153)));
    d = min(d,stroke(p,vec2(.06,.13),vec2(.69,.17)));
    d = min(d,stroke(p,vec2(.843,.94),vec2(.843,.05)));
    return 1.-smoothstep(.029,.088,d);
}

// 본문은 초점 바깥의 망점과 문단으로 나눈다.
float news(vec2 p) {
    if (abs(p.y+.255)<.054) {
        float mark = section((p+vec2(.302,.294))*vec2(15.,13.));
        float line = band(abs(p.y+.255)-.048,.0025,.002);
        return .89*mark+.61*line;
    }
    vec2 col = vec2(p.x*5.2,p.y*43.);
    vec2 cell = floor(col);
    float width = mix(.35+.48*hash(cell+.4),.91,step(.2,hash(cell)));
    vec2 type = floor(p*vec2(231.,179.));
    float letters = hash(type) * (.43+.65*hash(vec2(floor(p.x*67.),cell.y)));
    float ink = band(fract(col.y)-.48,.281,.126)*step(fract(col.x),width)*(.24+letters);
    vec2 photo = p-vec2(-.287,-.052);
    if (rect(photo,vec2(.088,.116))<0.) {
        vec2 flats = photo*vec2(40.,25.);
        float bulb = hash(floor(flats)+.1);
        ink = .66+.18*noise(photo*55.)-.42*bulb*step(.22,fract(flats.x))*step(.49,fract(flats.y));
    }
    return ink;
}

vec3 floorAndPaper(vec2 p) {
    // 바닥의 깊이에 따라 결, 종이의 모서리와 접촉 그림자가 같은 비율로 줄어든다.
    vec2 g = vec2(p.x,p.y/slope) / (1.-p.y*1.25);
    float beam = g.x-.38*g.y;
    float window = band(beam-.144,.51,.11)*(1.-.82*band(beam-.026,.052,.052));
    vec2 grain = g + vec2(.18,-.08)*g.yx;
    float wood = .54*noise(grain*vec2(7.,82.))+.46*noise(grain*vec2(22.,342.));
    float seam = band(fract(grain.y*3.7)-.5,.008,.008);
    vec3 c = mix(vec3(.082,.054,.037),vec3(.207,.142,.091),wood) * (.54+.69*window);
    c += vec3(.081,.159,.184) * window * (.22+.88*wood)*smoothstep(-.43,.52,g.y);
    c *= 1.-.8*seam;

    vec2 q = mat2(.977,.213,-.213,.977) * (g+vec2(.035,.009));
    q.y += .006*noise(q*16.)+.012*abs(q.x+.18);
    vec2 page = vec2(.568,.377);
    float edge = rect(q,page);
    float layer = rect(q+vec2(.012,.023),page);
    c *= .18+.82*smoothstep(-.025,.052,layer);
    c = mix(c,vec3(.084,.09,.083)+.064*noise(q*vec2(12.,290.)),1.-smoothstep(-.003,.003,layer));
    if (edge<.004) {
        float fold = q.x+.126;
        float ink = news(q) * (1.-smoothstep(-.049,-.033,edge));
        vec3 paper = mix(vec3(.18,.158,.12),vec3(.42,.43,.386),.18+.7*window);
        paper *= (1.-.8*ink)*(.81+.21*noise(q*48.)+.072*noise(q*146.));
        paper *= 1.-.23*bell((q.y+.34)/.021);
        paper *= 1.-.4*bell((fold+.005)/.008)+.24*bell((fold-.01)/.012);
        paper *= .58+.42*smoothstep(.195,.244,length(g)+.035*noise(g*24.));
        c = mix(c,paper,1.-smoothstep(-.003,.003,edge));
    }
    // 오른쪽 창에서 들어온 빛과 컵 바닥이 만든 그림자.
    c *= 1.-.74*pool(g+vec2(.19,.12),vec2(.35,.209));
    c *= .14+.86*smoothstep(.15,.205,length(g));
    c += blue*.058*bell((length(g)-.188)/.014)*smoothstep(.01,.15,g.x);
    return c;
}

// 컵 벽 너머의 수면. 물결은 밝기를 점멸시키지 않고 비친 창틀의 위치를 굴절시킨다.
vec3 surface(vec2 q, float radius) {
    vec2 d = q-vec2(.035,-.016);
    float r = length(d);
    float phase = r*169.-uTime*1.38;
    float wave = (.61*sin(phase)+.39*sin(phase*.73-.43*uTime)) * smoothstep(.001,.025,r);
    vec2 lens = q+.012*wave*d/(.018+r);
    float ray = lens.x+.23*lens.y;
    float stripe = band(ray-.082,.047,.012)*(1.-.9*band(lens.y+.008,.012,.006));
    float spot = band(ray-.143,.006,.005);
    vec3 c = mix(vec3(.037,.092,.111),vec3(.24,.384,.411),smoothstep(-.17,.15,q.y));
    c += blue*(stripe*.46+spot*.49)*(.48+.5*smoothstep(-.15,.12,q.y));
    c += warm * .51 * pool(lens+vec2(.112,-.034),vec2(.008,.039));
    c += .113*blue*wave*bell((r-.071)/.051);
    c += blue*.32*bell((length(q)-radius+.004)/.003);
    return c;
}

vec3 tumbler(vec3 bg, vec2 p, float aa) {
    // 투영된 원뿔대와 시선의 앞쪽 교점. 동일한 경사로 림, 수면과 바닥을 투영한다.
    float k = (topR-footR)/height;
    float a = 1.-k*k*slope*slope;
    float r = footR + k*p.y;
    float depth = (r*k*slope+sqrt(max(0.,r*r-a*p.x*p.x)))/a;
    float h = p.y+slope*depth;
    float x = clamp(p.x/(footR+k*max(h,0.)),-1.,1.);
    float base = length(vec2(p.x,p.y/slope)) - footR;
    float lip = length(vec2(p.x,(p.y-height)/slope)) - topR;
    float side = abs(p.x)*sqrt(a)-r;
    float cut = p.y<0. ? base : (p.y>height ? lip : side);
    if (cut>aa) return bg;

    float edge = pow(abs(x),7.);
    float bottom = smoothstep(.0,.041,h);
    float wall = .24+.32*smoothstep(-.76,.94,x)+.13*h;
    vec3 c = vec3(.77,.865,.844)*wall + .15*blue*edge;
    c += warm * .175*bell((x+.88)/.104);
    c *= .69+.31*bottom;
    c += .063*blue*bell((h-.021)/.005);
    c -= .078*bell((h-.012)/.004);

    vec2 water = vec2(p.x,(p.y-height*.493)/slope);
    float wr = .183;
    float meniscus = length(water)-wr;
    float front = water.y+sqrt(max(.0,wr*wr-p.x*p.x));
    float filled = 1.-smoothstep(-.018,.029,front);
    // 외곽에서는 보이는 수면보다 유리 벽이 더 두껍다. 벽과의 교점으로 흡수량을 이어 준다.
    filled = mix(filled,1.-smoothstep(.176,.252,h),smoothstep(.131,.188,abs(p.x)));
    vec3 submerged = c*vec3(.43,.616,.692)+blue*.044;
    submerged += blue*.116*bell((h-.05)/.017)*(.55+.4*sin(15.*x));
    submerged += warm*.085*bell((x+.61)/.174);
    submerged += blue*.072*bell((h-.046)/.029)*noise(vec2(x*21.,h*63.));
    c = mix(c,submerged,filled*.96);
    c = mix(c,surface(water,wr),(.71-.31*edge)*(1.-smoothstep(-.004,.002,meniscus)));
    c -= .11*bell((meniscus-.003)/.007)*(1.-edge);
    c += .136*blue*bell((meniscus+.004)/.003)*(1.-edge);
    c += blue*.052*bell((front-.031)/.024)*edge;

    // 컵 안쪽 벽과 두꺼운 테두리, 옆면에 비치는 가느다란 창문 빛.
    float back = smoothstep(-.092,.077,p.y-height);
    vec3 inside = mix(vec3(.1,.182,.196),vec3(.35,.467,.476),back);
    inside += blue*.32*bell((x+.74)/.27) * (.36+.64*back);
    inside -= .093*bell((lip+.022)/.01);
    c = mix(c,inside,1.-smoothstep(-.003,.001,lip+.015));
    float face = smoothstep(-.017,-.011,lip);
    float spec = .35*bell((x-.842)/.041)+.132*bell((x-.718)/.135)+.186*bell((x-.966)/.018);
    spec += .177*bell((x+.953)/.036);
    c += blue*spec*face*(.5+.52*bottom);
    c += warm*.086*bell((x+.7)/.022)*face;
    // 물이 닿은 벽면에 맺힌 작은 물방울. 중심을 비우고 외곽에만 반사광을 받는다.
    vec2 film = vec2(asin(x)*6.2,h*29.);
    vec2 bead = fract(film)-.5;
    vec2 tile = floor(film);
    bead -= .39*(vec2(hash(tile+2.),hash(tile+6.))-.5);
    float wet = smoothstep(.63,.93,hash(tile))*smoothstep(.04,.11,h)*(1.-smoothstep(.18,.235,h));
    float distanceToDrop = length(bead*vec2(1.,.88))/(.4+.95*hash(tile+4.2));
    c += wet*blue*(.096*bell((distanceToDrop-.135)/.044)-.052*bell(distanceToDrop/.096));
    c += wet*.22*pool(bead-vec2(.054,.066),vec2(.055));
    vec2 thumb = vec2(x+.56+1.72*(h-.15),(h-.15)*5.);
    float smudge = pool(thumb,vec2(.164,.238)) * (.38+noise(thumb*23.));
    c += smudge*.037*(1.+.41*sin(161.*length(thumb)));
    float rim = band(lip+.0075,.0076,aa);
    vec3 ivory = mix(vec3(.46,.55,.547),vec3(.833,.9,.88),.48+.48*x);
    c = mix(c,ivory+.225*blue*bell((lip+.005)/.0028),rim);
    c += blue*.233*bell((lip+.004)/.005)*bell((p.x-.147)/.043);
    return mix(bg,c,1.-smoothstep(-aa,aa,cut));
}

void main() {
    vec2 uv = gl_FragCoord.xy / uResolution;
    float aspect = uResolution.x/uResolution.y;
    float size = min(1.,aspect*.677);
    vec2 p = (uv-vec2(.704,.274))*vec2(aspect,1.)/size;
    vec3 shadow = vec3(.014,.025,.031);
    vec3 c = shadow;
    if (uv.x>.274) {
        if (p.y<.36) c=floorAndPaper(p);
        if (p.y>.221) c=mix(c,room(p),smoothstep(.221,.36,p.y));
        c += blue*.046*pool(p-vec2(.225,.36),vec2(.19,.291));
        c = tumbler(c,p,.95/(size*uResolution.y));
        c *= 1.-.63*smoothstep(.32,.77,length(p-vec2(0.,.17)));
        c = mix(shadow,c,smoothstep(.274,.577,uv.x));
    }
    float grain = hash(gl_FragCoord.xy)-.5;
    c += grain*(.018+.04*sqrt(max(c.g,0.)));
    finalColor = vec4(c,1.);
}
