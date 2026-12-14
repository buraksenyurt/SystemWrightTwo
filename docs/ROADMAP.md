# Yol haritası

Projenin amacı ve gereksinimleri [PROJECT_OVERVIEW.md](../PROJECT_OVERVIEW.md) dosyasındadır. Bu dosya neyin hazır olduğunu, açık işleri ve alınan kararları tutar. İşler GitHub issue'ları ve etiketlerle izlenir.

## v1.1.0'da neler var

**İçerik (`scenarios`)**

- Dördüncü konu: dağıtık sistemler. İlk bölümü "Ağ bölünmesinde stok tutarlılığı" (orta zorluk), CAP teoremini ağ bölünmesi örneğiyle anlatır. Oyuncu, stok düşme işlemi için tutarlılığı seçer (çoğunluk onayıyla yazma, bölünmede isteği reddetme). Yorumlar ve gezinme geçmişi içinse erişilebilirliği seçer (yerel kopyaya yazma, asenkron çoğaltma). Böylece kütüphanede dört konuda altı bölüm olur.
- Sözlüğe altı yeni terim: kopya (replica), ağ bölünmesi, CAP teoremi, çoğunluk onayı (quorum), nihai tutarlılık ve son yazan kazanır.

**Arayüz (`crates/web`)**

- Bölüm ekranında süre sayacı. Puanı etkilemez. Bölüm ekrandayken, vaka çözülmemişken ve robot oynamamışken sayar. Geri alma süreyi korur, yeniden başlatma sıfırlar. Bölüm özetinde süre gösterilir; robotun çözdüğü denemelerde süre sayılmaz. Sayaç Ayarlar'dan gizlenebilir.

## v1.0.0'da neler var

**Oyun çekirdeği (`crates/game-core`)**

- Blok, palet, bölge, tasarım ve hamle modeli. Editör geçersiz hamleleri engeller; çekirdek de bunları ayrıca reddeder.
- Üç koşul türü (bileşen, sıra, yerleşim) ve yasaklar. Puan, tasarımın o anki değeridir; bir hamlenin puanı, hamleden önceki ve sonraki puan arasındaki farktır.
- Geri alma ve yeniden başlatma, her hamle için gerekçe cümleleri, bölüm özeti.
- Sürümlü senaryo biçimi ve içerik doğrulaması. Örnek oyun kaydı ve eşdeğer çözümler testlerle doğrulanır; çekirdek Linux, Windows, macOS ve wasm32'de aynı sonucu verir.
- Kurallardan çözüm hesaplayan robot.

**İçerik (`scenarios`)**

- Üç konuda beş bölüm: trafik yönetimi, asenkron iş akışları ve yazılım tasarımı ilkeleri. Vaka metinleri yaklaşık 500 kelimedir; anahtar terimler kalın, ipuçları renkli vurgulanır.
- Kalın terimlerin açıklandığı sözlük.

**Arayüz (`crates/web`) ve masaüstü (`src-tauri`)**

- Blockly editörü; her işlem klavyeyle de yapılabilir.
- Geri bildirim paneli, başlıkta puan, koşul sayacı (türüne göre) ve çözüm durumu.
- Ana ekran ve üst çubuk; konuya göre gruplanan, aranabilen ve durum ile zorluğa göre süzülebilen bölüm kütüphanesi.
- Nasıl oynanır, Hakkında, İlerleme, Ayarlar (tema, vaka metni boyutu, ipuçları, ilerlemeyi sıfırlama) ve Sözlük sayfaları.
- Takılan oyuncu için vakayı tasarımından başlayarak çözen robot.
- Windows, macOS ve Linux'ta çevrimdışı çalışan Tauri 2 uygulaması; ilerleme ve ayarlar bilgisayarda saklanır.
- Sürüm etiketiyle üç sistem için kurulum paketi üreten yayın workflow'u.

## Açık işler

Aşağıdaki işler `parked` etiketiyle bekletiliyor; yeni oyunculara ve pilot oturumlarına bağlıdırlar.

- Yeni oyuncu testi
- Masaüstü doğrulaması: kurulum paketlerinin üç sistemde elle denenmesi
- Pilot oturum protokolü ve gözlem formu
- Pilot bulgularına göre iyileştirme

