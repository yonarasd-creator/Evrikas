# Evrikas

Alt-tab yapmadan her yerde (oyun, Discord, tarayıcı) doğal çeviri. Çeviri kendi bilgisayarında yapılır: sınırsız ve ücretsiz.

## Kurulum
1. [Releases](https://github.com/yonarasd-creator/Evrikas/releases) sayfasından `.exe` dosyasını indirip kur.
2. Açılan pencerede **Modeli indir**'e bas (bir kez, yaklaşık 1,1 GB).

## Kısayollar (pencereden değiştirilebilir)
| Kısayol | Ne yapar |
|---|---|
| **Alt+Q** | Küçük kutu açılır; yaz, Enter'a bas, çevirisi önceki pencereye yapıştırılır |
| **Alt+W** | Seçili yazının Türkçesini imlecin yanında gösterir |
| **Alt+E** | Yazı kutusuna yazdığını yerinde çevirir (göndermeden önce kontrol et) |
| **Alt+S** | Ekrandan alan seçersin, içindeki yazıyı okuyup Türkçesini gösterir |

Alt+S, Windows'un kendi yazı tanımasını kullanır. Rusça, Çince gibi Latin olmayan yazılar için Windows Ayarları'ndan o dili eklemen gerekir.

Alt+E, seçim yoksa yazı kutusunun tamamını seçer; belge düzenlerken önce çevirmek istediğin yeri seç.

## Bilmen gerekenler
- Oyunu **çerçevesiz pencere** modunda oynat; tam ekranda kutu görünmeyebilir.
- Oyun yönetici olarak çalışıyorsa Evrikas'ı da yönetici olarak aç.
- Program oyunun belleğine ya da dosyalarına dokunmaz, pano ve klavye kısayolu kullanır. Yine de bazı oyunlar otomatik yazmayı yasaklar; oyunun kurallarına bak.
- Panoda yazı dışında bir şey (ör. görsel) varsa çeviri sırasında silinebilir.
- Oyunda FPS düşerse "Ekran kartını kullan" ayarını kapat.

## Yeni sürüm yayınlama
`src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` ve `package.json` içindeki sürümü artır, merge et, sonra GitHub'da `v<sürüm>` etiketiyle Release oluştur.

Otomatik güncelleme için bir kez: **Settings → Secrets and variables → Actions → New repository secret**, ad `TAURI_SIGNING_PRIVATE_KEY`, değer imza anahtarı dosyasının içeriği. Bu dosyayı depoya yükleme ve kaybetme.

## Geliştirme
`npm ci && npm run dev` (Rust gerekir). `src-tauri/llama/` içine llama.cpp'nin `llama-server` dosyalarını koy.

## Kullanılanlar
[Tauri](https://tauri.app) · [llama.cpp](https://github.com/ggml-org/llama.cpp) · [Hy-MT2 1.8B](https://huggingface.co/tencent/Hy-MT2-1.8B-GGUF) (Apache-2.0)

## Sırada
Sesli çeviri, kişisel sözlük, son mesajları bağlam olarak kullanma.
