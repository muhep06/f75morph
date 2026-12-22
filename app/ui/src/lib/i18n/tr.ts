import type { Messages } from './en';

export const tr: Messages = {
  title: 'F75 Morph',
  unofficial: 'Resmi olmayan araç, AULA ile bağlantısı yoktur.',
  status: {
    heading: 'Klavye',
    notConnected: 'Bağlı değil',
    notAnswering: 'Başka cihazda ya da uykuda, tekrar deneniyor…',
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
  applying: 'Uygulanıyor…',
  autostart: 'Açılışta başlat',
  error: 'Bir sorun oluştu: {message}',
  retry: 'Tekrar dene',
  close: 'Kapat',
};
