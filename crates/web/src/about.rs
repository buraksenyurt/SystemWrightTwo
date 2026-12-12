//! "Hakkında": what System Wright II is for and who it is for.

use leptos::prelude::*;

use crate::focus_on_load;

#[component]
pub fn About() -> impl IntoView {
    let heading = NodeRef::new();
    focus_on_load(heading);
    view! {
        <main class="page about prose" data-testid="about">
            <h1 node_ref=heading tabindex="-1">"Hakkında"</h1>
            <p>
                "System Wright II, yazılım geliştiricilerin bir vakadaki gereksinimleri okuyup "
                "çalışan bir sistem tasarımına dönüştürme pratiği yaptığı bir bulmaca oyunudur. "
                "Her bölüm yaklaşık 500 kelimelik bir vaka sunar; bileşenleri birbirine geçirerek "
                "ya da doğru bölgelere yerleştirerek tasarımı kurarsın. Oyun her hamleyi "
                "değerlendirir ve sonucunu vakadan bir gerekçeyle açıklar."
            </p>

            <h2>"Kimin için?"</h2>
            <p>
                "Temel programlama bilgisi olan geliştiriciler ve yazılım mimarisi dersi alan "
                "öğrenciler için."
            </p>

            <h2>"Bir bölümün sonunda"</h2>
            <p>"Şu üç soruyu yanıtlayabilmen amaçlanır:"</p>
            <ul>
                <li>"Hangi bileşene ihtiyaç vardı?"</li>
                <li>"Akışın neresinde çalışmalıydı?"</li>
                <li>"Bu kararı vakadaki hangi koşul belirledi?"</li>
            </ul>

            <h2>"Uygulama"</h2>
            <ul>
                <li>
                    "Windows, macOS ve Linux'ta çalışan bir masaüstü uygulamasıdır; "
                    "internet bağlantısı gerektirmez."
                </li>
                <li>"İlerlemen yalnızca bu bilgisayarda saklanır; hiçbir yere gönderilmez."</li>
                <li>"Vakalardaki kişi, kurum ve mekân adları kurgusaldır."</li>
            </ul>
            <p class="version" data-testid="version">
                "Sürüm " {env!("CARGO_PKG_VERSION")}
            </p>
        </main>
    }
}
