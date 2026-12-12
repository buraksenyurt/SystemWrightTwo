---
title: System Wright II — Proje amacı ve gereksinimleri
description: System Wright II projesinin amacı, hedef kitlesi ve gereksinimlerini açıklayan doküman.
release: 0.1
---
# System Wright II — Proje amacı ve gereksinimleri

## 1. Amaç ve hedef kitle

System Wright II, yazılım geliştiricilerin bir senaryodaki gereksinimleri okuyup bunları çalışan bir sistem tasarımına dönüştürme pratiği yapacağı bir bulmaca oyunudur. Her bölüm yaklaşık 500 kelimelik bir vaka sunar. Oyuncu, bileşen paletinden seçtiği blokları Scratch tarzında birbirine geçirir veya tanımlı bölgelere yerleştirir. Oyun, tamamlanan her anlamlı hamleyi değerlendirir ve sonucunu senaryodan bir gerekçeyle açıklar.

Hedef kitle, temel programlama bilgisine sahip geliştiriciler ve yazılım mimarisi dersi alan öğrencilerdir. Bir bölüm sonunda oyuncunun üç soruyu yanıtlayabilmesi amaçlanır;

- Hangi bileşene ihtiyaç vardı?
- Akışın neresinde çalışmalıydı?
- Bu kararı vakadaki hangi koşul belirledi?

## 2. İlk oynanabilir sürüm

| Alan | İlk sürüm kararı |
|---|---|
| İçerik | Bir Türkçe API Gateway vakası, altı blok türü, bir istek akışı ve bölüm sonu değerlendirmesi. Teknik blok adları İngilizce, açıklamaları Türkçe. |
| Etkileşim | Paletten seçme, yerine oturtma, sıralama, çıkarma ve hamleyi geri alma. Oyuncu senaryo ile tasarım arasında ilerlerken ikisini de ekranda görebilir. |
| Dağıtım | Tauri 2 ile Windows, macOS ve Linux'ta çalışan, çevrimdışı oynanan bir masaüstü uygulaması. Tarayıcıda yayın yapılmaz. |
| Sonraki sürümlere bırakılanlar | Kullanıcı hesabı, çevrimiçi sıralama, mobil arayüz, görsel senaryo yazma aracı ve zaman içinde değişen yük simülasyonu. |

## 3. Oyuncu deneyimi ve işlevsel gereksinimler

| | Gereksinim | Kabul ölçütü |
|---|---|---|
| F01 | Oyuncu vakayı ve görevini çalışma alanından okuyabilmeli. | Metni kaydırmak veya yeniden açmak blok dizilimini ve puanı korur. |
| F02 | Oyuncu paletten bir bileşenin sorumluluğunu öğrenip seçim yapabilmeli. | Her blokta ad ve kısa açıklama bulunur. Palet hem gerekli bileşenleri hem de vakaya uygun görünse bile koşulları karşılamayan seçenekleri içerir. |
| F03 | Bloklar belirlenmiş yuvalara eklenebilmeli, sıralanabilmeli ve çıkarılabilmeli. | Fareyi bırakmak ya da klavyeyle bir ekleme, taşıma veya çıkarmayı onaylamak tek hamle üretir. İptal edilen sürükleme ve çalışma alanını kaydırma puanı korur. |
| F04 | Her hamle için oyuncuya sonuç bildirilmeli. | Etkilenen blok, puan farkı ve gerekçe birlikte görünür. Hamle birden fazla kuralın durumunu değiştirirse her değişim kendi cümlesi ve puanıyla, sırayla gösterilir. Henüz değerlendirilemeyen bir ilişki “bekliyor” olarak gösterilir. |
| F05 | Eşdeğer çözümler kabul edilmeli. | Birbirine göre sırası serbest iki bloğun yer değiştirmesi, ikisi de aynı koşulları sağladığı sürece sonucu korur. |
| F06 | Oyuncu önceki hamleyi geri alabilmeli ve bölümü yeniden başlatabilmeli. | Geri alma önceki dizilimi ve puanı birlikte yükler. Yeniden başlatma boş çalışma alanı ve sıfır puanla yeni deneme açar. |
| F07 | Oyuncu bölümün tamamlanma gerekçesini görebilmeli. | Tüm zorunlu koşullar sağlandığında ve etkin ihlal kalmadığında bölüm tamamlanır. Özet, her kararı ilgili vaka koşuluyla eşler. |
| F08 | Oyuncunun ilerlemesi uygulama kapansa da korunmalı. | Uygulama yeniden açıldığında son oynanan bölüm, o bölümdeki tasarım, puan, geri alma geçmişi ve deneme sayısı geri gelir. Bölümler arasında geçmek denemeyi silmez. Bölüm listesi tamamlanan bölümleri en iyi puanla gösterir. Okunamayan bir kayıt oyunu durdurmaz. |

