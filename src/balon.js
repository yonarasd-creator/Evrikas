const { getCurrentWindow } = window.__TAURI__.window;
const pencere = getCurrentWindow();
const p = document.getElementById("metin-balon");
let sayac;

pencere.listen("balon", ({ payload }) => {
  clearTimeout(sayac);
  p.textContent = payload.metin;
  p.classList.toggle("hata", payload.tur === "hata");
  // Uzun yazı daha uzun süre ekranda kalsın.
  if (payload.tur !== "bekle") sayac = setTimeout(() => pencere.hide(), 5000 + payload.metin.length * 50);
});

addEventListener("click", () => pencere.hide());
