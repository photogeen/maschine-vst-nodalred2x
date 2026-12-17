#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::cell::Cell;
use std::ffi::{c_char, c_void, CString};

use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};

use vst3::{uid, Class, ComRef, ComWrapper, Steinberg::Vst::*, Steinberg::*};

fn copy_cstring(src: &str, dst: &mut [c_char]) {
    let c_string = CString::new(src).unwrap_or_else(|_| CString::default());
    let bytes = c_string.as_bytes_with_nul();

    for (src, dst) in bytes.iter().zip(dst.iter_mut()) {
        *dst = *src as c_char;
    }

    if bytes.len() > dst.len() {
        if let Some(last) = dst.last_mut() {
            *last = 0;
        }
    }
}

fn copy_wstring(src: &str, dst: &mut [TChar]) {
    let mut len = 0;
    for (src, dst) in src.encode_utf16().zip(dst.iter_mut()) {
        *dst = src as TChar;
        len += 1;
    }

    if len < dst.len() {
        dst[len] = 0;
    } else if let Some(last) = dst.last_mut() {
        *last = 0;
    }
}

// VST3 plumbing adapted from vst3-rs 0.3 gain.rs (see VST3-RS-LICENSE).
mod voice;
use std::cell::RefCell;
use voice::Voice;
const PLUGIN_NAME: &str = "NODALRED2X";
struct Spec {
    key: &'static str,
    name: &'static str,
    lo: f64,
    hi: f64,
    options: &'static [&'static str],
}
include!("bank.rs");
extern "C" {
    fn nr_count() -> i32;
    fn nr_value(program: i32, field: i32) -> i32;
    fn nr_name(program: i32) -> *const c_char;
    fn nr_status(p: *mut c_void) -> i32;
}
impl Spec {
    fn max(&self) -> f64 {
        if self.key == "preset" {
            unsafe { (nr_count() - 1) as f64 }
        } else {
            self.hi
        }
    }

    fn steps(&self) -> i32 {
        if self.key == "preset" || !self.options.is_empty() {
            (self.max() - self.lo) as i32
        } else {
            0
        }
    }
    fn plain(&self, x: f64) -> f64 {
        let v = self.lo + x.clamp(0., 1.) * (self.max() - self.lo);
        if self.steps() > 0 {
            v.round()
        } else {
            v
        }
    }
}
unsafe fn read_state(stream: *mut IBStream) -> Option<[f64; N]> {
    let s = ComRef::from_raw(stream)?;
    let mut v = [0f64; N];
    let mut bytes = 0;
    if s.read(v.as_mut_ptr().cast(), (N * 8) as i32, &mut bytes) != kResultOk
        || bytes != (N * 8) as i32
        || !v.iter().all(|x| (0.0..=1.0).contains(x))
    {
        return None;
    }
    Some(v)
}
// Maschine can cache the writable host-side value even for read-only VST3
// parameters. Read telemetry independently of that value. The live display follows
// the most recently processed block when several instances share a module.
static PROCESSORS: AtomicU64 = AtomicU64::new(0);
static LIVE: AtomicU64 = AtomicU64::new(1);
fn telemetry(fallback: f64) -> f64 {
    if PROCESSORS.load(Ordering::Acquire) > 0 {
        LIVE.load(Ordering::Acquire) as f64 / 4.
    } else {
        fallback
    }
}
impl Drop for Processor {
    fn drop(&mut self) {
        PROCESSORS.fetch_sub(1, Ordering::AcqRel);
    }
}
struct Processor {
    values: [AtomicU64; N],
    voice: RefCell<Voice>,
    latency: AtomicU64,
}
impl Class for Processor {
    type Interfaces = (IComponent, IAudioProcessor, IProcessContextRequirements);
}

impl Processor {
    const CID: TUID = uid(0x4E523201, 0x89BC817D, 0xAA69301A, 0xF318797D);

    fn new() -> Processor {
        if PROCESSORS.fetch_add(1, Ordering::AcqRel) == 0 {
            LIVE.store(1, Ordering::Release);
        }
        Processor {
            values: BANK[0].map(|x| AtomicU64::new(x.to_bits())),
            voice: RefCell::new(Voice::new()),
            latency: AtomicU64::new(1537),
        }
    }
}

impl IPluginBaseTrait for Processor {
    unsafe fn initialize(&self, _context: *mut FUnknown) -> tresult {
        kResultOk
    }

    unsafe fn terminate(&self) -> tresult {
        kResultOk
    }
}

impl IComponentTrait for Processor {
    unsafe fn getControllerClassId(&self, class_id: *mut TUID) -> tresult {
        *class_id = Controller::CID;
        kResultOk
    }

