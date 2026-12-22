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
  access: {
    heading: 'Input Monitoring is needed',
    why: "macOS shows this keyboard's settings channel as part of the keyboard itself. To read and change the mode, F75 Morph needs the Input Monitoring permission.",
    privacy: 'F75 Morph does not read, record or send anything you type.',
    open: 'Allow',
    steps: 'In System Settings, open Privacy & Security → Input Monitoring and turn on F75 Morph.',
    granted: 'Permission granted. Restart F75 Morph for it to take effect.',
    restart: 'Restart',
  },
};

export type Messages = typeof en;
