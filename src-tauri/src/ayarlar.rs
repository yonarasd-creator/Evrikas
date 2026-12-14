use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Ayarlar {
    /// Senin dilin ve karşıdakinin dili (modele İngilizce adıyla verilir).
    pub benim_dilim: String,
    pub hedef_dil: String,
    /// "samimi" | "oyuncu" | "resmi"
    pub ton: String,
    pub ekran_karti: bool,
    /// Motor bu kadar saniye kullanılmazsa kapanır. 0: hemen, -1: hiç.
    pub bosta_kapat_sn: i64,
    pub kisayol_kutu: String,
    pub kisayol_oku: String,
    pub kisayol_yerinde: String,
    pub kisayol_ekran: String,
}

impl Default for Ayarlar {
    fn default() -> Self {
        Self {
            benim_dilim: "Turkish".into(),
            hedef_dil: "English".into(),
            ton: "samimi".into(),
            ekran_karti: true,
            bosta_kapat_sn: 0,
            // Ctrl+Alt kullanılmaz: Türkçe klavyede AltGr ile aynı şeydir.
            kisayol_kutu: "Alt+Q".into(),
            kisayol_oku: "Alt+W".into(),
            kisayol_yerinde: "Alt+E".into(),
            kisayol_ekran: "Alt+S".into(),
        }
    }
}

fn dosya(app: &AppHandle) -> Result<PathBuf, String> {
    let klasor = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&klasor).map_err(|e| e.to_string())?;
    Ok(klasor.join("ayarlar.json"))
}

pub fn yukle(app: &AppHandle) -> Ayarlar {
    dosya(app)
        .ok()
        .and_then(|d| fs::read_to_string(d).ok())
        .and_then(|m| serde_json::from_str(&m).ok())
        .unwrap_or_default()
}

pub fn kaydet(app: &AppHandle, ayarlar: &Ayarlar) -> Result<(), String> {
    let metin = serde_json::to_string_pretty(ayarlar).map_err(|e| e.to_string())?;
    fs::write(dosya(app)?, metin).map_err(|e| e.to_string())
}
