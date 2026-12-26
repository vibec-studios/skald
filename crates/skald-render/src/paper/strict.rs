use super::{
    cmd::{layout, slice},
    reach,
    state::{MARK, State, raw, state},
};
use skald_gpu::vk::{self, ImageLayout as L, ImageUsageFlags as U};
use std::fmt::{Display, Formatter, Result};

pub(super) struct Look {
    pub name: String,
    pub image: u64,
    pub usage: U,
    pub format: vk::Format,
    pub mip: u32,
    pub mips: u32,
    pub solid: bool,
}
#[derive(Clone, Default, PartialEq)]
pub(super) struct Surface {
    pub colors: Vec<vk::Format>,
    pub depth: vk::Format,
}
impl Display for Surface {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{:?} with the depth {:?}", self.colors, self.depth)
    }
}

pub(super) fn needs(l: L) -> U {
    match l {
        L::GENERAL => U::STORAGE,
        L::SHADER_READ_ONLY_OPTIMAL => U::SAMPLED,
        L::DEPTH_READ_ONLY_OPTIMAL => U::SAMPLED | U::DEPTH_STENCIL_ATTACHMENT,
        L::COLOR_ATTACHMENT_OPTIMAL => U::COLOR_ATTACHMENT,
        L::DEPTH_ATTACHMENT_OPTIMAL => U::DEPTH_STENCIL_ATTACHMENT,
        L::TRANSFER_SRC_OPTIMAL => U::TRANSFER_SRC,
        L::TRANSFER_DST_OPTIMAL => U::TRANSFER_DST,
        _ => U::empty(),
    }
}

impl State {
    pub fn fault(&mut self, c: vk::CommandBuffer, what: String) {
        let after = self.commands.get(&raw(c)).map_or("", |c| &c.pipe);
        let whole = if after.is_empty() { what } else { format!("{what} ({after} was bound)") };
        let text = whole.replace(MARK, "");
        if !self.faults.contains(&text) {
            self.faults.push(text);
        }
    }
    fn is_drawing(&self, c: vk::CommandBuffer) -> bool {
        self.commands.get(&raw(c)).is_some_and(|c| c.open.is_some())
    }
    fn stands(&mut self, c: vk::CommandBuffer, (image, mip): (u64, u32), want: L, what: &str) {
        let Some(p) = self.images.get(&image) else { return };
        let (name, is) = (p.name.clone(), p.layouts.get(mip as usize).copied().unwrap_or_default());
        if is != want {
            self.fault(c, format!("{name} mip {mip} is {what} as {}, but it is {}", layout(want), layout(is)));
        }
    }
}

