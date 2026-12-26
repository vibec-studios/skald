#define RASTER
#include "haze.slang"
#include "lamp_shadow.slang"
#include "mist_shape.slang"
#include "view.slang"

struct Push {
    Frame* f;
    uint* lamps;
    uint depth;
};
[[vk::push_constant]] Push pc;

static const float LEAST = .004, EVEN = .11, NEAREST = .05;
static const float2 CORNER[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1),
    float2(-1, 1) };

struct Shine {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation float3 to: PLACE;
    [[vk::location(1)]] nointerpolation float far: FAR;
    [[vk::location(2)]] nointerpolation float3 color: COLOR;
    [[vk::location(3)]] nointerpolation float body: BODY;
    [[vk::location(4)]] nointerpolation uint lamp: LAMP;
};

float3 air_near(Frame* f, float3 p) {
    float3 o = p - f->origin, den = f->fog_density * (exp(-max(p.y, 0) / max(f->fog_height, .01)) * 1.2 + .10);
    for (uint k = 0; k < f->mists_n; k++) den += f->mists[k].color * mist_at(f, f->mists[k], p, o);
    return den;
}
[shader("vertex")]
Shine shine_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f;
    Shine o = {};
    uint id = pc.lamps[vi / 6];
    Light l = f->lights[id];
    float3 to = l.pos - f->cam, c = l.color * l.fog * EVEN * air_near(f, l.pos);
    float d = max(length(to), 1e-3), far = min(l.range, lum(c) * PI * f->exposure / LEAST);
    if (!(far > NEAREST)) return o;
    float w = dot(to, -float3(f->view[2].xyz));
    if (w < -far) return o;
    float2 q = CORNER[vi % 6];
    if (d > far * 1.5) {
        float3 side, up;
        basis(to / d, side, up);
        float wide = far * d / sqrt(d * d - far * far);
        o.pos = mul(f->vp, float4(l.pos + (side * q.x + up * q.y) * wide, 1));
    } else {
        o.pos = float4(q, 0, 1);
    }
    uint a, b, n;
    T3[f->fog_tex].GetDimensions(a, b, n);
    float4 at = mul(f->vp, float4(l.pos, 1));
    float3 air = float3(saturate(at.xy / max(at.w, f->near) * .5 + .5),
        pow(saturate(max(w, 0) / f->fog_far), 1 / 2.2) - .5 / n);
    o.to = to;
    o.far = far;
    o.color = c * T3[f->fog_tex].SampleLevel(S_LINEAR, air, 0).a;
    o.body = sq(l.radius) + sq(NEAREST);
    o.lamp = id;
    return o;
}
[shader("fragment")]
float4 shine_fs(Shine v) : SV_Target0 {
    Frame* f = pc.f;
    float3 d = ray_dir(f, v.pos.xy * f->res_inv);
    float z = T2[pc.depth].Load(int3(v.pos.xy, 0)).x, along = max(dot(d, -float3(f->view[2].xyz)), 1e-3);
    float close = dot(v.to, d), h2 = max(dot(v.to, v.to) - close * close, 0);
    float half_way = sqrt(max(v.far * v.far - h2, 0)), end = z > 0 ? f->near / z / along : 1e5;
    float from = max(-half_way, -close), to = min(half_way, end - close);
    if (to <= from) discard;
    float s = sqrt(h2 + v.body), a = atan(from / s), b = atan(to / s);
    float2 j = blue2(f, uint2(v.pos.xy), 5);
    LAMP_TURN = j.y * 2 * PI;
    float3 p = f->cam + d * (close + s * tan(lerp(a, b, j.x)));
    float3 way = normalize(f->cam + v.to - p + float3(0, 1e-5, 0));
    float open = lamp_open(f, v.lamp, p, way, true);
    return float4(v.color * ((b - a) / s * sq(saturate(1 - h2 / (v.far * v.far))) * open), 0);
}
