#pragma once
#include "effect_types.slang"
#include "scene_access.slang"

static const float WHOLE = 4096;

float share_of_layers() {
    if (pc.n == 0) return 1;
    return min(1, float(pc.n) * WHOLE / max(float(pc.count->layers), 1));
}
uint weight_of(FxKind* k) { return k->look == L_SMOKE ? 1 : k->look == L_FLAME ? 2 : 0; }
uint covered(Frame* f, float4 q, float r, float away) {
    float2 half_size = r / (pixel_size(f) * max(away, .05)) * f->res_inv * 2, at = q.xy / max(q.w, f->near);
    float2 seen = max(min(at + half_size, 1) - max(at - half_size, -1), 0) * .5;
    return uint(seen.x * seen.y * WHOLE + .5);
}
float thinned(float a, float lot, float share) {
    float stays = saturate((share * 1.25 - lot) / (share * .25));
    return (1 - pow(1 - min(saturate(a), .97), 1 / share)) * stays;
}
