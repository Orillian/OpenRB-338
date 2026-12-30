//! The Audio Unit (AUv2) build (task-366, `docs/plugin.md` section 15): the CLAP entry that
//! clap-wrapper wraps into `OpenRB-338.component`.
//!
//! The library exports `clap_entry` only with the cargo feature `au` (off by default), which
//! `cargo xtask au` turns on; the VST3 library has no CLAP entry (CLAP is not shipped,
//! task-278). The entry is ours, not nice-plug's `nice_export_clap!`: besides nice-plug's plugin
//! factory (the same [`PluginDescriptor`]s and [`Wrapper`]s the macro makes) it answers
//! clap-wrapper's `clap.plugin-factory-info-as-auv2.draft0`, which gives each plugin its fixed
//! AU type and subtype and the bundle its manufacturer code ([`AU_PLUGINS`]). clap-wrapper's
//! build helper reads that factory when it writes the component's `Info.plist`; without it a
//! multi-plugin CLAP gets subtypes hashed from the CLAP ids by `std::hash`, which is not fixed.

use std::ffi::{CStr, c_char, c_void};
use std::sync::{Arc, OnceLock};

use nice_plug::prelude::*;
use nice_plug::wrapper::clap::{
    CLAP_PLUGIN_FACTORY_ID, CLAP_VERSION, PluginDescriptor, Wrapper, clap_host, clap_plugin,
    clap_plugin_descriptor, clap_plugin_entry, clap_plugin_factory,
};

use crate::fx::FxKind;
use crate::{OrbPlugin, fx};

/// The AU manufacturer code, permanent after the first AU release (task-366). Apple reserves
/// the codes of lower-case letters only; this one has upper-case letters.
pub const AU_MANUFACTURER: &str = "OpRb";
/// The manufacturer name the AU registry shows ("OpenRB-338: OpenRB-338 PCF").
pub const AU_MANUFACTURER_NAME: &str = "OpenRB-338";

/// One plugin of the bundle: its CLAP id and its AU type and subtype.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuPlugin {
    /// The CLAP id; clap-wrapper finds the plugin in the CLAP by it, so it is permanent too.
    pub clap_id: &'static str,
    /// `aumu` (a music device: MIDI in, audio out) or `aufx` (an effect).
    pub au_type: &'static str,
    /// The subtype, unique within the manufacturer.
    pub au_subtype: &'static str,
}

/// The five plugins in the factory's order, which is the order of the component's
/// `AudioComponents`. The codes are permanent after the first AU release (hosts find a plugin in
/// a saved project by type, subtype and manufacturer).
pub const AU_PLUGINS: [AuPlugin; 5] = [
    AuPlugin {
        clap_id: crate::CLAP_ID,
        au_type: "aumu",
        au_subtype: "Rb38",
    },
    AuPlugin {
        clap_id: fx::PcfKind::CLAP_ID,
        au_type: "aufx",
        au_subtype: "RPcf",
    },
    AuPlugin {
        clap_id: fx::DistKind::CLAP_ID,
        au_type: "aufx",
        au_subtype: "RDst",
    },
    AuPlugin {
        clap_id: fx::DelayKind::CLAP_ID,
        au_type: "aufx",
        au_subtype: "RDly",
    },
    AuPlugin {
        clap_id: fx::CompKind::CLAP_ID,
        au_type: "aufx",
        au_subtype: "RCmp",
    },
];

const COUNT: usize = AU_PLUGINS.len();

/// The CLAP descriptors of the five plugins, in [`AU_PLUGINS`]' order.
pub fn descriptors() -> &'static [PluginDescriptor; COUNT] {
    static DESCRIPTORS: OnceLock<[PluginDescriptor; COUNT]> = OnceLock::new();
    DESCRIPTORS.get_or_init(|| {
        [
            PluginDescriptor::for_plugin::<OrbPlugin>(),
            PluginDescriptor::for_plugin::<fx::PcfPlugin>(),
            PluginDescriptor::for_plugin::<fx::DistPlugin>(),
            PluginDescriptor::for_plugin::<fx::DelayPlugin>(),
            PluginDescriptor::for_plugin::<fx::CompPlugin>(),
        ]
    })
}

