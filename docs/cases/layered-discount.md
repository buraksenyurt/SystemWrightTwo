# Vaka metni — Öğrenci indirimi ve katmanlar

> **Durum:** Tamamlandı, yaklaşık 500 kelime. Oyunda kullanılan kopya `scenarios/layered-discount.json` dosyasındadır. Bu dosyada yapılan metin değişiklikleri JSON'a da işlenmelidir. Her kuralın `condition` alanı metinden kelimesi kelimesine alıntıdır; doğrulama bunu denetler.

## Yazar notları

**Konu:** Katmanlı mimari. Oyuncu her sorumluluğu üç katmandan birine yerleştirir. Öğretici tuzaklar: kişi başı bilet sınırı bir biçim denetimine benzediği için sunuma, indirim ise Hakan'ın önerisiyle veri erişimine kayabilir. Denetleyiciden doğrudan SQL, katman atlamanın örneğidir.

Kurallar `placed_in` türündedir: blok doğru bölgede olunca sağlanır, başka bir bölgeye konunca bozulur. Bölgelerin içindeki sıra puanı etkilemez.

| Kural | Metindeki dayanak (alıntı) |
|---|---|
| K1 Read Request → Sunum katmanı | İsteğin gövdesini okumak ve eksik alan ya da yanlış tarih biçimi gibi biçim hatalarını yakalamak sunumun işi. |
| K2 Format Response → Sunum katmanı | Sonucu web sitesinin beklediği JSON biçimine çevirmek de sunumda kalacak, çünkü mobil uygulama başka bir biçim bekliyor. |
| K3 Apply Student Discount → İş katmanı | Öğrenci indirimi hangi kanaldan gelinirse gelinsin aynı oranda uygulanmalı. |
| K4 Check Ticket Limit → İş katmanı | Kişi başı bilet sınırı bir biçim denetimi değil, bir iş kuralı; web sitesinde ve mobil uygulamada aynı olmalı. |
| K5 Load Cart → Veri erişim katmanı | Sepetin hangi tablolardan okunduğunu yalnızca veri erişim katmanı bilecek. |
| K6 Save Order → Veri erişim katmanı | Siparişin kaydedilmesi de aynı katmanın işi; iş katmanı yalnızca "siparişi kaydet" diyecek, kaydın nasıl yapıldığını bilmeyecek. |
| Yasak: Run SQL In Controller | Sunum katmanı veritabanına hiçbir koşulda doğrudan erişmeyecek. |

Kişi, şirket ve ürün adları kurgusaldır.

---

# Öğrenci indirimi ve katmanlar

Kuzey Sahnesi'nin yazılım ekibi bilet sitesinin en eski parçasını elden geçiriyor: sepeti onaylayan uç nokta. Kod yıllar içinde **tek bir denetleyici sınıfında** büyümüş ve dokuz yüz satırı bulmuş. Sınıfa dokunmaya cesaret eden pek kimse kalmamış; son değişikliklerin çoğu kopyalayıp yapıştırarak yapılmış. Aynı sınıf HTTP isteğini okuyor, indirimleri hesaplıyor, veritabanına SQL gönderiyor ve yanıtı hazırlıyor.

Geçen ay öğrenci indirimi kampanyası başladığında sorunlar art arda geldi. Mobil uygulama ekibi indirim kuralını kendi koduna kopyalamıştı. Bir satırlık bir yanlışlık yüzünden web sitesi yüzde yirmi, mobil uygulama yüzde on beş indirim uyguladı; muhasebe farkı ancak ay sonunda gördü. İki hafta sonra kişi başı bilet sınırı altıdan dörde indirildi. Değişiklik web sitesine yapıldı, mobil uygulamaya yapılmadı ve bir kullanıcı telefonundan on iki bilet aldı. Destek ekibi iki hafta boyunca aynı soruyu yanıtladı: "Arkadaşım telefondan aldı, neden daha ucuza aldı?" Geriye dönük incelemede ortaya çıkan tablo netti: aynı kurallar dört ayrı yerde yazılmıştı ve hiçbiri diğerinden haberdar değildi.

Mimar Zeynep toplantıda **üç katmanlı bir yapı** önerdi: **sunum, iş ve veri erişimi**. Her sorumluluk yalnızca bir katmanda duracak ve her katman ==yalnızca hemen altındaki katmanla konuşacak==. Bir katman alttakinin nasıl çalıştığını bilmez, yalnızca ondan ne istediğini bilir; böylece bir katman değiştiğinde yalnızca hemen üstündeki etkilenir. Web sitesi ve mobil uygulama ayrı sunum katmanlarına sahip olabilir, ama ikisi de aynı iş katmanını çağıracak.

**Sunum katmanı** HTTP'ye özgü işleri yapar. İsteğin gövdesini okumak ve eksik alan ya da yanlış tarih biçimi gibi ==biçim hatalarını yakalamak sunumun işi==. Sonucu web sitesinin beklediği ==JSON biçimine çevirmek de sunumda kalacak==, çünkü mobil uygulama başka bir biçim bekliyor.

Zeynep'in en çok üzerinde durduğu konu iş kurallarıydı: "Bir kural iki yerde yazılırsa er ya da geç iki farklı sonuç verir." **İş katmanı** HTTP'den de veritabanından da habersiz olacak. Bir kural değiştiğinde yalnızca iş katmanı değişecek ve web sitesi ile mobil uygulama yeni kuralı aynı anda kullanmaya başlayacak. Öğrenci indirimi ==hangi kanaldan gelinirse gelinsin aynı oranda== uygulanmalı. Ekipten biri bilet sınırını isteğin biçimiyle birlikte denetlemeyi önerdi, ama Zeynep ayrımı netleştirdi: Kişi başı bilet sınırı ==bir biçim denetimi değil, bir iş kuralı==; web sitesinde ve mobil uygulamada aynı olmalı.

Veritabanı yöneticisi Hakan, indirimi bir **saklı yordamla** doğrudan veritabanında hesaplamayı önerdi; böylece her kanal aynı sonucu alırdı. Zeynep kabul etmedi: veritabanı gelecek yıl başka bir sisteme taşınacak ve iş kuralları o taşımadan etkilenmemeli. Hakan da sonunda ikna oldu: eski saklı yordamlar, her taşımada elden geçirilmesi en zor kod parçalarıydı. Sepetin hangi tablolardan okunduğunu ==yalnızca veri erişim katmanı bilecek==. Siparişin kaydedilmesi de ==aynı katmanın işi==; iş katmanı yalnızca "siparişi kaydet" diyecek, kaydın nasıl yapıldığını bilmeyecek.

Stajyer Can'ın önerisi daha kısa bir yoldu: sepet sayfası yavaş açıldığı için denetleyiciden **doğrudan bir SQL sorgusu** çalıştırmak. Zeynep bunun ==bir katmanı atlamak== olduğunu, eski dokuz yüz satırın da tam böyle kısa yollarla büyüdüğünü hatırlattı. Ölçümler, yavaşlığın asıl nedeninin eksik bir dizin olduğunu gösterdi; Hakan dizini aynı gün ekledi. Sunum katmanı veritabanına ==hiçbir koşulda doğrudan erişmeyecek==.

Ekip yeni yapıyı önce sepeti onaylayan uç noktada deneyecek; deneme başarılı olursa aynı yapı ödeme ve iade uç noktalarına da uygulanacak. Üç katman hazır; eksik olan, sorumlulukların doğru katmanlara dağıtılması.

**Görev:** Her sorumluluğu ait olduğu katmana yerleştir. Bir katmanın içindeki sıra önemli değil. Her bileşenden en fazla bir örnek kullan.
