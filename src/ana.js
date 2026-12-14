const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);
const METIN = ["benim_dilim", "hedef_dil", "ton", "kisayol_kutu", "kisayol_oku", "kisayol_yerinde", "kisayol_ekran"];

function durum(yazi, hata = false) {
  $("durum").textContent = yazi;
  $("durum").classList.toggle("hata", hata);
}

async function yukle() {
  dilDoldur($("benim_dilim"));
  dilDoldur($("hedef_dil"));
  const a = await invoke("ayar_getir");
  for (const k of METIN) $(k).value = a[k];
  $("ekran_karti").checked = a.ekran_karti;
  $("bosta_kapat_sn").value = a.bosta_kapat_sn;
  $("kurulum").hidden = await invoke("model_var");
}

$("kaydet").onclick = async () => {
  const yeni = Object.fromEntries(METIN.map((k) => [k, $(k).value.trim()]));
  yeni.ekran_karti = $("ekran_karti").checked;
  yeni.bosta_kapat_sn = Number($("bosta_kapat_sn").value);
  try {
    await invoke("ayar_kaydet", { yeni });
    bilgi();
    durum("Kaydedildi.");
  } catch (e) {
    durum(String(e), true);
  }
};

$("indir").onclick = async () => {
  $("indir").disabled = true;
  $("ilerleme").hidden = false;
  durum("İndiriliyor…");
  try {
    await invoke("model_indir");
    $("kurulum").hidden = true;
    durum("Hazır! Kısayolları kullanabilirsin.");
  } catch (e) {
    $("indir").disabled = false;
    durum(String(e), true);
  }
};

$("guncelle").onclick = async () => {
  durum("Denetleniyor…");
  try {
    durum(await invoke("guncelle"));
  } catch (e) {
    durum("Güncelleme denetlenemedi: " + e, true);
  }
};

listen("indirme", (e) => {
  $("ilerleme").value = e.payload;
  durum(`İndiriliyor… %${e.payload}`);
});

let aygit = "";
let sure = "";
function bilgi() {
  $("bilgi").textContent = [aygit && ($("ekran_karti").checked ? `Ekran kartı: ${aygit}` : "İşlemci kullanılıyor"), sure].filter(Boolean).join(" · ");
}
listen("sure", (e) => {
  sure = `Son çeviri: ${(e.payload / 1000).toFixed(1)} sn`;
  bilgi();
});
invoke("aygit_bilgisi").then((a) => {
  aygit = a;
  bilgi();
});

yukle();
