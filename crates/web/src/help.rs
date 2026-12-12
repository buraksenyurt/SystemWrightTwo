//! "Nasıl oynanır": how a chapter is played, scored and solved.
//! Points come from the core's constants, so the page cannot drift from
//! the rules.

use game_core::{PENDING_POINTS, RESTRICTION_POINTS, SATISFIED_POINTS, VIOLATED_POINTS};
use leptos::prelude::*;

use game_core::RequirementCategory;

use crate::feedback::signed;
use crate::focus_on_load;
use crate::game::category_label;
use crate::workspace::ShortcutList;

#[component]
pub fn Help() -> impl IntoView {
    let heading = NodeRef::new();
    focus_on_load(heading);
    let points: [(&str, &str, i32); 4] = [
        (
            "Sağlandı",
            "Vakadaki bir koşulu karşılayan yerleşim ya da sıra.",
            SATISFIED_POINTS,
        ),
        (
            "Bekliyor",
            "Henüz değerlendirilemeyen ilişki; örneğin sıranın diğer bloğu yok.",
            PENDING_POINTS,
        ),
        (
            "Bozuldu",
            "Yanlış sıra ya da yanlış bölge: koşul açıkça çiğneniyor.",
            VIOLATED_POINTS,
        ),
        (
            "İhlal",
            "Vakanın yasakladığı bir bloğun her örneği.",
            RESTRICTION_POINTS,
        ),
    ];

    view! {
        <main class="page help prose" data-testid="help">
            <h1 node_ref=heading tabindex="-1">"Nasıl oynanır"</h1>
            <p>
                "Her bölüm bir vaka anlatır. Vakadaki koşulları bulup onları karşılayan "
                "bir tasarım kurarsın. Kurallar sana gösterilmez; kararını yalnızca metinden çıkarırsın."
            </p>

            <h2>"Bir bölüm adım adım"</h2>
            <ol>
                <li>
                    <strong>"Vakayı oku. "</strong>
                    "Kalın yazılar anahtar terimlerdir. Renkli vurgular, bir karara götüren ipuçlarıdır."
                </li>
                <li>
                    <strong>"Paletten bir blok seç. "</strong>
                    "Her bloğun adı ve kısa bir açıklaması var. Bazı bloklar vakaya uygun görünür "
                    "ama koşullarından birini çiğner."
                </li>
                <li>
                    <strong>"Bloğu yerine bırak. "</strong>
                    "İstek zincirinde bloklar yukarıdan aşağıya sırayla çalışır: bir adım isteği "
                    "reddederse arkasındakiler onu görmez. Katman, sınıf ya da modül bölgelerinde "
                    "sıra önemli değildir; önemli olan bloğun hangi bölgede durduğudur."
                </li>
                <li>
                    <strong>"Geri bildirimi oku. "</strong>
                    "Her hamleden sonra puan farkını ve hangi koşulun neden değiştiğini görürsün."
                </li>
            </ol>

            <h2>"Koşullar ve bloklar"</h2>
            <p>"Vakadaki koşullar üç türdür; başlıktaki sayaç onları türlerine göre sayar:"</p>
            <dl class="condition-kinds" data-testid="condition-kinds">
                <dt>{category_label(RequirementCategory::Component)}</dt>
                <dd>"Bir blok tasarımda olmalı."</dd>
                <dt>{category_label(RequirementCategory::Order)}</dt>
                <dd>
                    "İki blok belli bir sırada olmalı. Sıra koşulu yeni bir blok istemez; "
                    "zaten yerleştirdiğin blokların sırasıyla sağlanır."
                </dd>
                <dt>{category_label(RequirementCategory::Placement)}</dt>
                <dd>"Bir blok yalnızca doğru bölgede (katman, sınıf, modül) durmalı."</dd>
            </dl>
            <p>
                "Bu yüzden koşul sayısı blok sayısına eşit olmak zorunda değildir: bir blok birden "
                "çok koşulu sağlayabilir. Paletteki her bloğu kullanman da gerekmez; bazı bloklar "
                "vakanın yasakladığı tuzaklardır ve her biri ihlal sayılır."
            </p>

            <h2>"Puanlama"</h2>
            <p>"Tasarımın puanı, her koşulun ve yasağın o anki durumunun toplamıdır:"</p>
            <table class="points-table" data-testid="points-table">
                <thead>
                    <tr>
                        <th scope="col">"Durum"</th>
                        <th scope="col">"Anlamı"</th>
                        <th scope="col">"Puan"</th>
                    </tr>
                </thead>
                <tbody>
                    {points
                        .into_iter()
                        .map(|(state, meaning, value)| {
                            view! {
                                <tr>
                                    <th scope="row">{state}</th>
                                    <td>{meaning}</td>
                                    <td class="points">{signed(value)}</td>
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
            <p>
                "Bir hamlenin puanı, tasarımın hamleden sonraki ve önceki puanı arasındaki farktır. "
                "En yüksek puan, koşul sayısının "
                {SATISFIED_POINTS}
                " katıdır; başlıkta "
                <q>"Puan: 30 / 50"</q>
                " gibi görünür."
            </p>

            <h2>"Vaka ne zaman çözülür?"</h2>
            <p>
                "Bütün koşullar sağlandığında ve hiçbir ihlal kalmadığında. O anda başlıkta "
                <q>"✓ Vaka çözüldü"</q>
                " yazar, puan en yüksek puana eşittir ve geri bildirim panelinde her kararını "
                "vakadaki koşulla eşleyen bir özet açılır. Çözüldükten sonra yapılan bir hamle "
                "çözümü bozarsa durum hemen geri döner; ama bölüm, kütüphanede tamamlanmış ve en iyi "
                "puanıyla kalır."
            </p>
            <p>
                "Oynarken başlıktaki "
                <q>"Bileşen 3/5 · Sıra 2/4 · 1 ihlal"</q>
                " gibi bir yazı, her türden kaç koşulu sağladığını ve ne kadar yolun kaldığını gösterir."
            </p>

            <h2>"Geri alma, yeniden başlatma ve kayıt"</h2>
            <ul>
                <li>
                    <strong>"Geri al"</strong>
                    " (Ctrl+Z) son hamleden önceki tasarımı ve puanı birlikte geri getirir."
                </li>
                <li>
                    <strong>"Yeniden başlat"</strong>
                    " boş bir tasarımla yeni bir deneme açar."
                </li>
                <li>
                    "Başlıktaki "
                    <strong>"Süre"</strong>
                    " bu denemede ne kadar çalıştığını gösterir. Vaka çözülünce durur ve özette "
                    "yazar; geri alma onu etkilemez, yeniden başlatma sıfırlar. Başka bir ekrana "
                    "geçince durur, döndüğünde kaldığı yerden devam eder. Robot çözdüğünde süre "
                    "geçerli sayılmaz. Ayarlar'dan gizleyebilirsin."
                </li>
                <li>
                    "İlerlemen bu bilgisayarda kendiliğinden kaydedilir. Başka bir bölüme geçmek ya da "
                    "uygulamayı kapatmak hiçbir hamleyi silmez; "
                    <strong>"Devam et"</strong>
                    " seni kaldığın yere götürür."
                </li>
            </ul>

            <h2>"Takıldığında: robot"</h2>
            <p data-testid="help-robot">
                "Bir vakayı çözemezsen Tasarım alanındaki "
                <strong>"Robota çözdür"</strong>
                " butonuna bas. Robot senin tasarımından başlar: doğru sıradaki bloklara dokunmaz, "
                "yasak ve gereksiz blokları çıkarır, eksikleri ekler ve yeri yanlış olanları taşır. "
                "Bloklar tek tek, izleyebileceğin bir hızda yerine kayar; geri bildirim panelinde her "
                "hamlenin gerekçesi görünür. Robotun çözdüğü deneme tamamlanmış sayılmaz ve en iyi puana "
                "yazılmaz. Kendin çözmek için "
                <strong>"Yeniden başlat"</strong>
                "."
            </p>

            <h2>"Klavye kısayolları"</h2>
            <p>
                "Bütün hamleler klavyeyle de yapılabilir. Aynı liste, tasarım alanındaki "
                <q>"Klavye kısayolları"</q>
                " kutusunda da var."
            </p>
            <ShortcutList />
        </main>
    }
}
