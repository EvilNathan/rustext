//! Plugin rustext Rust Fase 8 — pengganti ziggi/rustext.
//!
//! Clean-room: ditulis dari `pawn/rustext.inc` (6 native, enum
//! RussifierType) dan README repo aslinya. Source C++ plugin asli
//! tidak dibaca.
//!
//! Plugin asli meng-hook paket RakNet (GameText/TextDraw/Menu) dan
//! mengonversi teks Rusia per pemain sesuai russifier client-nya.
//! ABI plugin Fase 8 tidak punya permukaan hook paket/teks, jadi
//! konversi otomatis itu BELUM (lihat QA-LEDGER.md); yang jalan:
//! keenam native .inc, termasuk `GetRussifierText` sebagai fungsi
//! konversi eksplisit dan penyimpanan tipe per pemain/default.
//!
//! Konversi: huruf Kiril dipetakan ke slot byte CP1251-nya
//! (А=0xC0 .. я=0xFF, Ё=0xA8, ё=0xB8, Ukraina Є/І/Ї/Ґ sesuai
//! CP1251) yang dirender glyph Kiril oleh font russifier. Tabel
//! persis tiap tipe russifier (SanLtd/OneC/Rush/MG/dst) tidak
//! terdokumentasi publik di .inc/README — perbedaan antar-tipe
//! BELUM TERBUKTI, semua tipe memakai peta CP1251 yang sama untuk
//! sekarang (dicatat di QA-LEDGER).

use samp_plugin_sdk::{Host, Plugin};
#[cfg(feature = "export")]
use samp_plugin_sdk::export_plugin;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub const RUSTEXT_VERSION: &str = "2.0.11";

pub const RUSSIFIER_DISABLED: i32 = -1;
pub const RUSSIFIER_SANLTD: i32 = 0;
pub const RUSSIFIER_HUNGARIAN: i32 = 9;

pub fn valid_russifier_type(t: i32) -> bool {
    (RUSSIFIER_DISABLED..=RUSSIFIER_HUNGARIAN).contains(&t)
}

/// Konversi teks Kiril → slot byte CP1251 (sebagai char Latin-1).
/// Karakter non-Kiril diteruskan apa adanya. Tipe Disabled =
/// tanpa konversi. `None` bila tipe tidak valid.
pub fn russifier_text(russifier_type: i32, text: &str) -> Option<String> {
    if !valid_russifier_type(russifier_type) {
        return None;
    }
    if russifier_type == RUSSIFIER_DISABLED {
        return Some(text.to_owned());
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        out.push(cp1251_slot(c).unwrap_or(c));
    }
    Some(out)
}

fn cp1251_slot(c: char) -> Option<char> {
    let byte: u32 = match c {
        // А..я berurutan 0xC0..0xFF di CP1251.
        '\u{0410}'..='\u{044F}' => 0xC0 + (c as u32 - 0x0410),
        'Ё' => 0xA8,
        'ё' => 0xB8,
        // Ukraina / Belarusia di CP1251.
        'Є' => 0xAA,
        'є' => 0xBA,
        'І' => 0xB2,
        'і' => 0xB3,
        'Ї' => 0xAF,
        'ї' => 0xBF,
        'Ґ' => 0xA5,
        'ґ' => 0xB4,
        'Ў' => 0xA1,
        'ў' => 0xA2,
        'Ђ' => 0x80,
        'Ѓ' => 0x81,
        '‚' => 0x82,
        '„' => 0x84,
        '…' => 0x85,
        '†' => 0x86,
        '‡' => 0x87,
        '€' => 0x88,
        '‰' => 0x89,
        'Љ' => 0x8A,
        '‹' => 0x8B,
        'Њ' => 0x8C,
        'Ќ' => 0x8D,
        'Ћ' => 0x8E,
        'Џ' => 0x8F,
        'ђ' => 0x90,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '™' => 0x99,
        'љ' => 0x9A,
        '›' => 0x9B,
        'њ' => 0x9C,
        'ќ' => 0x9D,
        'ћ' => 0x9E,
        'џ' => 0x9F,
        ' ' => 0xA0,
        '¤' => 0xA4,
        '¦' => 0xA6,
        '§' => 0xA7,
        '©' => 0xA9,
        '«' => 0xAB,
        '¬' => 0xAC,
        '®' => 0xAE,
        '°' => 0xB0,
        '±' => 0xB1,
        'µ' => 0xB5,
        '¶' => 0xB6,
        '·' => 0xB7,
        '№' => 0xB9,
        '»' => 0xBB,
        'ј' => 0xBC,
        'Ѕ' => 0xBD,
        'ѕ' => 0xBE,
        _ => return None,
    };
    char::from_u32(byte)
}

#[derive(Debug)]
pub struct RustextState {
    pub default_type: i32,
    pub player_types: HashMap<i32, i32>,
}

