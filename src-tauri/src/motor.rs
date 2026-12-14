//! Yerel çeviri motoru: modeli indirir, llama-server'ı çalıştırır, çeviri ister.
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

const MODEL_ADI: &str = "Hy-MT2-1.8B-Q4_K_M.gguf";
const MODEL_ADRESI: &str =
    "https://huggingface.co/tencent/Hy-MT2-1.8B-GGUF/resolve/main/Hy-MT2-1.8B-Q4_K_M.gguf";

#[derive(Default)]
pub struct Motor {
    surec: Mutex<Option<(Child, u16)>>,
    indiriliyor: Mutex<()>,
    /// Süren çeviri sayısı ve son kullanım anı.
    aktif: AtomicUsize,
    son: Mutex<Option<Instant>>,
}

/// Yaşadığı sürece motor "kullanımda" sayılır.
pub struct Kullanim(AppHandle);

impl Drop for Kullanim {
    fn drop(&mut self) {
        let motor = self.0.state::<Motor>();
        *motor.son.lock().unwrap() = Some(Instant::now());
        motor.aktif.fetch_sub(1, Ordering::SeqCst);
    }
}

pub fn kullan(app: &AppHandle) -> Kullanim {
    app.state::<Motor>().aktif.fetch_add(1, Ordering::SeqCst);
    Kullanim(app.clone())
}

pub fn kapanmali(bosta: Duration, ayar_sn: i64) -> bool {
    // "Hemen" de birkaç saniye bekler: art arda basınca baştan yüklenmesin.
    ayar_sn >= 0 && bosta >= Duration::from_secs((ayar_sn as u64).max(3))
}

/// Arka planda boşta kalan motoru kapatır.
pub fn bekci(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        let motor = app.state::<Motor>();
        let acik = |ad: &str| {
            app.get_webview_window(ad).and_then(|p| p.is_visible().ok()).unwrap_or(false)
        };
        if motor.aktif.load(Ordering::SeqCst) > 0 || acik("kutu") || acik("secim") {
            *motor.son.lock().unwrap() = Some(Instant::now());
            continue;
        }
        let Some(bosta) = motor.son.lock().unwrap().map(|s| s.elapsed()) else {
            continue;
        };
        if kapanmali(bosta, crate::ayarlar::yukle(&app).bosta_kapat_sn) {
            // Yükleme sürüyorsa kilit doludur; sonraki turda bakılır.
            if let Ok(mut surec) = motor.surec.try_lock() {
                if let Some((mut c, _)) = surec.take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
                *motor.son.lock().unwrap() = None;
            }
        }
    });
}

