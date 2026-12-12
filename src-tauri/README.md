# src-tauri (Tauri 2)

Arayüzü Windows, macOS ve Linux'ta çalışan bir masaüstü uygulaması olarak paketler. Derlenmiş sayfa (`crates/web/dist`: WebAssembly oyun çekirdeği, Blockly, Blockly'nin imleç ve görselleri, ilk bölüm) çalıştırılabilir dosyanın içine gömülür. Bu yüzden oyun ağ bağlantısı olmadan açılır ve oynanır.

CI, uygulamayı her PR'da Linux, Windows ve macOS'ta derler (macOS zorunlu kontrolün dışındadır). Kurulum paketleri yalnızca bir sürüm etiketi push'landığında `.github/workflows/release.yml` ile üretilir: Windows `.msi` ve `.exe`, macOS `.dmg` (Apple Silicon), Linux `.AppImage` ve `.deb`. Paketler imzasızdır; macOS paketi yalnızca ad-hoc imzalıdır (`signingIdentity: "-"`), böylece Apple Silicon'da açılabilir.

## Gerekenler

- Rust (stable) ve `wasm32-unknown-unknown` hedefi
- [Trunk](https://trunkrs.dev) ve Node.js (Blockly için `crates/web/blockly-adapter` içinde bir kez `npm ci`)
- Tauri CLI: `cargo install tauri-cli --version ^2.13 --locked`
- İşletim sistemine göre WebView:
  - **Windows:** WebView2 (Windows 11'de hazır gelir) ve MSVC derleme araçları.
  - **macOS:** Xcode Command Line Tools (`xcode-select --install`); WebKit sistemle gelir.
  - **Linux (Debian/Ubuntu):** `sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev build-essential`. Diğer dağıtımlar için bkz. [Tauri ön koşulları](https://v2.tauri.app/start/prerequisites/).

## Çalıştırma

Depo kökünden:

```sh
cargo tauri dev     # trunk serve ile canlı yeniden yükleme
cargo tauri build   # trunk build --release, uygulama ve bu sistemin kurulum paketleri
```

`cargo tauri build` sonunda `src-tauri/target/release/` altında tek bir çalıştırılabilir dosya (Windows'ta `system-wright-ii.exe`, macOS ve Linux'ta `system-wright-ii`) ve `bundle/` altında bu sistemin kurulum paketleri oluşur. Yalnızca belirli paketler için: `cargo tauri build --bundles nsis` (Windows), `dmg` (macOS), `appimage,deb` (Linux). Linux'ta WebKitGTK çalışma zamanı kitaplıkları kurulu olmalıdır.

## Notlar

- `src-tauri` kendi Cargo çalışma alanıdır. Ana çalışma alanındaki `cargo build/test/clippy` komutları onu derlemez; derlemesi önce `crates/web/dist` klasörünün oluşmasını gerektirir. CLI olmadan, CI'daki gibi gömülü sayfayla derlemek için: `cargo build --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol`.
- İçerik güvenlik politikası (`tauri.conf.json` içindeki `csp`) yalnızca uygulamanın kendi dosyalarına izin verir. Dışarıya giden bir istek engellenir.
- İkonlar `app-icon.png` dosyasından `cargo tauri icon app-icon.png` ile üretilir.
- Oyuncunun ilerlemesi WebView'ın `localStorage`'ında, `systemwright.save` anahtarında tutulur; WebView bunu uygulamanın veri klasöründe saklar. `cargo tauri dev` (`http://127.0.0.1:8080`) ile derlenmiş uygulamanın kayıtları ayrıdır. Kaydı silmek için uygulamanın veri klasörünü silmek yeterlidir. Kayıt biçimi `crates/game-core/src/save.rs` belgelerinde anlatılır.
