const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;
const pencere = getCurrentWindow();
const metin = document.getElementById("metin");
const hedef = document.getElementById("hedef");
const durum = document.getElementById("durum");
const IPUCU = "Enter: gönder · Esc: kapat";
let mesgul = false;

function yaz(y, hata = false) {
  durum.textContent = y;
  durum.classList.toggle("hata", hata);
}

dilDoldur(hedef);

pencere.listen("ac", async () => {
  hedef.value = (await invoke("ayar_getir")).hedef_dil;
  yaz(IPUCU);
  metin.focus();
  metin.select();
});

addEventListener("keydown", async (e) => {
  if (e.key === "Escape") return pencere.hide();
  if (e.key !== "Enter" || e.shiftKey) return;
  e.preventDefault();
  if (mesgul || !metin.value.trim()) return;
  mesgul = true;
  yaz("Çevriliyor…");
  try {
    await invoke("kutu_gonder", { metin: metin.value, hedef: hedef.value });
    metin.value = "";
  } catch (h) {
    yaz(String(h), true);
  }
  mesgul = false;
});
