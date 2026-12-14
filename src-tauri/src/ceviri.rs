use crate::motor;
use serde_json::{json, Value};
use std::time::Duration;
use tauri::AppHandle;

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

pub fn cevir(app: &AppHandle, metin: &str, hedef: &str, ton: &str) -> Result<String, String> {
    let metin = metin.trim();
    if metin.is_empty() {
        return Err("Çevrilecek yazı yok.".into());
    }
    if metin.chars().count() > 1500 {
        return Err("Yazı çok uzun (en fazla 1500 karakter).".into());
    }
    let port = motor::hazirla(app)?;
    let istek = json!({
        "messages": [{ "role": "user", "content": istem(metin, hedef, ton) }],
        "temperature": 0.3,
        "max_tokens": 1024
    });
    let yanit: Value = ureq::post(format!("http://127.0.0.1:{port}/v1/chat/completions"))
        .config()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .send_json(&istek)
        .map_err(|e| format!("Çeviri başarısız: {e}"))?
        .body_mut()
        .read_json()
        .map_err(|e| format!("Yanıt okunamadı: {e}"))?;
    sonuc_al(&yanit)
}

fn sonuc_al(yanit: &Value) -> Result<String, String> {
    yanit["choices"][0]["message"]["content"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .ok_or_else(|| "Model boş yanıt verdi.".into())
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
    fn yanittan_sonuc_okunur() {
        let v = json!({"choices":[{"message":{"content":" hey bro \n"}}]});
        assert_eq!(sonuc_al(&v).unwrap(), "hey bro");
        assert!(sonuc_al(&json!({})).is_err());
    }
}
