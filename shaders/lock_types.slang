#pragma once
#include "scene_ref.slang"

struct LockRow {
    Ref<uint4> locks;
    uint thing;
    uint material;
    uint first;
    uint count;
    float width;
    float least;
    float3 root;
    float taper;
    float3 tip;
    float sway;
    float length;
    float scale;
    float focal;
    float ball;
    float thick;
    float vary;
};
struct Locks {
    Ref<LockRow> rows;
    Ref<uint> heaps;
};
static const uint HEAP = 64;
