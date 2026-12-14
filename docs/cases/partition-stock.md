# Vaka metni — Ağ bölünmesinde stok tutarlılığı

> **Durum:** Tamamlandı, yaklaşık 500 kelime. Oyunda kullanılan kopya `scenarios/partition-stock.json` dosyasındadır. Bu dosyada yapılan metin değişiklikleri JSON'a da işlenmelidir. Her kuralın `condition` alanı metinden kelimesi kelimesine alıntıdır; doğrulama bunu denetler.

## Yazar notları

**Konu:** Dağıtık sistemler, CAP teoremi. Oyuncu her bileşeni iki veri işleminden birine yerleştirir: stok düşme bölünmede tutarlılığı, yorumlar ve gezinme geçmişi erişilebilirliği seçer. Öğretici tuzaklar: tutarlılık iyi bir şey gibi göründüğü için bölünmede reddetmenin yorumlara da konması; arka plan eşitlemesinin stokta da zararsız sanılması; "son yazan kazanır" kuralının çakışmaları çözen basit bir yol gibi görünmesi; okumaları lider kopyadan yapmanın daha tutarlı görünmesi.

Kurallar `placed_in` türündedir: blok doğru bölgede olunca sağlanır, başka bir bölgeye konunca bozulur. Bölgelerin içindeki sıra puanı etkilemez. Stok kayıtlarının üçüncü kopyası Amsterdam'dadır; bölünmede çoğunluğu yalnızca Amsterdam'la konuşabilen taraf bulur, bu yüzden iki taraf aynı anda satış yapamaz.

| Kural | Metindeki dayanak (alıntı) |
|---|---|
| K1 Quorum Write → Stok düşme | Stok düşme, üç kopyanın en az ikisi onaylamadan tamamlanmayacak. |
| K2 Reject On Partition → Stok düşme | Çoğunluğa ulaşılamadığında sipariş beklemeye alınmayacak, hemen reddedilecek ve müşteriye "şu an tamamlanamıyor" denecek. |
| K3 Local Replica Write → Yorumlar ve gezinme geçmişi | Yorumlar ve gezinme geçmişi her bölgede o bölgenin kendi kopyasına yazılacak ve müşteri beklemeden yanıt alacak. |
| K4 Async Replication → Yorumlar ve gezinme geçmişi | Bu kopyalar arka planda eşitlenecek; bağlantı koptuğunda biriken değişiklikler bağlantı dönünce aktarılacak. |
| Yasak: Last Write Wins | Eşitleme sırasında hiçbir kayıt sessizce silinmeyecek. |
| Yasak: Read From Leader | Okumalar her zaman bölgenin kendi kopyasından yapılacak. |

Stokta arka plan eşitlemesinin yeri olmadığını "Stok kopyaları yazma anında eşitlenecek" cümlesi söyler; K4 bu yüzden yerleşim kuralıdır, yasak değil.

Kişi, şirket ve ürün adları kurgusaldır.

---

# Ağ bölünmesinde stok tutarlılığı

Yelken Market ev eşyası satan bir çevrimiçi mağaza. Site iki veri merkezinde çalışıyor: Türkiye'deki müşterilere İstanbul, Avrupa'dakilere Frankfurt yanıt veriyor. Her merkez verinin kendi **kopyasını** tutuyor ve kopyalar aradaki bağlantı üzerinden sürekli eşitleniyor. Stok kayıtlarının bir kopyası da Amsterdam'daki küçük bir üçüncü merkezde duruyor; şimdiye kadar yalnızca yedek olarak kullanıldı.

Geçen yılki indirim kampanyasında İstanbul ile Frankfurt arasındaki bağlantı on iki dakika koptu. Bu bir **ağ bölünmesiydi**: iki merkez de çalışıyordu, ama birbirinden haber alamıyordu. İkisi de sipariş almayı sürdürdü. Kampanyanın en çok satan ürünü olan kahve makinesinden son kırk adet kalmıştı; bölünme boyunca İstanbul otuz bir, Frankfurt otuz yedi adet sattı. Bağlantı geri geldiğinde depoda olmayan yirmi sekiz makine için sipariş alındığı anlaşıldı. Ekip bu siparişleri iptal edip müşterilere özür e-postası gönderdi; bazı müşteriler bir daha alışveriş yapmadı.

