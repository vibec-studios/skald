use brotli_decompressor::DecompressorWriter;
use std::io::Write;

const PART: usize = 1 << 16;

pub struct Unpack {
    part: Vec<u8>,
    to: DecompressorWriter<Vec<u8>>,
}

#[unsafe(no_mangle)]
pub extern "C" fn begin() -> *mut Unpack {
    Box::into_raw(Box::new(Unpack { part: vec![], to: DecompressorWriter::new(vec![], PART) }))
}
#[unsafe(no_mangle)]
pub extern "C" fn room(u: &mut Unpack, bytes: usize) -> *mut u8 {
    u.part.resize(bytes, 0);
    u.part.as_mut_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn unpack(u: &mut Unpack) -> i32 {
    u.to.get_mut().clear();
    if u.to.write_all(&u.part).is_err() { -1 } else { u.to.get_ref().len() as i32 }
}
#[unsafe(no_mangle)]
pub extern "C" fn made(u: &Unpack) -> *const u8 {
    u.to.get_ref().as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn whole(u: &mut Unpack) -> bool {
    u.to.get_mut().clear();
    u.to.close().is_ok() && u.to.get_ref().is_empty()
}
