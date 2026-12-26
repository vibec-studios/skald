use crate::RATE;
use anyhow::{Context, Result, ensure};
use ogg::writing::PacketWriteEndInfo as End;
use unsafe_libopus as lib;

const FRAME: usize = 960;
const ROLL: usize = 3840;

const AUDIO: i32 = 2049;
const SET_BITRATE: i32 = 4002;
const SET_COMPLEXITY: i32 = 4010;
const GET_LOOKAHEAD: i32 = 4027;
const RESET: i32 = 4028;

pub fn encode(x: &[[f32; 2]], channels: usize, rate: i32) -> Result<Vec<u8>> {
    encode_in(x, channels, rate, |_| FRAME)
}
fn encode_in(x: &[[f32; 2]], channels: usize, rate: i32, size: impl Fn(usize) -> usize) -> Result<Vec<u8>> {
    let mut err = 0;
    #[allow(unsafe_code, reason = "called as the manual of libopus says, every buffer is large enough")]
    let e = unsafe { lib::opus_encoder_create(RATE as i32, channels as i32, AUDIO, &mut err) };
    ensure!(err == 0 && !e.is_null(), "the Opus encoder did not start ({err})");
    let mut skip = 0i32;
    unsafe {
        lib::opus_encoder_ctl!(e, SET_BITRATE, rate);
        lib::opus_encoder_ctl!(e, SET_COMPLEXITY, 10i32);
        lib::opus_encoder_ctl!(e, GET_LOOKAHEAD, &mut skip);
    }
    let skip = skip.max(0) as usize;
    let mut head = b"OpusHead\x01".to_vec();
    head.push(channels as u8);
    head.extend((skip as u16).to_le_bytes());
    head.extend(RATE.to_le_bytes());
    head.extend([0, 0, 0]);
    let mut tags = b"OpusTags".to_vec();
    tags.extend(5u32.to_le_bytes());
    tags.extend(b"skald");
    tags.extend(0u32.to_le_bytes());
    let mut w = ogg::PacketWriter::new(vec![]);
    w.write_packet(head, 1, End::EndPage, 0)?;
    w.write_packet(tags, 1, End::EndPage, 0)?;
    let whole = x.len() + skip;
    let mut out = vec![0u8; 4000];
    let mut from = 0;
    for k in 0.. {
        let long = size(k);
        let at = |i: usize| x.get(from + i).copied().unwrap_or([0.0; 2]);
        let pcm: Vec<f32> = (0..long * channels).map(|i| at(i / channels)[i % channels]).collect();
        let n = unsafe { lib::opus_encode_float(e, pcm.as_ptr(), long as i32, out.as_mut_ptr(), out.len() as i32) };
        if n < 0 {
            unsafe { lib::opus_encoder_destroy(e) };
            anyhow::bail!("Opus could not encode ({n})");
        }
        from += long;
        let last = from >= whole;
        let pos = from.min(whole);
        let end = if last { End::EndStream } else { End::NormalPacket };
        w.write_packet(out[..n as usize].to_vec(), 1, end, pos as u64)?;
        if last {
            break;
        }
    }
    unsafe { lib::opus_encoder_destroy(e) };
    Ok(w.into_inner())
}

pub struct Index {
    pub channels: usize,
    pub frames: usize,
    skip: usize,
    packets: Vec<Vec<u8>>,
    starts: Vec<usize>,
}
#[allow(unsafe_code, reason = "the packet is as long as it says")]
fn length(packet: &[u8]) -> usize {
    let n = unsafe { lib::opus_packet_get_nb_samples(packet.as_ptr(), packet.len() as i32, RATE as i32) };
    n.max(0) as usize
}
pub fn index(b: &[u8]) -> Result<Index> {
    let mut r = ogg::PacketReader::new(std::io::Cursor::new(b));
    let head = r.read_packet()?.context("the Opus file is empty")?.data;
    ensure!(head.len() >= 19 && head.starts_with(b"OpusHead"), "the Opus header is broken");
    ensure!(head[18] == 0 && head[9] <= 2, "Opus with more than two channels cannot be read");
    let (channels, skip) = (head[9] as usize, u16::from_le_bytes([head[10], head[11]]) as usize);
    r.read_packet()?;
    let (mut packets, mut starts, mut at, mut end) = (vec![], vec![], 0, 0);
    while let Some(p) = r.read_packet()? {
        end = end.max(p.absgp_page() as usize);
        starts.push(at);
        at += length(&p.data);
        packets.push(p.data);
    }
    Ok(Index { channels, frames: end.saturating_sub(skip), skip, packets, starts })
}

