#define RASTER
#include "ambient.slang"
#include "mask.slang"
#include "noise.slang"
#include "sun_shadow.slang"
#include "view.slang"

struct Push {
    Frame* f;
    Fall* falls;
    uint depth;
};
[[vk::push_constant]] Push pc;

static const float2 CORNER[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1),
    float2(-1, 1) };
static const float DRAG = 1.1;

struct Wet {
    float4 pos: SV_Position;
    [[vk::location(0)]] float2 uv: UV;
    [[vk::location(1)]] nointerpolation float4 color: COLOR;
    [[vk::location(2)]] nointerpolation float seed: SEED;
    [[vk::location(3)]] float w: W;
};
struct Flown {
    float3 pos;
    float3 vel;
    float age;
    float life;
    float size;
};
Flown flown(Frame* f, Fall a, uint own, bool puff) {
    uint s = pcg(own);
    Flown o;
    o.life = puff ? lerp(1.2, 3.6, rnd(s)) : lerp(.4, 1.3, rnd(s));
    float turns = f->time / o.life + rnd(s);
    o.age = frac(turns) * o.life;
    s = pcg(own * 31 + uint(turns));
    float3 aside = float3(-a.dir.y, 0, a.dir.x), ahead = float3(a.dir.x, 0, a.dir.y);
    float force = min(sqrt(19.6 * max(a.top.y - a.base.y, .1)), 11), across = (rnd(s) + rnd(s) - 1) * .55 * a.width;
    o.pos = a.base + aside * across + ahead * (rnd(s) * 1.1 - .1) + float3(0, .05, 0);
    float3 n = normalize(ahead * (.35 + .9 * rnd(s)) + aside * (rnd(s) - .5) * 2.4 + float3(0, .9, 0));
    float z = rnd(s), t = o.age;
    if (puff) {
        o.vel = n * force * (.10 + .45 * z * z) + float3(0, rnd(s) * .7, 0);
        float gone = (1 - exp(-DRAG * t)) / DRAG;
        o.pos += o.vel * gone + float3(.5, 0, .22) * f->wind * (t - gone);
        o.size = (.3 + .7 * sq(rnd(s))) * (1 + t * 1.5);
    } else {
        o.vel = n * force * (.18 + .42 * z);
        o.pos += o.vel * t - float3(0, 4.9 * t * t, 0);
        o.vel.y -= 9.8 * t;
        o.size = lerp(.005, .018, pow(rnd(s), 3));
    }
    return o;
}
[shader("vertex")]
Wet spray_vs(uint vi: SV_VertexID, uint who: SV_InstanceID) {
    Frame* f = pc.f;
    Wet o = {};
    Fall a = pc.falls[who];
    uint k = vi / 6;
    bool puff = k % 12 == 0;
    Flown s = flown(f, a, k + who * 7919, puff);
    float3 v = f->cam - s.pos, rt = float3(f->view[0].xyz), up = float3(f->view[1].xyz);
    float d = max(length(v), 1e-3), alpha;
    if (!puff && s.pos.y < a.base.y - .05) return o;
    v /= d;
    float2 q = CORNER[vi % 6];
    o.uv = q;
    o.seed = puff ? frac(k * .618034 + who * .37) + 1 : 0;
    if (puff) {
        s.size = min(s.size, d * .25);
        alpha = .26 * smoothstep(0, .25, s.age) * smoothstep(0, .9, s.life - s.age) / (1 + s.age * .7);
        alpha *= smoothstep(.4, 2, d);
    } else {
        float px = s.size / (pixel_size(f) * d), l = max(length(s.vel), .01);
        s.size *= clamp(1 / px, 1, 1e4);
        alpha = saturate(px) * .85 * smoothstep(.6, 2.2, d);
        float3 dir = s.vel / l, side = cross(dir, v);
        if (dot(side, side) > 1e-5) {
            rt = normalize(side);
            up = dir * (1 + l * .006 / s.size);
        }
    }
    float ahead = pow(saturate(dot(-v, f->sun_dir)), 6), sun = sun_in_air(f, s.pos, max(s.size, .1));
    float3 c = ambient_foam(f, s.pos, v) + f->sun_color * sun * (.12 + .30 * ahead);
    o.pos = mul(f->vp, float4(s.pos + (rt * q.x + up * q.y) * s.size, 1));
    o.w = o.pos.w;
    o.color = float4(c, alpha);
    return o;
}
[shader("fragment")]
Over spray_fs(Wet v) {
    Frame* f = pc.f;
    float r = length(v.uv), z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x;
    float room = (z <= 0 ? 1e4 : f->near / z) - v.w;
    if (r > 1 || room < 0) discard;
    float a = smoothstep(1, .25, r);
    if (v.seed > 0) {
        float n = vnoise(float3(v.uv * 1.8 + v.seed * 40, f->time * .4)) * .65
            + vnoise(float3(v.uv * 4.1 - v.seed * 23, f->time * .6)) * .35;
        a = smoothstep(1, .15, r) * smoothstep(.22, .75, n + .28 * (1 - r)) * saturate(room * 2.2);
    }
    a = saturate(a * v.color.a);
    return over(f, float4(v.color.rgb * a, a));
}
