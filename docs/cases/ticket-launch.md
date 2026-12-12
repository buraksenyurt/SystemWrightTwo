# Vaka metni — Bilet satışında açılış trafiği

> **Durum:** Tamamlandı, yaklaşık 500 kelime. Oyunda kullanılan kopya `scenarios/ticket-launch.json` dosyasındadır. Bu dosyada yapılan metin değişiklikleri JSON'a da işlenmelidir. Her kuralın `condition` alanı metinden kelimesi kelimesine alıntıdır; doğrulama bunu denetler.

## Yazar notları

Metindeki her koşul bir kurala karşılık gelir. Oyuncu kuralı göremez; kararı yalnızca metinden çıkarabilmelidir.

| Kural | Metindeki dayanak |
|---|---|
| K1 IP Rate Limiter | Tek IP'den gelen yoğun trafik; IP başına dakikalık kota. |
| K2 Authentication | "Biletlerim" kişisel bilgi sunuyor; kota içindeki istekler doğrulanmalı. |
| K3 Route to Ticket Service | Bilgiyi bilet servisi üretiyor. |
| K4 Kota → Kimlik | Zincirdeki adımlar sırayla çalışır, reddedilen isteği arkadakiler görmez; kimlik hizmeti darboğazı (bağlantı havuzunun dolması); Selin'in notu; destek ekibinin "istekler kimlik hizmetinde bekliyordu" gözlemi; kotanın, kimlik doğrulanmadan bilinebilen IP'ye göre tutulması. |
| K5 Kimlik → Yönlendirme | Adımların sırayla çalışması; servis isteğin doğrulanmış olduğunu varsayıyor (güvenlik ekibinin hatırlatması); aksi halde başkasının bilgisi açığa çıkabilir. |
| Yasak: Shared Response Cache | Yanıt kişiye özel ve saniyeler içinde değişiyor (Mert). |
| Yasak: Message Queue | Kullanıcı yanıtı o anda görmek istiyor; asenkron işlemeye izin yok. |
| Yasak: Retry | Ağ geçidindeki yeniden denemeler yükü katlıyor (Deniz); kullanıcıların kendisi de sayfayı tekrar tekrar yeniliyor. |

Kişi ve mekân adları kurgusaldır.

---

# Bilet satışında açılış trafiği

Kuzey Sahnesi'nin yaz konserinin biletleri cuma sabahı saat 10.00'da satışa açılacak. Geçen ayki satışta ekip zor bir sabah geçirmişti. Bu kez aynı hataları tekrarlamamak için **ağ geçidindeki istek zincirini** baştan kuruyor.

Geçen satışın ilk dakikalarında trafik, olağan günlerin kırk katına çıkmıştı. Kayıtlar incelendiğinde yükün büyük kısmının küçük bir istemci grubundan geldiği görüldü: bazı botlar ve hatalı yazılmış betikler, **tek bir IP adresinden** saniyede yüzlerce istek gönderiyordu. Ağ geçidi bu isteklerin her biri için önce **kimlik hizmetine** gidip kullanıcının oturum belirtecini doğrulatıyordu. Kimlik hizmeti bu yükü kaldıramadı. Satış açıldıktan üç dakika sonra **bağlantı havuzu** doldu ve yanıt süreleri saniyeleri buldu. Sırada bekleyen gerçek kullanıcılar da giriş yapamaz hale geldi; sistem ancak yirminci dakikada, botların çoğu vazgeçtiğinde toparlandı.

Destek ekibi o sabah yüzlerce şikâyet aldı. Şikâyetlerin neredeyse hepsi aynıydı: kullanıcılar sayfayı yenileyip duruyor, ama "Biletlerim" ekranı ya çok geç açılıyor ya da hiç açılmıyordu. Bir kullanıcı, on dakikada sayfayı otuz kez yenilediğini yazmıştı. Oysa **bilet servisinin** kendisi o dakikalarda rahattı; isteklerin çoğu ona hiç ulaşamadan kimlik hizmetinde bekliyordu.

Kimlik ekibinden Selin'in toplantıya getirdiği not kısaydı: "Kimlik hizmetine ulaşan her istek bize bir maliyet. ==Zaten reddedeceğiniz trafiği bize hiç göndermeyin.=="

Ekip bu nedenle her istemci IP'si için **dakikalık bir kota** tanımladı. Kotanın kullanıcı hesabına göre değil IP'ye göre tutulmasının bir nedeni var: isteğin hangi kullanıcıya ait olduğu ancak kimlik doğrulandıktan sonra bilinebiliyor, IP adresi ise istek ağ geçidine ulaştığı anda belli. Kotayı aşan istekler ağ geçidinde ==hemen reddedilecek== ve kimlik hizmetine ==hiç ulaşmayacak==. Kota içinde kalan isteklerde ise kullanıcının kimliği ==doğrulanmalı==, çünkü bu uç noktanın sunduğu bilgi herkese açık değil.

Söz konusu uç nokta "Biletlerim" sayfasını besliyor. Kullanıcı burada sepetindeki biletleri, ödeme durumunu ve kendisine ayrılan koltukları görüyor. Bu bilgileri bilet servisi üretiyor. Servis, kendisine gelen her isteğin doğrulanmış bir kullanıcıya ait olduğunu varsayıyor ve kimliği ==kendisi yeniden denetlemiyor==. Güvenlik ekibi bu varsayımı her denetimde hatırlatıyor. Doğrulanmamış bir isteğin servise ulaşması, başka birinin hesabına ait bilgilerin açığa çıkması anlamına gelebilir.

Toplantıda yükü azaltmak için üç öneri daha masaya geldi.

İlk öneri, bilet servisinin yanıtlarını ağ geçidinde **ortak bir önbellekte** tutmaktı. Ürün sahibi Mert bu fikre hemen karşı çıktı. Yanıt her kullanıcıya özel ve koltuk ayırma süresi dolduğunda saniyeler içinde değişiyor. Ortak bir önbellek, bir kullanıcıya başka birinin biletlerini ya da birkaç saniye önceki durumu gösterebilir. Bu akışta ortak yanıt önbelleği ==kullanılmayacak==.

İkinci öneri, istekleri bir **kuyruğa** alıp bilet servisinin onları kendi hızında işlemesiydi. Ancak kullanıcı "Biletlerim" sayfasını açtığında yanıtı o anda görmek istiyor. "İsteğiniz alındı, daha sonra tekrar bakın" demek bu sayfa için kabul edilemez. Ekip bu uç noktada ==asenkron işlemeye izin vermiyor==.

Üçüncü öneri, bilet servisine yapılan çağrı başarısız olduğunda ağ geçidinin isteği otomatik olarak **yeniden denemesiydi**. Altyapı ekibinden Deniz, geçen satışın grafiklerini açarak itiraz etti: servis zaten zorlanırken ağ geçidinin yaptığı her yeniden deneme yükü katlamış ve toparlanmayı geciktirmişti. Yeniden deneme kararı istemciye bırakılacak. Ağ geçidi seviyesinde yeniden deneme ==olmayacak==.

Satış sabahına iki gün kaldı. **Sabit giriş noktası** hazır ve gelen her istek oradan geçiyor. Zincirdeki adımlar isteği sırayla işliyor: bir adım isteği reddederse, ==arkasındaki adımlar onu hiç görmüyor==. Eksik olan, giriş noktasından sonra çalışacak istek zinciri.

**Görev:** Sabit giriş noktasından sonra çalışacak istek zincirini kur. Her bileşenden en fazla bir örnek kullan.
