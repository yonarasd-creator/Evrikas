const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;
const pencere = getCurrentWindow();
const kutu = document.getElementById("kutu-secim");
let bas = null;

function alan(e) {
  return {
    x: Math.min(bas.x, e.clientX),
    y: Math.min(bas.y, e.clientY),
    w: Math.abs(e.clientX - bas.x),
    h: Math.abs(e.clientY - bas.y),
  };
}

function sifirla() {
  bas = null;
  kutu.hidden = true;
}

pencere.listen("sec", sifirla);

addEventListener("mousedown", (e) => {
  if (e.button === 0) bas = { x: e.clientX, y: e.clientY };
});

addEventListener("mousemove", (e) => {
  if (!bas) return;
  const a = alan(e);
  // CSP'ye uygun: stil CSSOM üzerinden verilir.
  Object.assign(kutu.style, { left: `${a.x}px`, top: `${a.y}px`, width: `${a.w}px`, height: `${a.h}px` });
  kutu.hidden = false;
});

addEventListener("mouseup", (e) => {
  if (!bas) return;
  const a = alan(e);
  sifirla();
  if (a.w < 8 || a.h < 8) return pencere.hide();
  invoke("ekran_sec", a);
});

addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    sifirla();
    pencere.hide();
  }
});
