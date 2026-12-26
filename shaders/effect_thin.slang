#pragma once
#include "effect_types.slang"
#include "scene_access.slang"

#ifdef RASTER
static const float WHOLE = 4096, DENSEST = 1.6, LEAST = .125, FADE = 4;

struct Cover {
    float2 lo;
    float2 hi;
    float good;
};
uint weight_of(FxKind* k) { return k->look == L_SMOKE ? 1 : k->look == L_FLAME ? 2 : 0; }
float worth_of(Part p, FxKind* k, float size, float d, float w) {
    if (k->look != L_SMOKE) return 1;
    float a = half4_of(p.tint).a * color_over(k, p.age / p.life).a;
    a *= smoothstep(.15, .9 + size, d) * smoothstep(.1, .9, w / max(size, .05));
    return clamp(a * 3, .05, 1);
}
Cover cover_of(Part p, FxKind* k) {
    Frame* f = pc.f;
    float size = p.size * size_over(k, p.age / p.life), d = max(distance(p.pos, f->cam), .05);
    float4 q = mul(f->vp, float4(p.pos, 1));
    float2 wide = size / (pixel_size(f) * d) * f->res_inv * 2, at = q.xy / max(q.w, f->near);
    Cover s;
    s.lo = (clamp(at - wide, -1, 1) * .5 + .5) * FIELDS;
    s.hi = (clamp(at + wide, -1, 1) * .5 + .5) * FIELDS;
    s.good = worth_of(p, k, size, d, q.w);
    return s;
}
uint2 first_of(Cover s) { return min(uint2(s.lo), FIELDS - 1); }
uint2 last_of(Cover s) { return min(uint2(s.hi), FIELDS - 1); }
float within(Cover s, uint x, uint y) {
    float2 a = max(min(s.hi, float2(x, y) + 1) - max(s.lo, float2(x, y)), 0);
    return a.x * a.y;
}
void lay_on(Cover s, float weight) {
    uint2 a = first_of(s), b = last_of(s);
    for (uint y = a.y; y <= b.y; y++)
        for (uint x = a.x; x <= b.x; x++)
            InterlockedAdd(pc.count->tiles[y * FIELDS.x + x], uint(within(s, x, y) * weight * s.good * WHOLE + .5));
}
void even_out() {
    float room = float(pc.n) * WHOLE * FIELDS.x * FIELDS.y, most = float(pc.n) * WHOLE, all = 1, top = 1;
    for (uint k = 0; k < FIELDS.x * FIELDS.y; k++) {
        all += float(pc.count->tiles[k]);
        top = max(top, float(pc.count->tiles[k]));
    }
    if (all < room) most = top * room / all;
    for (uint turn = 0; turn < 8 && all >= room; turn++) {
        float used = 0, full = 0;
        for (uint k = 0; k < FIELDS.x * FIELDS.y; k++) {
            float lies = float(pc.count->tiles[k]);
            used += min(lies, most);
            full += lies > most ? 1 : 0;
        }
        if (full < 1) break;
        most += max(room - used, 0) / full;
    }
    pc.count->most = uint(min(most, 4e9));
}
float share_of(Cover s) {
    uint2 a = first_of(s), b = last_of(s);
    float all = 0, sum = 0;
    for (uint y = a.y; y <= b.y; y++) {
        for (uint x = a.x; x <= b.x; x++) {
            float part = within(s, x, y), lies = max(float(pc.count->tiles[y * FIELDS.x + x]), 1);
            all += part;
            sum += part * min(1, s.good * float(pc.count->most) / lies);
        }
    }
    return all > 0 ? sum / all : 1;
}
float stays(float lot, float share) { return saturate((share * 1.25 - lot) / (share * .25)); }
uint kept(float share, float stay) {
    return uint(max(share, LEAST) * 127 + .5) << 18 | uint(stay * 127 + .5) << 25;
}
uint thinned(uint i, Part p, FxKind* k) {
    if (pc.n == 0 || weight_of(k) == 0) return kept(1, 1);
    float share = share_of(cover_of(p, k)), stay = stays(frac(p.turn * 7.193), share);
    uint old = p.flags >> 4 & 0xfff;
    if (old > 0) {
        float was = float(old - 1) / 4094;
        stay = was + clamp(stay - was, -pc.dt * FADE, pc.dt * FADE);
    }
    pc.parts[i].flags = p.flags & ~0xfff0u | (uint(stay * 4094 + .5) + 1) << 4;
    return kept(share, stay);
}
float closer(float a, float share) { return 1 - pow(1 - min(saturate(a), .97), 1 / share); }
#endif
