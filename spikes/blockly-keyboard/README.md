# Spike — Blockly klavye erişimi

Soru: Oyuncu blokları **yalnızca klavyeyle** seçebilir, ekleyebilir, sıralayabilir ve kaldırabilir mi? (PROJECT_OVERVIEW §6 Kullanılabilirlik, F02, F03, F06)

**Sonuç: Evet.** Blockly 13'ün çekirdeğindeki klavye navigasyonu dört işlemi de karşılıyor; ayrı bir eklenti gerekmiyor.

Bu klasör bir denemedir, ürün kodu değildir. Ürünün editörü daha sonra `crates/web/blockly-adapter` altında yazıldı.

## Çalıştırma

```sh
npm install
npx playwright install chromium
npm run verify   # 17 adımı klavyeyle oynar, her adımdan sonra zinciri doğrular
npm run probe    # Blockly'nin kayıtlı kısayollarını listeler
```

`index.html` tarayıcıda doğrudan açılabilir: örnek bölümün altı bloğu ve silinemez, taşınamaz bir giriş noktası içerir.

## Kullanılan tuşlar (Blockly 13.5.1 varsayılanları)

| İşlem | Tuş |
|---|---|
| Palete / çalışma alanına git | `T` / `W` (sayfaya ilk girişte `Tab` paletteki ilk bloğa gelir) |
| Gezin | Ok tuşları |
| Bloğun açıklamasını göster (F02) | `Ctrl+J` |
| Paletten seç → taşıma modu | `Enter` / `Space` |
| Yerleştirilmiş bloğu taşı | `M`, ok tuşları, `Enter` |
| Taşımayı iptal et | `Esc` |
| Kaldır | `Delete` / `Backspace` |
| Geri al / yinele | `Ctrl+Z` / `Ctrl+Y` |

## Doğrulanan davranışlar (`verify.mjs`)

| Davranış | Sonuç |
|---|---|
| Paletteki bloğun açıklaması klavyeyle okunuyor (F02) | ✅ |
| Örnek oyun kaydının 6 hamlesi yalnızca klavyeyle oynanıyor | ✅ |
| Tamamlanan her ekleme, taşıma ve silme **tek bir olay grubu** üretiyor (F03 "tek hamle") | ✅ |
| `Esc` ile iptal edilen taşıma hiçbir olay üretmiyor; yeni blok iptal edilirse siliniyor | ✅ |
| `maxInstances` ile kullanılmış bir palet bloğu ikinci kez seçilemiyor | ✅ |
| Ortadaki blok silinince zincir kopmuyor, alttaki bloklar yukarı bağlanıyor | ✅ |
| Sabit giriş noktası silinemiyor ve taşınamıyor | ✅ |
| `Ctrl+Z` / `Ctrl+Y` son düzenlemeyi geri alıyor / yineliyor | ✅ |

## Riskler ve sonraki işlere notlar

1. **Taşıma modunda ok tuşları bağlantı noktalarını mekânsal olarak dolaşıyor:** bağsız konum → baş → orta → son gibi bir döngü. Sıra bloğun ilk oluştuğu yere göre değişiyor ve taşıma sırasında zincirde önizleme bloğu oluşmuyor. Oyuncu bloğun nereye bağlanacağını kestirmekte zorlanabilir. **Klavye işlemleri için:** taşıma sırasında hedef konumu metin olarak duyuran bir `aria-live` bölgesi eklenmeli (ör. "Authentication'dan sonra").
2. **Blok bağsız bırakılabiliyor.** Çekirdekte bağsız blok kavramı yok. **Ürün editörü için:** bağsız bırakılan blok çekirdeğe ya `Remove` olarak bildirilmeli ya da reddedilip geri alınmalı.
3. **İki ayrı geri alma yığını oluşuyor.** Blockly'nin kendi geri alma yığını var, çekirdekteki `Session`'ın da var. **Ürün editörü için:** `Ctrl+Z` / `Ctrl+Y` kısayolları çekirdeğin geri almasına yönlendirilmeli ve çalışma alanı çekirdekteki tasarımdan yeniden çizilmeli. Böylece puan ve dizilim hep birlikte geri gelir (F06).
4. **Bağdaştırıcı hamleyi olay grubu tamamlanınca bildirmeli.** Paletten seçim (`create`) ile yerleştirme (`move`) aynı olay grubunda geliyor. **Ürün editörü için:** bağdaştırıcı grup kapanınca tek bir hamle üretmeli, ara olaylara tepki vermemeli.
5. **Küçük gözlemler:**
   - `T` palette en son odaklanılan bloğa dönüyor.
   - Tooltip'i `Esc` ile kapatmak odağı paletten çıkarıyor.
6. **Ekran okuyucu çıktısı denenmedi.** Testler başsız tarayıcıda çalıştı. Blockly 13'te ekran okuyucu modu var (`Shift+Alt+A`); **Klavye işlemleri yazılırken** NVDA ile elle denenmeli.

## Seçilen yol

- Blockly **13.5** ve çekirdeğindeki klavye navigasyonu kullanılacak. `@blockly/keyboard-navigation` eklentisi (3.0.5) yalnızca Blockly 12'yi destekliyor ve gerekmiyor.
- "Her bileşenden en fazla bir örnek" kuralı editörde `maxInstances` ile uygulanacak. Çekirdek de aynı kuralı ayrıca denetliyor.
- Sabit giriş noktası `setDeletable(false)` ve `setMovable(false)` ile korunacak.
- Bağdaştırıcı, olay grubu tamamlandığında tek bir hamle üretecek. Geri alma çekirdeğe yönlendirilecek.
