# Vaka metni — Sipariş onayı

> **Durum:** Tamamlandı, yaklaşık 500 kelime. Oyunda kullanılan kopya `scenarios/order-confirmation.json` dosyasındadır. Bu dosyada yapılan metin değişiklikleri JSON'a da işlenmelidir. Her kuralın `condition` alanı metinden kelimesi kelimesine alıntıdır; doğrulama bunu denetler.

## Yazar notları

Bu bölüm birinci bölümün aynası olarak yazıldı. Orada yasak olan iki bileşen burada doğru seçimdir; yeter ki doğru yere konsun:

- **Message Queue:** "Biletlerim" sayfasında kullanıcı yanıtı o anda bekliyordu. Burada e-postayı ve faturayı kimse o saniyede beklemiyor.
- **Retry:** Orada ağ geçidindeki yeniden deneme zorlanan servisin yükünü katlıyordu. Burada kuyruğun arkasında güvenlidir, ödeme çağrısında ise çift tahsilata yol açar.

Oyuncu kuralı göremez; kararı yalnızca metinden çıkarabilmelidir. Kuyruğun önünün ve arkasının ne anlama geldiğini Deniz'in paragrafı anlatır.

| Kural | Metindeki dayanak |
|---|---|
| K1 Charge Payment | Kullanıcı ödeme sonucunu sayfadan ayrılmadan görmeli (Mert). |
| K2 Message Queue | Deniz'in önerisi: beklenmesi gerekmeyen işler kuyruğun arkasına. |
| K3 Send Confirmation Email | Her siparişten sonra onay e-postası gönderiliyor. |
| K4 Generate Invoice | Muhasebe her sipariş için PDF fatura istiyor. |
| K5 Retry | E-posta sağlayıcısının geçici hataları; e-posta almayan yüzde iki; fatura servisinin bakım kesintileri. |
| K6 Tahsilat → Kuyruk | Tahsilat yanıt dönmeden tamamlanmalı; kuyruktan sonraki adımlar yanıt döndükten sonra çalışır; reddedilen kartla hemen yeniden deneme. |
| K7 Kuyruk → E-posta | E-posta sekiz saniye sürebiliyor; kullanıcılar onu dakikalar sonra açıyor; çarkı uzun izleyenlerin üçte biri vazgeçiyor. |
| K8 Kuyruk → Fatura | Fatura üç saniye ekliyor; hesap sayfasından istendiğinde indiriliyor. |
| K9 Kuyruk → Retry | Elif: ödeme çağrısı asla otomatik tekrarlanmayacak; kırk iki çift tahsilat; kuyruğun arkasında tekrar güvenli. |
| Yasak: Shared Response Cache | Sipariş yanıtı kişiye özel: kart, koltuk, tutar (Mert). |

Kişi ve mekân adları kurgusaldır. Mert ve Deniz birinci bölümde de geçer; Elif bu bölümde katılır.

---

# Sipariş onayı

Kuzey Sahnesi'nin bilet satışı artık açılış trafiğini kaldırıyor, ama satın alma adımı yeni bir sorun çıkardı. Kullanıcı "Satın al" düğmesine bastığında ağ geçidi isteği sipariş akışına veriyor ve akış bitince kullanıcıya yanıt dönüyor. Bugünkü akışta **kartın tahsil edilmesi**, **onay e-postasının gönderilmesi** ve **faturanın üretilmesi** ==aynı istek içinde, art arda== yapılıyor. Her siparişten sonra kullanıcıya bir onay e-postası gönderiliyor. Muhasebe de her sipariş için bir PDF fatura istiyor.

Geçen haftaki tiyatro satışında bu akış ilk kez yoğun trafik gördü. Kart tahsilatı ortalama bir saniyede bitiyordu; ödeme sağlayıcısı o gece hiç zorlanmadı. Ancak e-posta sağlayıcısı yük altında yavaşladı ve tek bir gönderim sekiz saniyeyi buldu; fatura üretimi de üç saniye ekledi. Kullanıcılar, ödemeleri çoktan alınmış olduğu halde on saniyeden uzun süre dönen bir çark izledi. Bazıları sayfayı kapattı, bazıları düğmeye bir kez daha bastı. Destek ekibine gelen şikâyetlerin çoğu aynı soruyu soruyordu: "Param çekildi mi, siparişim oluştu mu?" Bir kullanıcı, bankasının tahsilat bildirimi telefonuna düştüğünde sitenin hâlâ beklediğini yazmıştı.

