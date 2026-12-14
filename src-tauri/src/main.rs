#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ayarlar;
mod ceviri;
mod motor;
mod yapistir;

use ayarlar::Ayarlar;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, PhysicalPosition, RunEvent, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_updater::UpdaterExt;

/// Aynı anda tek kısayol işlemi (üst üste basınca pano karışmasın).
static MESGUL: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy)]
enum Is {
    Kutu,
    Oku,
    Yerinde,
}

fn balon(app: &AppHandle, tur: &str, metin: &str) {
    if let Some(p) = app.get_webview_window("balon") {
        if let Ok(k) = app.cursor_position() {
            let _ = p.set_position(PhysicalPosition::new(k.x + 16.0, k.y + 16.0));
        }
        let _ = p.emit("balon", serde_json::json!({ "tur": tur, "metin": metin }));
        let _ = p.show();
    }
}

fn calistir(app: AppHandle, is: Is) {
    if let Is::Kutu = is {
        if let Some(p) = app.get_webview_window("kutu") {
            let _ = p.center();
            let _ = p.show();
            let _ = p.set_focus();
            let _ = p.emit("ac", ());
        }
        return;
    }
    if MESGUL.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let a = ayarlar::yukle(&app);
        let sonuc = match is {
            Is::Oku => yapistir::al(false).and_then(|m| {
                balon(&app, "bekle", "Çevriliyor…");
                let c = ceviri::cevir(&app, &m, &a.benim_dilim, "samimi")?;
                balon(&app, "sonuc", &c);
                Ok(())
            }),
            _ => yapistir::al(true).and_then(|m| {
                balon(&app, "bekle", "Çevriliyor…");
                let c = ceviri::cevir(&app, &m, &a.hedef_dil, &a.ton)?;
                if let Some(p) = app.get_webview_window("balon") {
                    let _ = p.hide();
                }
                yapistir::yaz(&c)
            }),
        };
        if let Err(h) = sonuc {
            balon(&app, "hata", &h);
        }
        MESGUL.store(false, Ordering::SeqCst);
    });
}

fn kisayollari_kur(app: &AppHandle, a: &Ayarlar) -> Result<(), String> {
    let gs = app.global_shortcut();
    gs.unregister_all().map_err(|e| e.to_string())?;
    for (tus, is) in [
        (&a.kisayol_kutu, Is::Kutu),
        (&a.kisayol_oku, Is::Oku),
        (&a.kisayol_yerinde, Is::Yerinde),
    ] {
        gs.on_shortcut(tus.as_str(), move |app, _, olay| {
            if olay.state == ShortcutState::Released {
                calistir(app.clone(), is);
            }
        })
        .map_err(|e| format!("'{tus}' kısayolu kurulamadı: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn ayar_getir(app: AppHandle) -> Ayarlar {
    ayarlar::yukle(&app)
}

#[tauri::command(async)]
fn ayar_kaydet(app: AppHandle, yeni: Ayarlar) -> Result<(), String> {
    let eski = ayarlar::yukle(&app);
    if let Err(h) = kisayollari_kur(&app, &yeni) {
        let _ = kisayollari_kur(&app, &eski);
        return Err(h);
    }
    ayarlar::kaydet(&app, &yeni)?;
    if eski.ekran_karti != yeni.ekran_karti {
        app.state::<motor::Motor>().durdur();
    }
    Ok(())
}

#[tauri::command]
fn model_var(app: AppHandle) -> bool {
    motor::model_yolu(&app).map(|y| y.exists()).unwrap_or(false)
}

#[tauri::command(async)]
fn model_indir(app: AppHandle) -> Result<(), String> {
    motor::model_indir(&app)?;
    motor::hazirla(&app).map(|_| ())
}

/// Hızlı kutu: çevir, kutuyu kapat, önceki pencereye yapıştır.
#[tauri::command(async)]
fn kutu_gonder(app: AppHandle, metin: String, hedef: String) -> Result<(), String> {
    let a = ayarlar::yukle(&app);
    let c = ceviri::cevir(&app, &metin, &hedef, &a.ton)?;
    if let Some(p) = app.get_webview_window("kutu") {
        p.hide().map_err(|e| e.to_string())?;
    }
    std::thread::sleep(std::time::Duration::from_millis(200));
    // Kutu artık gizli: hata olursa balonda göster.
    if let Err(h) = yapistir::yaz(&c) {
        balon(&app, "hata", &h);
    }
    Ok(())
}

#[tauri::command]
async fn guncelle(app: AppHandle) -> Result<String, String> {
    let g = app.updater().map_err(|e| e.to_string())?;
    match g.check().await.map_err(|e| e.to_string())? {
        None => Ok("Güncelsin.".into()),
        Some(yeni) => {
            app.state::<motor::Motor>().durdur();
            yeni.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
            app.restart()
        }
    }
}

fn ana_pencere(app: &AppHandle) {
    if let Some(p) = app.get_webview_window("main") {
        let _ = p.show();
        let _ = p.unminimize();
        let _ = p.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| ana_pencere(app)))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(motor::Motor::default())
        .invoke_handler(tauri::generate_handler![
            ayar_getir, ayar_kaydet, model_var, model_indir, kutu_gonder, guncelle
        ])
        .setup(|app| {
            let h = app.handle().clone();
            if let Err(e) = kisayollari_kur(&h, &ayarlar::yukle(&h)) {
                eprintln!("{e}");
            }
            let ac = MenuItem::with_id(app, "ac", "Evrikas'ı aç", true, None::<&str>)?;
            let cik = MenuItem::with_id(app, "cik", "Çıkış", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&ac, &cik])?;
            let mut tepsi = TrayIconBuilder::new()
                .tooltip("Evrikas")
                .menu(&menu)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "ac" => ana_pencere(app),
                    "cik" => app.exit(0),
                    _ => {}
                });
            if let Some(ikon) = app.default_window_icon() {
                tepsi = tepsi.icon(ikon.clone());
            }
            tepsi.build(app)?;
            // Model hazırsa motoru arkada ısıt: ilk çeviri beklemesin.
            std::thread::spawn(move || {
                if model_var(h.clone()) {
                    let _ = motor::hazirla(&h);
                }
            });
            Ok(())
        })
        .on_window_event(|p, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close(); // tepsiye in
                let _ = p.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("Evrikas başlatılamadı")
        .run(|app, e| {
            if let RunEvent::Exit = e {
                app.state::<motor::Motor>().durdur();
            }
        });
}
