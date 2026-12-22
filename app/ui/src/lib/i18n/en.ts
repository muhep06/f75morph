export const en = {
  title: 'F75 Morph',
  unofficial: 'Unofficial tool, not affiliated with AULA.',
  status: {
    heading: 'Keyboard',
    notConnected: 'Not connected',
    notAnswering: 'Elsewhere or asleep, retrying…',
    unreachable: 'Could not reach the keyboard.',
    mode: 'Mode',
    unknown: 'unknown',
    refresh: 'Refresh',
  },
  link: { receiver: '2.4G receiver', bluetooth: 'Bluetooth', wired: 'Cable' },
  mode: { windows: 'Windows', mac: 'Mac', android: 'Android' },
  target: {
    heading: 'This computer is',
    hint: 'The keyboard is switched to this mode whenever it connects here.',
  },
  auto: 'Automatic mode',
  switchNow: 'Switch now',
  applying: 'Applying…',
  autostart: 'Start at login',
  error: 'Something went wrong: {message}',
  retry: 'Retry',
  close: 'Close',
};

export type Messages = typeof en;
