# scenarios

Sürümlü JSON senaryo dosyaları. Her bölüm iki dosyadan oluşur:

| Dosya | İçerik |
|---|---|
| `<ad>.json` | Vaka metni, öğrenme hedefi, görev, palet, bölgeler, kurallar ve oyuncuya dönük gerekçeler. Biçim `crates/game-core/src/scenario.rs` belgelerinde anlatılır. |
| `<ad>.checks.json` | İçerik testleri: en az bir geçerli çözüm ve gerekçesi yazılmış en az bir hatalı çözüm, beklenen puanları ve bozduğu kurallarla. |

## Kural türleri

| Tür | Anlamı |
|---|---|
| `present` | Blok bölgede olmalı. Yokken bekler, hiç bozulmaz. |
| `before` | Bölgede bir blok diğerinden önce gelmeli. İki blok da yerleşene kadar bekler. |
| `placed_in` | Blok yalnızca bu bölgede durmalı. Yokken bekler; başka bir bölgeye konunca bozulur. Katman, sınıf ya da modül soruları için. |
| `forbidden` (yasak) | Blok hiçbir yerde kullanılmamalı; her örneği ayrı bir ihlaldir. |
| `at_most` (yasak) | Bloğun belirtilen sayıdan fazlası ihlaldir. |

## Konu ve zorluk

Bölüm kütüphanesi bölümleri konu başlıkları altında gruplar ve zorluğa göre süzer:

- `topic`: `topics.json` içindeki bir konunun kimliği. Konular dosyadaki sırayla gösterilir; her konunun adı (`title`) ve tek cümlelik açıklaması (`description`) vardır. Yeni bir konu için önce `topics.json`'a ekle.
- `difficulty`: `beginner` (Giriş), `intermediate` (Orta) ya da `advanced` (İleri).

Biçim iki alanı da isteğe bağlı tutar (eksikse bölüm "Diğer" altında, zorluksuz görünür), ama içerik testleri depodaki her senaryoda ikisini de ister.

Bir bölgenin `description` alanı, editörde bölge adının altında görünür (örneğin "Katman"). Boş bırakılırsa "Sabit giriş noktası" yazar.

Her kural, denetlediği vaka koşulunu `condition` alanında vaka metninden **kelimesi kelimesine** alıntılar. Bölüm özeti, oyuncunun her kararını bu alıntıyla eşler (F07). Alıntı metinde birebir geçmeli; satır sonu ve fazladan boşluklar önemsenmez, ama yeniden ifade etmek kabul edilmez.

## Vaka metninde vurgu

Vaka metni iki işaret kullanabilir; oyunda işaretler görünmez:

| İşaret | Görünüm | Ne için |
|---|---|---|
| `**terim**` | Kalın | Vakanın anahtar terimleri: bileşenler, kavramlar, ilkeler. Bir terimi genellikle ilk geçtiği yerde işaretle. |
| `==ipucu==` | Renkli vurgu | Bir karara götüren sözcükler: kısıtlar, yasaklar, sıra ve yer bildiren ifadeler. |

İşaretler iç içe kullanılamaz ve bir paragrafın içinde kapanmalıdır. `condition` alıntıları işaretsiz metinden yapılır: `**ortak bir önbellekte** ==tutulmayacak==` geçen bir cümle, işaretler olmadan alıntılanır. Yazar notlarındaki (`docs/cases/`) kopyalar da aynı işaretleri taşır; GitHub `==` işaretini vurgulu göstermez, düz metin olarak bırakır.

Vurguyu az kullan: her paragrafı renklendirmek, hiçbirini renklendirmemek kadar az yol gösterir. İpucu oyuncuyu metindeki dayanağa yönlendirmeli, cevabı tek başına vermemeli.

Bir senaryo yüklenirken içerik doğrulaması da yapılır. Bölüm açılmadan bildirilen hatalardan bazıları:

- bilinmeyen blok kimliği
- çelişen sıra kuralı
- palette olmayan zorunlu bileşen
- eksik gerekçe cümlesi
- eksik ya da vaka metninde geçmeyen `condition`
- kapanmamış, iç içe ya da boş vurgu işareti

## Sözlük

Kalın yazılan terimlerin açıklamaları `glossary.json` dosyasındadır. Oyunda sözlük sayfasında alfabetik listelenir; vaka metninde sözlükte karşılığı olan bir terime tıklayınca açıklaması terimin altında açılır.

```json
{ "id": "connection-pool", "term": "Bağlantı havuzu", "stems": ["bağlantı havuz"], "definition": "…" }
```

- `term`: sözlükte görünen ad. Gerekirse İngilizce karşılığı parantez içinde yazılır.
- `stems`: kalın terimde bir sözcüğün başında geçmesi gereken kökler. Türkçe ekler terimi değiştirdiği için her yazımı değil, kökü yaz: `bağlantı havuz` hem `bağlantı havuzu` hem `bağlantı havuzunda` ile eşleşir. Ek alınca yumuşayan harfi köke katma: `önbellek` değil `önbelle` (`önbelleğe` de eşleşsin). Büyük/küçük harf ve Türkçe harfler eşleşmede fark etmez.
- `definition`: bir üç cümlelik genel açıklama. Kavramı anlatır, bir bölümün cevabını vermez.

Bir kalın terimle birkaç giriş eşleşirse terimde en önce geçen kök, eşitlikte en uzun kök kazanır. Testler her girişin en az bir vaka metninde geçtiğini, kimliklerin ve köklerin girişler arasında tekrar etmediğini denetler. Sözlükte karşılığı olmayan kalın terimler düz kalın yazı olarak kalır.

## Yeni bölüm eklemek

1. `<ad>.json` ve `<ad>.checks.json` dosyalarını yaz.
2. İkisini `crates/game-core/tests/content.rs` içindeki `SCENARIOS` listesine ekle. Listede olmayan bir senaryo dosyası testleri kırar.
3. Arayüzde görünmesi için `crates/web/src/main.rs` içindeki `CHAPTERS` listesine ekle; sıra, kütüphanedeki numaralandırma sırasıdır. `topic` ve `difficulty` alanlarını doldur.
4. Yeni kalın terimler için gerekirse `glossary.json`'a giriş ekle.
5. `cargo test -p game-core` çalıştır.

## Bölümler

| Dosya | Bölüm |
|---|---|
| `ticket-launch.json` | Bilet satışında açılış trafiği (API Gateway). Yazar notları: `docs/cases/ticket-launch.md`. |
| `order-confirmation.json` | Sipariş onayı (mesaj kuyruğu, güvenli yeniden deneme). Yazar notları: `docs/cases/order-confirmation.md`. |
| `layered-discount.json` | Öğrenci indirimi ve katmanlar (katmanlı mimari). Yazar notları: `docs/cases/layered-discount.md`. |
| `invoice-single-responsibility.json` | Fatura sınıfını bölmek (tek sorumluluk ilkesi). Yazar notları: `docs/cases/invoice-single-responsibility.md`. |
| `payment-dependency-inversion.json` | Ödeme sağlayıcısını değiştirmek (bağımlılıkların tersine çevrilmesi). Yazar notları: `docs/cases/payment-dependency-inversion.md`. |
| `partition-stock.json` | Ağ bölünmesinde stok tutarlılığı (CAP teoremi, çoğunluk onayı, nihai tutarlılık). Yazar notları: `docs/cases/partition-stock.md`. |
