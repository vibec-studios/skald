use super::{
    make::chained,
    state::{Block, MARK, Picture, Room, fresh, raw, state},
    strict::Look,
};
use skald_gpu::vk::{self, Handle};
use std::{
    alloc::{Layout, alloc_zeroed, dealloc},
    ffi::c_void,
};

const KINDS: u32 = 0b111;
const TEXEL: u64 = 16;
const BOTH: vk::ImageUsageFlags = vk::ImageUsageFlags::from_raw(
    vk::ImageUsageFlags::STORAGE.as_raw() | vk::ImageUsageFlags::COLOR_ATTACHMENT.as_raw(),
);

fn layout(size: usize) -> Layout {
    Layout::from_size_align(size.max(1), 4096).unwrap()
}
pub(super) unsafe extern "system" fn allocate(
    _: vk::Device,
    info: *const vk::MemoryAllocateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::DeviceMemory,
) -> vk::Result {
    let (kind, size) = unsafe { ((*info).memory_type_index, (*info).allocation_size as usize) };
    let at = if kind == 0 { 0 } else { unsafe { alloc_zeroed(layout(size)) as usize } };
    let mut s = state();
    let base = (kind as u64 + 1) << 56 | (s.number(&format!("memory {kind}")) as u64) << 36;
    let id = fresh();
    s.blocks.insert(id, Block { at, size, base, kind });
    unsafe { *out = vk::DeviceMemory::from_raw(id) };
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn free(_: vk::Device, m: vk::DeviceMemory, _: *const vk::AllocationCallbacks<'_>) {
    if let Some(b) = state().blocks.remove(&raw(m)).filter(|b| b.at != 0) {
        unsafe { dealloc(b.at as *mut u8, layout(b.size)) };
    }
}
pub(super) unsafe extern "system" fn map(
    _: vk::Device,
    m: vk::DeviceMemory,
    offset: u64,
    _: u64,
    _: vk::MemoryMapFlags,
    out: *mut *mut c_void,
) -> vk::Result {
    unsafe { *out = (state().blocks[&raw(m)].at + offset as usize) as *mut c_void };
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn unmap(_: vk::Device, _: vk::DeviceMemory) {}
pub(super) unsafe extern "system" fn buffer(
    _: vk::Device,
    info: *const vk::BufferCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::Buffer,
) -> vk::Result {
    let id = fresh();
    unsafe {
        state().buffers.insert(id, Room { size: (*info).size, addr: 0 });
        *out = vk::Buffer::from_raw(id);
    }
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn buffer_needs(_: vk::Device, b: vk::Buffer, out: *mut vk::MemoryRequirements) {
    let size = state().buffers[&raw(b)].size;
    unsafe { *out = vk::MemoryRequirements { size, alignment: 16, memory_type_bits: KINDS } };
}
pub(super) unsafe extern "system" fn bind_buffer(
    _: vk::Device,
    b: vk::Buffer,
    m: vk::DeviceMemory,
    at: u64,
) -> vk::Result {
    let mut s = state();
    let addr = s.blocks[&raw(m)].base + at;
    s.buffers.get_mut(&raw(b)).unwrap().addr = addr;
    s.spots.insert(addr, raw(b));
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn address(_: vk::Device, info: *const vk::BufferDeviceAddressInfo<'_>) -> u64 {
    state().buffers[&raw(unsafe { (*info).buffer })].addr
}
pub(super) unsafe extern "system" fn image(
    _: vk::Device,
    info: *const vk::ImageCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::Image,
) -> vk::Result {
    let i = unsafe { &*info };
    let e = i.extent;
    let mut kind = format!("{:?} {}x{}", i.format, e.width, e.height).to_lowercase();
    if e.depth > 1 {
        kind += &format!("x{}", e.depth);
    }
    if i.array_layers > 1 {
        kind += &format!(" with {} layers", i.array_layers);
    }
    let texels = e.width as u64 * e.height as u64 * e.depth as u64 * i.array_layers as u64;
    let mut s = state();
    let name = format!("{MARK}{kind} #{}{MARK}", s.number(&kind));
    let id = fresh();
    let new = Picture {
        name,
        size: texels * TEXEL,
        both: i.usage.contains(BOTH),
        usage: i.usage,
        edge: [e.width, e.height],
        layouts: vec![vk::ImageLayout::UNDEFINED; i.mip_levels as usize],
    };
    s.images.insert(id, new);
    unsafe { *out = vk::Image::from_raw(id) };
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn image_needs(_: vk::Device, i: vk::Image, out: *mut vk::MemoryRequirements) {
    let size = state().images[&raw(i)].size;
    unsafe { *out = vk::MemoryRequirements { size, alignment: 256, memory_type_bits: KINDS } };
}
pub(super) unsafe extern "system" fn bind_image(
    _: vk::Device,
    _: vk::Image,
    _: vk::DeviceMemory,
    _: u64,
) -> vk::Result {
    vk::Result::SUCCESS
}
pub(super) unsafe extern "system" fn view(
    _: vk::Device,
    info: *const vk::ImageViewCreateInfo<'_>,
    _: *const vk::AllocationCallbacks<'_>,
    out: *mut vk::ImageView,
) -> vk::Result {
    let (i, id) = (unsafe { &*info }, fresh());
    let (first, mut s) = (i.subresource_range.base_mip_level, state());
    let name = if first > 0 { format!("{} mip {first}", s.image(i.image)) } else { s.image(i.image).into() };
    let whole = s.images.get(&raw(i.image)).map(|p| p.usage).unwrap_or_default();
    let usage = unsafe { chained::<vk::ImageViewUsageCreateInfo<'_>>(i.p_next) }.map_or(whole, |u| u.usage);
    let (count, all) = (i.subresource_range.level_count, s.images.get(&raw(i.image)).map_or(0, |p| p.layouts.len()));
    let mips = if count == vk::REMAINING_MIP_LEVELS { all as u32 - first } else { count };
    let solid = i.view_type == vk::ImageViewType::TYPE_3D;
    s.views.insert(id, Look { name, image: raw(i.image), usage, format: i.format, mip: first, mips, solid });
    unsafe { *out = vk::ImageView::from_raw(id) };
    vk::Result::SUCCESS
}
