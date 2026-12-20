import type { Messages } from './en';

export const tr: Messages = {
  title: 'f75morph',
  unofficial: 'Resmi olmayan araç, AULA ile bağlantısı yoktur.',
  status: {
    heading: 'Klavye',
    notConnected: 'Bağlı değil',
    notAnswering: 'Cevap vermiyor (muhtemelen uykuda), tekrar deneniyor…',
    unreachable: 'Klavyeye ulaşılamadı.',
    mode: 'Mod',
    unknown: 'bilinmiyor',
    refresh: 'Yenile',
  },
  link: { receiver: '2.4G alıcı', bluetooth: 'Bluetooth', wired: 'Kablo' },
  mode: { windows: 'Windows', mac: 'Mac', android: 'Android' },
  target: {
    heading: 'Bu bilgisayar',
    hint: 'Klavye buraya her bağlandığında bu moda alınır.',
  },
  auto: 'Otomatik mod',
  switchNow: 'Şimdi geç',
  autostart: 'Açılışta başlat',
  working: 'Uygulanıyor…',
  error: 'Bir sorun oluştu: {message}',
  retry: 'Tekrar dene',
};
