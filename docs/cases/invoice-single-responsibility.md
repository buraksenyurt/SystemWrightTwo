# Vaka metni — Fatura sınıfını bölmek

> **Durum:** Tamamlandı, yaklaşık 500 kelime. Oyunda kullanılan kopya `scenarios/invoice-single-responsibility.json` dosyasındadır. Bu dosyada yapılan metin değişiklikleri JSON'a da işlenmelidir. Her kuralın `condition` alanı metinden kelimesi kelimesine alıntıdır; doğrulama bunu denetler.

## Yazar notları

**Konu:** Tek sorumluluk ilkesi (SRP). İlke, Robert C. Martin'in yorumuyla "bir sınıfın değişmek için tek bir nedeni olmalı; neden, değişiklik isteyen kişi ya da ekiptir" biçiminde öğretilir. Öğretici tuzaklar: aylık sorgu muhasebeye hizmet ettiği için hesaplama sınıfına kayabilir; e-posta metodu yeni sınıflardan birine taşınmaya hazır görünür.

Kurallar `placed_in` türündedir: blok doğru bölgede olunca sağlanır, başka bir bölgeye konunca bozulur. Bölgelerin içindeki sıra puanı etkilemez.

| Kural | Metindeki dayanak (alıntı) |
|---|---|
| K1 Calculate Subtotal → InvoiceCalculator | Toplamın nasıl hesaplandığına muhasebe karar veriyor. |
| K2 Apply VAT → InvoiceCalculator | KDV oranı değiştiğinde değişiklik isteğini yine muhasebe getiriyor. |
| K3 Render Page Layout → InvoicePdfRenderer | Sayfa düzeni tasarım ekibinin işi; Pınar her yıl yeni bir kurumsal şablon getiriyor. |
| K4 Add Company Logo → InvoicePdfRenderer | Logo da şablonla birlikte değişiyor, geçen yıl iki kez değişti. |
| K5 Save Invoice → InvoiceRepository | Faturaların nerede ve nasıl saklandığına ise veritabanı ekibi karar veriyor. |
| K6 Find Invoices By Month → InvoiceRepository | Aylık rapor için faturaları okuyan sorgu da Hakan'ın ekibinin sorumluluğunda. |
| Yasak: Send Invoice Email | Fatura sınıfları e-posta göndermeyecek; bunun için bildirim servisi zaten var. |

Kişi, şirket ve ürün adları kurgusaldır.

---

# Fatura sınıfını bölmek

Kuzey Sahnesi'nde her bilet satışından sonra bir fatura üretiliyor. Bu işi yıllardır tek bir sınıf yapıyor: **Invoice**. Sınıf tutarı hesaplıyor, PDF sayfasını çiziyor, faturayı veritabanına yazıyor ve geçmiş faturaları arıyor. Kod kısa olduğu sürece kimse bunu sorun etmedi. Bugün sınıf bin iki yüz satır ve son bir yılda kırk üç kez değişti.

Ocak ayında **KDV oranı** değişti. Muhasebeden Elif'in isteğiyle oran güncellendi ve aynı gün tutarı yuvarlayan ortak bir yardımcı metot da düzeltildi. Ertesi sabah tasarım ekibi PDF'lerdeki sütunların kaydığını fark etti: **sayfa düzeni** de aynı yuvarlama metodunu kullanıyormuş. İki hafta sonra veritabanı ekibi fatura tablosuna bir sütun ekledi; bu kez tutar hesabındaki bir sorgu bozuldu ve on iki fatura sıfır liralık çıktı. Her değişiklik, onu istemeyen bir ekibin işini bozuyordu. Her olaydan sonra aynı soru soruldu: "Bu değişikliği kim istedi, kimin işi bozuldu?" Yanıtta her seferinde iki farklı ekip vardı.

Yazılım ekibinden Burcu, sorunun kaynağını tek bir cümleyle anlattı: "Bu sınıfın **değişmek için üç ayrı nedeni** var, çünkü üç ayrı ekip ondan bir şey istiyor." **Tek sorumluluk ilkesine** göre bir sınıfın ==değişmek için yalnızca bir nedeni olmalı==. Buradaki neden, bir kod satırı değil; ==o sınıftan değişiklik isteyen kişi ya da ekip==. Burcu bir örnek de verdi: tutar hesabı ile sayfa düzeni aynı sınıfta durdukça muhasebe ile tasarım ekibi aynı dosyada birbirinin değişikliğini bekliyor. Geçen yıl iki ekibin aynı hafta yaptığı değişiklikler birbirine karışmış, birleştirme bir gün sürmüştü. Ekip, Invoice sınıfını her biri tek bir ekibe hizmet eden **üç sınıfa** bölmeye karar verdi.

Toplamın nasıl hesaplandığına ==muhasebe karar veriyor==. KDV oranı değiştiğinde değişiklik isteğini ==yine muhasebe getiriyor==. Muhasebe yılda birkaç kez yeni bir vergi istisnası da istiyor. Elif, bu işlerin yeni sınıfta yan yana durmasını istedi; bir oran değişikliğinin yalnızca onun ekibinin kodunu değiştirmesi gerekiyor.

Sayfa düzeni ==tasarım ekibinin işi==; Pınar her yıl yeni bir kurumsal şablon getiriyor. Logo da ==şablonla birlikte değişiyor==, geçen yıl iki kez değişti. Tasarım ekibi yazdırılabilir bir sürüm üzerinde de çalışıyor. Pınar'ın tek isteği, yeni bir şablonun tutar hesabına dokunmadan yayına alınabilmesi.

Faturaların nerede ve nasıl saklandığına ise ==veritabanı ekibi karar veriyor==. Hakan'ın ekibi gelecek yıl faturaları ayrı bir arşiv veritabanına taşımayı planlıyor; kayıt ve okuma kodunun tek bir sınıfta toplanması bu taşımayı çok kolaylaştıracak. Toplantıda en çok tartışılan konu **aylık rapor** oldu. Raporu muhasebe kullanıyor, bu yüzden biri aylık faturaları getiren metodu hesaplama sınıfına koymayı önerdi. Hakan itiraz etti: rakamları muhasebe okuyor ama faturaları hangi tablodan, hangi dizinle getireceğini bilen onun ekibi. Aylık rapor için faturaları okuyan sorgu da ==Hakan'ın ekibinin sorumluluğunda==.

Son tartışma e-posta üzerineydi. Eski sınıfta faturayı müşteriye gönderen bir metot da vardı ve bu metodu yeni sınıflardan birine taşımak kolay görünüyordu. Ancak e-posta şablonlarını, gönderim saatlerini ve hata durumlarını **bildirim ekibi** yönetiyor; bu da ==dördüncü bir değişme nedeni== demek. Fatura sınıfları e-posta ==göndermeyecek==; bunun için bildirim servisi zaten var.

Üç yeni sınıf oluşturuldu ama henüz boş; adları, hizmet ettikleri ekiplerin işini anlatıyor. Burcu, her sınıfın başına onu isteyen ekibin adını yazmayı da önerdi. Eksik olan, eski sınıftaki metotların doğru sınıflara dağıtılması.

**Görev:** Eski Invoice sınıfının metotlarını yeni sınıflara dağıt. Bir sınıfın içindeki sıra önemli değil. Her bileşenden en fazla bir örnek kullan.
