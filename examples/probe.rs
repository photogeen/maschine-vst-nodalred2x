// Offline VST3 host. Runs without opening audio devices or the Maschine project.
use std::{
    ffi::{c_char, c_void, CStr, CString},
    mem::zeroed,
    ptr::null_mut,
};
use vst3::{Class, ComPtr, ComWrapper, Interface, Steinberg::Vst::*, Steinberg::*};
extern "C" {
    fn dlopen(path: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}
struct Snapshot(std::cell::Cell<[f64; 80]>);
impl Class for Snapshot {
    type Interfaces = (IBStream,);
}
impl IBStreamTrait for Snapshot {
    unsafe fn read(&self, p: *mut c_void, n: i32, count: *mut i32) -> i32 {
        if n != 640 {
            return kResultFalse;
        }
        std::ptr::copy_nonoverlapping(self.0.get().as_ptr() as *const u8, p.cast(), 640);
        if !count.is_null() {
            *count = n;
        }
        kResultOk
    }
    unsafe fn write(&self, p: *mut c_void, n: i32, count: *mut i32) -> i32 {
        if n != 640 {
            return kResultFalse;
        }
        self.0.set(std::ptr::read_unaligned(p.cast()));
        if !count.is_null() {
            *count = n;
        }
        kResultOk
    }
    unsafe fn seek(&self, _: i64, _: i32, _: *mut i64) -> i32 {
        kNotImplemented
    }
    unsafe fn tell(&self, _: *mut i64) -> i32 {
        kNotImplemented
    }
}
struct Notes(i32);
impl Class for Notes {
    type Interfaces = (IEventList,);
}
impl IEventListTrait for Notes {
    unsafe fn getEventCount(&self) -> i32 {
        1
    }
    unsafe fn getEvent(&self, _i: i32, e: *mut Event) -> tresult {
        let i = self.0;
        *e = zeroed();
        (*e).r#type = i as u16;
        if i == 0 {
            (*e).sampleOffset = 32;
            (*e).__field0.noteOn.pitch = 48;
            (*e).__field0.noteOn.velocity = 0.8;
        } else {
            (*e).sampleOffset = 32;
            (*e).__field0.noteOff.pitch = 48;
        }
        kResultOk
    }
    unsafe fn addEvent(&self, _: *mut Event) -> tresult {
        kNotImplemented
    }
}
struct Change(u32, f64);
impl Class for Change {
    type Interfaces = (IParamValueQueue,);
}
impl IParamValueQueueTrait for Change {
    unsafe fn getParameterId(&self) -> u32 {
        self.0
    }
    unsafe fn getPointCount(&self) -> i32 {
        1
    }
    unsafe fn getPoint(&self, _: i32, t: *mut i32, x: *mut f64) -> tresult {
        *t = 0;
        *x = self.1;
        kResultOk
    }
    unsafe fn addPoint(&self, _: i32, _: f64, _: *mut i32) -> tresult {
        kNotImplemented
    }
}
struct Changes(Vec<ComPtr<IParamValueQueue>>);
impl Class for Changes {
    type Interfaces = (IParameterChanges,);
}
impl IParameterChangesTrait for Changes {
    unsafe fn getParameterCount(&self) -> i32 {
        self.0.len() as i32
    }
    unsafe fn getParameterData(&self, i: i32) -> *mut IParamValueQueue {
        self.0[i as usize].as_ptr()
    }
    unsafe fn addParameterData(&self, _: *const u32, _: *mut i32) -> *mut IParamValueQueue {
        null_mut()
    }
}
thread_local! {static VALUES:std::cell::RefCell<[u64;80]>=const {std::cell::RefCell::new([0;80])};static KEY:std::cell::Cell<usize>=const {std::cell::Cell::new(0)};}
struct Sink;
impl Class for Sink {
    type Interfaces = (IParamValueQueue,);
}
impl IParamValueQueueTrait for Sink {
    unsafe fn getParameterId(&self) -> u32 {
        KEY.get() as u32
    }
    unsafe fn getPointCount(&self) -> i32 {
        0
    }
    unsafe fn getPoint(&self, _: i32, _: *mut i32, _: *mut f64) -> i32 {
        kNotImplemented
    }
    unsafe fn addPoint(&self, _: i32, x: f64, idx: *mut i32) -> i32 {
        assert!((0.0..=1.0).contains(&x));
        VALUES.with_borrow_mut(|v| v[KEY.get()] = x.to_bits());
        *idx = 0;
        kResultOk
    }
}
struct Output(ComPtr<IParamValueQueue>);
impl Class for Output {
    type Interfaces = (IParameterChanges,);
}
impl IParameterChangesTrait for Output {
    unsafe fn getParameterCount(&self) -> i32 {
        0
    }
    unsafe fn getParameterData(&self, _: i32) -> *mut IParamValueQueue {
        null_mut()
    }
    unsafe fn addParameterData(&self, id: *const u32, idx: *mut i32) -> *mut IParamValueQueue {
        KEY.set(*id as usize);
        *idx = 0;
        self.0.as_ptr()
    }
}
fn main() {
    unsafe {
        let file = CString::new(std::env::args().nth(1).unwrap()).unwrap();
        let h = dlopen(file.as_ptr(), 2);
        if h.is_null() {
            panic!("{:?}", CStr::from_ptr(dlerror()))
        }
        let get: extern "system" fn() -> *mut IPluginFactory =
            std::mem::transmute(dlsym(h, c"GetPluginFactory".as_ptr()));
        let f = ComPtr::from_raw(get()).unwrap();
        let f2 = f.cast::<IPluginFactory2>().unwrap();
        let mut info: PClassInfo2 = zeroed();
        assert_eq!(f2.getClassInfo2(0, &mut info), 0);
        println!(
            "{:?} {:?}",
            CStr::from_ptr(info.name.as_ptr()),
            CStr::from_ptr(info.subCategories.as_ptr())
        );
        let mut factory_info: PFactoryInfo = zeroed();
        assert_eq!(f.getFactoryInfo(&mut factory_info), 0);
        assert_eq!(
            CStr::from_ptr(factory_info.vendor.as_ptr()),
            c"CreativeCave"
        );
        assert_eq!(CStr::from_ptr(info.vendor.as_ptr()), c"CreativeCave");
        println!("Vendor CreativeCave (factory and class)");
        let mut raw = null_mut();
        assert_eq!(
            f.createInstance(
                info.cid.as_ptr().cast(),
                IComponent::IID.as_ptr().cast(),
                &mut raw
            ),
            0
        );
        let comp = ComPtr::from_raw(raw as *mut IComponent).unwrap();
        assert_eq!(comp.initialize(null_mut()), 0);
        let mut cid = zeroed();
        assert_eq!(comp.getControllerClassId(&mut cid), 0);
        assert_eq!(
            f.createInstance(
                cid.as_ptr().cast(),
                IEditController::IID.as_ptr().cast(),
                &mut raw
            ),
            0
        );
        let ctrl = ComPtr::from_raw(raw as *mut IEditController).unwrap();
        ctrl.initialize(null_mut());
        assert_eq!(ctrl.getParameterCount(), 80);
        for i in 0..80 {
            let mut p = zeroed();
            assert_eq!(ctrl.getParameterInfo(i, &mut p), 0);
            assert_eq!(
                p.id,
                match i {
                    0 => 2,
                    1 => 0,
                    2 => 1,
                    _ => i as u32,
                }
            );
            if i < 3 {
                println!(
                    "{}: {}",
                    i + 1,
                    String::from_utf16_lossy(&p.title).trim_end_matches('\0')
                );
            }
            assert!((0.0..=1.0).contains(&p.defaultNormalizedValue));
        }
        let mut info: ParameterInfo = zeroed();
        assert_eq!(ctrl.getParameterInfo(0, &mut info), 0);
        let text = |id, x| {
            let mut s = [0; 128];
            assert_eq!(ctrl.getParamStringByValue(id, x, &mut s), 0);
            String::from_utf16_lossy(&s)
                .trim_end_matches('\0')
                .to_owned()
        };
        let mut programs = Vec::new();
        let mut starts = Vec::new();
        let total = text(2, 0.)
            .split('/')
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse::<i32>()
            .unwrap();
        for bank in 0..total {
            let b = bank as f64 / (total - 1).max(1) as f64;
            ctrl.setParamNormalized(2, b);
            let name = text(2, b);
            let size = name
                .rsplit('(')
                .next()
                .unwrap()
                .trim_end_matches(')')
                .parse::<i32>()
                .unwrap();
            assert!((1..=99).contains(&size));
            starts.push(programs.len() as i32);
            println!("{}", name);
            for slot in 0..size {
                let x = (slot as f64 * 98. / (size - 1).max(1) as f64).round() / 98.;
                let label = text(0, x);
                assert!(
                    label.starts_with(&format!("{:02} ", slot + 1))
                        || label == format!("Program {:02}", slot + 1),
                    "{}",
                    label
                );
                programs.push((b, x));
            }
        }
        let last = programs.len() as i32 - 1;
        println!("{} banks, {} slots verified", total, last + 1);
        ctrl.setParamNormalized(2, 0.);
        let stream = |v| {
            ComWrapper::new(Snapshot(std::cell::Cell::new(v)))
                .to_com_ptr::<IBStream>()
                .unwrap()
        };
        let initial = stream([0.; 80]);
        assert_eq!(comp.getState(initial.as_ptr()), 0);
        let saved = stream([0.; 80]);
        for (flat, &(bank, slot)) in programs.iter().enumerate() {
            let mut legacy = [0.35; 80];
            legacy[0] = flat as f64 / last as f64;
            legacy[1] = 0.22;
            legacy[2] = 0.25;
            let old = stream(legacy);
            assert_eq!(comp.setState(old.as_ptr()), 0);
            assert_eq!(comp.getState(saved.as_ptr()), 0);
            assert_eq!(ctrl.setComponentState(saved.as_ptr()), 0);
            assert!((ctrl.getParamNormalized(2) - bank).abs() < 1e-10);
            assert!((ctrl.getParamNormalized(0) - slot).abs() < 1e-10);
            for k in 1..80 {
                if k != 2 {
                    assert_eq!(ctrl.getParamNormalized(k), legacy[k as usize]);
                }
            }
        }
        println!(
            "{} legacy programs migrated and restored with master and edits",
            last + 1
        );
        assert_eq!(comp.setState(initial.as_ptr()), 0);
        assert_eq!(ctrl.setComponentState(initial.as_ptr()), 0);
        let sink = ComWrapper::new(Sink)
            .to_com_ptr::<IParamValueQueue>()
            .unwrap();
        let outchanges = ComWrapper::new(Output(sink))
            .to_com_ptr::<IParameterChanges>()
            .unwrap();
        assert_eq!(comp.getBusCount(1, 0), 1);
        assert_eq!(comp.getBusCount(0, 1), 1);
        let audio = comp.cast::<IAudioProcessor>().unwrap();
        let off = ComWrapper::new(Notes(1))
            .to_com_ptr::<IEventList>()
            .unwrap();
        let notes = ComWrapper::new(Notes(0))
            .to_com_ptr::<IEventList>()
            .unwrap();
        let silent = std::env::args().any(|a| a == "--silent");
        for rate in [44100., 48000., 88200., 96000.] {
            let mut setup: ProcessSetup = zeroed();
            setup.sampleRate = rate;
            setup.maxSamplesPerBlock = 4096;
            assert_eq!(audio.setupProcessing(&mut setup), 0);
            comp.setActive(1);
            audio.setProcessing(1);
            let mut l = [0f32; 4096];
            let mut r = l;
            let mut ptrs = [l.as_mut_ptr(), r.as_mut_ptr()];
            let mut out: AudioBusBuffers = zeroed();
            out.numChannels = 2;
            out.__field0.channelBuffers32 = ptrs.as_mut_ptr();
            let mut d: ProcessData = zeroed();
            d.numOutputs = 1;
            d.numSamples = 128;
            d.outputs = &mut out;
            d.outputParameterChanges = outchanges.as_ptr();
            if !silent && rate == 44100. {
                for _ in 0..2000 {
                    assert_eq!(audio.process(&mut d), 0);
                    std::thread::sleep(std::time::Duration::from_millis(4));
                }
            }
            let mut snapshots = std::collections::BTreeSet::new();
            let sample_banks = rate == 48000. && std::env::args().any(|a| a == "--sample-banks");
            let sequence = [0, 1, 2, 3, 2, 1, 8, 9, 10, 9, 48, 49, 50, 49];
            let sample_presets =
                rate == 48000. && std::env::args().any(|a| a == "--sample-presets");
            let count = if sample_presets {
                sequence.len() as i32
            } else if sample_banks {
                assert_eq!(last, 1235);
                13
            } else if rate == 48000. && std::env::args().any(|a| a == "--all") {
                last + 1
            } else {
                1
            };
            let start = std::time::Instant::now();
            let mut blocks = 0;

            let mut previous_bank = ctrl.getParamNormalized(2);
            for k in 0..count {
                let patch = if sample_presets {
                    sequence[k as usize]
                } else if sample_banks {
                    starts[k as usize + 1]
                } else {
                    (k + 1) % count
                };
                let (bank, slot) = programs[patch as usize];
                let changes = ComWrapper::new(Changes(
                    if previous_bank == bank {
                        vec![Change(0, slot)]
                    } else {
                        previous_bank = bank;
                        vec![Change(2, bank), Change(0, slot)]
                    }
                    .into_iter()
                    .map(|c| ComWrapper::new(c).to_com_ptr::<IParamValueQueue>().unwrap())
                    .collect(),
                ))
                .to_com_ptr::<IParameterChanges>()
                .unwrap();
                let mut peak = [0f32; 2];
                let mut capture = Vec::new();
                let length = if silent {
                    4
                } else {
                    (rate / 128. * 1.25) as i32
                };
                for i in 0..length {
                    d.inputEvents = if i == length / 5 {
                        notes.as_ptr()
                    } else if i == length * 3 / 4 {
                        off.as_ptr()
                    } else {
                        null_mut()
                    };
                    d.inputParameterChanges = if i == 0 { changes.as_ptr() } else { null_mut() };
                    assert_eq!(audio.process(&mut d), 0);
                    for (ch, buf) in [&l, &r].iter().enumerate() {
                        for x in &buf[..128] {
                            assert!(x.is_finite());
                            if i >= length / 4 {
                                peak[ch] = peak[ch].max(x.abs());
                            }
                        }
                    }
                    if i > length / 2 && i < length * 3 / 4 {
                        capture.extend_from_slice(&l[..128]);
                    }
                    blocks += 1;
                    if !silent {
                        std::thread::sleep(
                            std::time::Duration::from_secs_f64(blocks as f64 * 128. / rate)
                                .saturating_sub(start.elapsed()),
                        );
                    }
                }
                println!("{} Hz program {} peak {:?}", rate, patch, peak);
                if silent {
                    assert_eq!(peak, [0., 0.]);
                } else {
                    assert!(peak.iter().all(|v| *v > 0.0001));
                }
                if !silent && patch == 0 {
                    let loss = |lag: usize| {
                        capture
                            .iter()
                            .zip(capture.iter().skip(lag))
                            .map(|(x, y)| (x - y) * (x - y))
                            .sum::<f32>()
                    };
                    let best = ((rate / 145.) as usize..(rate / 115.) as usize)
                        .min_by(|&a, &b| loss(a).total_cmp(&loss(b)))
                        .unwrap();
                    println!("INIT MIDI 48, pitch near C3 {:.2} Hz", rate / best as f64);
                }
                assert_eq!(comp.getState(saved.as_ptr()), 0);
                assert_eq!(ctrl.setComponentState(saved.as_ptr()), 0);
                assert!((ctrl.getParamNormalized(2) - bank).abs() < 1e-10);
                assert!((ctrl.getParamNormalized(0) - slot).abs() < 1e-10);
                snapshots.insert(VALUES.with_borrow(|a| a[4..].to_vec()));
            }
            println!("{} snapshots, {} blocks", snapshots.len(), blocks);
            if count >= 8 && !sample_banks {
                assert!(snapshots.len() >= 8);
                if count == 1236 {
                    assert!(snapshots.len() >= 1208);
                }
            }
            audio.setProcessing(0);
            comp.setActive(0);
        }
        ctrl.terminate();
        comp.terminate();
    }
}
