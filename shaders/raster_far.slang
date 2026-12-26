#define RASTER
#include "portrait_shade.slang"
#include "raster_pixels.slang"

float shaded_to(Scene f) {
    if (!given(f.shades)) return .01;
    View<Shades> all = view(f.shades);
    return all.count > 0 ? all.maps[all.count - 1].reach : .01;
}

[shader("compute")] [numthreads(8, 8, 1)]
void shade_far(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    Scene f = scene(pc.f);
    if (any(float2(id.xy) >= f.res)) return;
    uint n = number_at(id.xy);
    uint slot = (n - 1) >> 7;
    if (n == 0 || slot < AT_FAR || slot >= AT_HAIR) return;
    uint2 seen = visible_at(slot);
    InstanceView i = instance(f, thing_of(seen));
    CHANNELS = i.channels;
    PLANT = true;
    float3 world;
    GOut o = portrait_shade(f, i, view(pc.portraits, seen.y), (n - 1) & 127, id.xy, shaded_to(f), world);
    put_lit(f, id.xy, o, world);
}
