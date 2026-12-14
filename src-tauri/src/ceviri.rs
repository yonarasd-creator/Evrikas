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
    let sozluk = oyun_sozlugu(metin, hedef);
    format!(
        "Translate the following text into {hedef}. {uslup}{sozluk} \
         Only output the translated result without any additional explanation:\n\n{metin}"
    )
}

/// Küçük modelin sık yanlış çevirdiği oyun sözleri (yalnızca Türkçeye).
fn oyun_sozlugu(metin: &str, hedef: &str) -> String {
    const SOZLER: [(&str, &str); 6] = [
        ("lol", "lol"),
        ("grind", "kasmak"),
        ("guild", "lonca"),
        ("afk", "afk"),
        ("noob", "çaylak"),
        ("gg", "gg"),
    ];
    if hedef != "Turkish" {
        return String::new();
    }
    let kucuk = metin.to_lowercase();
    let kelimeler: Vec<&str> = kucuk.split(|c: char| !c.is_alphanumeric()).collect();
    SOZLER
        .iter()
        .filter(|(s, _)| kelimeler.contains(s))
        .map(|(s, t)| format!(" Translate \"{s}\" as \"{t}\"."))
        .collect()
}

/// Ekran okuma sohbetteki "lol"u sık sık "101" sanıyor.
pub fn ocr_duzelt(satir: &str) -> String {
    let mut kelimeler: Vec<&str> = satir.split_whitespace().collect();
    let son = kelimeler.len().saturating_sub(1);
    for (i, k) in kelimeler.iter_mut().enumerate() {
        // Tek başına "101" sayı olabilir; yalnızca cümle sonundaysa değiştir.
        if matches!(*k, "1ol" | "lo1" | "1o1" | "l0l" | "101") && (*k != "101" || (i == son && i > 0)) {
            *k = "lol";
        }
    }
    kelimeler.join(" ")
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
    let _kullanim = motor::kullan(app);
    // Süreye motorun açılışı da dahil: kullanıcının gerçekten beklediği süre.
    let basla = Instant::now();
    let port = motor::hazirla(app)?;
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
    fn ekran_okuma_lol_duzeltir() {
        assert_eq!(ocr_duzelt("that's just how it is 101"), "that's just how it is lol");
        assert_eq!(ocr_duzelt("room 101 is open"), "room 101 is open");
        assert_eq!(ocr_duzelt("101"), "101");
    }

    #[test]
    fn oyun_sozlugu_yalnizca_gecen_kelimeler() {
        let s = oyun_sozlugu("u can grind levels first", "Turkish");
        assert!(s.contains("kasmak") && !s.contains("lonca"));
        assert!(oyun_sozlugu("egg", "Turkish").is_empty());
        assert!(oyun_sozlugu("grind", "English").is_empty());
    }

    #[test]
    fn akis_satiri_okunur() {
        let s = r#"data: {"choices":[{"delta":{"content":"hey"}}]}"#;
        assert_eq!(akis_parcasi(s).as_deref(), Some("hey"));
        assert_eq!(akis_parcasi("data: [DONE]"), None);
        assert_eq!(akis_parcasi(""), None);
    }
}