    unsafe fn setIoMode(&self, _mode: IoMode) -> tresult {
        kResultOk
    }

    unsafe fn getBusCount(&self, media: MediaType, dir: BusDirection) -> i32 {
        i32::from(matches!((media, dir), (0, 1) | (1, 0)))
    }
    unsafe fn getBusInfo(
        &self,
        media: MediaType,
        dir: BusDirection,
        index: i32,
        bus: *mut BusInfo,
    ) -> tresult {
        if index != 0 || self.getBusCount(media, dir) == 0 {
            return kInvalidArgument;
        }
        let b = &mut *bus;
        b.mediaType = media;
        b.direction = dir;
        b.busType = 0;
        b.flags = 1;
        b.channelCount = if media == 0 { 2 } else { 16 };
        copy_wstring(if media == 0 { "Stereo" } else { "Notes" }, &mut b.name);
        kResultOk
    }
    unsafe fn getRoutingInfo(
        &self,
        _in_info: *mut RoutingInfo,
        _out_info: *mut RoutingInfo,
    ) -> tresult {
        kNotImplemented
    }

    unsafe fn activateBus(
        &self,
        _media_type: MediaType,
        _dir: BusDirection,
        _index: i32,
        _state: TBool,
    ) -> tresult {
        kResultOk
    }

    unsafe fn setActive(&self, _state: TBool) -> tresult {
        kResultOk
    }

    unsafe fn setState(&self, s: *mut IBStream) -> tresult {
        let Some(v) = read_state(s) else {
            return kResultFalse;
        };
        for (a, x) in self.values.iter().zip(v) {
            a.store(x.to_bits(), Ordering::Relaxed)
        }
        kResultOk
    }
    unsafe fn getState(&self, s: *mut IBStream) -> tresult {
        let Some(s) = ComRef::from_raw(s) else {
            return kResultFalse;
        };
        let mut v = self.values.each_ref().map(|a| a.load(Ordering::Relaxed));
        v[2] = 0.25f64.to_bits(); // Never persist a transient diagnostic.
        s.write(v.as_mut_ptr().cast(), (N * 8) as i32, ptr::null_mut())
    }
}
impl IAudioProcessorTrait for Processor {
    unsafe fn setBusArrangements(
        &self,
        _inputs: *mut SpeakerArrangement,
        num_ins: i32,
        outputs: *mut SpeakerArrangement,
        num_outs: i32,
    ) -> tresult {
        if num_ins != 0 || num_outs != 1 {
            return kResultFalse;
        }

        if *outputs != SpeakerArr::kStereo {
            return kResultFalse;
        }

        kResultTrue
    }

    unsafe fn getBusArrangement(
        &self,
        dir: BusDirection,
        index: i32,
        arr: *mut SpeakerArrangement,
    ) -> tresult {
        if dir != 1 || index != 0 {
            return kInvalidArgument;
        }
        *arr = SpeakerArr::kStereo;
        kResultOk
    }
    unsafe fn canProcessSampleSize(&self, symbolic_sample_size: i32) -> tresult {
        match symbolic_sample_size as SymbolicSampleSizes {
            SymbolicSampleSizes_::kSample32 => kResultOk as i32,
            SymbolicSampleSizes_::kSample64 => kNotImplemented as i32,
            _ => kInvalidArgument,
        }
    }

