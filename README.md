# System Wright II

Yazılım geliştiricilerin bir vakadaki gereksinimleri okuyup çalışan bir sistem
tasarımına dönüştürme pratiği yaptığı bulmaca oyunu. Amaç, kapsam ve
gereksinimler için bkz. [PROJECT_OVERVIEW.md](PROJECT_OVERVIEW.md).

## İndir ve kur

System Wright II, Windows, macOS ve Linux'ta çalışan bir masaüstü uygulamasıdır. [Son sürümün sayfasından](https://github.com/buraksenyurt/SystemWrightTwo/releases/latest) **Assets** altındaki dosyalardan sistemine uygun olanı indir:

| Sistem | Dosya |
|---|---|
| Windows 10/11 | `System-Wright-II_<sürüm>_x64-setup.exe` (önerilen) ya da `.msi` |
| macOS (Apple Silicon: M1 ve sonrası) | `System-Wright-II_<sürüm>_aarch64.dmg` |
| Linux | `.AppImage` ya da Debian/Ubuntu için `.deb` |

Paketler imzasızdır; bu yüzden ilk açılışta sistem bir uyarı gösterir. Uyarı, uygulamanın kimin tarafından yayımlandığının doğrulanmadığını söyler. Uygulama internete bağlanmaz ve yalnızca kendi dosyalarını kullanır; kaynak kodu bu depodadır.

**Windows**

1. `-setup.exe` dosyasını çalıştır.
2. "Windows bilgisayarınızı korudu" uyarısı çıkarsa **Ek bilgi** → **Yine de çalıştır**'a tıkla.
3. Kurulum bitince System Wright II'yi Başlat menüsünden aç. Windows 10'da WebView2 yüklü değilse kurulum onu internetten indirir.

**macOS**

1. `.dmg` dosyasını aç ve System Wright II'yi **Uygulamalar** klasörüne sürükle.
2. İlk açılışta "açılamıyor" uyarısı çıkarsa uyarıyı kapat, **Sistem Ayarları** → **Gizlilik ve Güvenlik**'e git ve System Wright II satırında **Yine de Aç**'a tıkla.
3. "Hasarlı" uyarısı çıkarsa Terminal'de bir kez şunu çalıştır, sonra uygulamayı yeniden aç:

   ```sh
   xattr -dr com.apple.quarantine "/Applications/System Wright II.app"
   ```

Intel işlemcili Mac'ler için şimdilik paket yok; kaynaktan derlenebilir (bkz. [src-tauri/README.md](src-tauri/README.md)).

**Linux**

- `.deb` (Debian, Ubuntu ve türevleri): `sudo apt install ./System-Wright-II_<sürüm>_amd64.deb`, sonra uygulama menüsünden ya da `system-wright-ii` komutuyla aç.
- `.AppImage` (diğer dağıtımlar): dosyayı çalıştırılabilir yap ve aç: `chmod +x System-Wright-II_<sürüm>_amd64.AppImage && ./System-Wright-II_<sürüm>_amd64.AppImage`. "FUSE" hatası alırsan `libfuse2` paketini kur (Ubuntu: `sudo apt install libfuse2`).

**Güncelleme ve kaldırma:** Yeni sürümü indirip aynı şekilde kur; ilerlemen ve ayarların bilgisayarında kalır. Kaldırmak için Windows'ta **Ayarlar** → **Uygulamalar**'ı kullan, macOS'ta uygulamayı Çöp Sepeti'ne taşı, Linux'ta paketi paket yöneticisiyle kaldır ya da AppImage dosyasını sil.

## Depo yapısı

| Klasör | İçerik |
|---|---|
| `crates/game-core` | Rust oyun çekirdeği: senaryo, hamle, kural durumu, puan. |
| `crates/web` | Leptos arayüzü; Trunk ile derlenir, çekirdek aynı wasm modülünde çalışır. Masaüstü uygulamasının içinde açılır. |
| `crates/web/blockly-adapter` | Blockly editörü ve tamamlanan düzenlemeyi çekirdeğe bildiren JS bağdaştırıcısı. |
| `src-tauri` | Tauri 2 masaüstü uygulaması; Windows, macOS ve Linux'ta çevrimdışı oynanır (bkz. `src-tauri/README.md`). |
| `scenarios` | Sürümlü JSON senaryo dosyaları. |
| `spikes` | Kısa süreli denemeler (ürün kodu değil); her birinin README'sinde bulgular. |

## Geliştirme

System Wright II bir masaüstü uygulamasıdır. Gerekenler ve işletim sistemine göre kurulum için bkz. [src-tauri/README.md](src-tauri/README.md). Depo kökünden:

```sh
cargo tauri dev         # arayüzü trunk serve ile canlı yeniden yükleyerek açar
cargo tauri build       # gömülü sayfayla release derlemesi
```

Arayüz [Trunk](https://trunkrs.dev) (`cargo install trunk`) ile derlenir ve Node.js gerektirir. Blockly, `crates/web/blockly-adapter` içinden npm ile kurulur. Arayüz testleri başsız Chromium'da çalışır:

```sh
cd crates/web/blockly-adapter
npm ci                  # Blockly'yi kurar; trunk derlemeden önce bir kez
npx playwright install chromium
npm test                # bağdaştırıcı testleri (başsız Chromium)

cd ..
trunk build --release   # crates/web/dist

cd e2e                  # uçtan uca testler; önce trunk build --release
npm ci
npm test                # örnek oyun kaydını fare ve klavyeyle oynar
```

Kontroller:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p game-core --target wasm32-unknown-unknown
# wasmtime kuruluysa testleri wasm32 üzerinde de çalıştırır:
CARGO_TARGET_WASM32_WASIP1_RUNNER=wasmtime cargo test -p game-core --target wasm32-wasip1
```

## Sürüm yayınlama

`src-tauri/Cargo.toml` ve kök `Cargo.toml` içindeki sürümü artır, PR ile birleştir, sonra `main` üzerinde aynı sürümle bir etiket push'la:

```sh
git tag v1.0.1
git push origin v1.0.1
```

`.github/workflows/release.yml` üç sistem için paketleri üretir ve taslak bir GitHub Release'e ekler. Taslağı GitHub'da gözden geçirip yayımla: **Releases** sayfasında taslağın kalem simgesine (Edit) tıkla, sayfanın altındaki **Publish release**'e bas. Etiket sürümle uyuşmazsa workflow durur.

## Lisans

[MIT](LICENSE).

`main` dalına doğrudan push kapalıdır; değişiklikler pull request ile ve CI
geçtikten sonra birleştirilir. Dil kuralı ve katkı akışı için bkz.
[CONTRIBUTING.md](CONTRIBUTING.md).
