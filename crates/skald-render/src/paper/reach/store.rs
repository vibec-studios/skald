use super::super::state::{State, raw};
use skald_gpu::vk;
use std::collections::HashMap;

const PAGE: u64 = 4096;
const LARGE: u64 = 1 << 20;

struct Page {
    bytes: [u8; PAGE as usize],
    known: [bool; PAGE as usize / 4],
}
#[derive(Default)]
pub(in crate::paper) struct Store(HashMap<u64, Box<Page>>);
impl Store {
    fn word(&self, at: u64) -> Option<u32> {
        let (p, k) = (self.0.get(&(at / PAGE))?, (at % PAGE) as usize & !3);
        p.known[k / 4].then(|| u32::from_le_bytes([p.bytes[k], p.bytes[k + 1], p.bytes[k + 2], p.bytes[k + 3]]))
    }
    fn put(&mut self, at: u64, word: Option<u32>) {
        let new = || Box::new(Page { bytes: [0; PAGE as usize], known: [false; PAGE as usize / 4] });
        let (p, k) = (self.0.entry(at / PAGE).or_insert_with(new), (at % PAGE) as usize & !3);
        p.known[k / 4] = word.is_some();
        p.bytes[k..k + 4].copy_from_slice(&word.unwrap_or(0).to_le_bytes());
    }
}

impl State {
    pub(super) fn words(&self, from: u64) -> impl Fn(u64) -> Option<u32> {
        let mut all = self.blocks.values().map(|b| (b.base, b.base + b.size as u64, b.at as u64));
        let block = all.find(|(start, end, _)| (*start..*end).contains(&from));
        move |at| match block {
            Some((_, _, 0)) => self.store.word(at),
            Some((start, end, real)) if at >= start && at + 4 <= end => {
                Some(unsafe { ((real + at - start) as *const u32).read_unaligned() })
            }
            _ => None,
        }
    }
    fn room(&self, b: vk::Buffer, at: u64, size: u64) -> Option<u64> {
        let r = self.buffers.get(&raw(b)).filter(|r| !self.quiet && r.addr >> 56 == 1)?;
        (size.min(r.size) <= LARGE).then_some(r.addr + at)
    }
    pub(in crate::paper) fn copied(&mut self, [from, to]: [vk::Buffer; 2], r: &vk::BufferCopy) {
        let Some(to) = self.room(to, r.dst_offset, r.size) else { return };
        let Some(from) = self.buffers.get(&raw(from)).map(|b| b.addr + r.src_offset) else { return };
        let all: Vec<_> = {
            let read = self.words(from);
            (0..r.size).step_by(4).map(|k| read(from + k)).collect()
        };
        (0..).zip(all).for_each(|(k, word)| self.store.put(to + k * 4, word));
    }
    pub(in crate::paper) fn written(&mut self, (b, at): (vk::Buffer, u64), words: &[u32]) {
        let Some(to) = self.room(b, at, words.len() as u64 * 4) else { return };
        (0..).zip(words).for_each(|(k, w)| self.store.put(to + k * 4, Some(*w)));
    }
    pub(in crate::paper) fn filled(&mut self, (b, at): (vk::Buffer, u64), size: u64, value: u32) {
        let Some(to) = self.room(b, at, size) else { return };
        let size = size.min(self.buffers[&raw(b)].size - at);
        (0..size).step_by(4).for_each(|k| self.store.put(to + k, Some(value)));
    }
    pub(super) fn behind(&self, at: u64) -> Option<u64> {
        let (start, id) = self.spots.range(..=at).next_back()?;
        let end = start + self.buffers.get(id)?.size;
        let gpu = self.gpu.upgrade().filter(|_| at < end)?;
        Some(gpu.piece(*start..end, at)?.min(end - at))
    }
}
