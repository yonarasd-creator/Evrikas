use crate::motor;
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter};

pub fn istem(metin: &str, hedef: &str, ton: &str) -> String {
    let uslup = match ton {
        "oyuncu" => "Use short, casual gamer chat language with natural slang. Keep terms such as gg, afk, lol.",
        "resmi" => "Use a polite and formal register.",
        _ => "Use natural, friendly everyday chat language, as a native speaker would write it.",
    };
    format!(
        "Translate the following text into {hedef}. {uslup} \
         Only output the translated result without any additional explanation:\n\n{metin}"
    )
}

/// `parca`, çeviri geldikçe o ana kadarki yazıyla çağrılır.
pub fn cevir(
    app: &AppHandle,
    metin: &str,
    hedef: &str,
    ton: &str,
    mut parca: impl FnMut(&str),
) -> Result<String, String> {
    let metin = metin.trim();
    if metin.is_empty() {
        return Err("Çevrilecek yazı yok.".into());
    }
    if metin.chars().count() > 1500 {
        return Err("Yazı çok uzun (en fazla 1500 karakter).".into());
    }
    let port = motor::hazirla(app)?;
    let basla = Instant::now();
    let istek = json!({
        "messages": [{ "role": "user", "content": istem(metin, hedef, ton) }],
        "temperature": 0.3,
        "max_tokens": 1024,
        "stream": true
    });
    let mut yanit = ureq::post(format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .config()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .send_json(&istek)
        .map_err(|e| format!("Çeviri başarısız: {e}"))?;
    let mut tumu = String::new();
    for satir in BufReader::new(yanit.body_mut().as_reader()).lines() {
        let satir = satir.map_err(|e| format!("Yanıt okunamadı: {e}"))?;
        if let Some(ek) = akis_parcasi(&satir) {
            tumu.push_str(&ek);
            parca(tumu.trim());
        }
    }
    let _ = app.emit("sure", basla.elapsed().as_millis() as u64);
    let tumu = tumu.trim();
    if tumu.is_empty() {
        return Err("Model boş yanıt verdi.".into());
    }
    Ok(tumu.to_string())
}

/// Sunucunun "data: {...}" satırından yeni yazı parçasını alır.
fn akis_parcasi(satir: &str) -> Option<String> {
    let v: Value = serde_json::from_str(satir.strip_prefix("data: ")?).ok()?;
    v["choices"][0]["delta"]["content"].as_str().map(String::from)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn istem_dil_ton_ve_metni_tasir() {
        let i = istem("selam kanka", "English", "oyuncu");
        assert!(i.contains("into English"));
        assert!(i.contains("gamer"));
        assert!(i.ends_with("selam kanka"));
    }

    #[test]
    fn akis_satiri_okunur() {
        let s = r#"data: {"choices":[{"delta":{"content":"hey"}}]}"#;
        assert_eq!(akis_parcasi(s).as_deref(), Some("hey"));
        assert_eq!(akis_parcasi("data: [DONE]"), None);
        assert_eq!(akis_parcasi(""), None);
    }
}
