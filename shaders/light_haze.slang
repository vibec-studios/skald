#define RASTER
#include "effect_draw.slang"

[shader("vertex")]
float4 bent_vs(uint vi: SV_VertexID) : SV_Position { return float4(vi == 1 ? 3 : -1, vi == 2 ? 3 : -1, 0, 1); }
[shader("fragment")]
float4 bent_fs(float4 pos: SV_Position) : SV_Target0 {
    Frame* f = pc.f;
    float2 uv = pos.xy * f->res_inv;
    float4 b = T2[pc.sheet_b].SampleLevel(S_LINEAR, uv, 0);
    float2 at = uv + b.xy * float2(f->res_inv.x / f->res_inv.y, 1);
    float z = T2[pc.depth].SampleLevel(S_POINT, at, 0).x;
    if (b.a < .002 || (z > 0 && f->near / z < b.z / b.a)) discard;
    return float4(T2[pc.sheet_a].SampleLevel(S_LINEAR, at, 0).rgb, 1);
}
