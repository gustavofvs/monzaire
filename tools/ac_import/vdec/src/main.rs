//! Decode a .vpk (u32-length-prefixed Vorbis ident, comment, setup, then audio packets) to a 16-bit WAV
use lewton::audio::{read_audio_packet, PreviousWindowRight};
use lewton::header::{read_header_comment, read_header_ident, read_header_setup};
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let mut p = 0usize;
    fn next(d: &[u8], p: &mut usize) -> Vec<u8> { let n = u32::from_le_bytes(d[*p..*p + 4].try_into().unwrap()) as usize; *p += 4; let s = d[*p..*p + n].to_vec(); *p += n; s }
    let id = read_header_ident(&next(&d, &mut p)).unwrap();
    let _c = read_header_comment(&next(&d, &mut p)).unwrap();
    let setup = read_header_setup(&next(&d, &mut p), id.audio_channels, (id.blocksize_0, id.blocksize_1)).unwrap();
    let mut pwr = PreviousWindowRight::new();
    let ch = id.audio_channels as usize;
    let mut pcm: Vec<i16> = Vec::new();
    while p < d.len() {
        let pk = next(&d, &mut p);
        if let Ok(s) = read_audio_packet(&id, &setup, &pk, &mut pwr) {
            let s: Vec<Vec<i16>> = s;
            for i in 0..s[0].len() { for c in 0..ch { pcm.push(s[c][i]); } }
        }
    }
    let mut f = std::fs::File::create(&a[2]).unwrap();
    let db = (pcm.len() * 2) as u32; let sr = id.audio_sample_rate;
    f.write_all(b"RIFF").unwrap(); f.write_all(&(36 + db).to_le_bytes()).unwrap(); f.write_all(b"WAVEfmt ").unwrap();
    f.write_all(&16u32.to_le_bytes()).unwrap(); f.write_all(&1u16.to_le_bytes()).unwrap(); f.write_all(&(ch as u16).to_le_bytes()).unwrap();
    f.write_all(&sr.to_le_bytes()).unwrap(); f.write_all(&(sr * ch as u32 * 2).to_le_bytes()).unwrap();
    f.write_all(&((ch * 2) as u16).to_le_bytes()).unwrap(); f.write_all(&16u16.to_le_bytes()).unwrap();
    f.write_all(b"data").unwrap(); f.write_all(&db.to_le_bytes()).unwrap();
    for x in pcm { f.write_all(&x.to_le_bytes()).unwrap(); }
}