pub struct Decoder {
    d: *mut lib::OpusDecoder,
    channels: usize,
    packet: usize,
    drop: usize,
    at: usize,
}
#[allow(unsafe_code, reason = "nobody else has this pointer")]
unsafe impl Send for Decoder {}
impl Drop for Decoder {
    fn drop(&mut self) {
        unsafe { lib::opus_decoder_destroy(self.d) }
    }
}
impl Decoder {
    pub fn new(i: &Index) -> Result<Self> {
        let mut err = 0;
        let d = unsafe { lib::opus_decoder_create(RATE as i32, i.channels as i32, &mut err) };
        ensure!(err == 0 && !d.is_null(), "the Opus decoder did not start ({err})");
        Ok(Self { d, channels: i.channels, packet: 0, drop: i.skip, at: 0 })
    }
    pub fn seek(&mut self, i: &Index, frame: usize) {
        let goal = frame + i.skip;
        self.packet = i.starts.partition_point(|s| s + ROLL <= goal).saturating_sub(1);
        self.drop = goal - i.starts.get(self.packet).copied().unwrap_or(0);
        self.at = frame;
        unsafe { lib::opus_decoder_ctl!(self.d, RESET,) };
    }
    pub fn more(&mut self, i: &Index, out: &mut Vec<[f32; 2]>) -> Result<bool> {
        let Some(p) = i.packets.get(self.packet).filter(|_| self.at < i.frames) else { return Ok(false) };
        self.packet += 1;
        let mut pcm = vec![0f32; 5760 * self.channels];
        let n = unsafe { lib::opus_decode_float(self.d, p.as_ptr(), p.len() as i32, pcm.as_mut_ptr(), 5760, 0) };
        ensure!(n >= 0, "Opus could not decode a packet ({n})");
        let (n, c) = (n as usize, self.channels);
        let from = self.drop.min(n);
        self.drop -= from;
        let to = n.min(from + i.frames - self.at);
        out.extend((from..to).map(|k| [pcm[k * c], pcm[k * c + c - 1]]));
        self.at += to - from;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rest(i: &Index, from: usize) -> Vec<[f32; 2]> {
        let (mut d, mut out) = (Decoder::new(i).unwrap(), vec![]);
        d.seek(i, from);
        while d.more(i, &mut out).unwrap() {}
        out
    }
    #[test]
    fn a_file_with_packets_of_any_length_plays_from_the_right_place() {
        let rising = |k: usize| {
            let t = k as f32 / RATE as f32;
            0.5 * ((200.0 + 400.0 * t) * t * std::f32::consts::TAU).sin()
        };
        let x: Vec<[f32; 2]> = (0..RATE as usize * 2).map(|k| [rising(k); 2]).collect();
        for sizes in [&[960][..], &[480], &[1920], &[2880], &[120, 2880, 480, 1920, 240]] {
            let i = index(&encode_in(&x, 2, 128_000, |k| sizes[k % sizes.len()]).unwrap()).unwrap();
            assert_eq!(rest(&i, 0).len(), x.len(), "{sizes:?}");
            for from in [1, 3000, 20_001, 48_000, 77_777, x.len() - 500] {
                let y = rest(&i, from);
                assert_eq!(y.len(), x.len() - from, "{sizes:?} from {from}");
                let sum: f32 = y.iter().zip(&x[from..]).map(|(a, b)| (a[0] - b[0]).powi(2)).sum();
                let off = (sum / y.len() as f32).sqrt();
                assert!(off < 0.05, "{sizes:?} from {from}: {off}");
            }
        }
    }
}
