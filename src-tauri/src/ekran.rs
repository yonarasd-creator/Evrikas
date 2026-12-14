//! Ekranın seçilen parçasını görüntüler ve Windows'un yazı tanımasıyla (OCR) okur.

#[cfg(windows)]
pub fn oku(x: i32, y: i32, w: i32, h: i32) -> Result<String, String> {
    use windows::{
        Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
        Media::Ocr::OcrEngine,
        Storage::Streams::DataWriter,
    };
    let hata = |e: windows::core::Error| format!("Ekran okunamadı: {e}");

    let motor = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|_| "Windows'ta yazı tanıma dili yok. Dil ayarlarından İngilizce ekle.".to_string())?;
    let sinir = OcrEngine::MaxImageDimension().map_err(hata)? as i32;
    // Küçük oyun yazıları iki kat büyütülünce daha iyi okunur.
    let kat = if w.max(h) * 2 <= sinir { 2 } else { 1 };
    if w.max(h) > sinir {
        return Err("Seçilen alan çok büyük.".into());
    }
    let (gw, gh) = (w * kat, h * kat);
    let pikseller = goruntule(x, y, w, h, gw, gh)?;

    let yazici = DataWriter::new().map_err(hata)?;
    yazici.WriteBytes(&pikseller).map_err(hata)?;
    let tampon = yazici.DetachBuffer().map_err(hata)?;
    let resim = SoftwareBitmap::CreateCopyFromBuffer(&tampon, BitmapPixelFormat::Bgra8, gw, gh)
        .map_err(hata)?;
    let sonuc = motor.RecognizeAsync(&resim).map_err(hata)?.get().map_err(hata)?;

    let mut satirlar = Vec::new();
    for satir in sonuc.Lines().map_err(hata)? {
        satirlar.push(satir.Text().map_err(hata)?.to_string());
    }
    if satirlar.is_empty() {
        return Err("Seçilen alanda yazı bulunamadı.".into());
    }
    Ok(satirlar.join("\n"))
}

/// Ekrandaki (x, y, w, h) alanını gw×gh boyutunda BGRA piksel olarak döner.
#[cfg(windows)]
fn goruntule(x: i32, y: i32, w: i32, h: i32, gw: i32, gh: i32) -> Result<Vec<u8>, String> {
    use windows::Win32::Graphics::Gdi::*;
    unsafe {
        let ekran = GetDC(None);
        let bellek = CreateCompatibleDC(Some(ekran));
        let resim = CreateCompatibleBitmap(ekran, gw, gh);
        let eski = SelectObject(bellek, resim.into());
        SetStretchBltMode(bellek, HALFTONE);
        let kopyalandi = StretchBlt(bellek, 0, 0, gw, gh, Some(ekran), x, y, w, h, SRCCOPY).as_bool();
        SelectObject(bellek, eski);

        let mut bilgi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: gw,
                biHeight: -gh, // yukarıdan aşağıya
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pikseller = vec![0u8; (gw * gh * 4) as usize];
        let satir = GetDIBits(
            bellek,
            resim,
            0,
            gh as u32,
            Some(pikseller.as_mut_ptr().cast()),
            &mut bilgi,
            DIB_RGB_COLORS,
        );
        let _ = DeleteObject(resim.into());
        let _ = DeleteDC(bellek);
        ReleaseDC(None, ekran);
        if !kopyalandi || satir == 0 {
            return Err("Ekran görüntüsü alınamadı.".into());
        }
        Ok(pikseller)
    }
}

#[cfg(not(windows))]
pub fn oku(_x: i32, _y: i32, _w: i32, _h: i32) -> Result<String, String> {
    Err("Ekrandan okuma yalnızca Windows'ta çalışır.".into())
}
