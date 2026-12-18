# winget'e ekleme

Amaç: herkes UsbLens'i şu komutla kurabilsin:

```powershell
winget install UsbLens
```

Paket kimliği: `YunusKaya.UsbLens`. Bildirim dosyaları (manifest) bu repoda,
`winget/manifests/y/YunusKaya/UsbLens/<sürüm>/` altında.

## 1. İlk sürümü elle göndermek (bir kez)

1. https://github.com/microsoft/winget-pkgs adresine gidip sağ üstten **Fork** deyin.
2. Kendi fork'unuzda **Add file → Create new file** deyin. Dosya adı kutusuna şunu yazın
   (her `/` yeni bir klasör açar):
   `manifests/y/YunusKaya/UsbLens/0.4.0/YunusKaya.UsbLens.yaml`
   ve bu repodaki aynı adlı dosyanın içeriğini yapıştırın.
3. Diğer 3 dosya için: aynı `0.4.0` klasöründeyken **Add file → Upload files** deyip
   `winget/manifests/y/YunusKaya/UsbLens/0.4.0/` içindeki kalan dosyaları sürükleyin.
   (İlk dosyayı commit ederken 4. adımdaki gibi yeni dal açın; sonraki yüklemeleri aynı dala yapın.)
4. "Commit changes" kısmında **Create a new branch** seçip `usblens-0.4.0` adını verin, **Propose changes** deyin.
5. Açılan sayfada **Create pull request** deyin. Başlık: `New package: YunusKaya.UsbLens version 0.4.0`
6. Microsoft'un botları paketi otomatik test eder (kurulum, sessiz kurulum, virüs taraması).
   Genelde 1-3 gün içinde birleştirilir. PR'daki bot yorumlarını takip edin; bir şey isterlerse bana gönderin.

## 2. Sonraki sürümler (otomatik)

`.github/workflows/winget.yml`, her Release'in kurulum dosyaları eklendikten sonra
winget-pkgs'e yeni sürüm için otomatik PR açar. Bir kez şu ayar gerekir:

1. GitHub → **Settings → Developer settings → Personal access tokens → Tokens (classic)**
   → **Generate new token (classic)**. Ad: `winget`, süre: istediğiniz kadar, yetki: yalnızca **public_repo**.
2. USBLens reposu → **Settings → Secrets and variables → Actions → New repository secret**.
   Ad: `WINGET_TOKEN`, değer: az önce oluşan token.

Token yoksa iş akışı hiçbir şey yapmadan geçer. İlk sürüm winget'e girmeden otomatik güncelleme çalışmaz.
