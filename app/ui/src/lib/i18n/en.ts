export const en = {
  title: 'f75morph',
  unofficial: 'Unofficial tool, not affiliated with AULA.',
  status: {
    heading: 'Keyboard',
    notConnected: 'Not connected',
    notAnswering: 'Not answering (probably asleep), retrying…',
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
  autostart: 'Start at login',
  working: 'Applying…',
  error: 'Something went wrong: {message}',
  retry: 'Retry',
};

export type Messages = typeof en;