Pilotun başarı ölçütü: oyuncu, kota denetimini kimlik doğrulamadan önce koyma kararını kimlik hizmetindeki darboğazla açıklayabiliyor.

## Alınan kararlar

| Tarih | Karar |
|---|---|
| 2026-12-11 | Bir hamle birden fazla kuralın durumunu değiştirirse, her değişim kendi cümlesiyle ve sırayla gösterilir. |
| 2026-12-11 | Editör geçersiz hamleleri engeller; çekirdek de bunları ayrıca reddeder. Testler ve masaüstü sürümü editöre güvenmek zorunda kalmaz. |
| 2026-12-11 | Editör Blockly 13.5 ve çekirdeğindeki klavye navigasyonuyla yazılır; ayrı eklenti kullanılmaz. Geri alma çekirdeğe yönlendirilir. Bulgular: `spikes/blockly-keyboard/README.md`. |
| 2026-12-12 | Oyun yalnızca masaüstü uygulamasıdır ve Windows, macOS ve Linux'ta çalışmalıdır; tarayıcıda yayın hedef dışıdır. Arayüz Leptos/Trunk ile derlenir, uçtan uca testler başsız Chromium'da çalışır. İlerleme WebView'ın `localStorage`'ında saklanır. |
| 2026-12-12 | Windows ve Linux masaüstü derlemesi zorunlu `ci-ok` kontrolünün parçasıdır. macOS testleri ve derlemesi `macos.yml` içinde her PR'da çalışır ama zorunlu değildir, çünkü barındırılan macOS runner'ları zaman zaman takılır. |
| 2026-12-12 | Yazılım tasarımı ilkeleri de bölüm olarak öğretilir. "Bu sorumluluk nerede durmalı?" soruları için `placed_in` kuralı vardır: yanlış bölgeye konan blok kuralı bozar ve açıklanır. Bölgeler isteğe bağlı bir açıklama (Katman, Sınıf, Modül) gösterir. |
| 2026-12-12 | Gezinme uygulamanın içinde yapılır: ana ekran ve her ekranda görünen bir üst çubuk. Bölümler konu (`topics.json`) ve zorluk alanlarıyla kütüphanede gruplanır; arama Türkçe harfleri ve büyük/küçük harfi önemsemez. |
| 2026-12-12 | Başlıktaki sayaç koşulları türüne göre sayar (bileşen, sıra, yerleşim), çünkü bir blok birden çok koşulu sağlayabilir ve sıra koşulları yeni blok istemez. |
| 2026-12-12 | Takılan oyuncu için bir robot vardır. Çözümü kayıtlı bir cevaptan değil kurallardan hesaplar ve oyuncunun tasarımından başlar: doğru sıradaki bloklara dokunmaz, gerisini tek tek ve görünür hızda taşır. Robotun çözdüğü deneme tamamlanmış sayılmaz ve en iyi puana yazılmaz; yeniden başlatmak bu işareti kaldırır. |
| 2026-12-12 | Bölüm ekranında ileri sayan bir süre sayacı vardır. Yalnızca arayüzdedir ve puanı etkilemez. Bölüm ekrandayken, vaka çözülmemişken ve robot oynamamışken sayar; geri alma süreyi korur, yeniden başlatma sıfırlar, başka bir ekrana geçmek durdurur. Süre, kayıttan ayrı olarak `systemwright.timers` anahtarında bölüm ve deneme numarasıyla saklanır. Ayarlar'dan gizlenebilir; gizliyken de sayar. |
| 2026-12-12 | Proje, temiz bir geçmişle `SystemWrightTwo` adlı herkese açık depoda ve **System Wright II** adıyla sürer. Lisans MIT'dir. Bir `v*` etiketi Windows, macOS (Apple Silicon) ve Linux paketlerini taslak bir GitHub Release'e ekler; yayımlamak sahibine kalır. Paketler imzasızdır; ilk açılış uyarıları README'de anlatılır. İlk sürüm `v1.0.0`'dır. |
| 2026-12-13 | Dağıtık sistemler dördüncü konudur (`distributed`). İlk bölümü, CAP teoremini ağ bölünmesindeki stok ile yorum ve gezinme verileri üzerinden öğretir ve mevcut `placed_in` kuralıyla kurulur; bloklar senaryonun paletinde tanımlandığı için çekirdek değişmez. |
