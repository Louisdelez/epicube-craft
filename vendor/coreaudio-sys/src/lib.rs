#![allow(warnings)] // copie d'Epicube Craft (Apple TV) : voir Cargo.toml a la racine
#![cfg(any(target_os = "macos", any(target_os = "ios", target_os = "tvos")))]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

include!(concat!(env!("OUT_DIR"), "/coreaudio.rs"));
