# Mimari: çalışma akışı, modül, seçenek ve tasarım

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

- Mimari çalışma şablonu katlar, stiller, bloklar ve pafta kurar; açık çizimde farkı önce söyler, birimi kullanıcı
  seçmedikçe değiştirmez. (0346 §1, 0659)
- Etkin aracın ayarları görünür paneldedir; yeni araçta panel ayarların başına kayar. (0657, 0686)
- Komutun iki harfli adı vardır; Mimari'ye özel adlar `catalog/v1/names-mimari.json`'dadır. (8002)
- Bir seçenek harfi Mimari'nin her aracında aynı anlamdadır. Terim istemde, panelde ve Öznitelikler'de aynıdır. (8003)
- Komut geçmişi okunur Türkçe özet yazar; kimlik ve alanlar Ayrıntı'dadır. (8004)
- Bina nesnesinin bağlamı sekme, sağ tık menüsü ve karttır. (8017)
- Şerit bina işleriyle başlar: Duvar, Yerleştir, Mahal, Donatı, Düzenle, Belgele, Proje. (8015)
- Donatı duvara yaslanır; donatının kullanım alanı denetimde ölçülür. (8024, 8025)
- Oda modülü tanımdır: örnekler güncellenir, yerel istisna korunur, bağımsızlaştırılan örnek modülden çıkar. (0775)
- Modüle üye eklenir, çıkarılır; elle değişen nesne tanınır; katlar tekrarlanır ve hedefte aynısı olan yeniden
  kopyalanmaz. (0779, 0796, 0810)
- Çok katlı modül kata göre yerleşir; tek katı ayrıca yerleştirilebilir. (0796, 0811)
- Tasarım seçenekleri alternatifleri tutar; seçilen seçenek çizimde, paftada, metrajda ve çizelgede görünür. (0788)
- Bileşimler seçenekleri bir araya getirir; görünüş tarifi ve iki bileşim karşılaştırılabilir. (0808, 0809)
- Kütüphane malzemesi projenin malzeme tablosuna alınır; malzeme kimliği stil, duvar ve döşemeyi bağlar. (0785, 0791)
- Mimari maddeleri gerçek pencerede, gerçek fare ve klavyeyle kabul edilir. (8000)
- Büyük binada değişikliğin adımı yalnız ulaştığı parçayı ve çizelgeyi okur. (0782)

## Başlangıç, oda ve mutfak

- Yeni Mimari projesi Zemin kat, m birimi, 1:100 ve Mimari sekmesiyle açılır; duvar aracı Dış duvar 25 ile başlar.
  (8007)
- Mimari nesne, türünün EK-4 katmanına yazılır; katman ilk nesneyle açılır, anahtar kapatılabilir. (8008)
- Oda aracında mahalin adı A ile yazılır; duvarları duran yerde yalnız mahal ve etiketi yazılır. (8052)
- Oda içine tıklanarak seçilir ve kenar tutamacından büyütülür; bağ geçirmezse kart bunu yerinde söyler. (8023)
- Oda modülü kolon, merdiven, rampa, döşeme ve eğri duvar da taşır; akslara bağlı kolon modüle alınmaz. (8050)
- Mutfak dizisi (`cad.casework.run`) yol boyunca dolapları, cihazları ve tezgâhı tek adımda yazar; L ve U köşede kör
  modül olur. (0706, 0727)
- Dizi kalıcıdır: modülün eni değişince sonrakiler kayar, duvarı izler. (0727)
