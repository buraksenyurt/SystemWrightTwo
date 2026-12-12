# Vaka metni — Ödeme sağlayıcısını değiştirmek

> **Durum:** Tamamlandı, yaklaşık 500 kelime. Oyunda kullanılan kopya `scenarios/payment-dependency-inversion.json` dosyasındadır. Bu dosyada yapılan metin değişiklikleri JSON'a da işlenmelidir. Her kuralın `condition` alanı metinden kelimesi kelimesine alıntıdır; doğrulama bunu denetler.

## Yazar notları

**Konu:** Bağımlılıkların tersine çevrilmesi ilkesi (DIP). Bölümün asıl sorusu arayüzün yeridir: arayüzün sahibi onu kullanan üst seviye modüldür. Öğretici tuzaklar: Deniz'in önerisiyle arayüz altyapıya, sağlayıcı seçimi OrderService'in içine kayabilir; doğrudan SDK çağrısı eski yapının kendisidir.

Kurallar `placed_in` türündedir: blok doğru bölgede olunca sağlanır, başka bir bölgeye konunca bozulur. Bölgelerin içindeki sıra puanı etkilemez.

| Kural | Metindeki dayanak (alıntı) |
|---|---|
| K1 OrderService → Sipariş modülü | Siparişin nasıl oluşturulduğu şirketin kendi iş kuralı ve sipariş modülünde duruyor. |
| K2 PaymentGateway → Sipariş modülü | Ödeme sözleşmesini, onu kullanan taraf tanımlayacak: sipariş modülü neye ihtiyaç duyduğunu kendisi söyleyecek. |
| K3 NovaPay Adapter → Ödeme altyapısı | Bir sağlayıcıya özgü her satır ödeme altyapısı modülünde yazılacak. |
| K4 Fake Payment Gateway → Testler | Testler gerçek kartlardan para çekmeyecek; ödeme yalnızca test modülünde taklit edilecek. |
| K5 Dependency Wiring → Uygulama başlangıcı | Hangi sağlayıcının kullanılacağına uygulama başlarken, tek bir yerde karar verilecek. |
| Yasak: Call NovaPay SDK Directly | Sipariş servisi hiçbir sağlayıcının sınıfını kendisi oluşturmayacak ve SDK'sını doğrudan çağırmayacak. |

Kişi, şirket ve ürün adları kurgusaldır.

---

# Ödeme sağlayıcısını değiştirmek

Kuzey Sahnesi beş yıldır ödemeleri NovaPay üzerinden alıyor. Sözleşme mart sonunda bitiyor ve muhasebe daha düşük komisyon isteyen Pusula Ödeme'ye geçmek istiyor. Pusula Ödeme'nin SDK'sı farklı bir hata modeli ve farklı bir iade akışı kullanıyor. Yazılım ekibi geçişin ne kadar süreceğini hesaplamak için kodu açtığında tablo iç açıcı değildi.

Siparişi oluşturan **OrderService** sınıfı, ödeme almak için kendi içinde bir NovaPay istemcisi oluşturuyor ve NovaPay'in **SDK'sını doğrudan çağırıyor**. Aynı çağrılar iade akışında, abonelik yenilemede ve hediye kartlarında da tekrarlanmış; toplam on dört yerde NovaPay'e özgü sınıf adları geçiyor. Kodun geri kalanı da NovaPay'in tutarı kuruş cinsinden beklediğini biliyor. Sağlayıcıyı değiştirmek, siparişin kurallarını yazan sınıfı baştan sona değiştirmek demek. Burcu geçişin en az altı hafta süreceğini ve her ödeme akışının yeniden sınanması gerektiğini hesapladı; sözleşmenin bitmesine yedi hafta vardı.

