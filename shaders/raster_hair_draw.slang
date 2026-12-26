#define RASTER
#include "raster_hair.slang"

struct Push {
    Ref<Frame> f;
};
PASS(Push);

struct HairEdge {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS;
};

bool turned_away(Scene f, LockView r, Root q) {
    float3 v = f.cam - q.at;
    if (dot(v, v) < sq(.05)) return true;
    return r.length * r.scale < .07 && dot(q.now[2], normalize(v)) < -.3;
}

[shader("vertex")]
HairEdge hair_vs(uint corner: SV_VertexID, uint nr: SV_InstanceID) {
    Scene f = scene(pc.f);
    LockView r = row_of(f, nr);
    uint k = nr - r.first, c = corner % 6, part = corner / 6, at = k * (PARTS + 1);
    HairEdge o;
    o.pos = float4(0, 0, 0, 1);
    o.id = (AT_HAIR + nr) << 7 | part << 1 | (c > 2 ? 1 : 0);
    if (k >= r.count || asfloat(r.locks[at + 1].w) < r.length * .04) return o;
    Root q = root_of(f, r, at);
    if (turned_away(f, r, q)) return o;
    uint j = part + (c == 2 || c > 3 ? 1 : 0);
    float side = c == 1 || c == 3 || c == 4 ? 1 : -1, size = r.scale * whole(r, k), t = float(j) / PARTS;
    float3 push = pushed(f, r, q);
    float4 a = mul(f.vp, float4(q.at + point_of(r, q.now, at, j > 0 ? j - 1 : 0, push, size), 1));
    float4 p = mul(f.vp, float4(q.at + point_of(r, q.now, at, j, push, size), 1));
    float4 b = mul(f.vp, float4(q.at + point_of(r, q.now, at, min(j + 1, PARTS), push, size), 1));
    float2 d = (b.xy / max(b.w, f.near) - a.xy / max(a.w, f.near)) * f.res;
    float l = length(d);
    d = l > 1e-5 ? d / l : float2(0, 1);
    float wide = max(r.width * (1 - r.taper * t * t) * r.focal / max(p.w, f.near), r.least * lerp(1, .5, t * t));
    p.xy += float2(-d.y, d.x) * side * wide * f.res_inv * p.w;
    o.pos = p;
    return o;
}
[shader("fragment")]
uint hair_fs(HairEdge v): SV_Target0 { return v.id + 1; }