impl Default for RustextState {
    fn default() -> Self {
        // README: "Default russifier type is SanLtd."
        RustextState {
            default_type: RUSSIFIER_SANLTD,
            player_types: HashMap::new(),
        }
    }
}

impl RustextState {
    pub fn set_player(&mut self, playerid: i32, t: i32) -> bool {
        if playerid < 0 || !valid_russifier_type(t) {
            return false;
        }
        self.player_types.insert(playerid, t);
        true
    }
    pub fn player_type(&self, playerid: i32) -> i32 {
        self.player_types
            .get(&playerid)
            .copied()
            .unwrap_or(self.default_type)
    }
    pub fn set_default(&mut self, t: i32) -> bool {
        if !valid_russifier_type(t) {
            return false;
        }
        self.default_type = t;
        true
    }
}

#[derive(Default)]
pub struct RustextPlugin {
    state: Arc<Mutex<RustextState>>,
}

impl Plugin for RustextPlugin {
    fn name(&self) -> &'static str {
        "rustext"
    }
    fn version(&self) -> &'static str {
        RUSTEXT_VERSION
    }

    fn on_load(&mut self, host: &Host) -> Result<(), String> {
        host.register_native("GetRussifierVersion", "S", |call| {
            if call.write_string(0, RUSTEXT_VERSION) {
                1
            } else {
                0
            }
        })
        .map_err(|e| format!("GetRussifierVersion gagal daftar: {e}"))?;

        host.register_native("GetRussifierText", "isS", |call| {
            let t = call.cell(0);
            let text = call.string(1);
            match russifier_text(t, &text) {
                Some(converted) => {
                    if call.write_string(2, &converted) {
                        1
                    } else {
                        0
                    }
                }
                None => 0,
            }
        })
        .map_err(|e| format!("GetRussifierText gagal daftar: {e}"))?;

        let state = self.state.clone();
        host.register_native("SetPlayerRussifierType", "ii", move |call| {
            state.lock().unwrap().set_player(call.cell(0), call.cell(1)) as i32
        })
        .map_err(|e| format!("SetPlayerRussifierType gagal daftar: {e}"))?;

        let state = self.state.clone();
        host.register_native("GetPlayerRussifierType", "i", move |call| {
            state.lock().unwrap().player_type(call.cell(0))
        })
        .map_err(|e| format!("GetPlayerRussifierType gagal daftar: {e}"))?;

        let state = self.state.clone();
        host.register_native("SetDefaultRussifierType", "i", move |call| {
            state.lock().unwrap().set_default(call.cell(0)) as i32
        })
        .map_err(|e| format!("SetDefaultRussifierType gagal daftar: {e}"))?;

        let state = self.state.clone();
        host.register_native("GetDefaultRussifierType", "", move |_call| {
            state.lock().unwrap().default_type
        })
        .map_err(|e| format!("GetDefaultRussifierType gagal daftar: {e}"))?;

        host.log_info("plugin-rustext siap (6 native; hook paket BELUM ABI)");
        Ok(())
    }
}

#[cfg(feature = "export")]
export_plugin!(RustextPlugin);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn konversi_cp1251() {
        // "Привет" → slot CP1251 Ïðèâåò (0xCF 0xF0 0xE8 0xE2 0xE5 0xF2).
        assert_eq!(
            russifier_text(RUSSIFIER_SANLTD, "Привет").as_deref(),
            Some("\u{00CF}\u{00F0}\u{00E8}\u{00E2}\u{00E5}\u{00F2}")
        );
        assert_eq!(russifier_text(0, "Ёё").as_deref(), Some("\u{00A8}\u{00B8}"));
        assert_eq!(russifier_text(0, "ABC 123").as_deref(), Some("ABC 123"));
        assert_eq!(
            russifier_text(RUSSIFIER_DISABLED, "Привет").as_deref(),
            Some("Привет")
        );
        assert_eq!(russifier_text(10, "x"), None);
        assert_eq!(russifier_text(-2, "x"), None);
        // Ukraina: І=0xB2, ї=0xBF.
        assert_eq!(russifier_text(8, "Ії").as_deref(), Some("\u{00B2}\u{00BF}"));
    }

    #[test]
    fn state_default_dan_pemain() {
        let mut st = RustextState::default();
        assert_eq!(st.default_type, RUSSIFIER_SANLTD);
        assert_eq!(st.player_type(7), RUSSIFIER_SANLTD);
        assert!(st.set_player(7, 3));
        assert_eq!(st.player_type(7), 3);
        assert!(!st.set_player(7, 99));
        assert!(!st.set_player(-1, 0));
        assert!(st.set_default(RUSSIFIER_DISABLED));
        assert_eq!(st.player_type(8), RUSSIFIER_DISABLED);
        assert_eq!(st.player_type(7), 3, "tipe pemain tidak tertimpa default");
        assert!(!st.set_default(42));
    }
}