    unsafe fn getLatencySamples(&self) -> u32 {
        self.latency.load(Ordering::Relaxed) as u32
    }
    unsafe fn setupProcessing(&self, p: *mut ProcessSetup) -> tresult {
        if !matches!((*p).sampleRate, 44100.0 | 48000.0 | 88200.0 | 96000.0)
            || (*p).symbolicSampleSize != 0
        {
            return kResultFalse;
        }
        self.voice.borrow_mut().rate((*p).sampleRate);
        self.latency.store(
            (1537. * (*p).sampleRate / 44100.).round() as u64,
            Ordering::Relaxed,
        );
        kResultOk
    }
    unsafe fn setProcessing(&self, state: TBool) -> tresult {
        if state == 0 {
            let mut v = self.voice.borrow_mut();
            v.midi(&[176, 123, 0]);
        }
        kResultOk
    }
    unsafe fn process(&self, data: *mut ProcessData) -> tresult {
        let d = &*data;
        let mut v = self.voice.borrow_mut();
        let mut changes = [None; N];
        if let Some(c) = ComRef::from_raw(d.inputParameterChanges) {
            for i in 0..c.getParameterCount() {
                if let Some(q) = ComRef::from_raw(c.getParameterData(i)) {
                    let id = q.getParameterId() as usize;
                    let n = q.getPointCount();
                    let mut x = 0.;
                    let mut offset = 0;
                    if id < N
                        && n > 0
                        && q.getPoint(n - 1, &mut offset, &mut x) == kResultOk
                        && x.is_finite()
                    {
                        changes[id] = Some(x.clamp(0., 1.));
                    }
                }
            }
        }
        v.context(d.processContext.as_ref());
        let index = |i: usize, x: f64| SPECS[i].plain(x) as usize;
        let old = |i: usize| f64::from_bits(self.values[i].load(Ordering::Relaxed));
        let roll = changes[3].is_some_and(|x| x >= 0.5 && old(3) < 0.5);
        if roll {
            static RNG: AtomicU64 = AtomicU64::new(37971);
            let r = RNG
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
                    Some(v.wrapping_mul(6364136223846793005).wrapping_add(1))
                })
                .unwrap();
            let count = nr_count() as usize;
            changes[0] = Some(
                ((index(0, old(0)) + 1 + (r as usize >> 16) % (count - 1)) % count) as f64
                    / (count - 1) as f64,
            );
        }
        let state = nr_status(v.p) as u64;
        LIVE.store(state, Ordering::Release);
        let status = state as f64 / 4.;
        changes[2] = None;
        let program = index(0, changes[0].unwrap_or_else(|| old(0)));
        let recall = program != index(0, old(0));
        for i in 0..N {
            if (recall && (0..68).contains(&FIELDS[i]) && changes[i].is_none())
                || (i == 2 && old(i) != status)
                || (i == 0 && roll)
            {
                let value = if i == 2 {
                    status
                } else if i == 0 {
                    changes[0].unwrap()
                } else {
                    let p = &SPECS[i];
                    ((nr_value(program as i32, FIELDS[i]) as f64 - p.lo) / (p.hi - p.lo))
                        .clamp(0., 1.)
                };
                changes[i] = Some(value);
                if let Some(c) = ComRef::from_raw(d.outputParameterChanges) {
                    let mut idx = 0;
                    if let Some(q) = ComRef::from_raw(c.addParameterData(&(i as u32), &mut idx)) {
                        q.addPoint(0, value, &mut idx);
                    }
                }
            }
            if let Some(x) = changes[i] {
                self.values[i].store(x.to_bits(), Ordering::Relaxed);
            }
            let x = old(i);
            if i >= 1 && v.last[i] != x {
                v.set(i, x);
                v.last[i] = x;
            }
        }
        if d.numOutputs == 0 || d.numSamples <= 0 {
            return kResultOk;
        }
        let out = &mut *d.outputs;
        if out.numChannels != 2 || d.symbolicSampleSize != 0 {
            return kResultFalse;
        }
        out.silenceFlags = 0;
        let ptrs = out.__field0.channelBuffers32;
        let n = d.numSamples as usize;
        let l = std::slice::from_raw_parts_mut(*ptrs, n);
        let r = std::slice::from_raw_parts_mut(*ptrs.add(1), n);
        let mut start = 0;
        if let Some(events) = ComRef::from_raw(d.inputEvents) {
            for i in 0..events.getEventCount() {
                let mut e: Event = std::mem::zeroed();
                if events.getEvent(i, &mut e) != kResultOk {
                    continue;
                }
                let end = (e.sampleOffset.clamp(0, d.numSamples) as usize).max(start);
                v.render(&mut l[start..end], &mut r[start..end]);
                start = end;
                match e.r#type {
                    0 => v.midi(&[
                        144,
                        e.__field0.noteOn.pitch as u8,
                        (e.__field0.noteOn.velocity * 127.).round().clamp(1., 127.) as u8,
                    ]),
                    1 => v.midi(&[128, e.__field0.noteOff.pitch as u8, 0]),
                    _ => {}
                }
            }
        }
        v.render(&mut l[start..], &mut r[start..]);
        kResultOk
    }
    unsafe fn getTailSamples(&self) -> u32 {
        u32::MAX
    }
}
impl IProcessContextRequirementsTrait for Processor {
    unsafe fn getProcessContextRequirements(&self) -> u32 {
        4 | 64 | 1024
    }
}

struct Controller {
    values: [Cell<f64>; N],
}