Muhasebeden Elif'in tablosu toplantının ilk konusuydu: o akşam kırk iki kullanıcının kartından aynı sipariş için ==iki kez para çekilmişti==. Bunların bir kısmı ikinci tıklamadan geliyordu. Geri kalanı ise ağ geçidinin, zaman aşımına uğrayan tahsilat çağrısını ==kendiliğinden tekrarlamasından==. Ödeme sağlayıcısı sonucu bildirmeden düşerse, paranın çekilip çekilmediği ancak ertesi günkü mutabakatta anlaşılabiliyor. Çift tahsilatların iadesi iki gün sürdü ve her biri ayrı bir şikâyet kaydı açtı. Elif'in isteği netti: "Ödeme çağrısı hiçbir koşulda ==otomatik olarak tekrarlanmayacak==."

Ürün sahibi Mert kullanıcı tarafını anlattı. Ekranındaki tabloya göre çarkı beş saniyeden uzun izleyenlerin üçte biri satın almayı yarıda bırakmıştı. Kullanıcı ödemenin sonucunu sayfadan ayrılmadan görmeli; kartı reddedildiyse hemen başka bir kart deneyebilmeli. Bu yüzden tahsilat, ==yanıt dönmeden önce tamamlanmak zorunda==. Buna karşılık e-postayı ve faturayı ==kimse o saniyede beklemiyor==. Kullanıcıların çoğu onay e-postasını dakikalar sonra açıyor. Fatura ise hesap sayfasından istendiğinde indiriliyor.

Altyapı ekibinden Deniz bir **mesaj kuyruğu** önerdi. Akıştaki adımlar sırayla çalışıyor. Kuyruktan önceki adımlar isteğin içinde, ==kullanıcı beklerken== çalışıyor; kuyruktan sonra gelen adımlar ise ==kullanıcıya yanıt döndükten sonra== arka planda. Kuyruğa giren iş kaybolmuyor; arka plandaki işçiler onu kendi hızlarında alıp tamamlıyor. Yoğun dakikalarda kuyruk uzasa bile satın alma isteği beklemiyor. Deniz'in özeti kısaydı: "Kullanıcının beklemesi gerekmeyen her iş kuyruğun arkasına geçsin."

E-posta sağlayıcısı zaman zaman geçici hatalar da döndürüyor. Geçen hafta gönderimlerin yaklaşık yüzde ikisi ilk denemede başarısız oldu ve bu kullanıcılar onay e-postası hiç almadı. Fatura servisi de bakım sırasında birkaç dakika yanıt vermeyebiliyor. Başarısız e-posta ve fatura işleri ==kuyruğun arkasında yeniden denenmeli==. Orada bir işi tekrarlamak ==güvenli==: aynı e-posta iki kez gitse bile kimsenin kartından iki kez para çekilmiyor.

Toplantının sonunda biri, sipariş yanıtlarını ağ geçidinde **ortak bir önbellekte** tutmayı önerdi; düğmeye ikinci kez basan kullanıcıya önceki yanıt gösterilebilirdi. Mert itiraz etti: yanıt kullanıcının kendi kartını, koltuklarını ve tutarını içeriyor. Ortak bir önbellek bu bilgiyi başka bir kullanıcıya gösterebilir. Sipariş yanıtları ortak bir önbellekte ==tutulmayacak==.

Bir sonraki satışa üç gün var. **Sabit giriş noktası** hazır ve her satın alma isteği oradan geçiyor. Ekip, aynı hataları tekrarlamamak için akışı baştan kuruyor. Eksik olan, giriş noktasından sonra çalışacak sipariş akışı.

**Görev:** Sabit giriş noktasından sonra çalışacak sipariş akışını kur. Her bileşenden en fazla bir örnek kullan.