## 4. Değerlendirme ve puanlama

Her bölüm, geçerli blokları, sayısal sınırlarını, yerleşim bölgelerini ve gerekli sıra ilişkilerini tanımlar. Editör fiziksel olarak uyumsuz birleşmeleri engeller. Öğretici bir yanlış seçim ise yerleştirilebilir olmalıdır ki oyun bu seçimin sonucunu açıklayabilsin.

İlk sürüm için puan, **mevcut tasarımın değerlendirmesidir**. Her zorunlu kural üç durumdan birindedir: karşılandı (+10), bekliyor (0), ihlal edildi (−15). Kuralın değerlendirilebilmesi için gereken bloklardan biri eksikse kural bekler. Bu, bir bileşenin zincirde bulunmasını isteyen varlık kuralları için de geçerlidir: bileşen henüz eklenmemişse kural ihlal edilmiş değil, bekliyor sayılır. Yasak seçim veya fazla blok, kural durumlarından ayrı değerlendirilir: senaryoda tanımlanan her bağımsız ihlal −5 getirir. Aynı hataya aynı kural kapsamında tek ceza uygulanır.

Hamle puanı, yeni ve eski tasarım puanları arasındaki farktır. Dolayısıyla bir sıra kuralını ihlalden doğruya çevirmek +25 getirir. Aynı bloğu çıkarıp yeniden takmak fazladan puan üretmez. Yanlış hamleyle toplam puan sıfırın altına inebilir. Tamamlanmayı kural durumları belirler.

## 5. Örnek bölüm — Bilet satışında açılış trafiği

**Aşağıdaki metin oyuncuya gösterilecek vakanın kısa taslağıdır.** Yayınlanacak yaklaşık 500 kelimelik sürümde olay akışı ve ekip gözlemleri genişletilir. Kural tablosu içerik yazarına aittir.

Bir konserin biletleri saat 10.00'da satışa açılıyor. Önceki satışta bazı istemciler saniyede yüzlerce istek göndermiş, her istek için yapılan kimlik denetimi kimlik hizmetini yavaşlatmıştı. Ekip bu kez istemci IP’sine göre tanımlanan kotayı ağ geçidinde, kimlik hizmetine çağrı yapılmadan önce uygulamak istiyor. Kota içindeki isteklerde kullanıcı kimliği doğrulanmalı. Hesaba özel bilet bilgilerini sunan servise yalnızca doğrulanmış istekler iletilmeli. Servisin yanıtı kişiye özel ve anlık olduğundan bu akışta ortak yanıt önbelleği kullanılamaz. Ekip bu uç noktada asenkron işleme ve ağ geçidi seviyesinde yeniden denemeye de izin vermiyor.

**Görev:** Sabit giriş noktasından sonra çalışacak istek zincirini kur. Her bileşenden en fazla bir örnek kullan.

| Palet | Bölümdeki işlevi |
|---|---|
| IP Rate Limiter | İstemci IP’sine göre kotayı denetler. |
| Authentication | Kullanıcının kimliğini doğrular. |
| Route to Ticket Service | İsteği bilet servisine iletir. |
| Shared Response Cache | Yanıtı ortak önbelleğe alır. |
| Message Queue | İsteği daha sonra işlenmek üzere kuyruğa koyar. |
| Retry | Başarısız çağrıyı ağ geçidinde yeniden dener. |

| Kural | Değerlendirme |
|---|---|
| K1–K3 | İlk üç gerekli bileşenin zincirde bulunması üç ayrı kuraldır. Her biri +10 değerindedir. Bileşen eklenmemişse kural bekler. |
| K4 | IP kotası kimlik doğrulamadan önce denetlenmelidir. İki blok yerleştiğinde sıra değerlendirilir. |
| K5 | Kimlik doğrulama, yönlendirmeden önce çalışmalıdır. İki blok yerleştiğinde sıra değerlendirilir. |
| İhlaller | Son üç palet seçeneğinin zincire eklenen her örneği −5 getirir. İkinci örnek ekleme editörde engellenir. |

**Örnek oyun kaydı**

