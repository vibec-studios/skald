#define RASTER
#include "face.slang"
#include "raster_hair.slang"
#include "raster_pixels.slang"
#include "view.slang"

float3 tone_of(Layer l, float2 uv) { return image(l.base).SampleLevel(S_REPEAT, uv * l.tile, 2).rgb * l.tint.rgb; }
float3 varied(float a, float k) {
    float b = frac(a * 7.31);
    return (1 + (a - .5) * .8 * k) * lerp(float3(1), float3(1.10, 1, .88), (b - .5) * 2 * max(k - .2, 0));
}
float soaked(InstanceView i, float y) {
    float water = floor(i.wet.x) / 255 * smoothstep(.05, -.05, y - i.wet.y);
    return saturate(max(frac(i.wet.x), water));
}
float3 colour(Scene f, LockView r, InstanceView i, Root q) {
    MaterialView m = material(f, r.material);
    MeshView s = mesh(f, i.mesh);
    Vertex a = s.verts[q.v.x], b = s.verts[q.v.y], c = s.verts[q.v.z];
    float2 uv = a.uv * q.w.x + b.uv * q.w.y + c.uv * q.w.z;
    float4 color = unpack_u8(a.color) * q.w.x + unpack_u8(b.color) * q.w.y + unpack_u8(c.color) * q.w.z;
    float3 base = m.mean;
    if ((m.flags & M_BODY) == 0) base /= max(float3(m.paint.rough, m.paint.coat_rough, m.paint.flakes), 1e-3);
    if ((m.flags & M_UV_A) != 0) base = tone_of(m.a, uv);
    if ((m.flags & (M_LAYER_B | M_UV_B)) == (M_LAYER_B | M_UV_B)) base = lerp(base, tone_of(m.b, uv), color.a);
    return base * lerp(float3(1), i.tint.rgb, i.tint.a) * varied(i.variation, m.vary) * lerp(.82, 1.18, color.b);
}
float3 skin_at(InstanceView i, Root q) {
    return normalize(unpack_n(i.skinned[q.v.x].normal) * q.w.x + unpack_n(i.skinned[q.v.y].normal) * q.w.y
        + unpack_n(i.skinned[q.v.z].normal) * q.w.z);
}
float let_through(LockView r, float deep, float facing) {
    float above = min(r.thick, 4) * (1 - deep) * .5 / max(facing, .25);
    return exp(-above - r.thick * saturate(.3 - facing) * 1.5);
}

[shader("compute")] [numthreads(8, 8, 1)]
void shade_hair(uint3 id: SV_DispatchThreadID) {
    RICH = false;
    PLANT = false;
    Scene f = scene(pc.f);
    if (any(float2(id.xy) >= f.res)) return;
    uint n = number_at(id.xy), slot = (n - 1) >> 7;
    if (n == 0 || slot < AT_HAIR) return;
    uint nr = slot - AT_HAIR, part = (n - 1 & 127) >> 1;
    LockView r = row_of(f, nr);
    InstanceView i = instance(f, r.thing);
    CHANNELS = i.channels;
    uint k = nr - r.first, at = k * (PARTS + 1);
    Root q = root_of(f, r, at);
    float3 push = pushed(f, r, q);
    float size = r.scale * whole(r, k);
    float3 a = point_of(r, q.now, at, part, push, size), b = point_of(r, q.now, at, part + 1, push, size), d = b - a;
    float2 uv = (float2(id.xy) + .5) * f.res_inv;
    float3 seen = world_of(f, uv, front_at(int2(id.xy))) - q.at;
    float t = saturate(dot(seen - a, d) / max(dot(d, d), 1e-12)), along = (part + t) / PARTS;
    float3 before = part > 0 ? b - point_of(r, q.now, at, part - 1, push, size) : d;
    float3 after_ = part + 1 < PARTS ? point_of(r, q.now, at, part + 2, push, size) - a : d;
    float3 dir = normalize(lerp(normalize(before + 1e-9), normalize(after_ + 1e-9), t) + 1e-6);
    float3 hang = a + d * t, world = q.at + hang;
    float3 old = q.was
        + lerp(point_of(r, q.old, at, part, push, size), point_of(r, q.old, at, part + 1, push, size), t);
    float4 kept = asfloat(uint4(r.locks[at + 1].w, r.locks[at + 2].w, r.locks[at + 3].w, r.locks[at + 4].w));

    float wet = soaked(i, world.y), deep = lerp(along, along * kept.x / r.length, .5);
    float3 base = colour(f, r, i, q) * lerp(r.root, r.tip, smoothstep(0, 1, along));
    base *= lerp(1, lerp(.78, 1.22, kept.y) * lerp(1, .7, kept.z), r.vary) * lerp(1, .5, wet);
    float ao = lerp(.3, 1, smoothstep(0, .65, deep)) * kept.w;
    float rough = lerp(clamp(material(f, r.material).mean_rough, .25, .75), .22, wet);

    float3 skin = skin_at(i, q), v = normalize(f.cam - world), out_ = skin;
    if (r.ball > 0) out_ = normalize(lerp(normalize(hang + skin * r.ball), skin, exp(-length(hang) / .06)) + 1e-6);
    COAT = let_through(r, deep, dot(out_, f.sun_dir));
    float3 face = normalize(out_ - dir * dot(out_, dir) * .8 + 1e-6);
    float nv = dot(face, v);
    if (nv < .05) face = normalize(face + v * (.05 - nv));
    if (dot(out_, v) < 0) out_ = normalize(out_ - v * dot(out_, v) * 1.1);

    GOut o;
    o.albedo = float4(saturate(base), saturate(ao));
    o.normal = float4(oct_enc(face) * .5 + .5, oct_enc(out_) * .5 + .5);
    o.material = float4(rough, 0, .5, K_FUR);
    o.motion = motion_of(f, uv, mul(f.vp_prev, float4(old, 1)));
    o.emissive = float4(dir * .5 + .5, 0);
    put_lit(f, id.xy, o, world);
}
