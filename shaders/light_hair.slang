#include "hair_seed.slang"
#include "hair_shape.slang"

struct PlantPush {
    Hair* row;
    uint4* locks;
    uint count;
    uint pad;
};
[[vk::push_constant]] PlantPush plant;

static const uint PARTS = 4;

[shader("compute")] [numthreads(64, 1, 1)]
void plant_hair(uint3 id: SV_DispatchThreadID) {
    uint i = id.x;
    if (i >= plant.count) return;
    Hair* h = plant.row;
    Plot t;
    float3 n;
    Strand s = sown(h, i, t, n);
    Groom g = h->g;
    Trait me = self_of(g, i, float(s.shares >> 16 & 255) / 255);
    float3 shape[POINTS];
    lie(g, me, t.p, n, unpack_n(s.pull) * s.far, g.clump, h->ball, PARTS, shape);
    float4 kept = float4(me.length, me.c, me.under ? 1 : 0, float(s.shares >> 24) / 255);
    uint at = i * (PARTS + 1);
    plant.locks[at] = uint4(t.v, s.bary);
    for (uint k = 0; k < PARTS; k++) plant.locks[at + 1 + k] = asuint(float4(mul(t.rest, shape[k + 1]), kept[k]));
}
