# Katkı rehberi

## Dil kuralı

Repo metadata'sı ve kod İngilizce, insanların okuduğu dokümanlar Türkçedir.

| İngilizce | Türkçe |
|---|---|
| Workflow, job ve step adları; workflow yorumları ve log mesajları | Tüm `README.md` dosyaları |
| Ruleset, label, milestone ve dal adları | `PROJECT_OVERVIEW.md` ve diğer proje/tasarım dokümanları |
| Kod tanımlayıcıları, kod yorumları, Rust doc comment'leri, `Cargo.toml` açıklamaları | Issue ve PR şablonları, issue başlıkları ve açıklamaları |
| Commit mesajları, PR başlıkları ve açıklamaları | Bu dosya (`CONTRIBUTING.md`) |
| Config dosyaları (dependabot, toolchain, editorconfig) | Oyuncuya gösterilen içerik: vaka metni, blok açıklamaları, gerekçeler |

Blok **adları** (ör. `IP Rate Limiter`) oyuncu içeriğinde de İngilizce kalır.

## Çalışma akışı

Fazlar ve iş sırası için bkz. [docs/ROADMAP.md](docs/ROADMAP.md).

1. `main` korumalıdır: doğrudan push, force push ve dal silme kapalıdır.
2. İngilizce adlı bir dal aç (ör. `feat/rule-engine`, `fix/score-diff`, `chore/ci`).
3. Pull request aç. Birleştirme yalnızca **squash** ile yapılır; PR başlığı commit başlığı olur.
4. Zorunlu kontrol `ci-ok`'tur: rustfmt, clippy, Linux ve Windows'ta test, wasm32 derlemesi, uçtan uca testler ve Linux ile Windows'ta masaüstü derlemesi geçmelidir. macOS'ta masaüstü derlemesi ve testler her PR'da ayrı bir workflow'da (`macos.yml`) çalışır; runner'lar zaman zaman takıldığı için zorunlu kontrolün parçası değildir. Açık yorum konuşmaları çözülmeden PR birleşmez.

## Rust sürümü

Hem yerelde hem CI'da her zaman en güncel stable Rust kullanılır (`rust-toolchain.toml`, `channel = "stable"`). Eski sürümlerle uyumluluk hedeflenmez. `Cargo.toml`'daki `rust-version`, kodun en son doğrulandığı stable sürümü gösterir; yeni bir stable sürümün özelliği kullanıldığında güncellenir. Yerelde güncellemek için:

```sh
rustup update stable
```

## Yerel kontroller

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p game-core --target wasm32-unknown-unknown
```