impl Class for Controller {
    type Interfaces = (IEditController, IMidiMapping);
}
impl IMidiMappingTrait for Controller {
    unsafe fn getMidiControllerAssignment(
        &self,
        bus: i32,
        _: i16,
        cc: CtrlNumber,
        id: *mut ParamID,
    ) -> tresult {
        if bus != 0 {
            return kResultFalse;
        }
        let key = match cc {
            1 => "mod",
            64 => "pedal",
            5 => "Portamento",
            7 => "gain",
            71 => "Resonance",
            72 => "AmpEnvR",
            73 => "AmpEnvA",
            74 => "Cutoff",
            129 => "pitch",
            _ => return kResultFalse,
        };
        if let Some(i) = SPECS.iter().position(|p| p.key == key) {
            *id = i as u32;
            kResultOk
        } else {
            kResultFalse
        }
    }
}

impl Controller {
    const CID: TUID = uid(0x4E523202, 0x7F25CA80, 0x80F50D14, 0x13D2EAA0);

    fn new() -> Controller {
        Controller {
            values: BANK[0].map(Cell::new),
        }
    }
}

impl IPluginBaseTrait for Controller {
    unsafe fn initialize(&self, _context: *mut FUnknown) -> tresult {
        kResultOk
    }

    unsafe fn terminate(&self) -> tresult {
        kResultOk
    }
}

impl IEditControllerTrait for Controller {
    unsafe fn setComponentState(&self, s: *mut IBStream) -> tresult {
        let Some(v) = read_state(s) else {
            return kResultFalse;
        };
        for (i, (a, x)) in self.values.iter().zip(v).enumerate() {
            if i != 2 {
                a.set(x)
            }
        }
        kResultOk
    }
    unsafe fn setState(&self, _: *mut IBStream) -> tresult {
        kNotImplemented
    }
    unsafe fn getState(&self, _: *mut IBStream) -> tresult {
        kNotImplemented
    }
    unsafe fn getParameterCount(&self) -> i32 {
        N as i32
    }
    unsafe fn getParameterInfo(&self, i: i32, info: *mut ParameterInfo) -> tresult {
        let Some(p) = SPECS.get(i as usize) else {
            return kInvalidArgument;
        };
        let a = &mut *info;
        a.id = i as u32;
        copy_wstring(p.name, &mut a.title);
        copy_wstring(p.name, &mut a.shortTitle);
        a.units[0] = 0;
        a.stepCount = if i == 2 { 0 } else { p.steps() };
        a.unitId = 0;
        a.flags = if i == 2 { 2 } else { 1 };
        a.defaultNormalizedValue = BANK[0][i as usize];
        kResultOk
    }
    unsafe fn getParamStringByValue(&self, id: u32, x: f64, s: *mut String128) -> tresult {
        let Some(p) = SPECS.get(id as usize) else {
            return kInvalidArgument;
        };
        let v = p.plain(if id == 2 {
            telemetry(self.values[2].get())
        } else {
            x
        });
        let t = if id == 0 {
            let name = std::ffi::CStr::from_ptr(nr_name(v as i32)).to_string_lossy();
            if nr_count() > 8 {
                let mut parts = name.split_whitespace();
                let bank = parts.next().unwrap_or("");
                let n = parts.next().and_then(|v| v.parse::<usize>().ok());
                if let Some(slot) = n.filter(|_| parts.next().is_none()) {
                    if bank == "INTERNAL" {
                        format!("#NL2 {:02}", slot)
                    } else if bank.len() == 8 && bank.starts_with("N2LIB") {
                        format!("#{} {:02}", &bank[5..], slot)
                    } else {
                        format!("#{} {}", v as i32 + 1, name)
                    }
                } else {
                    format!("#{} {}", v as i32 + 1, name)
                }
            } else {
                name.into_owned()
            }
        } else if let Some(label) = p.options.get(v as usize) {
            label.to_string()
        } else if p.key == "pitch" {
            format!("{v:+.0}")
        } else if p.hi > 10. {
            format!("{v:.0}")
        } else {
            format!("{v:.1}")
        };
        copy_wstring(&t, &mut *s);
        kResultOk
    }
    unsafe fn getParamValueByString(&self, _: u32, _: *mut TChar, _: *mut f64) -> tresult {
        kResultFalse
    }
    unsafe fn normalizedParamToPlain(&self, id: u32, x: f64) -> f64 {
        SPECS.get(id as usize).map_or(0., |p| p.plain(x))
    }
    unsafe fn plainParamToNormalized(&self, id: u32, x: f64) -> f64 {
        SPECS
            .get(id as usize)
            .map_or(0., |p| ((x - p.lo) / (p.max() - p.lo)).clamp(0., 1.))
    }
    unsafe fn getParamNormalized(&self, id: u32) -> f64 {
        if id == 2 {
            return telemetry(self.values[2].get());
        }
        self.values.get(id as usize).map_or(0., Cell::get)
    }
    unsafe fn setParamNormalized(&self, id: u32, x: f64) -> tresult {
        if id == 2 {
            return kResultFalse;
        }
        let Some(a) = self.values.get(id as usize) else {
            return kInvalidArgument;
        };
        a.set(x.clamp(0., 1.));
        kResultOk
    }
    unsafe fn setComponentHandler(&self, _handler: *mut IComponentHandler) -> tresult {
        kResultOk
    }