/// clap-wrapper's `clap_plugin_info_as_auv2` (`include/clapwrapper/auv2.h`).
#[repr(C)]
pub struct ClapPluginInfoAsAuv2 {
    pub au_type: [c_char; 5],
    pub au_subt: [c_char; 5],
}

/// clap-wrapper's `clap_plugin_factory_as_auv2`.
#[repr(C)]
pub struct ClapPluginFactoryAsAuv2 {
    pub manufacturer_code: *const c_char,
    pub manufacturer_name: *const c_char,
    pub get_auv2_info: Option<
        unsafe extern "C" fn(
            factory: *const ClapPluginFactoryAsAuv2,
            index: u32,
            info: *mut ClapPluginInfoAsAuv2,
        ) -> bool,
    >,
}

// SAFETY: the pointers are to static C strings.
unsafe impl Sync for ClapPluginFactoryAsAuv2 {}

/// The id of clap-wrapper's AUv2 info factory.
pub const CLAP_PLUGIN_FACTORY_INFO_AUV2: &CStr = c"clap.plugin-factory-info-as-auv2.draft0";

static AUV2_FACTORY: ClapPluginFactoryAsAuv2 = ClapPluginFactoryAsAuv2 {
    manufacturer_code: c"OpRb".as_ptr(),
    manufacturer_name: c"OpenRB-338".as_ptr(),
    get_auv2_info: Some(get_auv2_info),
};

static PLUGIN_FACTORY: clap_plugin_factory = clap_plugin_factory {
    get_plugin_count: Some(get_plugin_count),
    get_plugin_descriptor: Some(get_plugin_descriptor),
    create_plugin: Some(create_plugin),
};

fn code(s: &str) -> [c_char; 5] {
    let b = s.as_bytes();
    assert_eq!(b.len(), 4, "an AU code has four characters: {s}");
    [
        b[0] as c_char,
        b[1] as c_char,
        b[2] as c_char,
        b[3] as c_char,
        0,
    ]
}

unsafe extern "C" fn get_auv2_info(
    _factory: *const ClapPluginFactoryAsAuv2,
    index: u32,
    info: *mut ClapPluginInfoAsAuv2,
) -> bool {
    match AU_PLUGINS.get(index as usize) {
        Some(p) if !info.is_null() => {
            // SAFETY: the caller passes a writable struct
            unsafe {
                (*info).au_type = code(p.au_type);
                (*info).au_subt = code(p.au_subtype);
            }
            true
        }
        _ => false,
    }
}

unsafe extern "C" fn get_plugin_count(_factory: *const clap_plugin_factory) -> u32 {
    COUNT as u32
}

unsafe extern "C" fn get_plugin_descriptor(
    _factory: *const clap_plugin_factory,
    index: u32,
) -> *const clap_plugin_descriptor {
    match descriptors().get(index as usize) {
        Some(d) => d.clap_plugin_descriptor(),
        None => std::ptr::null(),
    }
}

/// A new instance of the plugin `id` as nice-plug's CLAP wrapper (as `nice_export_clap!` makes
/// it: the `Arc` is released in the wrapper's `destroy`), given [`quiet_host`]'s copy of the
/// host.
///
/// # Safety
///
/// `host` is the host's `clap_host`, valid for the instance's life.
unsafe fn create<P: ClapPlugin>(host: *const clap_host) -> *const clap_plugin {
    // SAFETY: as the caller's
    let wrapper = unsafe { Wrapper::<P>::new(quiet_host(host)) };
    // SAFETY: the wrapper lives until the host destroys the plugin
    unsafe { (*Arc::into_raw(wrapper)).clap_plugin.as_ptr() }
}

