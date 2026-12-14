// [modele giden ad, ekranda görünen ad]
const DILLER = [
  ["Turkish", "Türkçe"], ["English", "İngilizce"], ["German", "Almanca"], ["French", "Fransızca"],
  ["Spanish", "İspanyolca"], ["Italian", "İtalyanca"], ["Portuguese", "Portekizce"], ["Russian", "Rusça"],
  ["Arabic", "Arapça"], ["Polish", "Lehçe"], ["Dutch", "Felemenkçe"], ["Ukrainian", "Ukraynaca"],
  ["Persian", "Farsça"], ["Chinese", "Çince"], ["Japanese", "Japonca"], ["Korean", "Korece"],
];
function dilDoldur(secim) {
  for (const [deger, ad] of DILLER) secim.add(new Option(ad, deger));
}
