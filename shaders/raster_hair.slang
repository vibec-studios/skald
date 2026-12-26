#pragma once
#include "common.slang"
#include "math.slang"
#include "raster_far_slots.slang"

typealias LockView = View<LockRow>;
static const uint PARTS = 4;

LockView row_of(Scene f, uint nr) {
    View<Locks> all = view(f.hairs);
    return view(all.rows, all.heaps[nr / HEAP]);
}

struct Root {
    uint3 v;
    float3 w;
    float3x3 now, old;
    float3 at, was;
};
Root root_of(Scene f, LockView r, uint at) {
    uint4 a = r.locks[at];
    InstanceView i = instance(f, r.thing);
    SkinnedVertex x = i.skinned[a.x], y = i.skinned[a.y], z = i.skinned[a.z];
    float2 b = float2(a.w & 0xffff, a.w >> 16) / 65535.0;
    Root o;
    o.v = a.xyz;
    o.w = float3(1 - b.x - b.y, b);
    o.now = frame_of(x.pos, y.pos, z.pos);
    o.old = frame_of(x.prev, y.prev, z.prev);
    float sink = min(.0015, r.length * r.scale * .1);
    o.at = x.pos * o.w.x + y.pos * o.w.y + z.pos * o.w.z - o.now[2] * sink;
    o.was = x.prev * o.w.x + y.prev * o.w.y + z.prev * o.w.z - o.old[2] * sink;
    return o;
}

float3 pushed(Scene f, LockView r, Root o) {
    float3 p = o.at, carried = (o.at - o.was) / max(f.dt, 1e-3);
    if (dot(carried, carried) > 3600) carried = 0;
    float t = f.time;
    float g = sin(dot(p, float3(2.1, 1.3, 1.7)) - t * 3.1) + .6 * sin(dot(p, float3(-5, 4, 7)) - t * 6.7);
    float3 swirl = float3(sin(p.z * 9 + t * 5.7), .6 * sin(p.x * 8 + t * 4.1), sin(p.y * 9 + t * 7.3));
    return r.sway * (f.wind * (float3(.9, 0, .4) * (1 + .55 * g) + swirl * .3) - carried);
}

float whole(LockView r, uint k) { return saturate(float(r.count - k) / max(float(r.count) * .12, 1)); }

float3 point_of(LockView r, float3x3 turn, uint at, uint k, float3 push, float size) {
    if (k == 0) return 0;
    float3 p = mul(asfloat(r.locks[at + k].xyz), turn) * size;
    float along = float(k) / PARTS, l = length(p);
    float3 o = push * along / sq(lerp(1.7, .75, along));
    o *= min(1, .35 * l / max(length(o), 1e-6));
    return normalize(p + o + 1e-9) * l;
}
