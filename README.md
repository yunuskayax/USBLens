<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" width="110" alt="UsbLens logo" />
</p>

<h1 align="center">UsbLens</h1>

<p align="center">
  USBDeview'den ilham alan, modern arayüzlü, açık kaynak <b>Windows USB cihaz görüntüleyici</b>.<br/>
  <i>A modern, open-source USB device viewer for Windows, inspired by NirSoft USBDeview.</i>
</p>

<p align="center">
  <a href="https://github.com/yunuskayax/USBLens/releases/latest"><img alt="Sürüm" src="https://img.shields.io/github/v/release/yunuskayax/USBLens?include_prereleases&label=s%C3%BCr%C3%BCm&color=5b7cfa"></a>
  <a href="https://github.com/yunuskayax/USBLens/actions/workflows/build.yml"><img alt="Derleme" src="https://img.shields.io/github/actions/workflow/status/yunuskayax/USBLens/build.yml?branch=main&label=derleme"></a>
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6">
  <a href="LICENSE"><img alt="Lisans" src="https://img.shields.io/badge/lisans-MIT-green"></a>
</p>

<p align="center">
  <a href="https://github.com/yunuskayax/USBLens/releases/latest"><b>⬇ İndir</b></a> ·
  <a href="#özellikler">Özellikler</a> ·
  <a href="#ekran-görüntüleri">Ekran görüntüleri</a> ·
  <a href="#geliştirme">Geliştirme</a> ·
  <a href="https://usblens.com"><b>usblens.com</b></a>
</p>

<p align="center">
  <img src="docs/screenshots/main-dark.png" alt="UsbLens ana ekran" width="900" />
</p>

Bilgisayara şu an bağlı olan ve **geçmişte bağlanmış** tüm USB cihazlarını tarihleri, seri numaraları
ve sürücü harfleriyle listeler. Canlı takılma bildirimi verir ve adli bilişim için raporlanabilir çıktı üretir.

## Özellikler

- **Liste, arama, filtre:** Bağlı / geçmiş / devre dışı, cihaz türü (depolama, telefon, HID, kamera…), anlık arama (ad, seri no, `VID:PID`, sürücü harfi). Sütunlara tıklayarak sıralama.
- **Tarihler:** İlk kurulum, son takılma, son çıkarılma (Windows PnP özelliklerinden).
- **Zaman çizelgesi:** Hangi gün hangi cihazın takıldığını / çıkarıldığını gün gün gösterir.
- **Cihaz işlemleri:** Etkinleştir / devre dışı bırak, güvenli çıkar, kaldır (geçmiş kayıtlar dahil).
- **Canlı bildirim:** USB takılınca / çıkarılınca uygulama içi uyarı, Windows bildirimi ve sesli uyarı (kısa ton veya cihaz adını sesli okuma).
- **Dışa aktarma:** HTML rapor (yazdır → PDF), CSV (Excel uyumlu, Türkçe karakterli) ve JSON. Rapora bilgisayar adı, kullanıcı, zaman damgası ve **SHA-256** özeti eklenir.
- **Kopyalanabilir etiket:** Depolama aygıtları için `Kingston 64 GB USB Bellek (S.No: …)` gibi hazır etiket; şablon ayarlardan değiştirilebilir. "Tümünü kopyala" ile bütün bilgiler düz metin olarak panoya.
- **Hız ve sahte bellek testi:** Gerçek yazma/okuma hızı; tam kapasite testi boş alanı test verisiyle doldurup geri okuyarak "64 GB yazıp 8 GB çıkan" sahte bellekleri ve arızalı sektörleri yakalar. Test dosyaları iş bitince silinir, mevcut dosyalara dokunulmaz.
- **Gezgin sağ tık menüsü:** Bir USB sürücüye sağ tıklayınca **UsbLens ▸ Etiketi kopyala / Tüm bilgileri kopyala / UsbLens'te göster**. Pencere açılmadan kopyalar, yönetici izni gerekmez (Windows 11'de "Diğer seçenekleri göster" altında).
- **Ayarlar:** Her zaman üstte, kapatınca sistem tepsisine küçült, Windows ile başlat, küçültülmüş başlat; depolama aygıtı takılınca uygulamayı öne getir / sürücüyü Gezgin'de aç; açılışta güncelleme denetimi.
- Sistem tepsisi simgesi (Göster / Ayarlar / Çıkış), tek örnek çalışma.
- Daraltılabilir kenar çubuğu (`Ctrl+B`), koyu / açık tema, Türkçe / İngilizce arayüz, `Ctrl+F` arama, `F5` yenile.

