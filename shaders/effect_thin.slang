#pragma once
#include "effect_types.slang"
#include "scene_access.slang"

static const float WHOLE = 4096;

static const float DENSEST = 4;

float share_of_layers() { return pc.n == 0 ? 1e6 : float(pc.n) * WHOLE / max(float(pc.count->layers), 1); }
float worth(Part p, FxKind* k, float size, float d, float w) {
    if (k->look != L_SMOKE) return 1;
    float a = half4_of(p.tint).a * color_over(k, p.age / p.life).a;
    a *= smoothstep(.15, .9 + size, d) * smoothstep(.1, .9, w / max(size, .05));
    return clamp(a * 3, .05, 1);
}
uint weight_of(FxKind* k) { return k->look == L_SMOKE ? 1 : k->look == L_FLAME ? 2 : 0; }
float covered(Frame* f, float4 q, float r, float away) {
    float2 half_size = r / (pixel_size(f) * max(away, .05)) * f->res_inv * 2, at = q.xy / max(q.w, f->near);
    float2 seen = max(min(at + half_size, 1) - max(at - half_size, -1), 0) * .5;
    return seen.x * seen.y * WHOLE;
}
float stays(float lot, float share) { return saturate((share * 1.25 - lot) / (share * .25)); }
float closer(float a, float share) { return 1 - pow(1 - min(saturate(a), .97), 1 / share); }
