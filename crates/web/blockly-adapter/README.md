# blockly-adapter

Blockly blokları çizer, sürükler ve birbirine oturtur. `adapter.js` tamamlanan her düzenlemeden sonra her bölgenin zincirini oyun çekirdeğine bildirir. Çekirdek eski ve yeni zincirden tek hamleyi çıkarır (`Design::move_to`) ve oynar. Değişiklik tek hamleyle açıklanamıyorsa ya da bölüm hamleyi reddediyorsa, editör çekirdeğin tasarımından yeniden çizilir; böylece ikisi hiçbir zaman ayrışmaz.

Bu klasör `crates/web` içinde durur, çünkü Rust tarafı `adapter.js` dosyasını wasm-bindgen ile crate köküne göre içe aktarır.

## Editörün uyguladığı kurallar (F02, F03)

- **Görünüm:** Her blokta ad ve kısa açıklama görünür. Açıklama ayrıca ipucu olarak da çıkar (`Ctrl+J`).
- **Tek hamle:**
  - Sürükleme bırakıldığında ya da klavyeyle taşıma onaylandığında tam olarak bir bildirim yapılır.
  - İptal edilen sürükleme, yerine geri bırakılan blok ve çalışma alanını kaydırma hiçbir bildirim üretmez.
- **Tek blok taşıma:** Zincirin ortasından alınan blok tek başına taşınır, zincir kapanır. Blockly'nin varsayılan davranışı alttaki tüm blokları birlikte sürüklemektir; bu davranış kapatıldı, çünkü çekirdek her hamlede tek blok oynatır.
- **Bağsız blok:** Zincir dışına bırakılan blok çıkarılmış sayılır.
- **Engellenen birleşmeler:**
  - Bir bölgenin kabul etmediği blok o bölgeye bağlanamaz.
  - Zincir dışında serbest blok yığını kurulamaz.
  - `maxInstances` aynı bloğun ikinci kez eklenmesini engeller.
- **Kapatılan Blockly özellikleri:** kopyala/yapıştır, çoğalt, yorum, devre dışı bırakma, daraltma ve Blockly'nin kendi geri alma yığını. Geri alma çekirdeğe bağlıdır; `Ctrl+Z` çekirdeğin geri almasını çağırır.

## Çalıştırma

```sh
npm ci
npx playwright install chromium
npm test
```

Testler `test/harness.html` sayfasını başsız Chromium'da açar. Bu sayfada iki bölgeli bir yapılandırma var; ikinci bölge yalnızca bir bloğu kabul eder. Testler sayfayı fare ve klavyeyle kullanır ve bağdaştırıcının bildirimlerini doğrular.