## USB güvenliği

- **BadUSB uyarısı:** Hem klavye hem depolama gibi davranan cihazlar ve klavye taklidi yapabilen programlanabilir
  kartlar (Arduino, Digispark, Raspberry Pi Pico, Teensy, Adafruit…) işaretlenir. Klavye tespiti Windows'un
  HID klavye kayıtlarından, cihazın asıl USB aygıtına kadar izlenerek yapılır.
- **Yeni klavye uyarısı:** Bilgisayara ilk kez takılan klavyeler için uyarı (saldırı cihazları genelde sıradan bir klavye gibi görünür).
- **Beyaz liste:** VID + PID (+ isteğe bağlı seri no) ile güvenilir cihaz listesi. Listede olmayan cihaz takılınca
  **uyar** veya **engelle** (cihazı devre dışı bırakır, yönetici yetkisi gerekir). Kapsam: yalnızca depolama veya tüm USB cihazları.
- **USB yazma koruması:** Tek tıkla bütün USB bellekleri salt okunur yapar (Windows'un kendi `StorageDevicePolicies` ayarı; yönetici izni gerekir, bellek yeniden takılınca etkinleşir).
- **Dosya etkinliği günlüğü:** USB belleğe yazılan, silinen ve adı değişen dosyaları zaman, cihaz ve kullanıcıyla kaydeder; CSV/JSON olarak dışa aktarılır. (USB'den bilgisayara yalnızca kopyalanan, yani okunan dosyaları Windows bildirmez; bunlar görünmez.)
- **Olay günlüğü:** Windows yalnızca son takılma zamanını saklar; UsbLens her takma/çıkarmayı zaman, kullanıcı ve
  uyarılarla `%APPDATA%\com.yunus.usblens\events.jsonl` dosyasına yazar. CSV / JSON olarak dışa aktarılabilir.

Bu kontroller Rust tarafında çalışır; uygulama tepsideyken de uyarı ve engelleme yapılır.
Kural motoru ve testleri: [`src-tauri/src/security.rs`](src-tauri/src/security.rs).

> Not: Bu bir uyarı aracıdır, tam bir uç nokta koruma (EDR) çözümü değildir. Kötü niyetli bir cihaz bilinen bir
> klavyenin kimliğini taklit edebilir; beyaz liste ve uyarılar riski azaltır ama sıfırlamaz.

## Ekran görüntüleri

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/details.png" alt="Cihaz ayrıntıları" /><br/><sub><b>Cihaz ayrıntıları ve işlemler</b> — seri no, VID/PID, tarihler, devre dışı bırak / güvenli çıkar / kaldır</sub></td>
    <td width="50%"><img src="docs/screenshots/timeline-light.png" alt="Zaman çizelgesi" /><br/><sub><b>Zaman çizelgesi</b> (açık tema) — hangi cihaz ne zaman takıldı / çıkarıldı</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/security.png" alt="BadUSB uyarısı" /><br/><sub><b>BadUSB uyarısı</b> — hem klavye hem depolama gibi davranan cihaz</sub></td>
    <td width="50%"><img src="docs/screenshots/events.png" alt="Olay günlüğü" /><br/><sub><b>Olay günlüğü</b> — her takma/çıkarma, kullanıcı ve uyarılar</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Ayarlar" /><br/><sub><b>Ayarlar</b> — bildirimler, sesli uyarı, pencere, depolama aygıtları, güncellemeler</sub></td>
    <td width="50%"><img src="docs/screenshots/main-en.png" alt="English UI" /><br/><sub><b>English UI</b> — Türkçe / İngilizce arayüz</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/export.png" alt="Dışa aktarma" /><br/><sub><b>Dışa aktarma</b> — HTML rapor, CSV, JSON</sub></td>
    <td width="50%" align="center"><img src="docs/screenshots/about.png" alt="Hakkında" width="70%" /><br/><sub><b>Hakkında</b></sub></td>
  </tr>
</table>

> Ekran görüntüleri örnek (demo) veriyle alınmıştır.

## Kurulum

[Releases](https://github.com/yunuskayax/USBLens/releases/latest) sayfasından indirin:

- **`UsbLens-setup.exe`** — kurulum dosyası (her zaman en son sürüm)

<p align="center"><img src="docs/screenshots/installer.png" alt="Kurulum sihirbazı" width="500" /></p>

Kurulum yönetici izni istemez (kullanıcı başına kurulur), Türkçe ve İngilizce arayüzlüdür.
Gereksinim: Windows 10/11 ve WebView2 (Windows 11'de hazır gelir).

İmzasız sürümlerde SmartScreen uyarısı çıkabilir: *Ek bilgi → Yine de çalıştır*.

## Kod imzalama

Windows sürümleri GitHub Actions'ta derlenip imzalanır; ayrıntılar ve kurulum için
[docs/KOD-IMZALAMA.md](docs/KOD-IMZALAMA.md), politika için [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org)
*(SignPath Foundation programına kabul edildikten sonra geçerlidir).*

## Mimari

```
src/                 React + TypeScript arayüz (Vite)
src-tauri/src/
  lib.rs             Tauri komutları (list_devices, set_device_enabled, eject_device, export_devices…)
  model.rs           Ortak veri modeli, VID/PID/seri ayrıştırma, sınıflandırma (+ birim testleri)
  export.rs          CSV / JSON / HTML rapor üretimi
  platform/win.rs    Windows arka ucu: SetupAPI + CfgMgr32 (windows-sys)
  platform/mock.rs   Windows dışı sistemler için örnek veri (arayüz geliştirme)
```

Windows tarafında veri şu kaynaklardan gelir:

| Ne | Nasıl |
|---|---|
| Cihaz listesi (geçmiş dahil) | `SetupDiGetClassDevsW("USB" / "USBSTOR")`, `DIGCF_PRESENT` olmadan |
| Ad, sınıf, servis, tarihler | `SetupDiGetDevicePropertyW` + `DEVPKEY_Device_*` (`FirstInstallDate`, `LastArrivalDate`, `LastRemovalDate`, `IsPresent`, `ConfigFlags`…) |
| Sürücü harfi | `\\.\X:` → `IOCTL_STORAGE_GET_DEVICE_NUMBER` ↔ disk arayüzü → `CM_Get_Parent` ile USB üst cihazı |
| Devre dışı / etkin | `DIF_PROPERTYCHANGE` (`DICS_ENABLE` / `DICS_DISABLE`) |
| Kaldır | `DiUninstallDevice` |
| Güvenli çıkar | `CM_Request_Device_EjectW` |
| Canlı izleme | `CM_Register_Notification` (`GUID_DEVINTERFACE_USB_DEVICE`) → `usb-event` |

> Tarih özellikleri (`LastArrivalDate` vb.) Windows 8 ve sonrasında vardır. Uygulama Windows 10/11 hedefler.

## Geliştirme gereksinimleri

- Windows 10/11
- [Rust](https://rustup.rs) (stable, MSVC araç zinciri) ve Visual Studio C++ Build Tools
- Node.js 20+
- WebView2 (Windows 11'de hazır gelir)

## Geliştirme

```bash
npm install
npm run tauri dev       # geliştirme
npm run tauri build     # kurulum dosyası: src-tauri/target/release/bundle/nsis
```

Sadece arayüz üzerinde çalışmak için (Windows gerekmez, örnek veriyle açılır):

```bash
npm run dev             # http://localhost:1420
```

Testler ve Windows kodunu başka bir işletim sisteminde tip kontrolü:

```bash
cd src-tauri
cargo test
RUSTFLAGS="--cfg usblens_check" cargo check   # win.rs'i Linux/macOS'ta derler (bağlamadan)
```

## Güncelleme denetimi

Uygulama yeni sürümü doğrudan **GitHub Releases** üzerinden kontrol eder: en son yayınlanmış
Release'in etiketindeki sürüm numarasını (`v0.2.5` gibi) yüklü sürümle karşılaştırır, yeni sürüm
varsa Release notlarını gösterir.

**Uygulama içi güncelleme:** "Şimdi güncelle" düğmesi `UsbLens-setup.exe` dosyasını indirir
(yalnızca bu reponun Release'lerinden), GitHub'ın verdiği **SHA-256** özetiyle doğrular ve kurulumu
pasif modda (`/P /R /UPDATE`) başlatır: uygulama kapanır, ayarlar ve kısayollar korunarak güncellenir
ve yeniden açılır. Bağlantılar Windows sertifika deposuyla doğrulanır (kurum/okul ağlarında da çalışır).
### Yeni sürüm yayınlama

1. [`src/changelog.json`](src/changelog.json) dosyasına yeni sürümün maddelerini ekle
   (`new` / `improved` / `fixed`, Türkçe ve İngilizce). Sürüm numarasını `package.json`,
   `src-tauri/Cargo.toml` ve `src-tauri/tauri.conf.json` içinde güncelle.
   `node scripts/changelog.mjs md` ile `CHANGELOG.md` yenilenir.
2. GitHub'da `vX.Y.Z` etiketli bir Release yayınla (açıklamayı boş bırakabilirsin).
3. Birkaç dakika içinde kurulum dosyası eklenir ve Release açıklaması changelog'dan doldurulur.

Kullanıcılar sürüm notlarını uygulamada **Ayarlar → Güncellemeler** bölümünde görür; güncellemeden sonraki
ilk açılışta **Yenilikler** penceresi gösterilir. Yeni sürüm varken o sürümün notları GitHub'dan okunur.

GitHub'a ulaşılamazsa yedek olarak `https://usblens.com/latest.json` ([`site/latest.json`](site/latest.json)) okunur.

Güvenlik için uygulama yalnızca `usblens.com` ve `github.com` bağlantılarını açar.
Ayarlar `%APPDATA%\com.yunus.usblens\settings.json` dosyasında saklanır.

## Yönetici yetkisi

Listeleme ve güvenli çıkarma standart kullanıcıyla çalışır. **Devre dışı bırakma ve kaldırma** yönetici
yetkisi ister. Alt çubuktaki "Yönetici olarak yeniden başlat" bağlantısı uygulamayı UAC ile yeniden açar.

## Yol haritası

- [ ] WPD (MTP telefon) ve Bluetooth cihazları için ek numaralandırma
- [ ] `setupapi.dev.log` ayrıştırma (kayıt defteri temizlenmiş olsa bile ilk takılma tarihi)
- [ ] Uzak bilgisayar / çevrimdışı kayıt defteri (`SYSTEM` hive) inceleme
- [ ] Beyaz liste: yalnızca izinli seri numaralarına izin ver, diğerlerinde uyar
- [ ] Doğrudan PDF dışa aktarma, imzalı rapor

## Web sitesi

**https://usblens.com** — tanıtım sitesi `site/` klasöründe ve GitHub Pages ile yayınlanır. Alan adı kurulumu: [docs/ALAN-ADI.md](docs/ALAN-ADI.md).

## Geliştirici

Yunus Kaya — [usblens.com](https://usblens.com)

## Lisans

MIT