unsafe extern "C" fn ignore_restart(_host: *const clap_host) {}

/// A copy of the host's `clap_host` whose `request_restart` does nothing, leaked (80 bytes an
/// instance; a host creates few).
///
/// nice-plug 0.4.2's CLAP wrapper asks for a restart when the latency it reports changes (from
/// 0 to the plugin's 64 frames after every first activation) and when the host changes the
/// process mode (a bounce: AU `kAudioUnitProperty_OfflineRender`). clap-wrapper's AU carries
/// a restart out on its next idle tick, in the middle of whatever it is rendering: it renders
/// silence until the plugin is active again, and the new activation starts the engine afresh
/// from the state (seen in REAPER as a gap of 2816 frames in a bounce, the song shifted after
/// it). The plugins need no restart: the latency is fixed for a rate, nice-plug tells the host
/// of it at the next activation, and the process mode is not used. The other members are the
/// host's own (its functions find their instance by `host_data`, which is copied).
///
/// # Safety
///
/// `host` is a valid `clap_host`.
unsafe fn quiet_host(host: *const clap_host) -> *const clap_host {
    // SAFETY: a valid struct of plain values
    let mut copy = unsafe { std::ptr::read(host) };
    copy.request_restart = Some(ignore_restart);
    Box::leak(Box::new(copy))
}

unsafe extern "C" fn create_plugin(
    _factory: *const clap_plugin_factory,
    host: *const clap_host,
    plugin_id: *const c_char,
) -> *const clap_plugin {
    if plugin_id.is_null() || host.is_null() {
        return std::ptr::null();
    }
    // SAFETY: a C string from the host
    let id = unsafe { CStr::from_ptr(plugin_id) };
    let Some(index) = descriptors().iter().position(|d| d.clap_id() == id) else {
        return std::ptr::null();
    };
    // SAFETY: the host's pointer, passed on
    unsafe {
        match index {
            0 => create::<OrbPlugin>(host),
            1 => create::<fx::PcfPlugin>(host),
            2 => create::<fx::DistPlugin>(host),
            3 => create::<fx::DelayPlugin>(host),
            _ => create::<fx::CompPlugin>(host),
        }
    }
}

extern "C" fn init(_plugin_path: *const c_char) -> bool {
    nice_plug::wrapper::setup_logger::<OrbPlugin>();
    true
}

extern "C" fn deinit() {}

/// The entry's `get_factory`: nice-plug's plugin factory and the AUv2 info factory.
///
/// # Safety
///
/// `factory_id` is null or a C string.
pub unsafe extern "C" fn get_factory(factory_id: *const c_char) -> *const c_void {
    if factory_id.is_null() {
        return std::ptr::null();
    }
    // SAFETY: a C string from the host
    let id = unsafe { CStr::from_ptr(factory_id) };
    if id == CLAP_PLUGIN_FACTORY_ID {
        &PLUGIN_FACTORY as *const _ as *const c_void
    } else if id == CLAP_PLUGIN_FACTORY_INFO_AUV2 {
        &AUV2_FACTORY as *const _ as *const c_void
    } else {
        std::ptr::null()
    }
}

/// The CLAP entry (exported only with the feature `au`).
pub const ENTRY: clap_plugin_entry = clap_plugin_entry {
    clap_version: CLAP_VERSION,
    init: Some(init),
    deinit: Some(deinit),
    get_factory: Some(get_factory),
};

/// The CLAP entry point clap-wrapper loads.
#[cfg(feature = "au")]
#[unsafe(no_mangle)]
#[used]
pub static clap_entry: clap_plugin_entry = ENTRY;

#[cfg(test)]
mod tests {
    use super::*;

    fn s(p: *const c_char) -> String {
        // SAFETY: the factories' strings are static C strings
        unsafe { CStr::from_ptr(p) }.to_str().unwrap().to_owned()
    }