| Hamle sonrası zincir | Fark | Toplam | Oyuncuya gösterilen açıklama | Bekleyen ilişkiler |
|---|---:|---:|---|---|
| Authentication | +10 | 10 | Hesaba özel bilgilere erişim için kimlik denetimini ekledin. (+10) | K4, K5 |
| Authentication → IP Rate Limiter | −5 | 5 | Kota denetimi eklendi. (+10)<br>Bu sırada kota dışı trafik hâlâ kimlik hizmetini meşgul ediyor. (−15) | — |
| IP Rate Limiter → Authentication | +25 | 30 | Kota dışı istekler artık kimlik hizmetine ulaşmadan eleniyor. (+25) | — |
| IP Rate Limiter → Authentication → Shared Response Cache | −5 | 25 | Bu uç nokta kişiye özel yanıt veriyor. Ortak yanıt önbelleği vaka koşulunu ihlal ediyor. (−5) | — |
| IP Rate Limiter → Authentication | +5 | 30 | Ortak önbelleği kaldırarak ihlali giderdin. (+5) | — |
| IP Rate Limiter → Authentication → Route to Ticket Service | +20 | 50 | Yönlendirmeyi ekledin. (+10)<br>Servise ulaşmadan önce kimlik denetimini sağladın. (+10)<br>**Bölüm tamamlandı.** | — |

Her satır, durumu değişen her kural için bir cümle içerir; parantez içindeki değer o kuralın puan değişimidir. "Bekleyen ilişkiler", hamlenin dokunduğu bloğu içeren ve diğer blok henüz yerleşmediği için değerlendirilemeyen sıra kurallarıdır. "Bölüm tamamlandı" mesajı bir kurala ait değildir; tamamlanma durumundan arayüz üretir.

## 6. Teknik tasarım ve kalite gereksinimleri

| Parça | Sorumluluk |
|---|---|
| Rust - game-core | Senaryo, blok, hamle, kural durumu ve puanın sahibi. Aynı senaryo ve hamleler her hedefte aynı sonucu vermeli. Testler arayüz açmadan çalışabilmeli. |
| Rust - Leptos | Vaka metni, palet açıklamaları, puan ve bölüm özeti. Çekirdek istemci tarafında WebAssembly olarak çalışır. |
| Blockly | Blokları çizme, sürükleme ve birbirine oturtma. Küçük bir JavaScript bağdaştırıcısı, tamamlanan düzenlemeyi çekirdeğin anlayacağı blok kimlikleri, bölgeler ve sıra bilgisine çevirir. |
| Tauri 2 | Arayüzü Windows, macOS ve Linux'ta çalışan masaüstü uygulaması olarak paketleme. Bütün bölümlerin kaynakları uygulamaya gömülür; oyun çevrimdışı oynanır. |
| Senaryo dosyaları | Sürümlü JSON içinde vaka metni, öğrenme hedefi, palet, bölgeler, kurallar ve oyuncuya dönük gerekçeler tutulur. Mevcut kural türleriyle ikinci bir vaka yazmak çekirdekte değişiklik gerektirmemeli. |

**Kullanılabilirlik.** Puan ve kural durumu renk yanında metinle gösterilir. Oyuncu klavyeyle blok seçip ekleyebilmeli, sırasını değiştirebilmeli ve kaldırabilmelidir. Vaka metni ve çalışma alanı bağımsız kaydırılabilmelidir.

**İçerik doğrulama.** Bilinmeyen blok kimliği, çelişen sıra koşulu veya palette bulunmayan zorunlu bileşen bölüm açılmadan önce anlaşılır bir hatayla bildirilir. Her bölüm için en az bir geçerli çözüm ve gerekçesi bilinen bir hatalı çözüm içerik testi olarak saklanır.

## 7. Teslim sırası ve ilk sürümün bitiş kriteri

1. **Kural prototipi.** API Gateway vakasını ve örnek oyun kaydını Rust testlerine aktar. Kural durumları, puan farkları ve geri alma aynı sonuçları üretmeli. Örnek bölümdeki bütün sıra ilişkileri sabit olduğundan F05'i sınamak için sırası serbest iki blok içeren küçük bir test senaryosu ekle.
2. **Oynanabilir bölüm.** Senaryo, altı blok, anlık gerekçe ve bölüm özeti birlikte çalışmalı. Yeni bir oyuncu tek oturumda vakayı okuyup tüm bölümü bitirebilmeli.
3. **Masaüstü uygulaması.** Uygulama Windows, macOS ve Linux'ta derlenir ve bölüm çevrimdışı tamamlanır. Örnek kaydın her adımında çekirdek testleriyle aynı toplam oluşur.
4. **Eğitsel değerlendirme.** Pilot oturum sonunda oyuncudan kota denetimini neden kimlik doğrulamadan önce koyduğunu açıklamasını iste. Yanıtı vakadaki kimlik hizmeti darboğazıyla ilişkilendirebilmesi öğrenme hedefinin gözlenebilir göstergesidir.