impl Motor {
    pub fn durdur(&self) {
        if let Some((mut c, _)) = self.surec.lock().unwrap().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

pub fn model_yolu(app: &AppHandle) -> Result<PathBuf, String> {
    let klasor = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&klasor).map_err(|e| e.to_string())?;
    Ok(klasor.join(MODEL_ADI))
}

/// Modeli indirir; ilerlemeyi "indirme" olayıyla (0-100) bildirir.
pub fn model_indir(app: &AppHandle) -> Result<(), String> {
    let motor = app.state::<Motor>();
    let _kilit = motor.indiriliyor.try_lock().map_err(|_| "İndirme zaten sürüyor.")?;
    let hedef = model_yolu(app)?;
    if hedef.exists() {
        return Ok(());
    }
    let gecici = hedef.with_extension("part");
    let yanit = ureq::get(MODEL_ADRESI).call().map_err(|e| format!("İndirilemedi: {e}"))?;
    let toplam: u64 = yanit
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut kaynak = yanit.into_body().into_reader();
    let mut dosya = fs::File::create(&gecici).map_err(|e| e.to_string())?;
    let mut tampon = vec![0u8; 1 << 20];
    let (mut inen, mut son_yuzde) = (0u64, 0u64);
    loop {
        let n = kaynak.read(&mut tampon).map_err(|e| format!("İndirme kesildi: {e}"))?;
        if n == 0 {
            break;
        }
        dosya.write_all(&tampon[..n]).map_err(|e| e.to_string())?;
        inen += n as u64;
        if toplam > 0 && inen * 100 / toplam != son_yuzde {
            son_yuzde = inen * 100 / toplam;
            let _ = app.emit("indirme", son_yuzde);
        }
    }
    if toplam > 0 && inen != toplam {
        return Err("İndirme yarım kaldı, tekrar dene.".into());
    }
    drop(dosya);
    fs::rename(&gecici, &hedef).map_err(|e| e.to_string())
}

fn sunucu_yolu(app: &AppHandle) -> Result<PathBuf, String> {
    let ad = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
    let yol = app.path().resource_dir().map_err(|e| e.to_string())?.join("llama").join(ad);
    if yol.exists() {
        Ok(yol)
    } else {
        Err("Çeviri motoru (llama-server) bulunamadı. Uygulamayı yeniden kur.".into())
    }
}

/// Motor çalışmıyorsa başlatır, hazır olunca port numarasını döner.
pub fn hazirla(app: &AppHandle) -> Result<u16, String> {
    let _kullanim = kullan(app);
    let motor = app.state::<Motor>();
    let mut surec = motor.surec.lock().unwrap();
    if let Some((cocuk, port)) = surec.as_mut() {
        if matches!(cocuk.try_wait(), Ok(None)) {
            return Ok(*port);
        }
    }
    let model = model_yolu(app)?;
    if !model.exists() {
        return Err("Önce Evrikas penceresinden modeli indir.".into());
    }
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map_err(|e| e.to_string())?
        .port();
    // Kapalıyken "-ngl 0" yetmez, bazı işlemler yine grafiğe gider: aygıtı tamamen kapat.
    let grafik: &[&str] = if crate::ayarlar::yukle(app).ekran_karti {
        &["-ngl", "99"]
    } else {
        &["--device", "none", "-ngl", "0"]
    };
    let mut komut = Command::new(sunucu_yolu(app)?);
    komut
        .arg("-m")
        .arg(&model)
        .args(["--host", "127.0.0.1", "-c", "2048", "--parallel", "1"])
        .args(grafik)
        .args(["--port", &port.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        komut.creation_flags(0x0800_0000); // siyah konsol penceresi açılmasın
    }
    let mut cocuk = komut.spawn().map_err(|e| format!("Motor başlatılamadı: {e}"))?;
    let saglik = format!("http://127.0.0.1:{port}/health");
    let basla = Instant::now();
    loop {
        if ureq::get(&saglik).call().is_ok() {
            // Isıtma yalnızca motor sürekli açıksa: yoksa ilk çeviriyi geciktirir.
            if crate::ayarlar::yukle(app).bosta_kapat_sn < 0 {
                let _ = ureq::post(format!("http://127.0.0.1:{port}/v1/chat/completions")).send_json(
                    serde_json::json!({"messages":[{"role":"user","content":"hi"}],"max_tokens":8}),
                );
            }
            *surec = Some((cocuk, port));
            return Ok(port);
        }
        if !matches!(cocuk.try_wait(), Ok(None)) {
            return Err("Motor kapandı. 'Ekran kartını kullan' ayarını kapatıp dene.".into());
        }
        if basla.elapsed() > Duration::from_secs(90) {
            let _ = cocuk.kill();
            return Err("Motor zamanında açılmadı.".into());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Motorun gördüğü ekran kartı (yavaşlığın sebebini anlamak için).
pub fn aygit(app: &AppHandle) -> String {
    let Ok(yol) = sunucu_yolu(app) else {
        return "bilinmiyor".into();
    };
    let mut komut = Command::new(yol);
    komut.arg("--list-devices");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        komut.creation_flags(0x0800_0000);
    }
    let Ok(c) = komut.output() else {
        return "bilinmiyor".into();
    };
    let cikti = String::from_utf8_lossy(&c.stdout).into_owned() + &String::from_utf8_lossy(&c.stderr);
    let kartlar: Vec<&str> = cikti.lines().map(str::trim).filter(|s| s.starts_with("Vulkan")).collect();
    if kartlar.is_empty() {
        "bulunamadı, işlemci kullanılıyor".into()
    } else {
        kartlar.join(" + ")
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn bosta_kapanma_suresi() {
        let sn = Duration::from_secs;
        assert!(!kapanmali(sn(1), 0));
        assert!(kapanmali(sn(3), 0));
        assert!(!kapanmali(sn(59), 60));
        assert!(kapanmali(sn(60), 60));
        assert!(!kapanmali(sn(9999), -1));
    }
}
