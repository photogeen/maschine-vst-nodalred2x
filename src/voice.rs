use super::*;
extern "C" {
    fn nr_new() -> *mut c_void;
    fn nr_drop(p: *mut c_void);
    fn nr_newrate(p: *mut c_void, rate: f64);
    fn nr_set(p: *mut c_void, i: i32, x: i32);
    fn nr_midi(p: *mut c_void, m: *const u8);
    fn nr_song(p: *mut c_void, beat: f64, bpm: f64, playing: i32);
    fn nr_render(p: *mut c_void, l: *mut f32, r: *mut f32, n: i32);
}
pub struct Voice {
    pub p: *mut c_void,
    pub last: [f64; N],
    pub rate: f64,
    beat: f64,
    bpm: f64,
    playing: bool,
}
impl Voice {
    pub fn new() -> Self {
        Self {
            p: unsafe { nr_new() },
            last: [-1.; N],
            rate: 44100.,
            beat: 0.,
            bpm: 0.,
            playing: false,
        }
    }
    pub fn rate(&mut self, rate: f64) {
        self.rate = rate;
        self.last = [-1.; N];
        unsafe { nr_newrate(self.p, rate) }
    }
    pub fn midi(&mut self, m: &[u8; 3]) {
        unsafe { nr_midi(self.p, m.as_ptr()) }
    }
    pub fn set(&mut self, i: usize, x: f64) {
        let val = SPECS[i].plain(x).round() as i32;
        match SPECS[i].key {
            "mod" => self.midi(&[176, 1, val as u8]),
            "pedal" => self.midi(&[176, 64, if val > 0 { 127 } else { 0 }]),
            "pitch" => self.midi(&[224, ((val + 8192) & 127) as u8, ((val + 8192) >> 7) as u8]),
            "panic" if val == 1 => self.midi(&[176, 123, 0]),
            "random" | "status" | "panic" => (),
            _ => unsafe { nr_set(self.p, i as i32, val) },
        }
    }
    pub fn context(&mut self, c: Option<&ProcessContext>) {
        self.bpm = 0.;
        self.playing = false;
        if let Some(c) = c {
            if c.state & 1536 == 1536 && c.tempo.is_finite() && c.projectTimeMusic.is_finite() {
                self.beat = c.projectTimeMusic;
                self.bpm = c.tempo;
                self.playing = c.state & 2 != 0;
            }
        }
    }
    pub fn render(&mut self, l: &mut [f32], r: &mut [f32]) {
        for (a, b) in l.chunks_mut(128).zip(r.chunks_mut(128)) {
            unsafe {
                nr_song(self.p, self.beat, self.bpm, self.playing as i32);
                nr_render(self.p, a.as_mut_ptr(), b.as_mut_ptr(), a.len() as i32)
            }
            if self.playing {
                self.beat += a.len() as f64 * self.bpm / (60. * self.rate);
            }
        }
    }
}
impl Drop for Voice {
    fn drop(&mut self) {
        unsafe { nr_drop(self.p) }
    }
}
