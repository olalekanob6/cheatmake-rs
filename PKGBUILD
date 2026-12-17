# Maintainer: olalekanob6
pkgname=cheatmaker-rs
pkgver=1.0.0
pkgrel=1
pkgdesc="Genera chuletas en PDF A4 ajustando el tamaño de letra por tema"
arch=(x86_64 aarch64)
url="https://github.com/olalekanob6/cheatmaker-rs"
license=(MIT)
depends=(gcc-libs dejavu-fonts)
makedepends=(cargo rust)
source=("$pkgname::git+$url.git#commit=a07ce5198d5a77a77972a825481d83f8a83d6f90")
sha256sums=(SKIP)

build() {
  cd "$pkgname"
  cargo build --release --locked --target-dir target
}

package() {
  cd "$pkgname"
  install -Dm755 target/release/cheatmaker-rs "$pkgdir/usr/bin/cheatmaker-rs"
  install -Dm644 README.md "$pkgdir/usr/share/doc/$pkgname/README.md"
}