    unsafe fn createView(&self, _name: *const c_char) -> *mut IPlugView {
        ptr::null_mut()
    }
}

struct Factory {}

impl Class for Factory {
    type Interfaces = (IPluginFactory2,);
}

impl IPluginFactory2Trait for Factory {
    unsafe fn getClassInfo2(&self, i: i32, a: *mut PClassInfo2) -> tresult {
        let mut b = std::mem::zeroed();
        if self.getClassInfo(i, &mut b) != kResultOk {
            return kInvalidArgument;
        }
        let a = &mut *a;
        a.cid = b.cid;
        a.name = b.name;
        a.category = b.category;
        a.cardinality = b.cardinality;
        a.classFlags = 0;
        copy_cstring(
            if i == 0 { "Instrument|Synth" } else { "" },
            &mut a.subCategories,
        );
        copy_cstring("CreativeCave", &mut a.vendor);
        copy_cstring("0.1.2", &mut a.version);
        copy_cstring("VST 3", &mut a.sdkVersion);
        kResultOk
    }
}
impl IPluginFactoryTrait for Factory {
    unsafe fn getFactoryInfo(&self, info: *mut PFactoryInfo) -> tresult {
        let info = &mut *info;

        copy_cstring("CreativeCave", &mut info.vendor);
        copy_cstring(
            "https://github.com/photogeen/maschine-vst-nodalred2x",
            &mut info.url,
        );
        copy_cstring("", &mut info.email);
        info.flags = PFactoryInfo_::FactoryFlags_::kUnicode as int32;

        kResultOk
    }

    unsafe fn countClasses(&self) -> i32 {
        2
    }

    unsafe fn getClassInfo(&self, index: i32, info: *mut PClassInfo) -> tresult {
        match index {
            0 => {
                let info = &mut *info;
                info.cid = Processor::CID;
                info.cardinality = PClassInfo_::ClassCardinality_::kManyInstances as int32;
                copy_cstring("Audio Module Class", &mut info.category);
                copy_cstring(PLUGIN_NAME, &mut info.name);

                kResultOk
            }
            1 => {
                let info = &mut *info;
                info.cid = Controller::CID;
                info.cardinality = PClassInfo_::ClassCardinality_::kManyInstances as int32;
                copy_cstring("Component Controller Class", &mut info.category);
                copy_cstring(PLUGIN_NAME, &mut info.name);

                kResultOk
            }
            _ => kInvalidArgument,
        }
    }

    unsafe fn createInstance(
        &self,
        cid: FIDString,
        iid: FIDString,
        obj: *mut *mut c_void,
    ) -> tresult {
        let instance = match *(cid as *const TUID) {
            Processor::CID => Some(
                ComWrapper::new(Processor::new())
                    .to_com_ptr::<FUnknown>()
                    .unwrap(),
            ),
            Controller::CID => Some(
                ComWrapper::new(Controller::new())
                    .to_com_ptr::<FUnknown>()
                    .unwrap(),
            ),
            _ => None,
        };

        if let Some(instance) = instance {
            let ptr = instance.as_ptr();
            ((*(*ptr).vtbl).queryInterface)(ptr, iid as *mut TUID, obj)
        } else {
            kInvalidArgument
        }
    }
}

#[cfg(target_os = "windows")]
#[no_mangle]
extern "system" fn InitDll() -> bool {
    true
}

#[cfg(target_os = "windows")]
#[no_mangle]
extern "system" fn ExitDll() -> bool {
    true
}

#[cfg(target_os = "macos")]
#[no_mangle]
extern "system" fn BundleEntry(_bundle_ref: *mut c_void) -> bool {
    true
}

#[cfg(target_os = "macos")]
#[no_mangle]
extern "system" fn BundleExit() -> bool {
    true
}

#[cfg(target_os = "linux")]
#[no_mangle]
extern "system" fn ModuleEntry(_library_handle: *mut c_void) -> bool {
    true
}

#[cfg(target_os = "linux")]
#[no_mangle]
extern "system" fn ModuleExit() -> bool {
    true
}

#[no_mangle]
extern "system" fn GetPluginFactory() -> *mut IPluginFactory {
    ComWrapper::new(Factory {})
        .to_com_ptr::<IPluginFactory>()
        .unwrap()
        .into_raw()
}