    #[test]
    fn the_codes_are_fixed() {
        // permanent after the first AU release: a change breaks saved projects
        let codes: Vec<_> = AU_PLUGINS
            .iter()
            .map(|p| (p.clap_id, p.au_type, p.au_subtype))
            .collect();
        assert_eq!(
            codes,
            [
                ("io.github.pingw33n.openrb-338", "aumu", "Rb38"),
                ("io.github.pingw33n.openrb-338.pcf", "aufx", "RPcf"),
                ("io.github.pingw33n.openrb-338.distortion", "aufx", "RDst"),
                ("io.github.pingw33n.openrb-338.delay", "aufx", "RDly"),
                ("io.github.pingw33n.openrb-338.compressor", "aufx", "RCmp"),
            ]
        );
        assert_eq!(AU_MANUFACTURER, "OpRb");
        assert!(AU_MANUFACTURER.bytes().any(|b| b.is_ascii_uppercase()));
    }

    #[test]
    fn the_descriptors_follow_the_codes() {
        let names = [
            "OpenRB-338",
            "OpenRB-338 PCF",
            "OpenRB-338 Distortion",
            "OpenRB-338 Delay",
            "OpenRB-338 Compressor",
        ];
        for ((d, p), name) in descriptors().iter().zip(&AU_PLUGINS).zip(names) {
            assert_eq!(d.clap_id().to_str().unwrap(), p.clap_id);
            let c = d.clap_plugin_descriptor();
            assert_eq!(s(c.name), name);
            assert_eq!(s(c.vendor), crate::VENDOR);
        }
    }

    #[test]
    fn the_entry_answers_both_factories() {
        assert!(ENTRY.get_factory.is_some());
        // SAFETY: null or C strings
        let get = |id: *const c_char| unsafe { get_factory(id) };
        assert!(get(std::ptr::null()).is_null());
        assert!(get(c"clap.preset-discovery-factory/2".as_ptr()).is_null());

        let f = get(CLAP_PLUGIN_FACTORY_ID.as_ptr()) as *const clap_plugin_factory;
        assert!(!f.is_null());
        // SAFETY: the factory above
        let f = unsafe { &*f };
        // SAFETY: called as a host does
        unsafe {
            assert_eq!(f.get_plugin_count.unwrap()(f), 5);
            for (i, p) in AU_PLUGINS.iter().enumerate() {
                let d = &*f.get_plugin_descriptor.unwrap()(f, i as u32);
                assert_eq!(s(d.id), p.clap_id);
            }
            assert!(f.get_plugin_descriptor.unwrap()(f, 5).is_null());
        }

        let a = get(CLAP_PLUGIN_FACTORY_INFO_AUV2.as_ptr()) as *const ClapPluginFactoryAsAuv2;
        assert!(!a.is_null());
        // SAFETY: the factory above
        let a = unsafe { &*a };
        assert_eq!(s(a.manufacturer_code), AU_MANUFACTURER);
        assert_eq!(s(a.manufacturer_name), AU_MANUFACTURER_NAME);
        for (i, p) in AU_PLUGINS.iter().enumerate() {
            let mut info = ClapPluginInfoAsAuv2 {
                au_type: [0; 5],
                au_subt: [0; 5],
            };
            // SAFETY: a valid struct
            assert!(unsafe { a.get_auv2_info.unwrap()(a, i as u32, &mut info) });
            assert_eq!(s(info.au_type.as_ptr()), p.au_type);
            assert_eq!(s(info.au_subt.as_ptr()), p.au_subtype);
        }
        let mut info = ClapPluginInfoAsAuv2 {
            au_type: [0; 5],
            au_subt: [0; 5],
        };
        // SAFETY: a valid struct
        assert!(!unsafe { a.get_auv2_info.unwrap()(a, 5, &mut info) });
    }
}