Testler ayrı bir dertti. OrderService'i sınamanın tek yolu NovaPay'in deneme ortamına gerçekten bağlanmaktı. Testler yavaştı, NovaPay'in deneme ortamı her bakıma girdiğinde kırmızıya dönüyordu ve geçen ay yanlış yapılandırılmış bir test, gerçek bir karttan otuz lira çekti. Ekip bu yüzden test yazmaktan kaçınır olmuştu; OrderService'in son altı aydaki on bir değişikliğinden yalnızca ikisi sınanmıştı.

Mimar Zeynep sorunun adını koydu: **bağımlılık yönü ters**. Siparişin kuralları şirketin en değerli kodu; ödeme sağlayıcısı ise her sözleşmede değişebilecek bir ayrıntı. Bugün bağımlılık oku siparişten sağlayıcıya gidiyor; Zeynep'in istediği, iki tarafın da ortadaki bir sözleşmeye bakması. **Bağımlılıkların tersine çevrilmesi ilkesine** göre üst seviyedeki modül alt seviyedekine bağımlı olmamalı; ==ikisi de bir soyutlamaya bağımlı olmalı==. Siparişin nasıl oluşturulduğu ==şirketin kendi iş kuralı== ve sipariş modülünde duruyor.

Toplantıda asıl tartışma, soyutlamanın yani **PaymentGateway arayüzünün** nereye konacağı üzerine oldu. Altyapı ekibinden Deniz, arayüzü ödeme kodunun yanına, altyapı modülüne koymayı önerdi; ne de olsa ödemeyle ilgiliydi. Zeynep bunun bağımlılığı yine altyapıya doğru çevireceğini söyledi. Ödeme sözleşmesini, ==onu kullanan taraf tanımlayacak==: sipariş modülü neye ihtiyaç duyduğunu kendisi söyleyecek. Arayüz sipariş modülündeyse altyapı sipariş modülüne bağımlı olur ve ok tersine döner.

Sağlayıcıya özgü kodun yeri tartışılmadı bile. Bir sağlayıcıya özgü her satır ==ödeme altyapısı modülünde yazılacak==. **Uyarlayıcı**, PaymentGateway arayüzünü uygular ve sağlayıcının hata kodlarını sipariş modülünün anladığı sonuçlara çevirir. NovaPay için bir uyarlayıcı hemen yazılabilir; Pusula Ödeme'ninki geldiğinde yanına eklenecek.

Testler için Burcu bir **taklit** önerdi. Testler gerçek kartlardan para çekmeyecek; ödeme yalnızca ==test modülünde taklit edilecek==. Burcu'nun hesabına göre testler on dakika yerine birkaç saniyede bitecek. Taklit ödeme, istenirse reddedilen bir kartı ya da zaman aşımını da canlandırabilecek. Ürün koduna karışmaması için yalnızca testlerin derlendiği modülde duracak.

Geriye uyarlayıcıların nerede seçileceği kaldı. Deniz, OrderService'in yapılandırma dosyasını okuyup sağlayıcıyı kendisinin seçmesini önerdi. Zeynep bunun OrderService'e sağlayıcıların adlarını yeniden öğreteceğini söyledi. Hangi sağlayıcının kullanılacağına ==uygulama başlarken, tek bir yerde== karar verilecek. Böylece testlerde taklit, canlı ortamda gerçek uyarlayıcı verilebilecek. Toplantının son kararı da kısaydı: Sipariş servisi hiçbir sağlayıcının sınıfını ==kendisi oluşturmayacak== ve SDK'sını ==doğrudan çağırmayacak==.

Geçiş planı bu yapı üzerine kurulacak: önce NovaPay uyarlayıcısı yazılacak, sonra Pusula Ödeme'ninki eklenecek ve geçiş tek bir satırla yapılacak. **Dört modül** hazır ama henüz boş. Eksik olan, bileşenlerin doğru modüllere yerleştirilmesi.

**Görev:** Bileşenleri ait oldukları modüllere yerleştir. Bir modülün içindeki sıra önemli değil. Her bileşenden en fazla bir örnek kullan.
