//! Başka uygulamalardan yazı alma ve yazma (pano + klavye kısayolu).
//! Oyunun belleğine veya dosyalarına dokunulmaz.
use arboard::Clipboard;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::{thread::sleep, time::Duration};

fn bekle(ms: u64) {
    sleep(Duration::from_millis(ms));
}

#[cfg(windows)]
fn harf(c: char) -> Key {
    // Sanal tuş kodu: Türkçe klavyede de Ctrl+C / Ctrl+V olarak algılanır.
    Key::Other(c.to_ascii_uppercase() as u32)
}
#[cfg(not(windows))]
fn harf(c: char) -> Key {
    Key::Unicode(c)
}

fn ctrl(c: char) -> Result<(), String> {
    let mut e = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    // Kısayoldan basılı kalan tuşlar Ctrl+C'yi bozmasın.
    for t in [Key::Alt, Key::Shift] {
        let _ = e.key(t, Direction::Release);
    }
    e.key(Key::Control, Direction::Press).map_err(|e| e.to_string())?;
    let sonuc = e.key(harf(c), Direction::Click);
    let _ = e.key(Key::Control, Direction::Release);
    sonuc.map_err(|e| e.to_string())
}

fn kopyala(pano: &mut Clipboard) -> Result<Option<String>, String> {
    let _ = pano.clear();
    ctrl('c')?;
    for _ in 0..20 {
        bekle(25);
        if let Ok(m) = pano.get_text() {
            if !m.trim().is_empty() {
                return Ok(Some(m));
            }
        }
    }
    Ok(None)
}

/// Seçili yazıyı döner. `hepsini` açıksa ve seçim yoksa yazı kutusunun tamamını alır.
pub fn al(hepsini: bool) -> Result<String, String> {
    let mut pano = Clipboard::new().map_err(|e| e.to_string())?;
    let eski = pano.get_text().ok();
    bekle(120); // kullanıcı tuşları bıraksın
    let mut metin = kopyala(&mut pano)?;
    if metin.is_none() && hepsini {
        ctrl('a')?;
        bekle(40);
        metin = kopyala(&mut pano)?;
    }
    if let Some(e) = eski {
        let _ = pano.set_text(e);
    }
    metin.ok_or_else(|| "Yazı alınamadı. Önce yazıyı seç.".into())
}

/// Yazıyı imlecin olduğu yere yapıştırır, sonra eski panoyu geri koyar.
pub fn yaz(metin: &str) -> Result<(), String> {
    let mut pano = Clipboard::new().map_err(|e| e.to_string())?;
    let eski = pano.get_text().ok();
    pano.set_text(metin).map_err(|e| e.to_string())?;
    bekle(40);
    ctrl('v')?;
    bekle(250);
    if let Some(e) = eski {
        let _ = pano.set_text(e);
    }
    Ok(())
}