pub(super) fn moves(c: vk::CommandBuffer, d: &vk::DependencyInfo<'_>) {
    let mut s = state();
    if s.quiet {
        return;
    }
    if s.is_drawing(c) {
        s.fault(c, "something waits in the middle of a drawing".into());
    }
    for b in unsafe { slice(d.p_image_memory_barriers, d.image_memory_barrier_count) } {
        let Some(p) = s.images.get_mut(&raw(b.image)) else { continue };
        let r = b.subresource_range;
        let count = if r.level_count == vk::REMAINING_MIP_LEVELS { usize::MAX } else { r.level_count as usize };
        let (mut wrong, name) = (None, p.name.clone());
        for (m, l) in p.layouts.iter_mut().enumerate().skip(r.base_mip_level as usize).take(count) {
            if b.old_layout != L::UNDEFINED && *l != b.old_layout {
                wrong = Some((m, *l));
            }
            *l = b.new_layout;
        }
        let lacks = !p.usage.contains(needs(b.new_layout));
        if let Some((m, l)) = wrong {
            s.fault(c, format!("{name} mip {m} is said to be {}, but it is {}", layout(b.old_layout), layout(l)));
        }
        if lacks {
            s.fault(c, format!("{name} was not made to be {}", layout(b.new_layout)));
        }
    }
}
pub(super) fn copies(c: vk::CommandBuffer, i: vk::Image, l: L, mips: &[u32]) {
    let mut s = state();
    if s.quiet {
        return;
    }
    if s.is_drawing(c) {
        s.fault(c, "something is copied in the middle of a drawing".into());
    }
    let Some(p) = s.images.get(&raw(i)) else { return };
    let all: Vec<_> = if mips.is_empty() { (0..p.layouts.len() as u32).collect() } else { mips.into() };
    if !p.usage.contains(needs(l)) {
        let name = p.name.clone();
        s.fault(c, format!("{name} was not made to be {}", layout(l)));
    }
    for m in all {
        s.stands(c, (raw(i), m), l, "used");
    }
}
pub(super) fn opens(c: vk::CommandBuffer, i: &vk::RenderingInfo<'_>) {
    let mut s = state();
    if s.quiet {
        return;
    }
    if s.is_drawing(c) {
        s.fault(c, "a drawing begins in the middle of another one".into());
    }
    let mut on = Surface::default();
    let colors = unsafe { slice(i.p_color_attachments, i.color_attachment_count) };
    let depth = unsafe { slice(i.p_depth_attachment, 1) };
    for (a, deep) in colors.iter().map(|a| (a, false)).chain(depth.iter().map(|a| (a, true))) {
        let Some(v) = s.views.get(&raw(a.image_view)) else {
            s.fault(c, "a drawing goes into a view that does not exist".into());
            continue;
        };
        let (name, at, format) = (v.name.clone(), (v.image, v.mip), v.format);
        if !v.usage.contains(needs(a.image_layout)) {
            s.fault(c, format!("{name} has no view to be {}", layout(a.image_layout)));
        }
        s.stands(c, at, a.image_layout, "drawn");
        let edge = s.images.get(&at.0).map_or([0; 2], |p| p.edge.map(|e| (e >> at.1).max(1)));
        let (o, e) = (i.render_area.offset, i.render_area.extent);
        if o.x as u32 + e.width > edge[0] || o.y as u32 + e.height > edge[1] {
            s.fault(c, format!("{name} is smaller than the {}x{} that are drawn", e.width, e.height));
        }
        if deep { on.depth = format } else { on.colors.push(format) }
    }
    s.commands.entry(raw(c)).or_default().open = Some(on);
}
pub(super) fn closes(c: vk::CommandBuffer) {
    if let Some(c) = state().commands.get_mut(&raw(c)) {
        c.open = None;
    }
}
pub(super) fn works(c: vk::CommandBuffer, draws: bool) {
    let mut s = state();
    if s.quiet {
        return;
    }
    let Some((bound, open)) = s.commands.get(&raw(c)).map(|c| (c.bound, c.open.clone())) else { return };
    s.used.insert(bound);
    match (draws, open) {
        _ if !s.pipes.contains_key(&bound) => s.fault(c, "a step runs whose pipeline was never made".into()),
        (true, None) => s.fault(c, "something is drawn outside of a drawing".into()),
        (false, Some(_)) => s.fault(c, "something is computed in the middle of a drawing".into()),
        (true, Some(on)) => {
            let made = s.surfaces.get(&bound).cloned().unwrap_or_default();
            if made != on {
                s.fault(c, format!("a pipeline made for {made} draws into {on}"));
            }
        }
        (false, None) => {}
    }
    reach::check(&mut s, c);
}
pub(super) fn shows(w: &vk::WriteDescriptorSet<'_>) {
    let want = match w.descriptor_type {
        vk::DescriptorType::STORAGE_IMAGE => L::GENERAL,
        vk::DescriptorType::SAMPLED_IMAGE => L::SHADER_READ_ONLY_OPTIMAL,
        _ => return,
    };
    let mut s = state();
    if s.quiet {
        return;
    }
    for (k, i) in (0..).zip(unsafe { slice(w.p_image_info, w.descriptor_count) }) {
        s.shown.insert((w.dst_binding, w.dst_array_element + k), (raw(i.image_view), i.image_layout));
        let v = s.views.get(&raw(i.image_view)).map(|v| (v.name.clone(), v.usage));
        match v {
            None => s.fault(vk::CommandBuffer::null(), "a shader is shown a view that does not exist".into()),
            Some((name, usage)) if !usage.contains(needs(want)) => {
                s.fault(vk::CommandBuffer::null(), format!("{name} has no view to be {}", layout(want)));
            }
            _ => {}
        }
    }
}