Aynı on iki dakikada ürün yorumları ve "son bakılan ürünler" listesi de iki merkezde ayrı ayrı yazılmaya devam etti. Bağlantı dönünce kopyalar birleşti. İstanbul'da yazılan birkaç yorum Frankfurt'ta birkaç dakika geç göründü; destek ekibine bu konuda tek bir şikâyet gelmedi.

Mimar Defne toplantıyı **CAP teoremiyle** açtı: "Bölünmeyi önleyemeyiz. Bölünme sürerken bir veri ya tutarlı kalır ya erişilebilir; ikisi birden olmaz. Seçimi her veri için ayrı yapacağız."

Stok için seçim kolaydı: çift satış, kampanyanın en pahalı hatasıydı. Stok düşme, üç kopyanın ==en az ikisi onaylamadan== tamamlanmayacak. Bu **çoğunluk onayı** sayesinde bölünmede iki taraf aynı anda satış yapamaz; Amsterdam'la konuşabilen taraf çoğunluğu bulur, diğeri bulamaz. Stok kopyaları ==yazma anında== eşitlenecek; arka planda eşitlenmeyi bekleyen bir stok kaydı olmayacak. Çoğunluğu bulamayan taraf ne yapacak? Defne'nin cevabı netti: Çoğunluğa ulaşılamadığında sipariş beklemeye alınmayacak, ==hemen reddedilecek== ve müşteriye "şu an tamamlanamıyor" denecek. Satış ekibinden Elif itiraz edince Defne ekledi: "Reddedilen sipariş can sıkar, iptal edilen sipariş güven kaybettirir."

Yorumlar ve gezinme geçmişinde öncelik tersine dönüyor. Yorum yazan ya da ürünlere göz atan müşteri bölünme yüzünden hata görmemeli. Yorumlar ve gezinme geçmişi her bölgede o bölgenin ==kendi kopyasına yazılacak== ve müşteri beklemeden yanıt alacak. Bu kopyalar ==arka planda eşitlenecek==; bağlantı koptuğunda biriken değişiklikler bağlantı dönünce aktarılacak. Defne buna **nihai tutarlılık** dedi: kopyalar bir süre farklı olabilir, ama sonunda aynı hale gelir.

Altyapı ekibinden Kerem, eşitlemedeki çakışmalar için **son yazan kazanır** kuralını önerdi: aynı kayıt iki bölgede değiştiyse saati yeni olan tutulur. Defne bir örnekle karşı çıktı: İstanbul ve Frankfurt aynı ürünün stoğunu kırktan otuz dokuza düşürdüyse kural iki satıştan birini yok sayar. Gezinme geçmişinde de bir bölgede bakılan ürünler kaybolur. Eşitleme sırasında hiçbir kayıt ==sessizce silinmeyecek==.

Kerem'in ikinci önerisi her okumayı İstanbul'daki lider kopyadan yapmaktı. Ölçümler Frankfurt'tan İstanbul'a her gidişin otuz milisaniye sürdüğünü gösterdi; bir ürün sayfası ise kırktan fazla okuma yapıyor. Bölünmede Frankfurt'taki müşteriler hiçbir sayfayı açamazdı. Ürün sayfasındaki "stokta var" bilgisi yaklaşık olabilir; kesin karar sipariş anında, stok düşülürken veriliyor. Okumalar ==her zaman bölgenin kendi kopyasından== yapılacak.

Ekip yeni düzeni kampanyadan önce bir tatbikatla deneyecek: bağlantı bilerek kesilecek ve iki merkezin davranışı izlenecek. İki veri işlemi tasarımda hazır; eksik olan, bileşenlerin doğru işleme yerleştirilmesi.

**Görev:** Her bileşeni ait olduğu veri işlemine yerleştir. Bir işlemin içindeki sıra önemli değil. Her bileşenden en fazla bir örnek kullan.
